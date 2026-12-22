# Origem de `code`

Destilada de três skills de Matt Pocock (`mattpocock/skills`, MIT, Copyright (c) 2026 Matt Pocock). O aviso de licença
está em `vendor/mattpocock/LICENSE` e precisa continuar no repo depois da troca.

| Parte nova | Veio de |
|---|---|
| `SKILL.md`, vocabulário | `codebase-design/SKILL.md` |
| `SKILL.md`, teste que vale | `tdd/SKILL.md`, `tdd/tests.md`, `tdd/mocking.md` e a seção Testes do `AGENTS.md` |
| `SKILL.md`, implementação geral | `claude-prompting-best-practices.md`, "Avoid focusing on passing tests" |
| `SKILL.md`, camadas, tipagem e quem roda o teste | `AGENTS.md` |
| `references/debugging.md` | `diagnosing-bugs/SKILL.md` |
| `references/test-first.md` | `tdd/SKILL.md`, `tdd/mocking.md` |
| `references/module-design.md` | `codebase-design/SKILL.md`, `DEEPENING.md`, `DESIGN-IT-TWICE.md` |

## Mudou em relação ao original

- Seam de teste: o original exige confirmação sempre; aqui só com interface pública nova ou ambiguidade.
- Desenhar duas vezes: o original sempre sobe três ou mais subagentes; aqui só em interface cara de errar, por causa do `AGENTS.md`.
- "Service" era termo proibido no glossário; na stack do Gui ele nomeia o processo gRPC e ficou com esse sentido.
- Pergunta não edita o repo: regra do `AGENTS.md` aplicada a diagnóstico e a avaliação de módulo.

Acrescentado por mim, fora das fontes:

- `go test -count=1` e `-race -count=100` (tradução do "loop 100×" pra Go) e `pprof`.
- Erro de compilação não conta como vermelho.
- Atalho pro erro que já aponta a causa, sem passar pelas seis fases.

## Ficou de fora

- `scripts/hitl-loop.template.sh`: depende de `read` num terminal interativo, que o shell do agente não tem; virou passos no chat.
- Exemplos de código em Jest e Stripe: o modelo já sabe escrever; a regra de cada um ficou em uma linha.
- Diagramas de módulo profundo e raso: repetem a definição.
- "Rejected framings" e "Relationships" do glossário: sobrou só o que muda decisão.
- Termos "leverage" e "locality": explicados em frase comum, sem virar jargão novo.
- Frases de incentivo ("be aggressive", "refuse to give up", "superpower"): ênfase sem instrução.
- Checklists no fim de cada fase: viraram uma condição de saída.
- `agents/openai.yaml` das três: metadado do Codex, fora do formato do briefing.
