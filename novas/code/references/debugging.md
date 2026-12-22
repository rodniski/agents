# Bug ou lentidão

O trabalho difícil é ter **um comando que fica vermelho neste bug**. Com ele, bissecção, hipótese e instrumentação são
mecânicas. Sem ele, ler código só produz teoria. Gaste o esforço na fase 1.

## 1. Monte o loop

Tente mais ou menos nesta ordem:

1. Teste que falha no seam que alcança o bug.
2. `curl` ou script HTTP contra o servidor de desenvolvimento.
3. CLI com fixture, comparando o stdout com um resultado sabidamente bom.
4. Navegador headless que dirige a tela e verifica DOM, console ou rede.
5. Replay de um payload, request ou log real salvo em disco, com o caminho isolado.
6. Harness descartável: um serviço só, com as dependências trocadas, e uma chamada que passa pelo bug.
7. Fuzz: 1000 entradas aleatórias, quando a saída é "às vezes errada".
8. `git bisect run`, quando apareceu entre dois estados conhecidos (commit, dataset, versão).
9. Diferencial: a mesma entrada na versão velha e na nova, ou em duas configs, comparando as saídas.
10. Pessoa no loop, por último: passe ao Gui passos numerados e diga o que observar e colar de volta em cada um.

Depois aperte o loop: mais rápido (corte setup, estreite o escopo), mais nítido (verifique o sintoma exato em vez de
"não quebrou") e mais determinístico (fixe tempo e seed, isole disco e rede). Dois segundos determinísticos é a meta;
trinta segundos com flake quase não ajuda.

Em Go, use `go test -count=1`: sem isso um resultado verde pode vir do cache.

**Bug intermitente.** A meta é subir a taxa de reprodução. Repita 100 vezes, paralelize, ponha carga, estreite a janela
de tempo, injete sleep. Com 50% de falha dá pra depurar; com 1% ainda não. Em Go, comece por `-race -count=100`.

**A fase acaba** quando um comando já rodou pelo menos uma vez, ficou vermelho com o sintoma que o Gui descreveu, repete
o veredito e leva segundos. Se perceber que está montando teoria lendo código antes disso, volte ao loop.

**Não deu pra montar?** Pare e diga o que tentou. Peça uma destas coisas: acesso ao ambiente que reproduz, um artefato
capturado e já redigido (HAR, log, dump, gravação com horário) ou autorização pra instrumentar produção por um tempo.
Não siga pra hipótese sem o loop.

## 2. Reproduza e reduza

Confirme que a falha é a que o Gui relatou; uma falha vizinha leva ao conserto errado. Guarde a mensagem, o valor ou o
tempo exato pra comparar no fim.

Corte entrada, chamador, config, dado e passo **um de cada vez**, rodando o loop a cada corte. Acabou quando tirar
qualquer peça restante deixa o loop verde. O que sobrou limita as hipóteses e vira o teste de regressão.

## 3. Levante hipóteses

Escreva de 3 a 5, em ordem de probabilidade, antes de testar a primeira; quem levanta uma só se prende à primeira ideia
plausível. Cada uma traz uma previsão que pode falhar: "se for X, mudar Y faz o bug sumir". Sem previsão, descarte ou
afie.

Mostre a lista curta ao Gui, que muitas vezes sabe o que mudou ontem e reordena na hora. Siga sem esperar resposta.

## 4. Instrumente

- Cada sonda testa uma previsão. Mude uma variável por vez.
- Prefira debugger ou REPL. Depois, log pontual no ponto que separa duas hipóteses.
- Todo log de debug leva um prefixo único, como `[DEBUG-a4f2]`, pra um grep só limpar tudo no fim.
- **Lentidão** pede medida em vez de log: linha de base primeiro (`performance.now()`, profiler, `pprof`, plano da
  query), depois bissecção. Compare o depois com a mesma medida.

## 5. Conserte

Escreva o teste de regressão antes do conserto, se houver um seam que exercite o bug **como ele acontece no ponto de
chamada**. Um teste raso demais, como o de um chamador só quando o bug precisa de dois, dá confiança falsa.

- **Com seam:** transforme o caso reduzido em teste, veja falhar, conserte, veja passar, e rode o loop da fase 1 no
  cenário original, sem redução.
- **Sem seam:** essa falta é um achado. Conserte, prove com o loop e relate o que no desenho impede o teste.

## 6. Feche

- Loop original verde; teste de regressão verde ou ausência explicada.
- Grep do prefixo de debug sem resultado; harness descartável apagado.
- A mensagem de commit diz a causa confirmada, pra quem depurar depois.
