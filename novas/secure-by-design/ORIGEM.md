# Origem de `secure-by-design`

Reescrita de `own/secure-by-design/SKILL.md`, do Gui (MIT). O método, a lista de gatilhos, os controles por camada e o
threat model mínimo são dele.

| Parte nova | Veio de |
|---|---|
| Gatilhos, método, BFF, domínio, arquivos, mobile, log, infra, template de PR | Skill do Gui |
| Identidade pela claim, nunca por campo do request | `AGENTS.md` |
| Web em TanStack Start (server function, loader, env, CSRF, cache) | Documentação oficial do TanStack Start, guias "Server Functions" e "Environment Variables", consultados em 2026-12-22 |
| Tabela de situações e critério de pronto | Escrita nova |

## Corrigido

- SvelteKit virou TanStack Start: `{@html` virou `dangerouslySetInnerHTML`, e `PUBLIC_*` virou `VITE_*`.
- "Cuidado com `None` sem Secure" estava incompleto: `SameSite=None` exige `Secure`, e o risco maior é perder a defesa de CSRF.
- "Só helix/plataforma" virou "o gateway de platform", termo do `AGENTS.md`.

## Acrescentado por mim

- O motivo de RS256 e de pinning em uma frase.
- Avisar pra rotacionar segredo que entrou no git.
- Testar o caminho negado (sem token, scope errado, id de outra pessoa) como critério de pronto.

## Ficou de fora

- Bloco de certo e errado: repetia as regras das camadas.
- Rótulos "checklist mental" e "suco": a lista ficou, o rótulo não.
- Metadados `harness` e `platform`: o briefing pede só `name` e `description`.
