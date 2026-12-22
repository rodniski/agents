# Web no celular

Quase tudo aqui é uma linha de CSS ou uma meta tag. Se a solução virou um hook de "é touch?", volte uma casa: pergunte à
plataforma com media query, nunca com user agent ou largura de tela.

## Sintoma e conserto

| Sintoma | Conserto |
| --- | --- |
| Hover gruda depois do toque | `@media (hover: hover) and (pointer: fine)` |
| Clarão cinza ou azul ao tocar | `-webkit-tap-highlight-color: transparent`, com `:active` próprio no lugar |
| Altura errada, botão escondido pela barra | `100dvh` em app; `100svh` em hero |
| Página dá zoom ao focar o campo | Fonte do campo com 16px ou mais |
| Toque parece lento | `:active` ou `pointerdown`, mais `touch-action: manipulation` |
| Puxar pra atualizar atrapalha a rolagem | `overscroll-behavior: none` em `html, body` |
| Página atrás do sheet rola junto | `overscroll-behavior: contain` no conteúdo do sheet |
| Conteúdo embaixo do notch | `viewport-fit=cover` e `env(safe-area-inset-*)` |
| Segurar seleciona o texto do botão | `user-select: none` e `-webkit-touch-callout: none` no controle |
| Carrossel rola a página na vertical | `touch-action: pan-y` na superfície |
| Barra de status de outra cor | Um `theme-color` por esquema |
| Teclado cobre o campo | Veja "Teclado" |

## Base de app

```html
<meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover, interactive-widget=resizes-content" />
<meta name="theme-color" media="(prefers-color-scheme: light)" content="#ffffff" />
<meta name="theme-color" media="(prefers-color-scheme: dark)" content="#0a0a0a" />
```

```css
html {
  -webkit-tap-highlight-color: transparent;
  -webkit-text-size-adjust: 100%;
  overscroll-behavior: none; /* tire em documento, onde puxar pra atualizar é bem-vindo */
}
@media (pointer: coarse) {
  input, textarea, select { font-size: 16px; }
}
button, [role="button"] {
  touch-action: manipulation;
  -webkit-user-select: none;
  user-select: none;
}
```

O `theme-color` é a cor do topo da página, não a da marca. Se o tema troca por classe, atualize a tag no toggle.

## O porquê, onde se erra

- **Altura**: `100vh` é a maior viewport, com a barra do navegador recolhida. `dvh` acompanha a barra, o que serve a um
  app e faz um hero pular no meio da rolagem; por isso o hero usa `svh`.
- **Zoom no campo**: conserte a fonte. `maximum-scale=1` e `user-scalable=no` tiram o zoom de quem precisa dele.
- **`touch-action` diz o que o navegador ainda pode fazer.** `pan-y` no carrossel: a vertical é dele, a horizontal é sua.
  Alça de sheet vertical: `pan-x`. `none` só em superfície que trata todos os eixos, senão a pessoa não consegue rolar
  por cima dela.
- **Carrossel**: tente rolagem nativa antes de gesto em JS, com `scroll-snap-type: x mandatory` no trilho e
  `scroll-snap-align: start` nos itens.
- **Área segura**: sem `viewport-fit=cover`, `env()` vale zero. Quem precisa é o que fica fixo: cabeçalho, barra de baixo,
  toast, sheet. Em `calc`, dê reserva: `env(safe-area-inset-bottom, 0px)`.
- **Seleção**: `user-select: none` fica no controle. Endereço, erro e número de pedido são conteúdo e precisam ser
  copiados.
- **Rolagem presa**: `touchmove` com `preventDefault()` bloqueia tudo e custa quadros. Use `overscroll-behavior`.

## Teclado

- `inputmode="numeric"` em código, `"decimal"` em valor, `enterkeyhint` com a ação da tecla, `autocapitalize="none"` em
  usuário e código.
- No Android, `interactive-widget=resizes-content` encolhe o layout quando o teclado abre. No iOS o teclado só muda a
  viewport visual: `100dvh` não encolhe, e barra presa embaixo fica coberta.
- Drawer com formulário no Base UI: envolva em `Drawer.VirtualKeyboardProvider` e some
  `var(--drawer-keyboard-inset, 0px)` no rodapé fixo. Fora dele, meça com `window.visualViewport`.

## Testar

O emulador do Chrome não reproduz hover grudado, clarão, zoom de campo, área segura, teclado nem elástico. Suba o dev
server em `0.0.0.0`, abra pelo IP da máquina num telefone e inspecione com o Safari (iOS) ou `chrome://inspect`
(Android). Teste com o teclado aberto e, se for PWA, instalado. Sem aparelho, diga quais consertos ficaram sem
confirmação.
