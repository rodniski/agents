# Plugins do GSAP

## Conteúdo
- SplitText
- Flip
- MorphSVG
- DrawSVG e MotionPath
- Draggable, Inertia e Observer
- CustomEase

## SplitText

As linhas dependem da fonte e da largura. Dividir antes de a fonte carregar corta o texto no lugar errado. Use
`autoSplit`, crie a animação **dentro** de `onSplit` e **devolva** o tween; assim o plugin refaz e sincroniza sozinho.

```ts
SplitText.create(heading, {
  type: "lines",
  mask: "lines",
  autoSplit: true,
  onSplit: (self) => gsap.from(self.lines, { yPercent: 100, stagger: 0.08 }),
});
```

- `mask` cria o recorte de cada unidade com `overflow: clip`; dispensa wrapper à mão. Aceita um tipo só.
- Divida só o que vai animar. `chars` sozinho quebra palavra no meio da linha: use `"words,chars"` ou `smartWrap: true`.
- Letra desloca ao dividir por causa do kerning: `font-kerning: none; text-rendering: optimizeSpeed`.
- `text-wrap: balance` atrapalha a divisão. SVG `<text>` não é suportado.
- O padrão `aria: "auto"` põe `aria-label` no elemento e esconde os pedaços. Se houver link dentro do texto, use
  `aria: "none"` e uma cópia só para leitor de tela.
- Dentro de `useGSAP` ou `gsap.context()`, o `revert()` é automático.

## Flip

`Flip.getState(alvos)`, muda o DOM, `Flip.from(state, vars)`. No React, o DOM só muda depois do commit: capture antes do
`setState` e anime no efeito.

```tsx
const before = useRef<Flip.FlipState | null>(null);

const toggle = () => {
  before.current = Flip.getState(gsap.utils.toArray(".card", root.current));
  setOpen((open) => !open);
};

useGSAP(
  () => {
    if (!before.current) return;
    Flip.from(before.current, { duration: 0.5, ease: "power2.inOut", absolute: true });
    before.current = null;
  },
  { scope: root, dependencies: [open] },
);
```

- Por padrão, o Flip anima `width` e `height`. `scale: true` usa transform: mais leve, mas distorce texto e borda durante
  o movimento.
- `absolute: true` evita que flex e grid empurrem os vizinhos durante a animação.
- `nested: true` quando pai e filho estão entre os alvos, para o movimento do pai não se somar ao do filho.
- `simple: true` pula os cálculos de rotação, escala e skew. Só serve se nenhum container tiver esses transforms.
- Se o React recria o nó, dê o mesmo `data-flip-id` ao antigo e ao novo.
- Cor, raio e afins só entram se forem capturados: `Flip.getState(alvos, { props: "borderRadius,backgroundColor" })`.
- `onEnter` e `onLeave` recebem os elementos que surgiram ou sumiram. Quem sai fica escondido, a menos que use `absolute`.

## MorphSVG

- Para morfar `circle`, `rect`, `ellipse` ou `line`, converta antes: `MorphSVGPlugin.convertToPath("circle, rect")`. Isso
  troca o elemento no DOM, então busque a referência depois.
- Forma que se cruza ou vira do avesso: rode uma vez com `shapeIndex: "log"`, copie o número do console e fixe-o. Path com
  vários segmentos usa array.
- Quina no meio do morph: tente `type: "rotational"`; depois `curveMode: true` ou `smooth: "auto"` (3.14+).
- Segmentos casados errado: `map: "position"` ou `"complexity"`. Se nenhum servir, separe em vários paths.
- Primeiro frame lento: `precompile: "log"` uma vez e cole o resultado. Não resolve engasgo durante o tween; para isso,
  simplifique o SVG.

## DrawSVG e MotionPath

- O valor de `drawSVG` é o **trecho visível** do traço, não início e fim da animação: `"20% 80%"` deixa vazio nas duas
  pontas. Para desenhar: `gsap.from(path, { drawSVG: 0 })`.
- Só afeta `stroke`; o elemento precisa de `stroke` e `stroke-width`. Não alcança o conteúdo de `<use>`.
- Para seguir um path sem sair dele: `motionPath: { path, align: path, alignOrigin: [0.5, 0.5], autoRotate: true }`.
- Girar vários elementos SVG em torno do mesmo ponto: `svgOrigin: "250 100"`, em coordenada do SVG. Ele não convive com
  `transformOrigin`.
- Giro pelo lado mais curto: `rotation: "-170_short"`; também há `_cw` e `_ccw`.

## Draggable, Inertia e Observer

- `inertia: true` no Draggable exige `InertiaPlugin` registrado.
- Inércia sem Draggable: `InertiaPlugin.track(el, "x")` e depois `gsap.to(el, { inertia: { x: "auto" } })`.
- `edgeResistance` vai de 0 a 1 e age ao passar de `bounds`.
- O Observer escuta roda, toque e ponteiro por padrão. `tolerance` é a distância em pixels antes de disparar.

## CustomEase

`CustomEase.create("nome", ".17,.67,.83,.67")` aceita os quatro números do `cubic-bezier` do CSS. Use para levar ao GSAP
as curvas do `SKILL.md` ou do design system. Crie uma vez, no topo do módulo.
