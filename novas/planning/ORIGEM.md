# Origem de `planning`

Destilada de três skills de Matt Pocock (`mattpocock/skills`, MIT, Copyright (c) 2026 Matt Pocock), nas versões que
estavam em `vendor/mattpocock/`; `wayfinder` já tinha corpo em português. O aviso de licença está em
`vendor/mattpocock/LICENSE` e precisa continuar no repo depois da troca.

| Parte nova | Veio de |
|---|---|
| `SKILL.md`, grelhar | `grilling/SKILL.md` |
| `SKILL.md`, handoff | `handoff/SKILL.md` |
| `references/project-map.md` | `wayfinder/SKILL.md` e `wayfinder/references/github-ops.md` |
| `SKILL.md`, tabela grelhar ou mapear | Escrita nova, pedida na tarefa; o "não force mapa" é da `wayfinder` |

## Mudou em relação ao original

- **Erro corrigido:** `github-ops.md` mandava `issue_id` com `gh api -f`, que envia string; a API pede inteiro, então é `-F`. O tipo foi conferido na documentação REST do GitHub.
- Criar issues passa por um rascunho no chat, porque agora o modelo pode acionar a skill sozinho e issue é visível pro time.
- `handoff` e `wayfinder` perderam o `disable-model-invocation`.
- Fatos: o original manda subagente sempre; aqui só em investigação longa, por causa do `AGENTS.md`.
- O tipo `prototype` aponta pra `visual-direction`, que substitui a skill antiga.

Acrescentado por mim, fora das fontes:

- A lista do que entra no handoff (estado, tentativas falhas, não verificado); o original pedia um resumo e as skills.
- Comando de sub-issue e filtro da fronteira por extenso; o original só dizia "preferir a API".
- Reler o corpo do mapa antes de gravar.

## Ficou de fora

- Formato de rodada com emojis e setas: contraria o `AGENTS.md`; ficaram número, decisão e recomendação.
- Bloco de certo e errado da `wayfinder`: repetia as regras do corpo.
- Siglas HITL e AFK: viraram a coluna "Com o Gui?".
- Comandos `gh` duplicados entre `SKILL.md` e `github-ops.md`: ficou uma cópia.
- `gh label create --force ... || true`: sobrescreve label existente e esconde falha.
- Metadados `harness`, `platform`, `argument-hint` e `agents/openai.yaml`: o briefing pede só `name` e `description`.
