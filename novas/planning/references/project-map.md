# Mapa de projeto

Pra um esforço que não cabe numa sessão e cujo caminho ainda não se vê. O mapa vive no issue tracker do repo, e cada
ticket é uma **decisão**, ou a investigação que destrava uma. Fatia de implementação não vira ticket aqui.

## Índice

- Criar o mapa
- Trabalhar o mapa
- Corpo do mapa e do ticket
- Tipos de ticket
- Operações no GitHub
- Sem GitHub

## Criar o mapa

1. **Nomeie o destino** em 1 ou 2 linhas, grelhando o Gui: o que significa ter chegado (spec, decisão travada, mudança
   feita). O destino fixa o escopo.
2. **Abra a fronteira em largura**: quais decisões existem e quais primeiros passos dá pra dar agora. Passe por todas
   antes de afundar em uma.
3. **Sem neblina, pare.** Se o caminho cabe numa sessão, diga isso e pergunte como seguir. O mapa seria só burocracia.
4. **Mostre o rascunho no chat** (destino, tickets, neblina, fora de escopo) e espere o ok, porque issue fica visível pro
   time. Se ele já mandou criar as issues, crie.
5. Crie o mapa, depois os tickets, e numa segunda passada ligue os bloqueios; os números só existem depois de criados.
6. Dispare os tickets `research` em subagentes paralelos, se houver, e registre cada resposta.
7. Pare aqui. Ticket que precisa do Gui fica pra uma sessão própria.

**Ticket ou neblina?** Se dá pra escrever a pergunta com precisão agora, é ticket, mesmo bloqueado. Se ainda está vaga,
vai em `Not yet specified`. Fatiar neblina em tickets cria perguntas que ninguém fez.

Pronto quando todo ticket tem uma pergunta que cabe em uma sessão, os bloqueios estão ligados e o que é vago está
declarado como vago.

## Trabalhar o mapa

1. Carregue só o corpo do mapa. Abra outros tickets quando precisar deles.
2. Pegue o ticket que o Gui nomeou ou o primeiro da **fronteira**: aberto, desbloqueado e sem responsável.
3. **Assuma antes de qualquer outra coisa**, atribuindo a issue. Outra sessão pode estar olhando o mesmo mapa.
4. Resolva conforme o tipo. **Um ticket com o Gui por sessão**; `research` pode correr em paralelo.
5. Comente a resolução, feche a issue e acrescente uma linha em `Decisions so far`.
6. O que ficou claro sai da neblina e vira ticket. O que passou do destino vai pra `Out of scope`, com a issue fechada.

Pronto quando a resolução está no ticket, o mapa aponta pra ela e a neblina foi revista.

Cite ticket pelo **título com link**. Uma fila de `#42, #43` obriga o Gui a abrir cada um.

## Corpo do mapa e do ticket

Mantenha os títulos em inglês, que é o formato dos mapas já criados.

```markdown
## Destination
<1 ou 2 linhas: o que é chegar>

## Notes
<domínio, preferências, skills a consultar (ex.: secure-by-design)>

## Decisions so far
- [Título do ticket fechado](url): a resposta em uma linha

## Not yet specified
<neblina dentro do escopo, ainda sem pergunta precisa>

## Out of scope
<além do destino; não volta a virar ticket>
```

Tickets abertos ficam fora do corpo: são sub-issues e se consultam. O detalhe da decisão mora no ticket.

```markdown
## Question
<a decisão ou investigação, do tamanho de uma sessão>
```

## Tipos de ticket

| Label | Com o Gui? | O que é |
|---|---|---|
| `wayfinder:grilling` | Sim | O padrão. Conversa pelo método Grelhar do `SKILL.md` |
| `wayfinder:prototype` | Sim | Artefato barato pra ele reagir: outline, tela estática. UI usa a skill `visual-direction` |
| `wayfinder:research` | Não | Fato externo: docs, API, wiki. Subagente resolve |
| `wayfinder:task` | Depende | Trabalho manual que destrava uma decisão: acesso, cadastro, amostra de dado |

`task` não entrega pedaço do destino. Execução dentro do mapa, só se `Notes` autorizar.

## Operações no GitHub

Rode `gh` dentro do clone. Na primeira vez no repo, crie as cinco labels (`wayfinder:map` e as quatro acima) com
`gh label create`.

```bash
# mapa e ticket (corpo por arquivo, pra não brigar com aspas)
gh issue create --label wayfinder:map --title "<destino>" --body-file map.md
gh issue create --label wayfinder:grilling --title "<decisão>" --body-file ticket.md

# sub-issue e bloqueio pedem o id de banco, não o #número, e como inteiro: use -F, porque -f manda string
CHILD_ID=$(gh api "repos/{owner}/{repo}/issues/<filho>" --jq .id)
gh api -X POST "repos/{owner}/{repo}/issues/<mapa>/sub_issues" -F sub_issue_id="$CHILD_ID"

BLOCKER_ID=$(gh api "repos/{owner}/{repo}/issues/<bloqueador>" --jq .id)
gh api -X POST "repos/{owner}/{repo}/issues/<bloqueado>/dependencies/blocked_by" -F issue_id="$BLOCKER_ID"

# fronteira: aberto, sem responsável, sem bloqueador aberto (o padrão da API é 30 por página)
gh api --paginate "repos/{owner}/{repo}/issues/<mapa>/sub_issues?per_page=100" --jq '.[]
  | select(.state == "open" and (.assignees | length) == 0
      and (.issue_dependencies_summary.blocked_by // 0) == 0)
  | "\(.number)\t\(.title)"'

# assumir e resolver
gh issue edit <n> --add-assignee @me
gh issue comment <n> --body-file resolution.md
gh issue close <n>
```

Pra editar o mapa, releia o corpo logo antes (`gh issue view <mapa> --json body --jq .body`) e grave com
`gh issue edit <mapa> --body-file map.md`. A gravação troca o corpo inteiro, então partir de uma cópia velha apaga a
decisão de outra sessão.

Se a API de sub-issues falhar no repo, abra o ticket com `Part of #<mapa>` e liste-o numa seção `## Tickets` do mapa. Se
a de dependências falhar, use a linha `Blocked by: #12, #15` no ticket e filtre a fronteira por ela.

## Sem GitHub

Sem remote, ou a pedido do Gui, o mapa vai em `docs/wayfinder/<slug>-map.md` e os tickets em
`docs/wayfinder/<slug>/<ticket>.md`, com as mesmas seções. Assumir é escrever `Claimed-by: <nome>` no ticket.
