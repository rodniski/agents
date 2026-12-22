# Variações pra ele comparar

O valor está na **divergência**: três tons da mesma ideia não ensinam nada a quem escolhe.

## Quantas

A quantidade que ele pedir; sem número, três. Se duas convergirem durante a construção, refaça uma. Se não houver outra
direção honesta, entregue menos e diga.

"Novas" quer dizer novas em relação ao que ele já viu: liste as anteriores e não repita direção nem eixo.

## Passos

1. **Recorte uma peça.** "O dashboard" é grande demais: escolha a parte que mais decide e diga qual.
2. **Leia o chão**: stack, tokens, onde a peça aparece, ao lado do quê, em que tamanho. Em app de produto as variações
   usam os tokens do repo e divergem no resto.
3. **Nomeie as direções antes do código.** Cada uma tem um nome que a descreve ("Quieta", "Cartaz", "Densa", nunca
   "Opção A") e um eixo próprio: layout, densidade, personalidade, movimento ou modelo de interação. Se só a cor ou o
   texto mudou, é a mesma direção.
4. **Construa todas funcionando**: interação real, estados, texto com cara de produto. Variação malfeita perde pela
   execução e não testa a direção.
5. **Monte o seletor**, como descrito abaixo.
6. **Abra e passe por todas**, com o console limpo, antes de mostrar.
7. **Apresente e pare.** Para cada uma: nome, eixo, quando ela ganha, o que ela custa. Diga a URL e as teclas. A escolha
   é dele; se perguntar a sua, responda pelo uso do produto.

## Seletor

- **Sem projeto, ou mock pra publicar**: copie `assets/picker.html` desta skill e preencha o array `variants`.
- **Projeto com dev server**: rota isolada `/prototypes/<slug>`, um arquivo por variação, com o CSS e o comportamento do
  `picker.html`. Remontar a peça é trocar a `key`. Produção não importa nada dali.
- Mostre uma por vez, em tamanho real, no contexto real: toast pede página atrás, card pede vizinhos. Miniatura lado a
  lado engana em espaço e escala.
- O seletor é moldura, não concorrente: mantenha a aparência dele igual em todo projeto. Se cobrir a peça, use
  `data-position="top"`.
- A troca é instantânea e remonta a peça, então a animação de entrada roda de novo.
- Teclas: `1` a `9`, setas, `R` repete a animação. A escolha fica na URL em `?v=2`.

## Depois da escolha

- **Escolheu**: leve a vencedora pro lugar real, nas convenções do repo, e apague a rota de protótipo. No TanStack
  Router, confira que o `routeTree.gen.ts` foi regerado sem ela.
- **"Gostei da 2, mais nessa linha"**: mantenha o seletor e abra outra rodada em volta dela.
- **Nenhuma serviu**: pergunte o que incomodou na mais próxima e troque os eixos, em vez de polir as mesmas.
