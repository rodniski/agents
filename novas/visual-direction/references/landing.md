# Landing, portfólio e site público

Stack do `AGENTS.md`: Astro, Tailwind 4, GSAP e Three.js. Código GSAP segue a skill `gsap`; decisão de movimento, a
`motion`.

## Três botões

Fixe os três antes do layout, de 1 a 10. Eles impedem que "calmo" saia com pin de scroll e que "Awwwards" saia estático.

| Direção | Variação | Movimento | Densidade |
| --- | --- | --- | --- |
| Padrão de landing | 7–9 | 6–8 | 3–5 |
| Awwwards, agência, experimental | 9–10 | 8–10 | 3–4 |
| Premium, marca de consumo | 7–8 | 5–7 | 3–4 |
| Minimalista, editorial | 5–6 | 3–4 | 2–3 |
| Confiança primeiro (saúde, setor público) | 3–4 | 2–3 | 4–5 |

- Variação 1–3 é grade simétrica; 4–7, deslocamentos e proporções de imagem misturadas; 8–10, colunas fracionárias e
  grandes vazios.
- Movimento acima de 4 obriga a página a se mover de verdade. Se não der pra terminar bem, baixe pra 3 e entregue
  estática e limpa.
- Densidade 1–3 pede `py-32` a `py-48` entre seções; 4–7, `py-16` a `py-24`.

## Hero

- Cabe na primeira tela, com o CTA visível. Use `min-h-[100svh]`.
- Até quatro textos: um rótulo opcional, título em até 2 linhas, apoio em até 20 palavras e CTAs (um primário, no máximo
  um secundário). Prova social, preço e lista de recursos descem pra seção seguinte.
- Planeje fonte e imagem juntas. Título de 3 a 5 palavras aguenta `text-7xl`; mais longo fica entre `text-5xl` e
  `text-6xl`. Título em 4 linhas é erro de tamanho de fonte.
- Padding de topo até `pt-24`. Quer mais presença? Aumente o tipo ou a imagem.
- Texto com mancha de gradiente não é hero: ponha um visual de verdade. A exceção é o manifesto, em que o tipo é a
  imagem.
- Hero centralizado serve pra manifesto e lançamento. Nos outros, divida, desloque ou prenda no scroll.

## Seções

- Uma ideia por seção: título de até 8 palavras, apoio de até 25, e um visual ou um CTA.
- Cada família de layout aparece uma vez; página de 8 seções usa pelo menos 4. Imagem de um lado e texto do outro, no
  máximo duas seguidas.
- Título e apoio empilhados. Título à esquerda com parágrafo miúdo solto à direita só quando a direita tem algo visual.
- Bento tem uma célula por conteúdo, sem buraco, e pelo menos 2 ou 3 células com imagem, padrão ou fundo tonal.
- Mais de 5 itens pede outro componente: grupos, abas, trilho com `scroll-snap`, ou destaque de 3 a 5 com link pra lista.
  Ficha técnica com linha embaixo de cada item é o clichê; agrupe em blocos.
- Uma marquee por página, no máximo.
- Depoimento em até 3 linhas, com nome e papel.
- Logos de clientes logo abaixo do hero.
- Largura máxima do conteúdo entre 1200 e 1440px.

## Navegação e CTA

- Nav em uma linha no desktop, com 64 a 72px de altura e 80 no máximo.
- Um rótulo por intenção na página inteira: "Fale conosco" no topo e "Vamos conversar" no rodapé são o mesmo CTA com dois
  nomes.
- Texto de botão em uma linha, até 3 palavras.

## Celular

Declare o colapso de cada seção multicoluna no próprio componente. Abaixo de 768px, assimetria, rotação e sobreposição
viram coluna única: elemento sobreposto rouba o toque do vizinho.

## Desempenho

- LCP abaixo de 2,5s, INP abaixo de 200ms, CLS abaixo de 0,1. A imagem do hero entra com prioridade; o resto, preguiçoso.
- Grão e ruído ficam em camada `fixed` com `pointer-events: none`. Em contêiner que rola, a GPU repinta sem parar.
- `backdrop-blur` só em elemento fixo ou sticky.
- Three.js e cenas pesadas carregam sob demanda.
- Fonte hospedada no projeto, com `font-display: swap`.

## O que costuma faltar

Favicon, `<title>`, `description`, `og:image`, 404 própria, link de privacidade, link de pular pro conteúdo, página atual
marcada na nav.
