# GSAP ScrollTrigger

## Conteúdo
- Ordem de criação
- Refresh
- Pin
- Scrub, snap e toggleActions
- Scroll horizontal
- Batch
- Lenis e outros scrollers
- Diagnóstico

## Ordem de criação

Cada pin acrescenta espaço à página e empurra os triggers abaixo dele. Por isso o ScrollTrigger mede na ordem em que os
triggers foram criados, e essa ordem precisa ser a da página, de cima para baixo.

No React, o efeito do filho roda antes do efeito do pai. Um pin criado no pai nasce depois dos triggers dos filhos, e
eles são medidos sem o espaço do pin. Duas saídas:

- Crie o pin num componente irmão, montado antes do que vem abaixo dele.
- Dê `refreshPriority` ao trigger que está mais acima. O número **maior** é medido primeiro; o padrão é 0.

Se vários triggers nascem fora de ordem (conteúdo assíncrono), chame `ScrollTrigger.sort()` e depois
`ScrollTrigger.refresh()`. O `sort()` ordena por `refreshPriority` e, no empate, pela posição na página.

## Refresh

- É automático em `DOMContentLoaded`, em `load`, no resize (com espera de 200 ms) e logo depois de criar triggers.
- Não é automático quando a fonte carrega, uma imagem sem dimensão chega, um accordion abre ou dados entram na lista.
  Reserve o espaço da imagem com `width`/`height` e chame `ScrollTrigger.refresh()` uma vez depois da mudança.
- Valor que depende da tela precisa ser função, ou congela na criação: `end: () => "+=" + el.offsetHeight`. Para os
  valores do tween também serem recalculados, use função neles e `invalidateOnRefresh: true` no trigger.
- No toque, o ScrollTrigger já ignora o resize causado pela barra de endereço. Não escreva um `refresh()` no `resize`.

## Pin

- Anime os filhos do elemento pinado, não ele mesmo: as medidas dele são a referência do pin.
- `transform` ou `will-change: transform` em qualquer ancestral quebra o `position: fixed`, e o pin sai do lugar. Tire do
  ancestral. Se não der, `pinReparent: true` move o elemento para o `<body>` durante o pin e quebra CSS que dependa do
  aninhamento.
- Pin que pisca em rolagem rápida: `anticipatePin: 1`.
- `pinSpacing: false` só quando a seção seguinte deve passar por cima da pinada.
- Fixe apenas o necessário: cada pin promove uma camada e alonga a página.

## Scrub, snap e toggleActions

- `scrub` liga o progresso ao scroll; `toggleActions` dispara a animação no tempo dela. Os dois no mesmo trigger: `scrub`
  vence e o outro é ignorado.
- `scrub: true` acompanha o scroll exatamente. Um número é o tempo, em segundos, que a animação leva para alcançá-lo.
- Com scrub, a duração de cada tween da timeline vira proporção do trecho, não segundos.
- `toggleActions` segue a ordem onEnter, onLeave, onEnterBack, onLeaveBack. O padrão é `"play none none none"`.
- Snap espera o scroll parar. Sem `delay`, espera metade do scrub, ou 0,1 s se não houver scrub numérico. Se parece
  atrasado, ajuste `delay` antes de mexer na duração. Sem `duration`, ela fica entre 0,1 e 2 s.
- Snap segue a direção do último movimento. Para ir ao ponto mais próximo, use `directional: false`.
- `snap: "labels"` exige timeline com labels.
- Dois tweens com scrub sobre a mesma propriedade do mesmo elemento: o segundo guarda o valor inicial da criação e dá um
  salto. Junte os dois numa timeline com um trigger só, ou use `immediateRender: false` no segundo.
- `start: "clamp(top bottom)"` mantém o ponto dentro da página e evita que um elemento já visível no topo comece no meio
  da animação.
- `once: true` mata o trigger depois da primeira passagem; a animação continua.

## Scroll horizontal

O tween do trilho precisa de `ease: "none"`, ou a posição horizontal descola do scroll. O pin fica no wrapper e o
movimento no trilho.

```ts
const distance = () => track.scrollWidth - window.innerWidth;

const slide = gsap.to(track, {
  x: () => -distance(),
  ease: "none",
  scrollTrigger: {
    trigger: wrapper,
    pin: true,
    scrub: true,
    start: "top top",
    end: () => "+=" + distance(),
    invalidateOnRefresh: true,
  },
});

gsap.from(".caption", {
  y: 40,
  scrollTrigger: { trigger: ".caption", containerAnimation: slide, start: "left center" },
});
```

Trigger com `containerAnimation` não aceita pin nem snap. O elemento usado como `trigger` não deve se mover na horizontal
por outro tween.

## Batch

`ScrollTrigger.batch(alvos, config)` agrupa os elementos que cruzam a linha quase juntos, para um stagger só.

- Os callbacks recebem `(elementos, triggers)`, e não a instância.
- Não aceita `trigger`, `animation`, `scrub`, `snap`, `toggleActions` nem `invalidateOnRefresh`.
- `interval` é o tempo máximo de coleta, em segundos. `batchMax` limita o grupo e aceita função para grid responsivo.
- Passe `overwrite: true` nos tweens quando houver entrada e saída.

## Lenis e outros scrollers

O Lenis move o scroll nativo, então não precisa de `scrollerProxy`. Os dois precisam do mesmo relógio:

```ts
const lenis = new Lenis();
const tick = (time: number) => lenis.raf(time * 1000); // GSAP usa segundos, Lenis usa ms
const off = lenis.on("scroll", ScrollTrigger.update);
gsap.ticker.add(tick);
gsap.ticker.lagSmoothing(0);
// cleanup: off(), gsap.ticker.remove(tick), gsap.ticker.lagSmoothing(500, 33), lenis.destroy()
```

Não deixe o Lenis com um `requestAnimationFrame` próprio ao mesmo tempo.

- `ScrollSmoother` pede `#smooth-wrapper > #smooth-content`. Ele move o conteúdo por transform, então todo
  `position: fixed` fica fora do wrapper.
- Container com `overflow: auto`: passe `scroller`. `scrollerProxy` só serve para biblioteca que não usa scroll nativo;
  nesse caso, chame `ScrollTrigger.update` a cada movimento dela.

## Diagnóstico

Ligue `markers: true` e teste a animação sem o ScrollTrigger antes de culpar o scroll.

| Sintoma | Causa provável |
|---|---|
| Triggers abaixo de um pin disparam cedo, pela altura do pin | ordem de criação |
| Certo ao recarregar, errado depois de navegar | layout mudou sem `refresh()`, ou triggers da página antiga vivos |
| Certo em dev, deslocado em produção | fonte ou imagem chegou depois da medição |
| Pin aparece deslocado ou rola junto | `transform` ou `will-change` num ancestral |
| Errado só depois de redimensionar | valor fixo onde deveria haver função e `invalidateOnRefresh` |
| Elemento salta ao entrar no segundo trecho | dois tweens com scrub na mesma propriedade |
| Todos os itens animam juntos | um tween para todos; crie um por elemento ou use `batch` |
