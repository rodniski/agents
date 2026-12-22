---
name: visual-direction
description: >-
  Define a direção visual de telas e sites: landing, portfólio, redesign, paleta, fontes, estilo (premium,
  minimalista, brutalista, art déco) e variações pra comparar. Use quando o Gui pedir "faz uma landing", "deixa mais
  bonito", "tira a cara de IA", "5 variações novas", mock ou hero. Acabamento e comportamento de componente são da
  `interface`; animação, da `motion`.
---

# Direção visual

## Situação

| Pedido | Faça |
| --- | --- |
| Landing, portfólio ou site público novo | Leia [references/landing.md](references/landing.md) e siga "Antes de desenhar" |
| "Melhora", "moderniza" ou "tira a cara de IA" de algo que existe | Leia [references/redesign.md](references/redesign.md) |
| "N variações", "me mostra opções", direção ainda aberta | Leia [references/variations.md](references/variations.md); o seletor pronto é [assets/picker.html](assets/picker.html) |
| Escolher estilo, paleta ou par de fontes sem direção definida | Leia [references/catalog.md](references/catalog.md) e depois `variations.md` |
| Estilo nomeado: premium/Apple, minimalista/Notion/Linear, brutalista, art déco, clássico | Leia só a seção dele em [references/presets.md](references/presets.md) |
| App denso, dashboard, tabela | O design system do repo manda; daqui valem "Precedência", "Cor" e "Tipografia". O resto é da `interface` |

## Precedência

1. O que o Gui disse neste pedido.
2. O repo: `AGENTS.md`, tokens, skill de design, componentes. Se o repo já usa Inter, Lucide ou roxo, isso é marca, não
   defeito.
3. Esta skill.

O dialeto de um produto fica nele: a paleta e a fonte de um projeto não migram pra outro.

## Antes de desenhar

1. Leia os tokens e olhe a tela atual, se houver. Descubra que página é, pra quem, que tom ele pediu e que material de
   marca já existe. Quando o público exige confiança ou acessibilidade (saúde, setor público), isso vence o gosto.
2. Diga em uma linha a leitura e a direção: "landing de clínica pra paciente em tratamento, calma e séria, foto grande e
   sans humanista". Pergunte só quando duas leituras levarem a páginas diferentes, e uma pergunta só.
3. Escolha uma **ideia dona** da página: a coisa que se lembra depois de fechar a aba (uma imagem, um tipo gigante, um
   gesto de scroll). Ela sai do que o projeto é e de quem usa, não do gosto pessoal do Gui nem da pele de uma referência
   que ele citou. O resto da página fica quieto em volta dela.
4. Mudança de UI que não é trivial começa por mock separado, publicado, com a URL, e para ali até ele aprovar (regra do
   `AGENTS.md`).

## Ambição

O Opus 5.6 entrega visual simples quando ninguém pede mais. Trate todo pedido visual como pedido pelo resultado mais
bonito, mesmo quando ele vem curto.

- Depois que a primeira versão renderizar, olhe a captura e faça uma segunda passada só de visual: a ideia dona está
  forte? A escala tipográfica tem contraste? Há imagem de verdade? O fundo tem profundidade? Os detalhes pequenos foram
  desenhados?
- Ao delegar a tela pra um subagente, escreva no prompt dele "Make visuals look better." A Anthropic mediu melhora com
  essa frase, ao custo de 15 a 40% mais tokens de saída.
- Ambição não é quantidade de efeito. Em app de produto ela aparece em densidade, alinhamento e tipografia.

## O padrão que denuncia IA

São os lugares onde o modelo cai sozinho. Use um deles só com motivo do brief:

- Gradiente roxo ou azul com brilho; hero centralizado sobre mesh escuro; três cards iguais em linha; vidro em tudo.
- Fundo creme com latão, argila ou vinho e texto café (`#f5f1ea`, `#b08947`, `#1a1714` e vizinhos). É o clichê de
  "premium" e "artesanal", e também de "clássico": como o Gui gosta de classicismo, é a armadilha mais próxima. Saídas:
  prata com fumaça, verde profundo com osso, cobalto com um neutro só, terracota com ardósia, monocromo com um acento
  saturado.
- Fraunces e Instrument Serif, as serifas que o modelo sempre escolhe, e Space Grotesk, a sans equivalente.
- Rótulo minúsculo em caixa alta acima de todo título. No máximo um a cada três seções, contando o hero.
- Número de seção (`01 / Sobre`), pontinho colorido sem estado real, faixa de cidade, hora ou clima, "Scroll", versão no
  rodapé, linha fina decorativa, etiqueta em cima de foto.

## Cor

- Um acento por página, o mesmo em todas as seções, com saturação abaixo de 80%. Cor dominante com acento forte ganha de
  paleta distribuída por igual.
- Uma família de cinza só, quente ou fria. Prefira quase preto e quase branco aos valores puros.
- Um tema por página. Seção escura no meio de página clara parece erro de colagem: varie o tom dentro da mesma família.
  Uma virada de tema é aceitável quando ela é a composição.
- Contraste de 4,5:1 em texto e 3:1 em texto grande e contorno de controle, medido em cada tema. Inclua placeholder e
  botão sobre foto.

## Tipografia

- Sans com caráter é o padrão de título (Geist, Satoshi, Cabinet Grotesk, Outfit). Serifa entra quando a marca pede ou
  quando o tema é editorial, histórico ou clássico, e você sabe dizer por que aquela.
- Serifas pra revezar: EB Garamond, Cormorant Garamond, Playfair Display, Newsreader, Tiempos Headline, Canela, GT
  Sectra, PP Editorial New. Confira a licença antes de usar.
- Ênfase dentro do título é itálico ou peso da mesma família.
- Itálico grande com `g j p q y` corta em `leading-none`: use `leading-[1.1]` ou mais e `pb-1` de folga.

## Imagem e SVG

O Gui já reprovou SVG figurativo desenhado à mão ("um svg bagunçado e feio"). Procure imagem nesta ordem:

1. Material da marca ou captura real do produto.
2. Gerador de imagem, se houver ferramenta na sessão, na proporção da seção.
3. Foto de banco com licença. `https://picsum.photos/seed/<assunto>/<w>/<h>` serve de provisório.
4. Sem nada disso, deixe o espaço marcado e liste no fim quais imagens faltam.

- SVG escrito por você é só geometria (círculo, leque, degrau, filete, grade), de preferência calculada em código, ou um
  logo que ele pediu. Figura, paisagem e objeto vêm de imagem.
- Ícone vem da biblioteca do repo. Em projeto novo, Phosphor ou Tabler, uma família e uma espessura só.
- Produto aparece em captura real ou componente real funcionando, nunca em `<div>` imitando tela.
- Logo de empresa conhecida: Simple Icons (`https://cdn.simpleicons.org/<slug>/<cor>`), sem rótulo embaixo.

## Pronto quando

- Você abriu a página renderizada em largura de celular e de desktop, nos temas que ela suporta, e olhou as capturas.
- A ideia dona cabe em uma frase e aparece na primeira tela.
- Cada item de "O padrão que denuncia IA" está ausente ou tem motivo do brief.
- Todo texto visível foi relido: faz sentido, sem número inventado, sem "Acme", sem "Eleve". A prosa segue a `writing`.
- Raio, acento e família de ícone são os mesmos na página toda. Raio diferente por papel (botão, card, campo) só com
  regra dita.
- O relato diz o que ficou provisório: imagem, texto, dado.
