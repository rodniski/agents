---
name: interface
description: >-
  Dá acabamento e define o comportamento de componente web: estados, foco, formulário, popover, dialog, toast (Base UI,
  Sonner), vidro e profundidade, PWA e web no celular, escolha de lib e teste em todos os estados. Use quando o Gui disser
  "dá um polish", "estranho no celular", "quebra esse componente", "qual lib uso". Estilo e layout de página são da
  `visual-direction`; animação, da `motion`.
---

# Interface

## Situação

| Pedido | Faça |
| --- | --- |
| Criar ou dar acabamento em componente | Siga este arquivo |
| Vidro, sombra, camadas, tipografia fina | Leia [references/material.md](references/material.md) |
| Web no celular, PWA, sheet, carrossel, "no Chrome funciona e no telefone não" | Leia [references/mobile-web.md](references/mobile-web.md) |
| Toast: criar, estilizar, não aparece, aparece duas vezes | Leia [references/toast.md](references/toast.md) |
| "Quebra", "testa em todos os estados", ou componente novo que recebe dado externo | Leia [references/stress-test.md](references/stress-test.md) |
| "Qual lib uso pra…" ou vontade de instalar uma | Leia [references/libraries.md](references/libraries.md) |
| App nativo Swift ou Kotlin | Fora daqui: `swift` ou o guia da plataforma |

Tokens, componentes e skill de design do repo vencem os valores daqui. Procure o componente em `components/ui` antes de
criar outro.

## Base UI

O shadcn do Gui roda sobre Base UI, e a memória do modelo é de Radix. A documentação da versão instalada vem no pacote:
leia `node_modules/@base-ui/react/docs/react/components/<nome>.md` antes de usar uma parte ou prop de que não tem certeza.

- Composição é `render={<Botao />}`, não `asChild`.
- A origem da escala do popup é `transform-origin: var(--transform-origin)`. Dialog fica no centro.
- Entrada e saída usam `data-starting-style` e `data-ending-style`.
- Tooltips vizinhos abrem na hora depois do primeiro quando dividem um `Tooltip.Provider`. Em `data-instant`, zere a
  transição.
- Botão que entra em carregamento leva `focusableWhenDisabled`: sem isso, o foco do teclado se perde quando ele desabilita.
- Popup atrás da página: ponha `isolation: isolate` na raiz do app em vez de subir `z-index`.
- Safari do iOS 26: backdrop de dialog em `position: absolute`, com `position: relative` no `body`. Com `fixed` ele não
  cobre a área sob a barra do navegador.

## Estados

Todo componente interativo nasce com a lista inteira, porque o modelo tende a entregar só o caso feliz.

- **Pressionado**: resposta no toque, não no `click`. `scale(0.97)` em `:active`, sem mexer no layout em volta.
- **Hover**: só em ponteiro que tem hover. No Tailwind 4 `hover:` já cuida disso; em CSS puro, use
  `@media (hover: hover) and (pointer: fine)`.
- **Foco**: anel visível em `:focus-visible`, com 3:1 contra o fundo, e nunca escondido por barra fixa.
- **Desabilitado**: parece e é inoperante. Somente leitura tem aparência própria.
- **Carregando**: esqueleto no formato do conteúdo final. A largura do botão não muda quando o texto vira indicador.
- **Vazio**: diz o que aparece ali e oferece a ação que preenche.
- **Erro**: ao lado do problema, com causa e saída. Cor vem com ícone ou texto.

## Decisões de comportamento

- **Dialog** interrompe: use pra decisão ou tarefa curta que precisa de foco. Edição simples fica na própria linha;
  conteúdo de consulta vai em popover ou painel lateral.
- **Confirmar ou desfazer**: ação reversível executa na hora e oferece desfazer. Confirmação fica pro que é destrutivo e
  sem volta; em excesso, a pessoa aprende a clicar sem ler.
- **Segurar pra apagar**: 2s lineares enchendo, 200ms pra voltar ao soltar. Precisa de caminho equivalente no teclado.
- **Arrastar**: todo gesto tem alternativa por clique e teclado. Capture o ponteiro no início e ignore o segundo dedo,
  senão o elemento pula.
- **Fechar com alteração não salva**: avise antes, inclusive ao arrastar um sheet.
- **Voltar** devolve rolagem, filtro e campo preenchido. Filtro e aba que valem ser compartilhados moram na URL.
- **Texto que não cabe**: quebre antes de truncar. Se truncar, o texto inteiro fica acessível por mouse e teclado. ID e
  URL longos usam `overflow-wrap: anywhere` e `min-w-0` no filho do flex.
- **Rótulo** diz o conteúdo ("Agenda", "Laudos"), não uma gaveta genérica ("Geral").

## Formulário

- Rótulo visível acima do campo; ajuda e erro abaixo, ligados por `aria-describedby`.
- Valide quando a pessoa sai do campo, não a cada tecla. Depois de um envio com vários erros, foque um resumo com link pra
  cada campo; com um só, foque o campo.
- `autocomplete`, `type` e `inputmode` corretos. Senha aceita colar e gerenciador.
- Formulário longo guarda rascunho.

## Detalhes que somam

- Número que muda ou fica em coluna usa `tabular-nums`.
- Raio interno é o externo menos o padding entre os dois.
- Ícone ao lado de texto e play em círculo pedem 1 a 2px de ajuste ótico.
- Área de clique de 44px no toque, mesmo com desenho menor, e 24px no mínimo em qualquer ponteiro.
- Alvo pequeno em lista: feche o vão entre os itens com padding ou pseudo-elemento, pra não haver zona morta.
- Transição declara a propriedade (`transition-transform`), nunca `all`. Curva e duração vêm da `motion`.
- Ação repetida o dia todo ou disparada pelo teclado não anima.
- `z-index` sai de uma escala nomeada do projeto.

## Pronto quando

- Cada estado que o componente pode ter foi visto na tela, não deduzido do código.
- Tab, Enter, Espaço, Esc e setas funcionam, e o foco volta pro gatilho ao fechar.
- Texto longo, zero item e contêiner de 320px não quebram.
- Os dois temas foram conferidos, se o projeto tiver os dois.
- O relato separa o que foi verificado do que só um telefone de verdade confirma.
