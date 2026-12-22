# Vocabulário

Traduza o que a pessoa viu para o termo. Se nada bater, diga o mais próximo e avise que é aproximação.

## Pela descrição

| O que se vê | Nome |
| --- | --- |
| Aparece passando um pouco do ponto e assenta | Pop in |
| Cresce de dentro do botão que abriu | Origin-aware animation |
| Um atrás do outro, em cascata | Stagger |
| É descoberto aos poucos, como cortina | Reveal (com clip-path ou mask) |
| A miniatura viaja e vira a capa | Shared element transition |
| Os itens deslizam para o novo lugar quando a lista muda | Layout animation |
| Vai para um lado ao avançar e para o outro ao voltar | Direction-aware transition |
| Surge ao entrar na tela | Scroll reveal |
| Avança e volta junto com a rolagem | Scroll-driven animation; em GSAP, scrub |
| Fundo e frente em velocidades diferentes | Parallax |
| Trava na tela enquanto a cena passa | Pinning |
| Estica e volta ao puxar além do fim | Rubber-banding |
| Continua andando depois de soltar | Momentum |
| Arrasta para fora e fecha | Swipe to dismiss |
| Enche enquanto segura | Hold to confirm |
| Treme quando a senha está errada | Shake, wiggle |
| Onda que sai do toque | Ripple |
| A linha se desenha sozinha | Line drawing, draw-on |
| Números que rolam até o valor | Number ticker (com tabular numbers, para não dançar) |
| Letras que trocam uma a uma | Text morph |
| Faixa que corre sem parar | Marquee |
| Placeholder com brilho passando | Skeleton, shimmer |
| Sobe e desce de leve, parado | Float; o gênero é idle animation |
| Recua um pouco antes de ir | Anticipation |
| Uma parte chega depois e assenta | Follow-through |
| Achata e estica no impacto | Squash and stretch |
| Engasga | Jank; cada falha é um dropped frame |

## Pares que se confundem

- **Crossfade, morph, shared element.** No crossfade, um some enquanto o outro surge no mesmo lugar. No morph, a forma vira
  outra. No shared element, o elemento muda de lugar e de tamanho entre duas telas.
- **Shared element, layout animation.** O primeiro liga dois elementos em estados ou telas diferentes; o segundo é o mesmo
  elemento indo para a nova posição.
- **View transition, page transition.** Page transition é o efeito. View transition é o recurso do navegador que o faz.
- **Clip-path, mask.** Clip-path corta com borda dura; mask aceita borda esfumada.
- **Scroll reveal, scroll-driven.** O reveal dispara ao entrar na tela; o scroll-driven está preso à posição da rolagem.
- **Pop in, bounce.** Pop in é uma entrada; bounce é a mola passar do ponto em qualquer movimento.
- **Stagger, orchestration.** Stagger é o atraso entre irmãos; orchestration coordena movimentos diferentes.
- **Damping, stiffness, mass.** Damping controla quanto balança, stiffness o quanto puxa, mass o quanto pesa.
