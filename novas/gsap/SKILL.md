---
name: gsap
description: "Escreve e conserta código GSAP em React/TanStack Start e Astro: useGSAP, timeline, ScrollTrigger (pin, scrub, snap), SplitText, Flip, MorphSVG, Draggable. Use quando o pedido envolver GSAP, animação presa ao scroll, seção pinada, parallax, pin que pula, animação que duplica ou pisca ao carregar. Para decidir se anima, com que curva e duração, use motion."
---

# GSAP

Vale para `gsap` 3.13 ou mais novo e `@gsap/react` 2. Curva, duração e se a animação deve existir são decisões da skill
`motion`; aqui fica o código.

## Situação

| O pedido | O que fazer |
|---|---|
| Animação em componente React | `useGSAP` com `scope`, na seção React |
| Página ou script Astro | seção Astro |
| Pin, scrub, snap, scroll horizontal, `batch`, Lenis | leia `references/scrolltrigger.md` antes de escrever |
| Texto por letra ou linha, layout que muda, morph, traço, arrastar | escolha na tabela de plugins e leia `references/plugins.md` |
| Pin pula, trigger dispara no lugar errado | "Diagnóstico" em `references/scrolltrigger.md` |
| Conteúdo pisca ao carregar | seção "Entrada sem piscar" |
| Animação duplicada, presa no meio ou que some no segundo clique | seções React e "Conflito entre tweens" |
| Hover, fade ou troca de cor sem sequência | CSS resolve; não traga GSAP só para isso |

## Registro e licença

- Registre cada plugin uma vez, no topo do módulo: `gsap.registerPlugin(useGSAP, ScrollTrigger)`. Sem o registro, o
  bundler pode descartar o import (`sideEffects: false`), e a falha só aparece no build de produção.
- Todos os plugins são gratuitos, inclusive em projeto comercial, e vêm no pacote público `gsap`: SplitText, MorphSVG,
  DrawSVG, Inertia, ScrollSmoother. `.npmrc` com token, `npm.greensock.com` e Club GSAP são instruções antigas.
- A licença não é MIT. Ela proíbe usar GSAP em construtor visual de animação que concorra com o do Webflow. Avise o Gui
  se o projeto for uma ferramenta desse tipo.
- `GSDevTools`, `MotionPathHelper` e `markers: true` ficam só em desenvolvimento.

## React e TanStack Start

```tsx
gsap.registerPlugin(useGSAP, ScrollTrigger);

const root = useRef<HTMLElement>(null);
const { contextSafe } = useGSAP(
  () => {
    const mm = gsap.matchMedia();
    mm.add("(prefers-reduced-motion: no-preference)", () => {
      gsap.from(".item", { y: 24, autoAlpha: 0, stagger: 0.06 });
    });
    mm.add("(prefers-reduced-motion: reduce)", () => {
      gsap.set(".item", { autoAlpha: 1 });
    });
  },
  { scope: root },
);
const onSelect = contextSafe(() => gsap.to(".marker", { x: 40 }));
```

- **StrictMode** roda o efeito duas vezes em desenvolvimento. Com `useEffect` sem `revert()`, o segundo `from()` lê como
  destino o valor já alterado pelo primeiro, e o elemento fica preso em `opacity: 0`. `useGSAP` reverte sozinho. Se
  precisar de `useEffect`, use `gsap.context(fn, root)` e devolva `() => ctx.revert()`.
- **`scope`** limita os seletores ao componente. Sem ele, `.item` pega a página inteira.
- **O que nasce depois do efeito fica fora da limpeza**: handler, `setTimeout`, `onComplete` e tudo depois de um `await`.
  Embrulhe em `contextSafe` e remova os listeners manuais na função de cleanup.
- **`dependencies` não reverte a cada mudança.** Por padrão, a animação antiga fica viva até o unmount e a nova se soma a
  ela. Passe `revertOnUpdate: true` quando a animação precisar ser refeita do zero; mantenha o padrão quando ela deve
  continuar de onde está.
- **`matchMedia` já cria o próprio contexto.** Dentro de `useGSAP` ele é revertido junto; não o embrulhe em
  `gsap.context()`.
- **SSR:** importar e registrar plugin no topo do módulo é seguro no servidor. Tween com seletor e `matchMedia().add()`
  quebram lá, então ficam dentro do hook.
- **Plugin usado em uma rota só:** `await import("gsap/MorphSVGPlugin")`, registre e crie a animação dentro de
  `contextSafe`.
- **Troca de rota:** o cleanup do `useGSAP` mata os triggers da página que sai. `ScrollTrigger.getAll().forEach(t => t.kill())`
  mataria também os do layout persistente. Se a rota nova abrir na rolagem da antiga, chame
  `ScrollTrigger.clearScrollMemory()`.

## Astro

- Script de módulo roda **uma vez só** com `<ClientRouter />`; nas navegações seguintes ele é ignorado. Crie em
  `astro:page-load`, que também dispara na primeira carga, e reverta em `astro:before-swap`:

```ts
let mm: gsap.MatchMedia | undefined;

document.addEventListener("astro:page-load", () => {
  const hero = document.querySelector<HTMLElement>("[data-hero]");
  if (!hero) return;
  mm = gsap.matchMedia(hero);
  mm.add("(prefers-reduced-motion: no-preference)", () => {
    gsap.from("[data-line]", { yPercent: 100, stagger: 0.08 });
  });
});
document.addEventListener("astro:before-swap", () => mm?.revert());
```

- Sem `<ClientRouter />`, `astro:page-load` não dispara: chame a função direto no script.
- Ilha React usa `useGSAP` normalmente, e o Astro a desmonta na troca de página. Uma ilha com `transition:persist` não
  desmonta: os triggers dela continuam vivos e precisam de `ScrollTrigger.refresh()` depois da troca.
- `<ClientRouter />` desliga as próprias transições com reduced motion, mas não o seu código GSAP.

## Entrada sem piscar

O HTML do servidor é pintado antes de o JavaScript rodar, então `from()` mostra o estado final, some e anima. Esconda no
CSS com `visibility: hidden` e anime com `gsap.from(el, { autoAlpha: 0 })`, que devolve a visibilidade.

Com isso, o conteúdo passa a depender do JavaScript para aparecer. Todo ramo do `matchMedia`, inclusive o de reduced
motion, precisa revelar o elemento. `clearProps: "all"` nele devolve o `hidden` do CSS e o faz sumir. Não esconda assim
o texto principal nem o elemento de LCP.

## Conflito entre tweens

- `from()` usa o valor **atual** como destino. Se puder ser disparado de novo no meio, o destino vira um valor
  intermediário. Use `fromTo()`, ou crie a animação uma vez e chame `restart()`.
- `from()` e `fromTo()` aplicam o estado inicial na criação. No segundo tween da mesma propriedade e elemento, passe
  `immediateRender: false`.
- Dois tweens disputando a mesma propriedade: `overwrite: "auto"` no mais novo mata só a parte que conflita.
- `clearProps` com qualquer transform (`x`, `scale`) limpa o transform inteiro.
- Entrada por GSAP e hover por `transition: transform` no mesmo elemento brigam. Separe em dois elementos.
- ScrollTrigger vai na timeline ou num tween solto, nunca num tween filho de timeline.

## Qual plugin

| Preciso de | Use | Em vez de |
|---|---|---|
| Animar entre dois layouts do DOM | `Flip` | animar `width`, `top`, `left` |
| Texto por letra, palavra ou linha | `SplitText` com `autoSplit` | spans à mão |
| Desenhar traço de SVG | `DrawSVGPlugin` | calcular `dashoffset` à mão, se o GSAP já estiver na página |
| Transformar uma forma em outra | `MorphSVGPlugin` | igualar pontos de path à mão |
| Mover por um caminho | `MotionPathPlugin` | sequência de `x`/`y` |
| Arrastar com inércia | `Draggable` e `InertiaPlugin` | velocidade calculada à mão |
| Direção de roda ou swipe sem posição de scroll | `Observer` | `ScrollTrigger` |
| Rolar até um ponto | `ScrollToPlugin`, ou `lenis.scrollTo` se o repo usa Lenis | os dois juntos |
| Scroll suave | o que o repo já tem (Lenis ou `ScrollSmoother`) | um segundo suavizador |

## Desempenho

- Anime `x`, `y`, `scale`, `rotation` e opacidade. Tamanho e posição de layout passam por `Flip`.
- Valor que muda a cada `pointermove`: `gsap.quickTo(el, "x", { duration: 0.4, ease: "power3" })`, criado uma vez. Um
  `gsap.to()` por evento empilha tweens.
- `will-change` só no elemento que se move. Num ancestral de pin, ele quebra o `position: fixed`.
- Muitos cards entrando na tela: `ScrollTrigger.batch`. Loop infinito fora da tela: pause com `onToggle`.

## Pronto quando

- Nenhum tween, trigger ou listener sobra depois de sair da página e voltar: `ScrollTrigger.getAll().length` não cresce.
- Com reduced motion, todo o conteúdo aparece e nada se desloca.
- Em StrictMode, a entrada roda uma vez e termina no estado do CSS.
- Com `markers` ligados, start e end batem depois de redimensionar e depois de as fontes carregarem. Então remova-os.
- O build de produção anima igual ao dev.
