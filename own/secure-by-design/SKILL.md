---
name: secure-by-design
description: >-
  Desenha e revisa a segurança de uma feature antes do ship, com threat model curto e controles pra stack do Gui. Usar
  ao mexer em auth, sessão, cookie, API ou RPC, permissão, upload, webhook, admin, secrets, dado clínico ou PII, e em
  pedidos como "nascer seguro", "isso tá seguro?" ou review de segurança. Incidente em andamento fica fora; bug comum é
  `code`.
---

# Secure by design

Segurança entra no desenho, antes do ship. O contexto é a Med4U: clínicas oncológicas, web em TanStack Start, BFF em Go
com Connect, domínio em gRPC, mobile nativo. Segredo e dado clínico ficam fora do bundle, do log e do git.

## Qual é a situação

| O pedido | Faça |
|---|---|
| Feature nova ou alterada que toca um item da lista abaixo | O método inteiro, antes de implementar |
| Review de segurança de PR ou código pronto | Passos 1 a 5 sobre o diff; relate cada furo com arquivo, linha, como se explora e o conserto |
| Pergunta sobre um desenho | Responda com os casos de abuso que ele deixa abertos, sem editar |
| Incidente em andamento | Diga que esta skill não cobre triagem e siga o que o Gui decidir |

Itens que acionam:

- login, sessão, cookie, JWT, refresh, logout;
- rota ou RPC pública, ou com scope novo;
- upload, download, export, link assinado;
- admin, impersonation, bypass, feature flag perigosa;
- webhook, fila, worker com efeito colateral;
- PII, dado clínico, audit log;
- CORS, CSP, iframe, `postMessage`;
- secrets, CI, Terraform, IAM, NetworkPolicy.

## Método

1. **Fronteira de confiança.** Quem chama: browser, mobile, outro serviço, admin? O que vem dele e não merece confiança?
2. **O que proteger.** Token, dado clínico, ação destrutiva, dinheiro, operação.
3. **Casos de abuso.** De 3 a 5 jeitos concretos de quebrar **esta** feature. Passe por IDOR, replay, escalada de scope,
   path traversal, SSRF e mass assignment, e fique com os que se aplicam.
4. **Controles.** Pra cada caso, o que o desenho já cobre e o que falta neste PR.
5. **Fail-closed.** Sem auth ou sem config, a rota nega ou o serviço não sobe.
6. **Implemente** e volte aos casos de abuso: cada um ainda está fechado no código final?

## Controles por camada

### BFF (Go, Connect)

- Toda RPC passa pelo gate de JWT e scope na borda. O BFF continua sem regra de domínio.
- A identidade vem da claim, nunca de um campo do request.
- Scope por serviço e por RPC. Privilégio extra se confere no handler, pra um papel ADM não liberar tudo por acidente.
- JWT em RS256 com JWKS. Com HS256, quem valida também consegue emitir, então ele fica fora da borda.
- Web usa cookie httpOnly; mobile usa Bearer. Se o BFF é dono do cookie, o token não passa por `localStorage`.
- CORS com origin explícita e credentials; `*` não convive com cookie.
- Erro pro client é genérico (401, 403, `Unavailable`). O detalhe vai pro log, sem PII.

### Domínio e platform (gRPC interno)

- Chamada interna leva metadata de serviço (`*-service-token`) e o id do usuário de máquina. Caller externo não chega aqui.
- O domínio valida a entrada de novo, porque o BFF pode ter bug.
- Só o gateway de platform fala com o legado (Tasy/Oracle). Front, BFF e domínio passam por ele.

### Web (TanStack Start)

- **Server function é endpoint.** Dá pra chamá-la sem passar pela rota que a usa. `beforeLoad` protege a navegação, não o
  dado: ponha o middleware de auth em cada server function que lê ou grava dado privado, e valide a entrada com
  `.validator()`.
- **Loader também roda no browser** durante a navegação. Segredo se lê dentro do handler da server function; o loader a
  chama e recebe só o que a tela precisa.
- **Env:** tudo com prefixo `VITE_` entra no bundle. Segredo fica sem prefixo e se lê por request, dentro do handler, em
  vez de no topo do módulo.
- **CSRF:** o app sem `src/start.ts` recebe a proteção das server functions automaticamente. Ao criar esse arquivo,
  adicione `createCsrfMiddleware()` à mão, senão ela some. Ela cobre só as server functions; chamada direta do browser
  ao BFF depende do `SameSite` do cookie e da origin aceita lá. `SameSite=None` exige `Secure` e abre mão dessa defesa.
- **Cache:** resposta que depende de quem está logado leva `private` com `Vary: Cookie, Authorization`; dado clínico leva
  `no-store`.
- **XSS:** dado de usuário passa pelo escape do React, sem `dangerouslySetInnerHTML`.

### Arquivos

- Upload com allowlist de tipo e limite de tamanho. Conteúdo de usuário não é servido como HTML executável.
- Link de download ou do GED: expiração curta e permissão conferida no id do recurso. Aqui mora o IDOR clássico.

### Mobile

- Token no Keychain ou Keystore, fora do log.
- Mesmos scopes do proto. Esconder o botão não é autorização.
- Certificate pinning só se o time já tem processo pra rotacionar; sem ele, trocar o certificado derruba o app.

### Log e auditoria

- Auditoria guarda quem, quando e o id do que foi acessado, sem o payload clínico.
- Log leva `request_id`. Senha e token ficam fora sempre; `cd_medico` fica fora do stack de erro se a política do repo
  proíbe.

### Infra, quando a feature mexe nela

- Service account do workload com o menor privilégio. NetworkPolicy default deny onde o repo já usa.
- Segredo no Secret Manager ou no Infisical. Se um segredo entrou no git ou num PR, avise o Gui pra rotacionar: apagar a
  linha não basta.

## Threat model no PR

Quando a feature é sensível ou o risco é P1/P2, inclua na descrição do PR:

```markdown
### Threat model (mínimo)
- Boundary: …
- Assets: …
- Abuse cases: …
- Controles neste PR: …
- Residual / follow-up: …
```

Se não houver PR, entregue o mesmo bloco na resposta. Em review de PR, rode junto do `/code-review`.

## Pronto quando

- Cada caso de abuso aponta pro controle que o fecha, com arquivo e linha, ou está em Residual com o motivo.
- O caminho negado foi testado: sem token, com scope errado e com id de outra pessoa, a resposta é uma recusa.
- Nenhum segredo ou dado clínico aparece no diff, no bundle ou no log que a feature escreve.
