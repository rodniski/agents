# Testar um componente em todos os estados

O resultado é uma página temporária com o componente real em cada cenário que pode acontecer em produção, e as quebras
marcadas. É observação: "o texto sai pela direita do campo", nunca "o espaço parece apertado".

## 1. Um componente

"A página de ajustes" não é um componente; o campo de texto dela é. Se o pedido cobre vários, liste e pergunte qual.

## 2. Escolha os cenários

Leia props, slots e dados. Só entra o eixo cuja condição o componente cumpre. Escreva a lista antes de construir e diga em
uma linha quais eixos ficaram de fora.

| Eixo | Entra quando | Cenários |
| --- | --- | --- |
| Tamanho do texto | O texto vem de fora (pessoa, API, CMS) | vazio, uma palavra, típico, várias frases, 60 caracteres sem espaço |
| Forma do texto | Pessoas escrevem livremente ou há outros idiomas | emoji sozinho e no meio, acentos em caixa alta, RTL se o produto suporta |
| Número | Mostra valor ou coluna | zero, negativo, muitos dígitos, formato pt-BR |
| Quantidade | Repete itens | zero, um, normal, dez vezes o normal |
| Contêiner | Sempre | 320px, espremido por irmão em flex, muito largo |
| Estado | A prop existe | carregando, erro, desabilitado, selecionado |

## 3. Monte a página

- Rota de rascunho dentro do app, pra herdar layout, fonte e CSS global.
- Importe o componente real. A página só acrescenta rótulo, largura do contêiner e dados falsos: sem fonte, tema ou
  token próprio.
- Uma coluna, um cenário por linha, rótulo curto em cima. As larguras são contêineres fixos na mesma página, então uma
  carga mostra tudo sem redimensionar a janela.
- Dados fictícios, nunca de produção nem de paciente.

## 4. Olhe uma vez

Uma carga, uma passada de cima a baixo. Siga a regra de quem testa no `AGENTS.md`. Sem navegador à mão, entregue a URL e
diga que não foi visto: quebra prevista não é achado.

Se um cenário aparece sem o conteúdo que recebeu, o defeito é da página de teste.

Marque cada quebra na própria página, em uma linha sob o rótulo.

## 5. Relate

- As quebras, da pior pra menor: cenário e o que se viu. "Tudo resistiu" é um relato completo.
- A URL, e o que ele precisa experimentar com a mão: Tab entre as instâncias, tema escuro do sistema, zoom do navegador,
  movimento reduzido.
- Conserte só se ele pediu. Depois do conserto, renderize de novo os cenários que falharam.
- A página fica no ar até ele dizer que terminou. Aí apague a rota e os dados.
