# Direções prontas

Use uma quando ele nomear o estilo. São ponto de partida: o design system do repo e a marca vencem os valores daqui.

## Sumário

- Premium (Apple, agência)
- Minimalista (Notion, Linear)
- Brutalista e industrial
- Art déco e clássico

## Premium (Apple, agência)

Escolha uma textura e um layout, sem repetir o par do projeto anterior.

- **Textura**: vidro sobre quase preto (`#050505`) com luz radial discreta; ou editorial, com serifa de alto contraste e
  grão a 3%; ou estrutura suave, com prata e branco, grotesca pesada e sombra muito difusa.
- **Layout**: bento assimétrico; cartas sobrepostas com rotação de -2° a 3°; ou tipo gigante de um lado e trilho
  interativo do outro.
- **Moldura dupla** nos blocos principais: casca externa com fundo a 5%, fio de 1px e `p-1.5`; miolo com fundo próprio e
  brilho interno `inset 0 1px 1px rgb(255 255 255 / .15)`. O raio do miolo é o da casca menos o padding:
  `rounded-[calc(2rem-0.375rem)]` dentro de `rounded-[2rem]`.
- **CTA** em pílula. A seta mora num círculo próprio, encostado no padding direito do botão.
- **Nav** em pílula solta do topo (`mt-6 w-max mx-auto`), que abre em tela cheia com fundo desfocado.
- Seções de `py-24` a `py-40`. Ícone de traço fino (Phosphor Light).

O Liquid Glass da Apple não tem pacote web: o que se faz é aproximação com `backdrop-filter`. A receita de material está
na skill `interface`.

## Minimalista (Notion, Linear)

- **Neutros**: fundo `#FFFFFF` ou `#F7F6F3`, superfície `#F9F9F8`, linha `#EAEAEA`, texto `#111111` ou `#2F3437`,
  secundário `#787774`. O secundário dá 4,1:1 sobre `#F7F6F3`, abaixo do mínimo: escureça em texto pequeno.
- **Pastel** só pra significado, em par fundo/texto: vermelho `#FDEBEC`/`#9F2F2D`, azul `#E1F3FE`/`#1F6C9F`, verde
  `#EDF3EC`/`#346538`, amarelo `#FBF3DB`/`#956400`.
- **Tipo** faz a estrutura: título com tracking de `-0.02em` a `-0.04em` e altura de linha 1,1; corpo em 1,6; mono em
  tecla e metadado.
- **Forma**: raio de 8 a 12px em card e 4 a 6px em botão, padding de 24 a 40px, sem gradiente, sombra ausente ou abaixo
  de 5% de opacidade.
- Conteúdo em `max-w-4xl` ou `max-w-5xl`, com `py-24` a `py-32` entre seções.
- Minimalista ainda precisa de imagem: duas ou três, dessaturadas e de tom quente. Página só de texto parece inacabada.
- FAQ sem caixa, só linha entre itens, com `+` e `-`.

## Brutalista e industrial

Escolha um modo e fique nele.

| | Impresso suíço | Terminal tático |
| --- | --- | --- |
| Fundo | `#F4F4F0` ou `#EAE8E3` | `#0A0A0A` ou `#121212` |
| Texto | `#050505` a `#111111` | `#EAEAEA` |
| Acento único | `#E61919` | `#E61919`; verde `#4AF626` num elemento só |
| Força | Tipo monumental e vazio | Dado denso em mono |

O vermelho fica perto de 4,2:1 nos dois fundos: use em bloco, linha e tipo grande, não em texto pequeno.

- **Título**: grotesca preta em caixa alta, `clamp(4rem, 10vw, 15rem)`, tracking de `-0.03em` a `-0.06em`, altura de
  linha de 0,85 a 0,95. Em português, confira se `Ã`, `É` e `Ç` não batem na linha vizinha.
- **Dado**: mono de 10 a 14px, caixa alta, tracking de `0.05em` a `0.1em`. Reserve 10px pra metadado dispensável.
- **Grade visível**: `display: grid; gap: 1px`, com o fundo do pai contrastando, desenha as linhas sem borda. Canto reto
  em tudo; sem gradiente, sombra suave ou transparência.
- **Textura**: meio-tom com `mix-blend-mode: multiply`; scanline com
  `repeating-linear-gradient(0deg, transparent 0 2px, rgb(0 0 0 / .1) 2px 4px)`.
- Colchete, barra e mira enquadram dado real. Código de unidade inventado (`REV 2.6`) é enfeite.

## Art déco e clássico

Só entra quando o Gui pedir este estilo pelo nome. Ele gosta de art déco, Grécia, Renascimento e escultura, mas o gosto dele
é régua de qualidade, e não tema. O catálogo não cobre isto, então parta de fora dele.

- Escolha uma referência real (prédio, cartaz, moldura, inscrição, pintura) e diga qual é antes de desenhar. O art déco
  de que ele gosta é o do Fólio, no Kindle:
  `~/Documents/GitHub/folio/kindle/folio.koplugin/ui/arcanos_svg.lua` desenha o ornamento por cálculo.
- Ornamento déco é geometria repetida: gere leque, degrau, raio e filete em código, a partir de poucos parâmetros.
  Busto, coluna e paisagem vêm de imagem.
- Aqui a serifa se justifica. O creme com dourado continua sendo clichê: tire a paleta da referência.
- Par do catálogo pra déco: Poiret One só em título, com Didact Gothic no corpo. É uma opção entre outras.
- Projeto dele com mundo próprio, como o Castalia, traz a direção no `AGENTS.md` do repo. Leia antes de propor.
