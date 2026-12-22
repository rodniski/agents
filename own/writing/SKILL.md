---
name: writing
description: Escreve, revisa e reescreve texto pra gente ler, em português ou inglês, sem cara de IA. Use em README, PR, e-mail, post, perfil, documentação e copy, ou quando o Gui disser "tá com cara de ChatGPT", "humaniza", "tira o slop", "revisa esse texto", "escreve como eu", "make it sound human". Instrução pra agente é com agent-docs; visual da página, com visual-direction.
---

# Writing

O que denuncia texto de IA é, primeiro, a estrutura: a ordem, o fechamento, a alusão no lugar do nome. O vocabulário vem
depois. As duas camadas se resolvem na mesma passada.

## Situação

| O pedido | O que fazer |
|---|---|
| Escrever do zero | Siga "Escrever do zero". |
| "Revisa", "só aponta", "não mexe" | Siga "Revisar". O texto fica intacto. |
| "Reescreve", "humaniza", "limpa" | Siga "Reescrever". |
| "Escreve como eu", "soa como eu?", imitar alguém | Leia [references/voz.md](references/voz.md). |
| Ficção | Leia [references/ficcao.md](references/ficcao.md) no lugar das regras de clareza. |

Texto colado sem instrução: revise e ofereça a reescrita.

Leia também:

- [references/vocabulario.md](references/vocabulario.md), ao revisar, ao reescrever e antes de entregar texto que vai ser
  publicado. Tem os vícios em português e em inglês, e os falsos positivos.
- [references/exemplos.md](references/exemplos.md), quando for escrever PR, e-mail, documentação ou passo a passo e o
  formato não estiver claro. São pares de antes e depois.

O texto sai no idioma do original ou do pedido. As notas de revisão saem no idioma em que o Gui está falando, com os
trechos citados no idioma do texto.

## Escrever do zero

1. Escreva em uma frase o que o leitor precisa saber ou fazer. Se a frase não sai, falta informação: pergunte.
2. Comece por essa frase. Depois dê o que sustenta o ponto, do mais ao menos importante.
3. Junte os fatos antes de redigir: nomes, números, datas, arquivos. O que faltar, pergunte ou declare em aberto. Fato,
   caso pessoal e opinião só entram se vieram do Gui ou de uma fonte que você leu.
4. Escreva e passe pelas regras abaixo antes de entregar. Entregue só o texto, sem anunciar que ele foi humanizado.

O que abre cada formato:

- **PR:** o que quebrava ou faltava, e o que mudou. Depois, o que foi testado e o que não foi.
- **README:** o que o projeto faz e pra quem, em uma ou duas frases. Depois, como rodar.
- **E-mail:** a notícia ou o pedido. O contexto vem depois.
- **Perfil:** o que a pessoa faz e onde, com nomes. Adjetivo sobre si mesmo sai, fato fica.
- **Documentação:** a resposta que o leitor veio buscar, sem apresentar o guia.

## Revisar

Leia o texto inteiro, com títulos e final, antes de consultar o vocabulário. Entregue uma lista em ordem de impacto:

```markdown
- "<menor trecho com o defeito>": <por que atrapalha aqui>. <correção em uma linha>
```

Separe o defeito claro do que depende de gosto ou de contexto. Uma palavra da lista, um travessão ou uma frase curta não
provam nada sozinhos: aponte só quando você consegue dizer o que o leitor perde. Se o texto está bom, diga isso.

## Reescrever

1. Liste o que não pode mudar: números, datas, nomes, links, código, citações com o autor, condições e negações.
2. Reordene e corte o que as regras pedem. Frase sem defeito fica como está, na voz de quem escreveu.
3. Compare com a lista. O sentido também conta:
   - "cerca de 50%" continua aproximado, e "a maioria (73%)" não vira "os usuários";
   - "causou" não vira "influenciou", e "se A, então B" continua condicional;
   - "nunca", "deve" e "todos" ficam em regra de segurança, jurídica, médica ou técnica. "Pode" e "preliminar" também.
4. Devolva o texto pronto. Fora dele, em uma ou duas linhas, avise se o original se contradiz ou se falta um fato que
   deixaria um trecho concreto. Não complete por conta própria.

## Estrutura

- **Termine no último fato, na decisão ou no próximo passo.** O parágrafo que explica a lição ou repete a abertura sai.
- **Dê o nome da coisa:** arquivo e linha, número do PR, valor medido, autor e título. "Especialistas dizem" pede o nome;
  sem nome, veja se a frase precisa existir.
- **Diga direto.** "Está quebrado", "erramos". A imagem só fica quando informa algo que a palavra simples não informa.
- **Conclusão primeiro, caminho depois.** A ordem em que você descobriu as coisas raramente interessa a quem lê.
- **Deixe aberto o que está aberto.** Diga o que não foi verificado e o que é palpite. O que foi verificado se afirma sem
  ressalva.
- **Cada parte tem o tamanho do seu peso.** Uma seção pode ter uma linha. Três itens só quando são três coisas.
- **Escreva pra uma pessoa.** Use as palavras dela, e "você" quando couber.
- **Título diz o que a seção mostra:** resultado, decisão, mecanismo ou teste. "Arquitetura" e "Visão geral" escondem o
  ponto. Em documentação de consulta, o nome do assunto basta.

## Clareza

Valem fora da ficção.

- **Um nome por coisa.** Se é "o serviço", não vira "o backend" e depois "a API". Repetir o termo ajuda quem lê.
- **A ação fica no verbo.** "Realizar a migração da tabela" é "migrar a tabela".
- **Diga quem fez.** "O cron apaga o arquivo". A passiva serve quando o agente é desconhecido ou não importa; nesse caso,
  não invente um culpado.
- **Uma ideia por frase, um assunto por parágrafo.** Ligue as frases com a relação real: mas, então, porque, por isso.
- **"Isso", "ele" e "this" apontam pra uma coisa só.** Na dúvida, repita o substantivo.
- **Frase completa.** Mantenha artigo, preposição, verbo e conectivo. Pra encurtar, corte a ideia que sobra, nunca a
  gramática da que fica. Sujeito oculto é normal em português quando só cabe um agente.
- **Passo:** imperativo, uma ação por passo, condição antes do comando. Passo escondido em nota é passo pulado.
- **Aviso:** o comando e depois a consequência. "Não rode em produção: apaga todas as tabelas."

## Forma

- Prosa por padrão. Lista serve pra itens paralelos ou passos; tabela, pra comparação.
- Negrito raro, título em sentence case, sem emoji de enfeite.
- Vírgula, ponto ou parênteses no lugar do travessão de suspense. Em texto que o Gui escreveu, o travessão dele fica.
- **Limite de tamanho:** se for rígido (bio, formulário, resumo), conte com um comando antes de entregar, porque o modelo
  subestima o próprio tamanho. Numa resposta com máximo de palavras, mire em 70% dele. Num texto pra formulário ou ao
  editar texto do Gui, fique logo abaixo do máximo.
- **Documento de registro completo** (parecer, ata, postmortem): o tamanho é o que o material pedir. Encurte a frase,
  não a lista de pontos.

## Quando a correção vira outro vício

Frase picotada pra parecer humana, gíria e "sinceramente" jogados, dúvida sobre fato verificado, nome famoso encaixado à
força, final seco de propósito. O alvo é o texto claro, com fatos e na voz de quem assina. Se uma regra piora um trecho,
largue a regra.

Esta skill melhora texto. Ela não promete passar em detector de IA, e o texto não deve ser vendido assim.

## Pronto quando

- A primeira frase, sozinha, dá o ponto.
- A última traz fato, decisão ou próximo passo.
- Cada fato, número e nome do original está no texto novo, e nenhum foi acrescentado sem fonte.
- Cada "isso" tem um dono e cada coisa tem um nome só.
- A lista de vocabulário foi conferida no texto final, inclusive nos títulos.
