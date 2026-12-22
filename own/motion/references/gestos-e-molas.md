# Gestos e molas

A interface parece viva quando o movimento parte do valor que está na tela, herda a velocidade do dedo e pode ser agarrado
de novo a qualquer momento.

## Qual mola

Pense em amortecimento (1 = sem passar do ponto) e resposta (segundos até quase chegar).

| Situação | Amortecimento / resposta | Motion |
| --- | --- | --- |
| Padrão de UI, sem gesto | 1.0 / 0.4 | `bounce: 0, visualDuration: 0.4` |
| Reposicionar depois de arrastar | 1.0 / 0.4 | `stiffness: 247, damping: 31` |
| Arremessado (flick) | 0.8 / 0.4 | `stiffness: 247, damping: 25` |
| Drawer, sheet | 0.8 / 0.3 | `stiffness: 439, damping: 34` |

Bounce só depois de gesto com impulso; em menu que apenas apareceu, parece defeito. `bounce` é 1 − amortecimento e fica entre
0.1 e 0.3.

**Mola definida por tempo descarta a velocidade.** No Motion 13.4.4, qualquer mola com `duration` ou `bounce` (inclusive
`visualDuration` + `bounce`) ignora o `velocity`, e o elemento freia no instante em que o dedo solta. Para continuar o gesto,
passe `stiffness` e `damping`. Para outra resposta, com `mass: 1`: `stiffness = (2π / resposta)²` e
`damping = 4π × amortecimento / resposta`.

```ts
animate(y, alvo, { type: "spring", stiffness: 439, damping: 34, velocity: vPxPorSegundo });
```

Motion recebe px/s. API que pede velocidade relativa quer `velocidade / (alvo − atual)`.

## Durante o arrasto

- `setPointerCapture` ao começar, para o arrasto seguir fora do elemento. Guarde o ponto onde a pessoa pegou; centralizar no
  dedo dá um salto.
- Se já há arrasto, ignore novos pointers: trocar de dedo faria o elemento pular.
- Espere cerca de 10px antes de decidir a direção e então siga 1:1. Declare o eixo com `touch-action` (`pan-y` para swipe
  horizontal), ou o gesto briga com o scroll.
- Guarde posição e tempo dos últimos `pointermove`. A velocidade sai deles, não da média do arrasto inteiro.
- Se a pessoa pegou no meio de uma animação, comece do valor na tela: `.get()` no motion value, ou `getComputedStyle` sem
  Motion.
- Em movimento 2D, use uma mola para X e outra para Y.
- Na borda, resista em vez de parar:

```ts
const rubberband = (excesso: number, dimensao: number, c = 0.55) =>
  (excesso * dimensao * c) / (dimensao + c * Math.abs(excesso));
```

## Ao soltar

Decida pelo ponto em que o gesto terminaria, não pelo ponto onde soltou:

```ts
// v em px/s; d = 0.998 é a desaceleração do scroll, 0.99 é mais seco
const project = (v: number, d = 0.998) => ((v / 1000) * d) / (1 - d);
const destino = snapMaisPerto(atual + project(v));
```

- Sheet: fecha quando a projeção passa de 40% da altura. Um flick curto basta.
- Toast, com um destino só: fecha pela distância ou quando a velocidade passa de 0.11 px/ms.
- Se a pessoa inverteu a direção no fim, vale o sinal da velocidade, não a posição.
- Ao fechar, use amortecimento 1 para o sheet não passar da borda e abrir um vão.
- O backdrop deriva a opacidade da posição do sheet, e assim nunca sai de sincronia.

## Tap e háptico

- Destaque no pointer-down, ação no pointer-up. Sair do alvo cancela; voltar reativa.
- Detectar toque duplo atrasa todo toque simples. Só pague onde o duplo existe.
- Háptico ou som disparam no mesmo frame do encaixe, um por ação, e nunca são o único aviso.
- No app nativo, a navegação usa a transição da plataforma, que já traz o gesto de voltar.

## Conferir

No aparelho real: dê um flick, agarre no meio, inverta, troque de dedo, passe da borda. O simulador não basta.
