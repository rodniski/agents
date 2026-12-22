# Origem da `agent-docs`

## De onde veio

| Parte | Fonte |
|---|---|
| Ponteiro com condição, poda, regra num lugar só, critério de pronto, dizer o positivo, termo conhecido, dividir skill | `vendor/mattpocock/writing-for-agents` (Matt Pocock, MIT): `SKILL.md` e `SKILL-MECHANICS.md` |
| Frontmatter, terceira pessoa, um nível de referência, índice, scripts, 3 cenários, sessão nova, liberdade conforme o risco | Anthropic, "Skill authoring best practices" |
| Motivo junto da regra, exemplos variados | Anthropic, "Prompting best practices" |
| `opus-5-6.md` | Anthropic, "Prompting Claude Opus 5.6" e "What's new in Claude Opus 5.6". Os textos A a D são citação literal. |
| 150 linhas, 400 caracteres, situação primeiro, corpo em português | Briefing desta leva de skills |
| Pastas, `ensure-redirects`, uso raro de `disable-model-invocation` | `~/.agents/README.md` |
| Symlink que vira texto no Windows | Visto em 22/12/2026 no repo `castalia`: `CLAUDE.md` é symlink no git e, no disco, um arquivo de 9 bytes. |
| Diagnóstico de disparo e de regra ignorada, roteiro de enxugar | Montado aqui a partir das regras de description, ponteiro e poda das duas primeiras fontes. |

## O que ficou de fora

- "Context load" e "cognitive load" como vocabulário: a consequência prática está na tabela de lugares.
- Router skill: resolve excesso de skills manuais, e as do Gui disparam sozinhas.
- Skill manual sempre que só for usada à mão (Matt Pocock): o `README.md` reserva isso pra ação destrutiva.
- "Corte da description a identidade que o corpo já diz" (Matt Pocock): a Anthropic pede o que faz e quando usar.
- "MUST" e caixa alta pra reforçar (best practices): ficou o motivo ao lado da regra.
- Checklist pra copiar na resposta: o critério de pronto cobre.
- Nome em gerúndio: é sugestão do guia; a leva usa substantivos curtos.
- Exemplos em Python e BigQuery e a seção de runtime da API: fora da stack.
- Papel no prompt e tags XML: servem mais a prompt de aplicação que a skill ou `AGENTS.md`.
- Cache de 1 hora, compactação, exibição de progresso e nota pós-recusa: configuração de API, deixada pra `claude-api`.
- Texto literal do lembrete de comando lento: foi feito pra aplicação enviar durante a tarefa.

## Na troca

- `AGENTS.md`: a linha `writing-for-agents` vira `agent-docs`.
- `README.md`, "Conventions": diz que a description traz só o quando. O padrão novo pede o que faz e quando.
- A tabela de skills do `AGENTS.md` repete as descriptions. O Codex não carrega `skills/`, segundo o `README.md`, e depende dela.
