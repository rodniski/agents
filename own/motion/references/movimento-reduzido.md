# Movimento reduzido

Quem liga `prefers-reduced-motion` passa mal com deslocamento e profundidade, não com fade. Separe em três níveis.

| Nível | O que entra | Com `reduce` |
| --- | --- | --- |
| Tirar | Parallax, zoom ou deslize de área grande, giro, 3D, scroll suave ou sequestrado, cena com pin, movimento por caminho, loop automático | Estado final parado |
| Suavizar | Entrada pequena com deslocamento, pop, mola com bounce | Fade de até 200ms no lugar |
| Manter | Opacidade, cor, foco, spinner, progresso, movimento que é a própria informação | Igual |

Para efeito elaborado, escreva a página parada por padrão e ligue o movimento em
`@media (prefers-reduced-motion: no-preference)`. Se algo falhar, o conteúdo está visível.

Sobrescreva por componente. O reset global em `*` mata também o nível "manter", incluindo o spinner. Onde o JS espera
`transitionend` ou `animationend`, use `0.01ms` em vez de `0s`; se havia loop, some `animation-iteration-count: 1`.

## Por ferramenta

- **Motion:** o padrão é ignorar a preferência. Ponha `<MotionConfig reducedMotion="user">` na raiz; ele corta `x`, `y`,
  `scale`, `rotate` e layout e mantém opacidade. Ele não vê `transform` escrito como string nem `clipPath`: nesses, ramifique
  com `useReducedMotion()`.
- **GSAP:** `gsap.matchMedia()`, que desfaz sozinho quando a preferência muda. Todo ramo precisa deixar o conteúdo visível.
- **Lenis:** não instancie. Se a preferência ligar com a página aberta, chame `destroy()` e cancele o
  `requestAnimationFrame`.
- **Canvas, WebGL, Anime.js:** o CSS não alcança. Leia `matchMedia` e escute `change`, porque trocar a opção no sistema não
  recarrega a página.
- **SSR:** o servidor não sabe a preferência. Prefira resolver em CSS; se for em JS, comece com `false` e sincronize no
  efeito.

## Loop e movimento automático

Movimento automático com mais de 5s precisa de botão de pausa para todo mundo, com ou sem a preferência (WCAG 2.2.2, nível
A). Com `reduce`, ele já começa pausado. Movimento disparado por interação precisa poder ser desligado (2.3.3, AAA);
respeitar a preferência cumpre isso.

Evite para todos: fundo de tela inteira em movimento, oscilação lenta perto de um ciclo a cada 5s, salto brusco de brilho na
troca de tema.

## Conferir

Emule em DevTools → Rendering ou no Playwright (`reducedMotion: "reduce"`). Olhe os dois modos no meio da animação, e ligue
a opção com a página aberta: o loop tem que parar sem recarregar.
