# Formato de skill

## Pasta

```
~/.agents/own/<nome>/
  SKILL.md                  até 150 linhas (o guia da Anthropic aceita 500)
  references/<assunto>.md   só o que alguns casos usam
  scripts/                  se houver passo frágil ou repetido
```

`~/.agents/skills/` é gerada. Depois de criar ou remover uma skill, rode `~/.agents/bin/ensure-redirects`, que refaz os
symlinks. Pasta real criada dentro de `skills/` só gera aviso. Skill de um repo mora no repo.

## Frontmatter

- `name`: até 64 caracteres, minúsculas, números e hífen. Não pode conter `anthropic` nem `claude`. Nome que diz o
  assunto; `utils` e `helper` não dizem.
- `description`: até 400 caracteres aqui (o limite técnico é 1.024), sem tag XML. Diz o que a skill faz, quando usar e o
  limite com a vizinha.
- `disable-model-invocation: true`: só pra skill que causa dano se disparar sozinha, como deploy. O agente deixa de
  enxergar a skill, outras skills não conseguem chamá-la e o Gui precisa lembrar que ela existe.

A description segue este molde, em terceira pessoa, com o termo mais forte no começo:

```yaml
description: <O que faz>. Use <situações, nas palavras que o Gui digita>. <Pedido vizinho> é com <outra skill>.
```

## Corpo

Nesta ordem:

1. Uma ou duas frases com o princípio que decide os casos não previstos.
2. **Situação:** "se o pedido é X, faça Y / leia Z". O agente acha o caminho dele sem ler o resto.
3. As regras que valem em todos os casos.
4. **Pronto quando:** condições que dá pra checar.

Português direto, com termo técnico, código e nome de API em inglês. Código de exemplo só no detalhe que o modelo erraria.

## Referências

- O que todo caso usa fica no `SKILL.md`. O que só alguns usam desce.
- Um nível só: toda referência é apontada pelo `SKILL.md`. Arquivo citado dentro de outra referência tende a ser lido pela
  metade.
- Passou de 100 linhas, abre com índice.
- Nome que diz o conteúdo (`page-transition.md`) e caminho com `/`, inclusive no Windows.
- Informação com prazo de validade, como o guia de um modelo, fica em arquivo próprio e fácil de trocar.

## Quando dividir

Divida em duas skills quando o Gui pediria cada uma com palavras diferentes ou quando outra skill precisa chamar só uma
parte. Cada descrição nova pesa em toda sessão; se o gatilho é o mesmo, fique com uma skill e use referências.

## Scripts

- Diga se é pra rodar ("rode `scripts/valida.ts`") ou ler ("veja o algoritmo em `scripts/valida.ts`").
- O script trata o erro e diz como corrigir: "campo `data` não existe; os campos são `inicio` e `fim`".
- Toda constante leva o motivo do valor.
- Liste as dependências e como instalar.
- Em lote ou ação destrutiva: gere o plano num arquivo, valide com script e só então execute.
- Ferramenta MCP vai com o nome completo, `Servidor:ferramenta`, senão o agente pode não achar.
