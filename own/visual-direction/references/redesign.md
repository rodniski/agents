# Melhorar o que já existe

## 1. Descubra o modo

- **Preservar**: a marca fica, a execução melhora. É o padrão quando ele diz "melhora" ou "moderniza".
- **Refazer o visual**: linguagem nova em cima do mesmo conteúdo.

Na dúvida entre os dois, pergunte uma vez. Se conteúdo, navegação e SEO estão bons, evolua por partes. Refaça só quando
o problema for de estrutura: navegação quebrada, nenhum sistema, celular inutilizável.

## 2. Audite antes de tocar

Abra a tela e o código e anote: tokens e fontes atuais, raios, o que é assinatura da marca, o que é genérico, estados que
faltam, páginas que rankeiam e seus metadados. O ponto de partida é o que existe, não o padrão da skill.

Além da lista de IA do `SKILL.md`, procure o que passa batido:

- Só pesos 400 e 700: 500 e 600 dão hierarquia sem gritar.
- Número em coluna sem `tabular-nums`; título com palavra órfã (`text-wrap: balance`); parágrafo acima de 65 caracteres.
- Sombras com luz vindo de direções diferentes, ou pretas sobre fundo colorido: tinja com a cor do fundo.
- Cards lado a lado com título, preço, lista e botão em alturas diferentes. Alinhe as partes entre os cards e prenda o
  botão no rodapé.
- Centro matemático que parece torto: ícone em botão e play em círculo pedem 1 a 2px de ajuste ótico.
- Card onde espaço ou uma linha bastariam. Card só quando a elevação diz hierarquia.
- Modal pra tarefa simples que caberia na própria linha ou num painel lateral.
- Estados de carregando, vazio e erro ausentes.

## 3. Mexa nesta ordem

Do maior ganho com menor risco pro contrário. Pare quando o pedido estiver atendido.

1. Tipografia: família, escala, pesos.
2. Cor: um cinza, um acento, contraste.
3. Espaço e ritmo.
4. Estados: hover, pressionado, foco, carregando, vazio, erro (skill `interface`).
5. Movimento (skill `motion`).
6. Recomposição do hero e das seções principais.
7. Troca de bloco inteiro, só quando não há conserto.

Trabalhe na stack que está lá, em mudanças pequenas e revisáveis.

## 4. Só mude com o aval dele

- URL, slug, âncora e rótulo da navegação principal.
- Nome e ordem de campo de formulário, porque quebram analytics e autofill. O mesmo vale pra ID e evento rastreado.
- Logo, texto legal e consentimento de cookie.
- O tom do texto: modernizar o visual não é reescrever.

Acessibilidade que já funciona (foco, `alt`, teclado, contraste) não pode regredir.

## 5. Mostre

Entregue antes e depois da mesma tela, na mesma largura, com o que mudou em ordem de impacto.
