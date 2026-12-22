---
name: planning
description: >-
  Planeja sem implementar. Grelha um plano ou ideia que já existe ("me grelha", grilling, stress-test, "acha furo
  nisso"), mapeia projeto grande ainda nebuloso em decisões que atravessam sessões (wayfinder, épico, "por onde começo",
  "mapa disso") e escreve o handoff pra outra sessão continuar. Forma de módulo ou de interface de código é `code`.
---

# Planejamento

## Qual é a situação

A pergunta que separa as duas primeiras: **já existe uma proposta pra atacar, ou ainda falta descobrir o caminho?**

| | Grelhar | Mapear |
|---|---|---|
| O que o Gui traz | Um plano, ideia ou escolha que dá pra enunciar | Um destino grande, com caminho desconhecido |
| O que falta | Achar furo e fechar as decisões abertas | Saber quais são as decisões |
| Tamanho | Cabe numa conversa | Não cabe numa sessão |
| Sai com | Entendimento confirmado, decisão por decisão | Mapa com destino, tickets de decisão e neblina declarada |
| Ele diz | "me grelha", "stress-test", "acha furo", "fecha isso comigo" | "mapa disso", "épico", "não sei por onde começar", "wayfinder" |
| Faça | Seção Grelhar | Leia `references/project-map.md` |

Outros casos:

- **Trabalhar um mapa que já existe** ("trabalha o mapa #N", "próximo ticket"): leia `references/project-map.md`.
- **Passar pra outra sessão** ("handoff", "continua em outro chat"): seção Handoff.
- **Trabalho claro que cabe num PR pequeno**: não grelhe nem mapeie. Faça, ou dê o plano curto que ele pediu.
- **Não deu pra distinguir**: comece por uma rodada de grelha sobre o destino. Se as respostas abrirem mais decisões do
  que cabem na conversa, ou perguntas que ainda não dá pra formular, proponha o mapa. Se fecharem, siga na grelha.

A palavra que ele usou pesa menos que a situação. "Grelha esse épico", quando só há um título, pede mapa; "mapeia as
decisões desse plano", com o plano escrito, pede grelha. Quando trocar, diga numa linha o que vai fazer e por quê.

## Grelhar

Trate o plano como uma árvore: cada decisão abre as que dependem dela. A **fronteira** é o conjunto de decisões cujos
pré-requisitos já estão resolvidos.

1. Leia o plano e levante os **fatos** você mesmo (código, docs, config). Pergunte ao Gui só o que é **decisão** dele. Use
   subagente apenas pra investigação longa, e siga com as perguntas que não dependem dela.
2. Pergunte a **fronteira inteira numa rodada**, numerada. Cada item traz a decisão, as opções quando houver, sua
   recomendação e o motivo em uma linha. Pergunta que depende de outra da mesma rodada fica pra próxima.
3. Espere a resposta. Ela resolve algumas decisões, abre outras e pode derrubar uma já fechada. Recalcule e repita.

Formato de cada pergunta:

```markdown
**1. Onde fica a sessão do paciente?** Cookie httpOnly no BFF ou token no app.
Recomendo o cookie: o web já usa e o token não chega ao JavaScript.
```

Ataque o que sustenta o plano: a premissa não verificada, o caso em que ele falha, o que é caro de desfazer e o que ele
supõe sem dizer. Quando a resposta contradisser um fato ou uma decisão anterior, mostre a contradição.

**Acaba** quando a fronteira está vazia e nenhuma premissa ficou calada. Devolva as decisões fechadas em lista curta,
com o que ficou de fora, e peça a confirmação. Implemente só depois dela.

## Handoff

Escreva um documento pra um agente que não viu esta conversa. Salve na pasta temporária do sistema, fora do repo, e
devolva o caminho absoluto. Se o Gui disse no que a próxima sessão vai trabalhar, escreva pra isso e corte o resto.

Inclua:

- Objetivo da próxima sessão e o primeiro passo concreto.
- Estado: repo, branch, o que está commitado, o que está solto no working tree e o que roda.
- Decisões tomadas, com o motivo, e as que seguem abertas.
- O que foi tentado e não funcionou, pra ninguém repetir.
- O que não foi verificado.
- Skills que o próximo agente deve carregar, pelo nome.

Aponte por caminho ou URL o que já está em spec, issue, commit ou diff; copiar cria uma segunda versão que envelhece. Tire
chave, senha, dado pessoal e dado de paciente. Se o trabalho tem mapa, atualize o mapa e deixe no handoff só o que ele
não guarda.

## Regras das três

- O produto é decisão registrada. A vontade de já implementar costuma indicar que o plano está pronto: diga isso e deixe
  o Gui dar a partida.
- Decisão é dele. Recomende com firmeza e espere a resposta, mesmo quando ela parecer óbvia.
- Se o plano toca auth, cookie, PII, admin ou upload, consulte `secure-by-design` e traga os casos de abuso pra conversa.

## Pronto quando

- **Grelha**: fronteira vazia, lista de decisões entregue e confirmação do Gui recebida.
- **Mapa**: o critério de `references/project-map.md` pra sessão que você fez, criar ou trabalhar.
- **Handoff**: quem tem só o documento e o repo sabe qual comando rodar ou qual arquivo abrir primeiro.
