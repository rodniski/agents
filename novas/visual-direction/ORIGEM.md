# Origem de `visual-direction`

## De onde veio

Fontes MIT: taste-skill (Leonxlnx), skills do Emil Kowalski, ui-ux-pro-max (Next Level Builder). As licenças estão em
`vendor/taste-skill/LICENSE`, `vendor/emilkowalski/LICENSE` e `vendor/ui-ux-pro-max/LICENSE`.

| Arquivo | Fonte |
| --- | --- |
| `SKILL.md`, "Ambição" | Guia do Opus 5.6 da Anthropic, "Ask for more polished visual work" |
| `SKILL.md`, padrão de IA, cor, tipografia, imagem | `design-taste-frontend`; "Frontend design" das boas práticas da Anthropic |
| `SKILL.md`, precedência e mock antes | `AGENTS.md` |
| `references/landing.md` | `design-taste-frontend`, com limites de desempenho repetidos em `high-end-visual-design` |
| `references/redesign.md` | `redesign-existing-projects` e a seção 11 de `design-taste-frontend` |
| `references/presets.md` | `high-end-visual-design`, `minimalist-ui`, `industrial-brutalist-ui` |
| `references/variations.md`, `assets/picker.html` | `prototype` (Emil Kowalski) |
| `references/catalog.md` | `ui-ux-pro-max` e a regra de uso do `AGENTS.md` |

Escrito por mim, sem fonte antiga: a "ideia dona", a seção de art déco e clássico (histórico do Gui, código do Fólio e o
par de fontes do catálogo), a exceção de geometria no SVG, o que fazer quando nenhuma variação serve, e os avisos de
contraste (calculados: `#787774` sobre `#F7F6F3` dá 4,14:1; `#E61919` sobre `#F4F4F0` dá 4,22:1).

## O que ficou de fora

- **Proibição total de travessão**: regra de texto, e o assunto é da `writing`.
- **Esqueletos GSAP e regras de curva**: são da `gsap` e da `motion`.
- **Mapa de design systems (Fluent, Carbon, Polaris, GOV.UK) e apêndices de links**: ele não usa nenhum.
- **Next.js, RSC, `next/font`**: fora da stack.
- **Vocabulário de ~50 efeitos**: o modelo já conhece os nomes.
- **Contrato da "Block Library"**: descreve arquivos que nunca existiram.
- **Checklist de ~55 itens**: repetia o corpo; virou o critério de pronto.
- **Persona, "$150k agency", "roll the dice"**: teatro.
- **Rótulo em caixa alta antes de todo título** (premium): contradiz `design-taste-frontend`, que o trata como o sinal de
  IA mais comum.
- **"Todo elemento entra animado"** (premium e minimalista): briga com movimento com propósito, da `motion`.
- **`<div>` imitando janela de software** (minimalista): contradiz a regra de captura real.
- **Textos de código inventados e marcas decorativas** (brutalista): enfeite sem dado.
- **"Raio variado em tudo"** (redesign) contra **"um raio só"** (taste): ficou um sistema com papel definido.
- **Modo escuro obrigatório em toda página**: quem decide é o projeto.
- **Limite de 5 variações** e **só por invocação** (prototype): ele pede a quantidade e o disparo é por contexto.
- **Dados do ui-ux-pro-max**: seguem em `vendor/`. Se essa pasta sair, `references/catalog.md` quebra.

## Corrigido

- **Seletor**: as variações eram texto em `innerHTML`, o que não deixava ligar evento nem limpar timer. Agora cada uma tem
  `mount(root)` e pode devolver limpeza. A barra também rola quando há muitas variações.
- **Comando do catálogo**: apontava pra `skills/`, que é gerada; agora aponta pra `vendor/`.
- **Nesta máquina o comando não roda**: não há Python, só o atalho da Microsoft Store. Testei com um Python 3.13 portátil
  em pasta temporária e funcionou; por isso a skill traz a leitura direta dos CSV.
