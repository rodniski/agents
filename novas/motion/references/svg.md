# SVG

O SVG precisa estar inline no DOM para CSS e JS alcançarem as partes. Dentro de `<img>`, só roda a animação que está no
próprio arquivo.

| Objetivo | Use |
| --- | --- |
| Um traço que se desenha | CSS com `pathLength="1"` |
| Ícone que muda (menu ↔ fechar) | CSS, `transform` em cada linha |
| Vários traços coreografados ou ligados ao scroll | GSAP |
| Morph entre formas com pontos diferentes | GSAP MorphSVG |
| Seguir um caminho | CSS `offset-path`; GSAP MotionPath se houver timeline ou scroll |
| Arquivo solto, sem CSS nem JS externo | SMIL (`<animate>`) |

## Traço que se desenha

```svg
<path d="…" pathLength="1" fill="none" stroke="currentColor" class="draw"/>
```

```css
.draw { stroke-dasharray: 1; stroke-dashoffset: 1; animation: draw 1.4s var(--ease-in-out) forwards; }
@keyframes draw { to { stroke-dashoffset: 0; } }
@media (prefers-reduced-motion: reduce) { .draw { animation: none; stroke-dashoffset: 0; } }
```

- `pathLength="1"` dispensa `getTotalLength()` e sobrevive à edição do desenho.
- Só funciona em stroke. Texto e forma preenchida precisam virar caminho com traço antes.
- Um `d` com vários `M` desenha tudo ao mesmo tempo. Separe em vários `<path>` para sequenciar.
- A direção segue a ordem dos pontos. Se desenhar ao contrário, inverta o caminho no editor ou o sinal do offset.
- Se usar `getTotalLength()` e a ponta não fechar, some 1 ao comprimento.
- Ligado ao scroll: `offset = comprimento × (1 − progresso)`.

## Ícone que muda

`transform-box: fill-box; transform-origin: center` em cada parte. Sem o `transform-box`, a rotação usa a origem do SVG
inteiro. No menu com linhas em y = 6, 12 e 18: a de cima vai a `translateY(6px) rotate(45deg)`, a do meio some, a de baixo
vai a `translateY(-6px) rotate(-45deg)`, em 250ms.

## Morph

Animar `d` direto exige o mesmo número e tipo de comandos nos dois caminhos, e o suporte a `d` no CSS precisa ser conferido
nos navegadores do projeto. Se os caminhos diferem, use MorphSVG, que vem no pacote `gsap` público desde a 3.13. Pra
escrever, volte ao `SKILL.md` e siga a linha de morph com GSAP.

## Gradiente e filtro

Animar `gradientTransform`, `feGaussianBlur` ou `feDisplacementMap` repinta a cada frame. Rode uma vez ou em resposta a uma
ação, não em loop. Para brilho contínuo, mova com `transform` uma camada já desenhada.

## SVGO

O padrão apaga o que a animação usa. Desligue `cleanupIds`, `mergePaths`, `convertShapeToPath`, `removeHiddenElems` e
`inlineStyles`, e confirme que o `viewBox` ficou.

IDs repetidos entre SVGs inline fazem um gradiente vazar para o outro. O `prefixIds` resolve, mas renomeia ids e classes:
rode-o antes de escrever os seletores.
