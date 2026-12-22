# Disparo de skill

O agente escolhe pela `description`, antes de ver o corpo. Regra de uso escrita só no corpo não ajuda no disparo.

## O que a description precisa ter

1. O que ela faz, em terceira pessoa. "Eu ajudo" e "você pode usar" atrapalham a escolha.
2. "Use quando...", com as palavras que o Gui digita (informal, em português) e o termo em inglês que ele também usaria.
   Uma menção por situação: três sinônimos do mesmo pedido gastam espaço de outra situação.
3. O limite com a vizinha, se houver: "código GSAP é com gsap".

Ponha o termo mais forte no começo. Corte autor, método e elogio.

- Fraca: `Helps with writing documents.`
- Forte: `Escreve, revisa e reescreve texto pra gente ler. Use em README, PR e e-mail, ou quando o Gui disser "tá com cara de ChatGPT". Instrução pra agente é com agent-docs.`

## Não dispara

Pegue o pedido real que devia ter disparado e siga em ordem:

1. **A skill está visível?** Confira o symlink em `~/.agents/skills/`, o YAML do frontmatter e se não há
   `disable-model-invocation: true`. Abra uma sessão nova e veja se ela aparece na lista.
2. **As palavras do pedido estão na description?** Se ele disse "tá travando" e ela diz "performance regression", inclua
   as palavras dele.
3. **Outra skill levou o pedido?** Escreva o limite nas duas. Se não dá pra explicar a diferença em uma frase, junte.
4. **O modelo resolveu sem ela?** Se o resultado foi bom, talvez a skill não seja necessária.

## Dispara à toa

1. Ache a palavra larga demais: "qualquer texto", "interface", "sempre que", "na dúvida, use". Troque pela situação
   concreta.
2. Diga o que fica de fora, com o destino: "tabela densa é com interface".
3. Procure quem mais manda usar a skill: `AGENTS.md`, hook ou outra skill. Ordem escrita pra modelo que disparava pouco
   faz o atual disparar demais.

## Dispara, mas não lê a referência

O ponteiro é uma description em miniatura: diga o que há no arquivo e quando ler. Se todos os casos precisam dele, o
conteúdo pertence ao `SKILL.md`.

## Conferir

Teste em sessão nova o pedido original, uma variação dele e um pedido vizinho que não deve disparar. Mude uma coisa por
vez, pra saber o que resolveu. Se mexeu no limite entre duas skills, teste um pedido de cada.
