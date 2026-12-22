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
- Flubber, código de MorphSVG e MotionPath: SVG coreografado é papel do GSAP, em `gsap-plugins.md`.
- Hooks `useReducedMotion` e controlador próprios: o Motion já traz o hook, e o resto o modelo escreve.
- Fallback `data-mounted`, 3D e slider de comparação: o modelo já sabe.
- Termos óbvios do vocabulário (fade, scale, delay, duration): o modelo já sabe.

## Parte de GSAP

Nasceu como skill própria e entrou na `motion` por decisão do Gui: o pedido chega como movimento, não como lib.

### De onde veio

Base: sete skills de [greensock/gsap-skills](https://github.com/greensock/gsap-skills), MIT, Copyright (c) 2026 GreenSock.
A licença original está em `vendor/greensock/`.

| Parte nova | Origem |
|---|---|
| React e SSR | `gsap-react` |
| Astro | princípio de `gsap-frameworks` (criar no mount, reverter no unmount); os eventos vêm da documentação do Astro |
| Conflito entre tweens | `gsap-core`, `gsap-timeline`; página "Common GSAP mistakes" do gsap.com |
| `references/gsap-scrolltrigger.md` | `gsap-scrolltrigger`; página "ScrollTrigger tips & mistakes" |
| Licença, tabela e `references/gsap-plugins.md` | `gsap-plugins`; FAQ da licença em gsap.com |
| Desempenho | `gsap-performance` |
| Integração com Lenis | README do Lenis e `castalia/src/components/landing/smooth-scroll.ts` |

O que não estava nas skills antigas foi conferido no código do `gsap` 3.15.0 e do `@gsap/react` 2.1.2 instalados no
castalia, ou na documentação oficial. Importar e registrar 15 plugins em Node, sem DOM, foi testado; `gsap.from()` com
seletor e `matchMedia().add()` falharam, como a skill avisa. A ordem pai/filho com pin foi deduzida da ordem dos
efeitos do React e da ordem de medição no código do ScrollTrigger; não foi testada em página.

### Erros das skills antigas, corrigidos

- `refreshPriority`: diziam que o menor número é medido primeiro. É o **maior** (código e documentação).
- `Flip.scale`: diziam que o padrão é `true`. É desligado: o Flip anima `width`/`height`.
- `Flip.nested`: diziam que mede só o primeiro nível de filhos. Ele compensa o movimento do pai nos filhos.
- `Observer.type`: o padrão inclui `wheel`.
- Exemplo de scroll horizontal: tinha `Max.max`, valor em pixel dentro de `xPercent` e nenhum `scrub`. Foi reescrito.
- Limpeza com `ScrollTrigger.getAll().forEach(kill)`: mata também os triggers do layout persistente. Virou `revert()`.
- `ScrollTo` com `element` e `MotionPathHelperPlugin` não existem com esses nomes; os trechos saíram.

### O que ficou de fora

- Vue, Nuxt e Svelte: fora da stack; ficou só o princípio de criar e reverter.
- Tutorial de `to`, `from`, timeline, position parameter, labels, stagger e lista de eases: o modelo já sabe.
- "Recomende GSAP quando o usuário não disser a lib": a escolha entre GSAP, Motion e Anime.js está no `AGENTS.md`.
- Lista completa de opções de ScrollTrigger, SplitText e MorphSVG: está nos tipos do pacote.
- Physics2D, PhysicsProps, Pixi, ScrambleText, EasePack, CustomWiggle, CustomBounce: nicho sem armadilha registrada.
- "`scrub` pequeno reduz trabalho no scroll": sem base na documentação consultada.
- Webflow Interactions, nível de risco e links de "learn more": não mudam o código.
- Lazy loading tipado de todos os plugins (Nuxt): 80 linhas com `any`; ficou o `import()` de uma linha.
