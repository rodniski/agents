# Origem

Fontes, todas MIT: Emil Kowalski (`vendor/emilkowalski`, © 2026) e iart.ai (`vendor/iart-ai`, © 2026). Os dois `LICENSE`
precisam continuar no repo depois da troca.

## De onde veio cada parte

| Parte nova | Skill antiga |
| --- | --- |
| `SKILL.md`, roteiro, curvas e durações | `animate`, `emil-design-eng`, `STANDARDS.md` da `review-animations` (Emil) |
| `SKILL.md`, papéis de cada biblioteca e loop que repinta | `AGENTS.md` do Gui |
| `receitas.md` | `RECIPES.md` da `animate` e `emil-design-eng` (Emil); lista virtualizada e saída 20% mais curta, `animate-expo` |
| `gestos-e-molas.md` | `apple-design`, `animate`, `animate-expo` (Emil, a partir das WWDC da Apple) |
| `svg.md` | `svg-animation` (iart.ai) |
| `transicao-de-pagina.md` | `page-transition-animation` (iart.ai), refeita para TanStack e Astro |
| `movimento-reduzido.md` | `accessible-animation` (iart.ai); trecho de oscilação e brilho, `apple-design` (Emil) |
| `revisar-e-auditar.md` | `review-animations`, `improve-animations`, `find-animation-opportunities` (Emil) |
| `vocabulario.md` | `animation-vocabulary` (Emil), traduzida e invertida |

Informação que não estava nas skills antigas, conferida em 22/12/2026:

- **Motion 13.4.4** (código instalado no castalia): mola por tempo zera a velocidade; `x` e `scale` ficam fora da lista de
  valores acelerados; `reducedMotion` vem como `"never"` e não alcança a string `transform`.
- **TanStack Router 1.170.39** (código instalado): `viewTransition`, `types`, `__TSR_index` e o `Outlet` que lê da store.
- **Astro**: guia oficial de view transitions.
- **GSAP**: anúncio da 3.13 e a skill `gsap-plugins`.
- `stiffness` e `damping` da tabela de molas são a conversão matemática do amortecimento e da resposta da Apple.
- `touch-action`, limpeza em `astro:before-swap` e "Pinning" no vocabulário são tradução minha do princípio para a web.

## Erros corrigidos

- As receitas de arrasto do Emil soltam em mola `duration` + `bounce` e prometem manter a velocidade. O Motion atual a
  descarta. Troquei por `stiffness` + `damping`.
- A `svg-animation` diz que o MorphSVG é gratuito desde a 3.12. É desde a 3.13.
- A `svg-animation` manda preservar ids e logo depois usar `prefixIds`, que os renomeia. Agora há uma ordem.
- O exemplo de Flubber recalculava o interpolador a cada frame. Saiu junto com o Flubber.

## Conflitos e o que venceu

- **Saída `ease-in` (iart.ai) × nunca `ease-in` (Emil):** Emil.
- **UI até 300ms × modal e drawer até 500ms × toast de 400ms (tudo Emil):** 300ms com exceções nomeadas; modal cai para 300ms.
- **Reset global em `*` (iart.ai) × manter opacidade e cor (Emil):** por componente.
- **Fechar por velocidade de 0.11 × projetar o destino (Apple):** projeção no sheet; 0.11 no toast.
- **`x`/`scale` fora da GPU (Emil) × documentação atual do Motion, que diz o contrário:** ficou com Emil, porque o código da
  13.4.4 confirma.

## O que ficou de fora

- Frase de abertura obrigatória, persona e tom: teatro sem ganho.
- `emil-design-eng`, filosofia, Sonner e construção de componente: fica com a `interface`.
- `apple-design`, materiais, tipografia, oito princípios e processo: não é movimento; fica com `interface` ou `visual-direction`.
- `animate-expo`, Reanimated, Gesture Handler, Expo Router: o mobile é nativo.
- Next.js, `template.tsx`, FrozenRouter, `next-view-transitions`: fora da stack.
- Entrega em HTML único com `?t=N` e os scripts `seek-shot.sh`: os scripts citados não existem no repo.
- Modos `quick`, `deep`, `execute`, `reconcile` e subagente por categoria: o `AGENTS.md` já rege delegação.
- Formato obrigatório de tabela antes/depois e de veredito em seis níveis: virou sugestão.
- "Fade puro na entrada é erro": exagero; crossfade é legítimo.
- Flubber, código de MorphSVG e MotionPath: SVG coreografado é papel do GSAP, na skill `gsap`.
- Hooks `useReducedMotion` e controlador próprios: o Motion já traz o hook, e o resto o modelo escreve.
- Fallback `data-mounted`, 3D e slider de comparação: o modelo já sabe.
- Termos óbvios do vocabulário (fade, scale, delay, duration): o modelo já sabe.
