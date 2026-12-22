---
name: motion
description: >-
  Cria, revisa, conserta e audita movimento de interface: se anima, curva, duração, mola, gesto, SVG, transição de página,
  reduced motion e código GSAP (timeline, ScrollTrigger, pin, scrub, SplitText, Flip). Use para animar, sequenciar, prender
  ao scroll, corrigir animação que trava, pisca ou pula, achar onde falta movimento ou dar nome a um efeito. Acabamento sem
  movimento é da interface.
---

# Motion

Toda tela do Gui sai com movimento projetado: ele é parte da entrega, e não um extra que se pergunta no fim. O roteiro
abaixo decide a dose de cada elemento, e em alguns a dose certa é zero. O que se move sai com curva, duração,
interrupção e movimento reduzido decididos.

Ao criar ou refazer uma tela, passe por quatro pontos: a entrada, a resposta ao toque, a troca de estado e a saída.

## O que fazer em cada situação

| O pedido | O caminho |
| --- | --- |
| Criar uma animação | O roteiro abaixo, na ordem. Se for botão, popover, tooltip, modal, drawer, toast, accordion, aba, lista ou reveal, leia `references/receitas.md` |
| Arrastar, soltar, flick, sheet, swipe, mola | Roteiro + `references/gestos-e-molas.md` |
| Animar SVG: traço, morph, caminho, ícone, logo | Roteiro + `references/svg.md` |
| Transição entre páginas ou rotas; exit que não dispara | Roteiro + `references/transicao-de-pagina.md` |
| Escrever ou consertar código GSAP; sequência em timeline; animação que duplica, pisca ou some no segundo clique | `references/gsap.md` |
| Prender ao scroll: pin, scrub, snap, parallax, scroll horizontal; pin que pula | `references/gsap.md` + `references/gsap-scrolltrigger.md` |
| Texto por letra ou linha, layout que muda, morph, arrastar com GSAP | `references/gsap.md` + `references/gsap-plugins.md` |
| Tratar `prefers-reduced-motion`, enjoo, WCAG; marquee ou carrossel automático | `references/movimento-reduzido.md` |
| Revisar uma animação ou um diff | `references/revisar-e-auditar.md`, parte "Revisar" |
| Auditar o movimento do projeto | `references/revisar-e-auditar.md`, parte "Auditar" |
| Achar onde falta movimento | `references/revisar-e-auditar.md`, parte "Achar oportunidades" |
| "Como chama aquele efeito…" | `references/vocabulario.md`. Responda com o nome e, se houver dúvida, um ou dois vizinhos e a diferença |

Conserto de código que já existe dispensa o roteiro: vá direto à referência. Em iOS e Android valem o roteiro e os parâmetros
de mola; a API é a nativa (skill `swift` no iOS, `MotionScheme` no Android).

## Roteiro de decisão

Rode por elemento. Os passos 1 e 2 podem dar zero pra ele: diga por quê e siga com o resto da tela.

### 1. Com que frequência a pessoa vê isso?

| Frequência | Decisão |
| --- | --- |
| 100+ vezes por dia, ou iniciado pelo teclado (atalho, command palette, foco) | Sem animação: ela faz a ação parecer lenta |
| Dezenas por dia (hover, press, navegar em lista) | Quase imperceptível, ou nada |
| De vez em quando (modal, drawer, toast) | Animação normal |
| Raro ou primeira vez (onboarding, sucesso) | Aqui cabe encanto: bounce, tempo maior |

Troca de aba não desliza o conteúdo: abas são irmãs, e deslizar sugere uma hierarquia que não existe.

### 2. Para que serve?

Feedback, continuidade espacial (de onde veio, para onde foi), indicar estado, evitar um salto brusco, explicar algo
(marketing, onboarding) ou encanto (só no nível raro). Se não couber em um desses, não anime. Dado que a pessoa está
lendo ou operando também fica parado: um efeito que segue o mouse cabe na landing, não no gráfico do app.

### 3. Qual ferramenta?

Use a primeira da lista que resolve. O projeto pode já ter escolhido; siga a escolha dele.

| Necessidade | Ferramenta |
| --- | --- |
| Hover, press, cor, troca de estado | CSS transition |
| Entrada ao montar | CSS `@starting-style` |
| Movimento fixo que precisa ficar liso com a página ocupada | CSS animation (roda fora da main thread) |
| Controle por JS, sem biblioteca | WAAPI, `element.animate()` |
| Mola, layout, exit, gesto em React | Motion (`motion/react`) |
| Timeline, scroll, SVG coreografado, cena de landing | GSAP |
| Efeito pontual e leve que o CSS não dá | Anime.js v4 |

Cada componente usa uma biblioteca só: duas escrevendo o mesmo `transform` se sobrescrevem.

### 4. Quais propriedades?

- `transform` e `opacity`. `clip-path: inset()` é o terceiro recurso, bom para reveal. `height` só em accordion. `width`
  só em elemento absoluto e sem filhos (pílula de aba), onde `scaleX` deformaria o canto.
- Entrada parte de `scale(0.95)` com `opacity: 0` (faixa 0.9–0.97). `scale(0)` parece surgir do nada.
- O que nasce de um gatilho cresce dele: `transform-origin: var(--transform-origin)` no Base UI. Modal fica no centro.
- `translateY(100%)` é relativo ao próprio elemento e dispensa medir altura.
- Escreva o `transform` no elemento que se move. Variável CSS no pai recalcula o estilo de todos os filhos.
- Em Motion, `x`, `y` e `scale` rodam na main thread; a string inteira (`transform: "translateX(100px)"`) vai para a WAAPI.
  Use a string se a página estiver ocupada, e o atalho em gesto. A string escapa do `MotionConfig reducedMotion`: trate
  movimento reduzido à mão nela.
- Loop infinito usa só `transform` ou `opacity` e para quando sai da tela. Brilho, blur, sombra ou gradiente em loop
  repintam a cada frame.

### 5. Qual curva e quanto tempo?

Esta é a tabela única; as referências usam estes tokens. Se o projeto já tem os dele, estenda os dele.

```css
--ease-out: cubic-bezier(0.23, 1, 0.32, 1);      /* entrar, sair, responder à pessoa; é o padrão */
--ease-in-out: cubic-bezier(0.77, 0, 0.175, 1);  /* mover ou transformar o que já está na tela */
--ease-drawer: cubic-bezier(0.32, 0.72, 0, 1);   /* drawer e sheet */
```

As curvas nativas são fracas para movimento deliberado. `ease` serve para cor e hover; `linear`, para progresso e
marquee. `ease-in` atrasa o instante em que a pessoa mais olha, então a saída também usa `--ease-out`.

| Elemento | Duração |
| --- | --- |
| Press | 100–160ms |
| Tooltip, popover pequeno | 125–200ms |
| Dropdown, select | 150–250ms |
| Modal | 200–300ms |
| Drawer, sheet sem gesto | até 500ms, com `--ease-drawer` |
| Toast | até 400ms, com `ease` |
| Transição de página | 200–400ms |
| Fade de movimento reduzido | até 200ms |
| Landing, explicação | livre |

Fora as exceções da tabela, UI fica abaixo de 300ms. A saída dura cerca de 20% menos que a entrada. Stagger é de 30–80ms
por item e não bloqueia clique.

Se um dedo tocou, ou se a pessoa pode reverter no meio, use mola em vez de duração: `references/gestos-e-molas.md`.

### 6. O que acontece se interromper, e como sai?

- O que dispara rápido (toast, toggle) usa transition, que parte do valor atual. Keyframe recomeça do zero.
- Sai pelo mesmo caminho por onde entrou.
- Lento onde a pessoa decide, rápido onde o sistema responde: segurar para confirmar enche em 2s `linear` e volta em
  200ms.
- A interface aceita input durante a animação.

### 7. Movimento reduzido e toque

Vão junto com a animação. Com `prefers-reduced-motion: reduce`, troque deslocamento e escala por fade e mantenha opacidade
e cor: zerar tudo faz a interface saltar. Movimento em hover fica dentro de `@media (hover: hover) and (pointer: fine)`,
porque o toque dispara hover falso.

O tom acompanha o produto: painel denso é seco e rápido; peça lúdica aceita bounce.

## Pronto quando

- [ ] Frequência e finalidade têm resposta, e o que foi recusado está dito.
- [ ] Curva e duração saem da tabela ou dos tokens do projeto; cada transition nomeia as propriedades, sem `all`.
- [ ] Repetir o gatilho no meio não reinicia nem salta.
- [ ] Rodou com `prefers-reduced-motion` ligado: sem deslocamento grande, e o estado continua legível.
- [ ] Foi visto a 10% da velocidade no painel Animations: origem certa, propriedades em sincronia, sem imagem dupla.
- [ ] Se usa GSAP, passou também no "Pronto quando" de `references/gsap.md`.
- [ ] O que só dá para julgar sentindo (bounce, gesto em aparelho real) está listado para o Gui testar.
