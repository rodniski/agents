---
name: agent-docs
description: Escreve e conserta instruções pra agentes, como skill, AGENTS.md, CLAUDE.md e brief de subagente. Use pra criar uma skill, quando uma skill não dispara ou dispara à toa, pra enxugar o AGENTS.md ou CLAUDE.md, ou pra atualizar instruções pra um modelo novo ("atualiza pro Opus 5.6", "skill description", "system prompt"). Texto pra gente ler é com writing.
---

# Agent docs

Instrução boa faz o agente seguir o mesmo processo toda vez. Cada linha disputa atenção com o pedido e com o código, então
ela precisa mudar o que o modelo faria sem ela.

## Situação

| O pedido | O que fazer |
|---|---|
| Criar uma skill, ou juntar várias | "Criar skill" abaixo e [references/skill.md](references/skill.md) |
| Skill não dispara, ou dispara à toa | [references/disparo.md](references/disparo.md) |
| Dispara certo, mas o agente ignora parte dela | "Quando o agente não segue" abaixo |
| Enxugar ou revisar AGENTS.md/CLAUDE.md | "Enxugar AGENTS.md" abaixo |
| Atualizar instruções pro Opus 5.6 ou outro modelo | [references/opus-5-6.md](references/opus-5-6.md) |
| Escrever o brief de um subagente | "Escrever a instrução" abaixo. O subagente só sabe o que o brief diz: dê objetivo, o que já foi descartado, arquivos pra ler, limite e formato da resposta. |

## Onde cada coisa mora

| Conteúdo | Lugar |
|---|---|
| Vale em toda sessão e não se descobre olhando o repo | `AGENTS.md` |
| Vale num tipo de tarefa | `SKILL.md` |
| Só alguns casos da skill usam | `references/<assunto>.md`, com a condição de leitura no `SKILL.md` |
| Passo frágil que sai igual toda vez | script, com a ordem de rodar |
| Precisa valer sempre, sem exceção | hook, permissão ou CI. Texto não garante. |
| Está em `package.json`, config, `--help` ou na árvore de pastas | lá mesmo. A cópia envelhece. |

Cada regra mora num lugar só. Os outros apontam pra ele.

## Escrever a instrução

- **Diga o comportamento que você quer.** Citar o proibido chama atenção pra ele. Use proibição quando não houver forma
  positiva, e ponha o certo ao lado.
- **Dê o motivo em meia linha.** O agente estende o motivo a casos que a regra não previu. Motivo funciona melhor que
  caixa alta.
- **Ajuste a liberdade ao risco.** Se vários caminhos servem, dê critério. Se um erro quebra tudo, dê o comando exato.
- **Uma escolha padrão e a exceção.** "Use X; pra PDF escaneado, Y" funciona melhor que cinco opções.
- **Um termo por conceito.** Prefira o termo que o modelo já conhece ("tracer bullet", "red-green") a um inventado, que
  você teria que definir.
- **Exemplo quando o formato ou o tom importam.** Um par de entrada e saída ensina mais que a descrição. Varie os
  exemplos, porque o agente copia até o que é acidental neles.
- **Ponteiro com condição.** "Leia `x.md` antes de mexer em pagamento" é lido. "Veja também `x.md`" muitas vezes não é.
- **Frases completas.** Estilo telegráfico deixa a regra ambígua, e regra de estilo que corta gramática piora o texto que
  o modelo escreve.
- **Passo termina num critério que dá pra checar e que cobre tudo.** "Cada modelo alterado tem migração" faz o agente
  trabalhar; "revise os modelos" deixa ele parar cedo.
- **Peça resultado e evidência, não o raciocínio.** No Opus 5.6, pedir pra escrever o raciocínio na resposta pode ser
  recusado.

## Podar

Passe frase por frase:

1. **O modelo já faz isso sem a frase?** Corte a frase inteira. Tirar artigo e conectivo dela não é poda. Na dúvida, rode
   a tarefa com e sem.
2. **Ainda é verdade?** Confira caminho, comando, versão e nome de skill.
3. **Já está dito em outro lugar?** Fique com o lugar da tabela acima.
4. **Só alguns casos usam?** Desça pra uma referência com condição.

O que costuma valer a linha: valor exato que o modelo erraria, armadilha que só se aprende apanhando, convenção não
escrita, critério de escolha e o motivo de uma decisão.

## Criar skill

1. **Confirme a falha.** Rode a tarefa sem a skill e anote o que saiu errado ou o que o Gui teve que explicar. Se nada
   falhou, a skill não é necessária.
2. **Escreva 3 cenários** com o pedido nas palavras que ele usaria e o resultado esperado. Acrescente um pedido vizinho
   que não deve disparar.
3. **Escreva o mínimo que resolve essas falhas**, no formato de [references/skill.md](references/skill.md).
4. **Teste numa sessão nova**, que não viu a conversa. Observe se disparou, que arquivos leu e o que ignorou. Siga a regra
   de teste do `AGENTS.md` e rode também no modelo que vai usar a skill: o que basta pro Opus pode faltar pro Haiku.
5. **Corrija pelo que observou** e repita até os 3 passarem.

Pra juntar skills antigas, destile: leia todas, resolva cada conflito com uma escolha só e registre num arquivo ao lado de
onde veio cada parte e o que ficou de fora.

## Quando o agente não segue

Ache a causa antes de reforçar a frase:

- **Ele não leu.** O ponteiro está fraco ou a referência está a dois saltos. Reescreva a condição; se continuar, traga o
  conteúdo pro arquivo principal.
- **Leu e se perdeu.** O arquivo é longo ou a regra está longe do passo que a usa. Junte regra, exceção e exemplo.
- **Parou cedo.** O critério de pronto é vago. Se já é claro e ele ainda corre pros passos seguintes, passe esses passos
  pra outra sessão ou outro subagente.
- **Duas instruções brigam.** Procure a outra em `AGENTS.md` global, `AGENTS.md` do repo, skill vizinha e hook.
- **A regra é clara e mesmo assim falha às vezes.** Se a falha é cara, vira hook ou permissão.

## Enxugar AGENTS.md

1. **Confirme que o arquivo carrega.** O Claude Code lê `CLAUDE.md`. No Windows, com `core.symlinks=false`, um symlink
   `CLAUDE.md` → `AGENTS.md` vindo do git vira um arquivo de texto com a palavra "AGENTS.md", e nada é importado. A linha
   `@AGENTS.md` dentro de um `CLAUDE.md` comum funciona em qualquer sistema.
2. **Classifique cada bloco:** fica, desce pra skill ou referência, vira hook, volta pro ambiente ou sai. O critério de
   ficar é pesar em quase toda sessão.
3. **Separe preferência de sedimento.** Preferência do Gui sobre comunicação, estética, commit ou aprovação fica, mesmo
   que o modelo pareça já fazer aquilo. Se for sair ou mudar de sentido, pergunte.
4. **Corte gatilho repetido.** A `description` já está no contexto de quem carrega skills. O `AGENTS.md` só precisa da
   regra que ela não diz, como quem vence quando duas discordam. Harness que não carrega skills ainda precisa da lista.
5. **Mostre o que saiu**, com destino e motivo em uma linha cada, junto do tamanho antes e depois.

## Pronto quando

- Cada linha passou pelas quatro perguntas de "Podar".
- Nenhuma regra aparece em dois lugares nem contradiz outra instrução carregada junto.
- Todo caminho, comando e skill citado existe, e toda referência tem condição de leitura no arquivo principal.
- Skill: os 3 cenários passaram numa sessão nova, e o pedido vizinho não disparou.
- AGENTS.md: cada bloco removido tem destino ou motivo registrado.
- O que não foi testado está dito na entrega.
