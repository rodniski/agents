# Qual lib usar

1. Parta da tarefa, não da lib que o pedido citou.
2. Olhe o `package.json`. Se o repo já resolve com outra lib, use a dele; sugira a troca sem fazê-la.
3. Veja se o Base UI ou a família TanStack já cobrem.
4. Só então a tabela. Recomende uma, com o motivo em uma frase.

| Tarefa | Use |
| --- | --- |
| Dialog, popover, menu, select, combobox, drawer | Base UI, pelo shadcn |
| Paleta de comandos (⌘K) | `Autocomplete` dentro de `Dialog` do Base UI (exemplo "Command palette" na doc do `Autocomplete`); `cmdk` se o repo já tem |
| Código de verificação | `OTPField` do Base UI (`docs/react/components/otp-field.md` no pacote); `input-otp` se o repo já tem |
| Toast | Veja `toast.md` |
| Tabela, lista longa, formulário, dado do servidor | TanStack Table, Virtual, Form, Query |
| Estado compartilhado no cliente | URL (Router) se vale compartilhar; senão TanStack Store |
| Gráfico | A do repo. O labs usa TanStack Charts; em projeto novo, Recharts é a alternativa madura |
| Gráfico de dado ao vivo, que anda com o tempo | Liveline |
| Número que muda animado | NumberFlow (`@number-flow/react`) |
| Texto que se transforma | torph |
| Arrastar e soltar | dnd kit |
| Variantes de componente | `cva`; classe condicional avulsa, o `cn` do shadcn |
| Realce de código | shiki |
| Imagem OG dinâmica | Satori |
| Globo 3D leve | Cobe |
| Painel de ajuste durante o desenvolvimento | Leva |
| Animação | Decisão da skill `motion` |

## Trocas que valem apontar

- Dropdown ou dialog feito com `<div>` e foco manual: Base UI.
- Lista de mais de 1000 linhas renderizada inteira: TanStack Virtual.
- Ternário de `className` com três níveis: `cva`.

Fora da tabela, recomende por conta própria e diga que saiu da lista. Confira manutenção e tamanho antes de instalar.
