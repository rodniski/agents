---
name: brief
description: >-
  Entende e organiza um pedido grande ou solto antes de executar: objetivo, contexto, limites e critério de pronto. Use por
  conta própria quando o pedido abrir projeto, tela ou feature nova, vier com várias ideias misturadas ou tiver mais de uma
  leitura possível, e quando o Gui quiser um prompt pra outra IA. Achar furo num plano é da planning; skill e AGENTS.md são
  da agent-docs.
---

# Brief

O brief diz ao agente o que ele não tem como adivinhar. O que o modelo já faz bem fica de fora.

## Situação

| O pedido | O que fazer |
|---|---|
| Pedido grande ou solto pra executar aqui | Monte o brief pra você. Mostre só o que entendeu, em duas ou três linhas com as suposições, e siga executando |
| A dúvida muda o resultado e errar sai caro (apaga, publica, refaz muita coisa) | Pergunte antes, com a sua recomendação |
| Prompt pra outra IA ou outra sessão | Monte o brief completo, sem depender desta conversa, e entregue num bloco de código |
| "Melhora esse prompt" | Reescreva e diga em até três linhas o que mudou e por quê |
| Pedido que já está claro | Diga que está claro e execute. Brief de tarefa pequena só atrasa |

## Montar

1. **Junte o que já existe:** a conversa, o `AGENTS.md`, os arquivos citados. Procure antes de perguntar.
2. **Separe o que ele disse do que você supôs.** Suposição entra marcada, pra ele corrigir de relance.
3. **Pergunte só o que muda o resultado** e não dá pra descobrir: no máximo três perguntas, cada uma com a sua
   recomendação.
4. **Escreva** com as partes que o caso pede:

```markdown
**Objetivo:** o resultado, pra quem e por quê
**Contexto:** arquivos, links, o que já foi tentado e descartado
**Direção:** as escolhas já feitas, com as palavras dele
**Fora:** o que não mexer
**Pronto quando:** condições que dá pra checar
**Supus:** o que ele ainda não confirmou
```

## Regras

- Preserve a intenção e as palavras que carregam gosto. "Meio Tony Stark" diz mais que "interface futurista".
- Dê o motivo das restrições. O agente estende o motivo a casos que o brief não previu.
- Descreva o que quer, em vez de listar o que evitar.
- Peça resultado e evidência. Pedir pro modelo escrever o raciocínio na resposta pode ser recusado no Opus 5.6.
- Em pedido visual, peça acabamento alto de forma explícita, porque o Opus 5.6 entrega simples quando ninguém pede mais.
- Ao pedir prazo de trabalho que pessoas vão fazer, diga isso: o modelo estima como se fosse ele.

## Pronto quando

- Um agente que não viu a conversa saberia por onde começar e quando parar.
- Nada no brief contradiz o que ele disse, e toda suposição está marcada.
- Ele leu o que você entendeu antes de o trabalho aparecer pronto, ou o pedido era só o texto do prompt.
