---
name: code
description: >-
  Método pra código em TypeScript e Go em três situações: achar a causa de bug ou lentidão (debug, "tá quebrado",
  flaky), escrever com teste primeiro (TDD, red-green, teste de integração) e desenhar ou refatorar módulo (interface,
  seam, "onde isso mora", deixar testável). Animação travando é `motion`; visual de componente é `interface`;
  permissão e ameaça é `secure-by-design`.
---

# Código

## Qual é a situação

| O pedido | Faça |
|---|---|
| Algo quebra, falha às vezes, ficou lento ou "parou de funcionar" | Leia `references/debugging.md` e monte o loop que reproduz antes de teorizar |
| Feature ou fix com teste primeiro; pedido de teste de integração | Leia `references/test-first.md` |
| Desenhar interface, refatorar módulo, decidir em que camada algo mora, código difícil de testar | Leia `references/module-design.md` |
| O compilador ou o erro já aponta a linha e a causa | Corrija e rode de novo o comando que falhou; ele já é o loop |
| Pergunta ("por que isso quebra?", "esse módulo tá bom?") | Investigue e responda com causa e proposta, sem editar o repo. Harness de reprodução vai pra pasta temporária |

As situações se encadeiam. O bug termina num teste de regressão, então `debugging.md` usa as regras de teste abaixo. Se
não houver lugar bom pra esse teste, o problema é de desenho: relate e só então abra `module-design.md`. Refatorar o que
está em volta de um bug é outro pedido.

## Vocabulário

Use estes termos sempre com o mesmo sentido:

- **Módulo**: qualquer coisa com interface e implementação, de uma função a uma fatia que cruza camadas.
- **Interface**: tudo que quem chama precisa saber. Inclui tipos, invariantes, ordem de chamada, modos de erro,
  configuração e desempenho; é mais que o `interface` do TypeScript ou do Go.
- **Seam**: o lugar onde a interface mora e onde dá pra trocar o comportamento sem editar ali. O teste fica no seam.
- **Adapter**: o que ocupa um seam, como o cliente gRPC em produção e o fake em memória no teste.
- **Profundo**: muito comportamento atrás de uma interface pequena. **Raso**: interface quase tão complexa quanto o
  que ela esconde.

"Serviço" fica reservado pro processo de domínio ou de platform que fala gRPC.

## Onde cada regra mora e onde se testa

| Camada | O que mora ali | O que o teste prova |
|---|---|---|
| Domínio (`backend/domain/*`) | A regra de negócio | O resultado da regra, pela interface do caso de uso |
| BFF (`backend/bff/*`) | Orquestração e mapeamento campo a campo | O mapeamento, o erro devolvido e que a identidade veio da claim, com o serviço de domínio trocado no seam gRPC |
| Web e mobile | Apresentação e estado de tela | O que a pessoa consegue fazer, em vez do HTML cosmético |

Se um teste do BFF precisa de um cálculo pra saber o valor esperado, a regra está na camada errada. Serviços de domínio
não se chamam entre si; quem junta os dois é o BFF.

## Teste que vale

- **Passa pela interface pública.** Se um refactor sem mudança de comportamento quebra o teste, ele está preso à
  implementação. Contar chamada, checar ordem interna e testar método privado são os sinais.
- **Confere pelo mesmo lado que usa.** Depois de `createUser`, leia com `getUser` em vez de consultar a tabela.
- **O valor esperado vem de fora do código**: literal conhecido, exemplo resolvido ou spec. Recalcular o total com o
  mesmo `reduce` da implementação passa sempre e nunca discorda dela.
- **Troca só o que está na borda do sistema**: API de terceiro, serviço do outro lado da rede, tempo, aleatoriedade e,
  às vezes, disco. Pra banco, prefira um banco de teste. Módulo seu, no mesmo processo, roda de verdade.
- **Nome diz a capacidade**: "paciente sem consulta não entra no NPS", em vez de "chama `calcNps`".
- **Poucos e certos.** Um teste que falha quando a regra quebra vale mais que quarenta smokes que só abrem a página.

A implementação resolve o caso geral. Se o teste estiver errado, diga isso em vez de moldar o código a ele.

## Regras das três situações

- Leia o `AGENTS.md` do repo e, se existirem, o `CONTEXT.md` e os ADRs da área. O vocabulário de lá vence o daqui.
- Quem roda os testes é o subagente de teste que o `AGENTS.md` global manda (Haiku 5.5, esforço alto). Passe o comando
  exato e o resultado esperado; peça de volta o comando, a saída relevante e o veredito. Reaproveite o mesmo subagente
  durante o ciclo. Se você já é um subagente, rode direto.
- Redija segredo e dado de paciente (`<REDACTED>`) antes de mostrar comando, log, HAR ou payload. O loop lê credencial
  de variável de ambiente, e do artefato capturado você cita só as linhas que carregam o sinal.
- Reproduza e teste em ambiente local ou de desenvolvimento. Produção, só com autorização explícita do Gui.
- Tipagem de verdade: tipo gerado do proto, inferência, `unknown` com narrowing. Um `any` ou cast no caminho pode
  esconder o bug que você procura.

## Pronto quando

- O comando que prova o resultado rodou nesta sessão, depois da última edição, e você diz qual foi e o que deu.
- Bug: o cenário original ficou verde, e existe teste de regressão ou a explicação de por que não há seam pra ele.
- Teste primeiro: cada teste novo foi visto vermelho, pelo motivo certo, antes do código que o deixou verde.
- Desenho: nenhum chamador precisa saber algo que a interface não diz, e os testes dos módulos rasos absorvidos saíram.
- Não sobrou log de debug, harness descartável nem comentário descrevendo o comportamento antigo.
