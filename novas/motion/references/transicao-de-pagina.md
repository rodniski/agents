# Transição de página

A View Transitions API é o padrão no TanStack e no Astro. O navegador guarda uma imagem da página antiga, então a saída
acontece sem manter a rota antiga montada. Antes, passe pela frequência: navegação feita dezenas de vezes por dia num app
denso fica sem transição.

Duração de 200–400ms, `--ease-out` na entrada e na saída. O padrão é crossfade; deslize só quando há frente e trás.

## TanStack Router / Start

Em um link, `<Link viewTransition>`; no app todo, `defaultViewTransition: true` no `createRouter`. O valor do link vence o
do router. Sem suporte no navegador, a navegação acontece sem animação e dispensa guard.

Com direção, inclusive no botão voltar:

```ts
createRouter({
  routeTree,
  defaultViewTransition: {
    types: ({ fromLocation, toLocation, pathChanged }) => {
      if (!fromLocation || !pathChanged) return false; // só mudou search ou hash
      return [toLocation.state.__TSR_index < fromLocation.state.__TSR_index ? "voltar" : "avancar"];
    },
  },
});
```

```css
html:active-view-transition-type(avancar)::view-transition-new(root) { animation-name: entra-da-direita; }
html:active-view-transition-type(voltar)::view-transition-new(root) { animation-name: entra-da-esquerda; }
```

`__TSR_index` é interno do `@tanstack/history`; se a direção falhar depois de atualizar, comece por ele. Em navegador sem
`:active-view-transition-type`, a função `types` não é chamada e toda navegação faz a transição padrão, até as que
retornariam `false`.

## Astro

`<ClientRouter />` de `astro:transitions` no head do layout. Depois:

- `transition:name` liga o elemento entre as páginas, `transition:animate` escolhe (`fade`, `slide`, `none`, `initial`) e
  `transition:persist` mantém uma ilha ou um vídeo vivo.
- Script de módulo roda uma vez só. Inicialize em `astro:page-load` e limpe em `astro:before-swap` (GSAP, ScrollTrigger,
  Lenis), ou a segunda página fica sem animação e a primeira deixa listeners para trás.
- Tema por classe no `<html>` se reaplica em `astro:after-swap`, antes da pintura.
- O `ClientRouter` já desliga as transições dele com movimento reduzido.

Se o site só quer o fade, sem nada que persista, `@view-transition { navigation: auto; }` no CSS basta, sem JS. Aí o
movimento reduzido fica por sua conta.

## Elemento compartilhado (miniatura vira capa)

O mesmo `view-transition-name` nas duas páginas e único em cada uma: `cover-${id}` na lista. Nome repetido na mesma página
cancela a transição.

## Movimento reduzido

```css
@media (prefers-reduced-motion: reduce) {
  ::view-transition-group(*), ::view-transition-old(*), ::view-transition-new(*) { animation: none; }
}
```

## Exit que não dispara (Motion)

`AnimatePresence` só anima a saída de um filho direto que some enquanto ele próprio continua montado. Confira nesta ordem:

1. O `AnimatePresence` está fora do que desmonta. `{aberto && <AnimatePresence>…}` nunca anima a saída.
2. O filho direto tem `key` que muda junto com o conteúdo.
3. O `exit` está em um `motion.*` dentro desse filho.
4. Com `mode="wait"`, há um filho por vez. A saída inteira passa antes da entrada, então encurte-a.
5. Se antigo e novo convivem (sem `mode="wait"`), empilhe os dois em `grid-area: 1 / 1` para o layout não pular.

**Em volta do `<Outlet />` do TanStack, a página que sai passa a mostrar a nova.** O `Outlet` lê a rota atual da store, e o
que está saindo se atualiza junto. Use View Transitions entre rotas e deixe `AnimatePresence` para dentro da página. Se a
saída precisar de coreografia ou interrupção que View Transitions não dá, avise o Gui do custo antes: seria preciso
congelar o contexto interno do router.
