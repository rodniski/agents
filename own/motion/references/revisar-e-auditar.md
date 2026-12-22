# Revisar, auditar e achar oportunidades

Os três usam o roteiro do `SKILL.md` como régua e só leem o código. Corrija quando o Gui pedir a correção.

## O que procurar

| Gravidade | Achado | Correção |
| --- | --- | --- |
| Alta | Animação em atalho de teclado ou ação de 100+ por dia | Apagar |
| Alta | `ease-in`, `scale(0)`, UI acima do tempo sem motivo | Curva e duração da tabela; `scale(0.95)` + opacidade |
| Alta | Layout animado (`width`, `top`, `margin`…), `transition: all` | `transform`, `opacity`, propriedades nomeadas |
| Alta | Variável CSS no pai movendo filhos; `setState` a cada `pointermove` | `transform` direto no elemento ou motion value |
| Alta | Loop que repinta (brilho, blur, sombra) | `transform`/`opacity`, ou parar |
| Média | Popover crescendo do centro | Origem no gatilho. Modal no centro está certo |
| Média | Keyframe em toast ou toggle | Transition ou mola |
| Média | Arrasto que salta ao pegar, para seco na borda ou só fecha por distância | `gestos-e-molas.md` |
| Média | Mola com `duration` ou `bounce` depois de um gesto | `stiffness` e `damping`, para manter a velocidade |
| Média | Movimento sem `prefers-reduced-motion`; Motion sem `MotionConfig` | `movimento-reduzido.md` |
| Média | Hover com movimento fora de `(hover: hover) and (pointer: fine)` | Pôr dentro |
| Média | `x`/`scale` do Motion em animação que roda com a página carregando | String `transform` ou CSS |
| Baixa | Grupo que entra de uma vez; crossfade com imagem dupla; curvas quase iguais espalhadas | Stagger; `blur(2px)`; token |

Ao corrigir, prefira nesta ordem: apagar, reduzir, trocar a curva, acertar a origem, tornar interrompível, tirar da main
thread, polir.

## Revisar

1. Leia o componente inteiro, não só o diff: a frequência de uso e o gatilho mudam o veredito.
2. Liste os achados do mais grave ao mais leve, cada um com `arquivo:linha`, o que a pessoa sente e o valor exato que
   corrige. Uma tabela antes/depois ajuda quando há vários valores.
3. Feche com o veredito: bloqueia se houver achado de gravidade alta; aprova se não houver. Se estiver bom, diga e pare.
4. Separe o que o código não prova (bounce, crossfade) e diga como conferir.

## Auditar

1. **Reconheça.** Bibliotecas, tokens de curva e duração, `MotionConfig`, tom do produto e quais telas são usadas o dia todo.
   Buscas úteis: `transition`, `@keyframes`, `animate={`, `useSpring`, `ease-in`, `transition-all`, `scale(0)`, `scale-0`,
   `infinite`, `prefers-reduced-motion`, `transform-origin`.
2. **Procure** cada linha da tabela em toda a UI interativa, e o tom fora de lugar (um componente saltitante num app sóbrio).
3. **Confirme** cada achado no código citado. Descarte o que tem motivo registrado em doc ou comentário, e o que é isento.
4. **Entregue** uma tabela única, ordenada por impacto dividido por esforço: gravidade, local, problema, correção. Depois, de
   2 a 4 lugares onde falta movimento. Pare e deixe o Gui escolher.

A auditoria acaba quando cada linha da tabela tem achado ou foi descartada. "O movimento já está certo" é resultado válido.

## Achar oportunidades

Procure:

- elemento pressionável sem resposta no press;
- conteúdo que surge, some ou troca em um frame (`{aberto && …}`, `display: none`);
- painel sem relação visível com o gatilho, ou que sai por um lado diferente do que entrou;
- arrasto que encaixa sem física;
- ação destrutiva em um clique, onde segurar para confirmar evitaria o erro;
- momento raro e importante sem nenhum destaque (primeiro uso, vazio, sucesso).

Passe cada candidato pelos passos 1 e 2 do roteiro e recuse a maioria: no máximo 5 a 7 no app inteiro. Para cada um, dê
`arquivo:linha`, o que acontece hoje, a finalidade, a frequência e a receita com valores. Liste também de 2 a 5 recusados com
o motivo, para o Gui ver o limite.

## Plano para outro agente

Só quando o Gui escolher os achados e quiser delegar. Um plano por achado, na pasta de planos do repo, autossuficiente,
porque quem executa não viu esta conversa: commit de partida, `arquivo:linha` com o código atual, código final com todos os
valores, exemplo do próprio repo a imitar, o que não tocar, comando de verificação e o que observar em câmera lenta. Se o
código mudou desde o commit, quem executa para e avisa.
