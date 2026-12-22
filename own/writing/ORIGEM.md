# Origem da `writing`

## De onde veio

| Parte | Fonte |
|---|---|
| Estrutura, clareza, passos e avisos, vício da correção, escopo, ficção | `own/humanizing` (rodniski, MIT). A clareza adapta o ASD-STE100; a estrutura parte do StoryScope (Russell et al., COLM 2026). |
| Antes e depois | `own/humanizing/references/examples.md`; três foram traduzidos e adaptados. |
| Preservação de fatos, revisar sem mexer, falsos positivos, títulos | `vendor/unslop` (claytonkim, MIT segundo o `SKILL.md`): `core-contract.md`, `fact-preservation.md`, `taboo-phrases.md`. |
| Voz | `vendor/unslop`: `teach`, `mimic`, `harvest`, `calibrate`. |
| Vocabulário em inglês | `vendor/unslop/references/taboo-phrases.md`, que cita a Wikipedia, Berens & Kobak e o stop-slop. |
| Vocabulário em português | Equivalentes escritos aqui a partir das categorias do unslop e da seção Unslop do `AGENTS.md`. Nenhuma das fontes mede português. |
| Prosa, negrito, emoji, sentence case | `AGENTS.md`, seção Unslop. |
| Limite de tamanho e registro completo | Guia da Anthropic pro Opus 5.6 ("word limits", "full detail"). |
| O que abre PR, e-mail e documentação | Generalizado dos exemplos da humanizing. README e perfil seguem o mesmo princípio e foram escritos aqui. |

O unslop não traz arquivo `LICENSE`. Se for publicar, confirme a licença no repositório original.

## O que ficou de fora

- Os 21 scripts do unslop: os detectores são feitos pro inglês, e o próprio unslop recusa texto em outro idioma.
- Nota de 0 a 40, preset obrigatório e bloco de validação: formato sem ganho no texto.
- Presets `crisp`, `warm`, `expert` e `story`: há exemplos que inventam fatos ("three startups I advised"), o que o contrato do próprio unslop proíbe.
- "Corrija só a frase defeituosa e copie o resto byte a byte": impede reordenar, que é o centro da humanizing. Ficou "frase sem defeito fica como está".
- "Zero travessão": o contrato do unslop diz que pontuação sozinha não prova defeito, e o Gui usa travessão.
- "Listas de três: use duas ou uma": ficou "três itens só quando são três coisas".
- "Voz nunca compra exceção" (`mimic`): contradiz o `calibrate`, em que a voz real vence. Ficou a voz real pra cadência e pontuação.
- Fragmentos e "deixe bagunça" do `personality-guide.md`: vira casualidade encenada.
- Tetos de 20 e 25 palavras por frase do STE: ficou "uma ideia por frase".
- Proibição de contração do STE: a própria humanizing já a limitava a instrução pra leitor não nativo.
- Percentuais do StoryScope: justificam as regras, mas não mudam a escrita. Continuam na `own/humanizing`.
- Loop de refino, estatística, pipeline multiagente e manutenção do catálogo: ferramentas do projeto unslop.
- A maior parte da lista de frases: o modelo generaliza pela função.

## Gramática cortada por brevidade

Nenhuma regra nova pede isso. A humanizing já proibia estilo telegráfico; a regra virou "Frase completa". O que podia
empurrar pra esse lado, como os fragmentos do `personality-guide.md`, saiu.

## Na troca

- `AGENTS.md`, seção Unslop: "leia a `humanizing` antes e passe pela `unslop` depois" vira "use a `writing`". As duas linhas da tabela de skills viram uma.
- O repo público `rodniski/humanizing` não foi tocado. O `bin/ensure-redirects` ainda o clona em `own/` e o publica em `skills/`: sem mudar isso, as duas skills disputam os mesmos pedidos.
