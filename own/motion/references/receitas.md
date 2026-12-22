# Receitas

Só o detalhe que costuma sair errado. Os tokens de curva são os do `SKILL.md`. Os atributos `data-*` são os do Base UI.

## Press

`transform: scale(0.97)` em `:active` (faixa 0.95–0.98), 160ms `--ease-out`. A resposta começa no pointer-down; esperar o
`click` parece morto.

## Popover, dropdown, select

```css
.popover {
  transform-origin: var(--transform-origin);
  transition: opacity 200ms var(--ease-out), transform 200ms var(--ease-out);
}
.popover[data-starting-style], .popover[data-ending-style] { opacity: 0; transform: scale(0.95); }
.popover[data-ending-style] { transition-duration: 160ms; }
```

## Tooltip

Igual ao popover, com 125ms e `scale(0.97)`. O primeiro espera um atraso; com um aberto, os vizinhos abrem na hora:
`.tooltip[data-instant] { transition-duration: 0ms; }`.

## Modal

250ms, `scale(0.96)`, origem no centro. O backdrop faz o fade na mesma duração, para os dois lerem como uma superfície só.

## Drawer

De `translateY(100%)` a `0`, 500ms `--ease-drawer`. Se a pessoa arrasta, siga as regras de gesto (`gestos-e-molas.md`).

## Toast

Se for Sonner, a biblioteca já anima. Se for próprio, use transition em vez de keyframe, porque eles se empilham rápido:

```css
.toast {
  transition: opacity 400ms ease, transform 400ms ease;
  @starting-style { opacity: 0; transform: translateY(100%); }
}
```

## Accordion

`height` e `opacity` em 200ms `--ease-out`. É das poucas que pagam layout por frame, então fica curta. Use a altura que o
primitivo do design system fornece; sem ele, meça em JS.

## Lista em cascata

Cada item vai de `translateY(8px)` com `opacity: 0` ao lugar em 300ms, com stagger. Serve para lista vista de vez em
quando. Em lista virtualizada, anime o contêiner uma vez: as linhas são recicladas e a entrada dispararia a cada scroll.

## Segurar para confirmar

```css
.fill { clip-path: inset(0 100% 0 0); transition: clip-path 200ms var(--ease-out); } /* soltar */
.button:active .fill { clip-path: inset(0); transition: clip-path 2s linear; }       /* segurar */
```

## Aba com troca de cor

Animar a cor de cada aba nunca sincroniza com a pílula. Duplique a lista, pinte a cópia como ativa, esconda-a do leitor de
tela e anime o `clip-path: inset()` dela até a aba ativa em 250ms `--ease-in-out`. Texto e fundo mudam juntos.

## Reveal no scroll

Só em landing. De `clip-path: inset(0 0 100% 0)` a `inset(0)`, 600ms `--ease-in-out`, uma vez só. Em React,
`useInView(ref, { once: true, margin: "-100px" })`; fora dele, `IntersectionObserver`.

## Crossfade que não assenta

Se os dois estados aparecem sobrepostos apesar da curva, aplique `filter: blur(2px)` durante a troca: o olho passa a ler
uma transformação só. Mantenha abaixo de 20px; blur pesa, principalmente no Safari.

## Efeito que segue o mouse

Passe o valor por `useSpring` (`stiffness: 100, damping: 10`). Ligado direto ao ponteiro, parece mecânico. Só decorativo.
