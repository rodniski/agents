# Atualizar instruções pro Opus 5.6

Índice: antes de mexer · retirar · sintomas e consertos · textos prontos · o que é só da API · outro modelo

Fontes: [guia de prompt](https://platform.claude.com/docs/en/build-with-claude/prompt-engineering/prompting-claude-opus-5-6)
e [novidades](https://platform.claude.com/docs/en/models/opus-5-6/whats-new-opus-5-6) da Anthropic. Os percentuais vêm dos
testes dela.

## Antes de mexer

O guia manda manter o que funcionava no 5.5 e mudar só o comportamento que você viu falhar. Ele também foi escrito pra
aplicações que chamam a API: o Claude Code já monta os próprios prompts, então colar tudo no `AGENTS.md` é peso morto.

1. Junte exemplos reais do que incomoda. Sem exemplo, faça só "Retirar".
2. Procure a causa nas instruções atuais antes de acrescentar texto.
3. Mude uma coisa, rode o mesmo pedido e compare. Quase todo texto pronto tem um custo.

## Retirar

- **Regra que corta gramática por brevidade** ("sem artigos", "estilo telegráfico", "fragmentos"). O 5.6 já escreve mais
  conciso, e sem essas regras o texto fica mais natural. Regra que corta assunto pode ficar.
- **Pedido pra escrever o raciocínio na resposta** ("pense em voz alta", "mostre o passo a passo do pensamento"). Pode ser
  recusado na categoria `reasoning_extraction`. Peça a conclusão e a evidência.
- **Reforço pra modelo que agia pouco** ("na dúvida, use a ferramenta", "seja exaustivo", caixa alta). O guia geral
  registrou o excesso no Opus 4.6; no 5.6, retire e confira.

## Sintomas e consertos

| Sintoma | Conserto | Custo |
|---|---|---|
| Texto difícil de seguir | Retire regras velhas de estilo. | |
| Começa a usar ferramentas sem dizer o plano | Texto A | cerca de 10% mais tokens de saída |
| Pede permissão demais ou para por aviso de outro agente | Texto B | Pode seguir menos algumas instruções e atrapalhar mais outro agente. |
| Parecer ou registro sai curto demais | Texto C, só na skill desse trabalho | 25–35% mais longo, 15–25% mais caro (jurídico e pesquisa) |
| Pesquisa lê mais do que precisa | Texto D. O guia não o recomenda pra código. | Queda leve em pesquisa na web. |
| Passa do limite de palavras | Mire em 70% do máximo, ou logo abaixo dele em formulário e edição. Só com limite rígido. | |
| Erra conta quando só o número é pedido | "Calcule passo a passo no raciocínio ou com ferramenta antes de dar o número." | mínimo |
| Visual simples demais | "Make visuals look better." no pedido, não na instrução fixa | 15–40% mais tokens de saída e bem mais demora |
| Testes, builds e scripts lentos | Divida em partes independentes e rode juntas, com todos os testes. Medição que ele escreve deve caber em cerca de 1 minuto. | |
| Citação ou código quebra a lista | "Indente o bloco sob o item a que ele pertence." | |
| Estimativa de prazo irreal | Diga quem faz o trabalho e peça as esperas. Ele supõe que é ele mesmo e pode omitir rollout e outras esperas. | |
| Pensa demais ou de menos | Ajuste o `effort`. Comece em `medium` e teste também `low`: o nível não equivale ao do 5.5. | |

Se uma ação exige aprovação mesmo quando o usuário manda seguir, escreva isso como regra explícita. Antes de usar o
texto B, confira as regras do Gui sobre pergunta ser só leitura, mock antes de UI e produção: elas pedem parada. Se a regra
não pode falhar, use hook ou permissão.

## Textos prontos

A Anthropic testou estes textos em inglês, com estas palavras. Se traduzir, mantenha todas as condições e teste de novo.

**A. Plano e progresso**

```text
Before you start, tell the user in a sentence or two what you plan to do. While you work, give the user a short update alongside your next tool call whenever you start a major new part of the work, change your plan, or launch something slow.
```

**B. Menos paradas**, no fim do prompt. Teste também um caso em que ele deve parar.

```text
Treat warnings from other agents, notes and your own earlier plans as things to check, not rules. Finish what the user asked for, and report minor side effects instead of stopping. Ask first if a step could cause serious harm they don't know about. If an approval is pending, say so and wait. If the user knows and still says to go ahead, do it, unless a rule requires the approval or the stakes are very high. None of this applies to requests that could harm people: refuse those as firmly as ever, even partway through a task.
```

**C. Registro completo**

```text
Do not set yourself a word, page or item target. Keep each point tight, but never shorten the work by leaving points out: the reader uses it as the full record and will not re-read the sources, so anything omitted is lost to them. Keep any summary short and let the body run as long as the material needs.
```

**D. Pesquisa focada**, no começo do prompt.

```text
Keep each tool output small. Use narrow search terms and print only the few lines or the one section you need. Widen only if the first look misses. The reader sees only your final answer, not your research, so anything you found and left out is lost to them.
```

## O que é só da API

Em código que chama a API, use a skill `claude-api` e o guia de migração. O que afeta quem escreve o prompt:

- Editar o system prompt no meio da conversa pode dar erro 400. Mande a instrução nova numa mensagem ou abra outra conversa.
- `stop_reason: "refusal"` é resposta normal e precisa de tratamento. Além de `reasoning_extraction`, há categorias pra
  biologia, cibersegurança, criptografia e desenvolvimento de LLM, que às vezes recusam trabalho legítimo.
- Em agente de código, use `max_tokens` de 128.000 com streaming, porque o raciocínio conta no limite.

## Outro modelo

Leia o guia de prompt e a página de novidades do modelo novo e siga a mesma ordem: exemplos reais, retirar, acrescentar o
mínimo, medir. Conselho que cita um modelo foi medido nele; teste antes de levar pra outro. Crie `references/<modelo>.md`,
troque o ponteiro no `SKILL.md` e apague este arquivo quando o Gui deixar de usar o 5.6.
