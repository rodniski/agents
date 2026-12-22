# Origem de `interface`

## De onde veio

Fontes MIT: skills do Emil Kowalski, `break` (Jakub Krehel), ui-ux-pro-max (Next Level Builder). As licenças estão nas
pastas de cada um em `vendor/`. A doc do Base UI vem do pacote `@base-ui/react` 1.8.0 instalado no Castalia.

| Arquivo | Fonte |
| --- | --- |
| `SKILL.md`, "Base UI" | Doc do pacote (quick-start, Button, Tooltip, composition); origem do popup e tooltip também em `emil-design-eng` |
| `SKILL.md`, estados, decisões, formulário, detalhes | `emil-design-eng`, `apple-design`, `redesign-existing-projects`, `design-taste-frontend`, `quick-reference.md` do ui-ux-pro-max |
| `references/material.md` | `apple-design`, seções 12, 13 e 15 |
| `references/mobile-web.md` | `mobile-native`; teclado do Drawer na doc do Base UI |
| `references/toast.md` | `ask-sonner` e a doc do Base UI Toast |
| `references/stress-test.md` | `break` |
| `references/libraries.md` | `pick-ui-library`, ajustada à stack do `AGENTS.md` |

Escrito por mim, sem fonte antiga: quando um toast serve; filtro e aba na URL; largura fixa do botão ao carregar; eixo
"Número" e "acentos em caixa alta" no teste; aviso de não usar dado de paciente.

## O que ficou de fora

- **Curvas, durações, molas, gesto, `clip-path`, stagger, desempenho de animação** (Emil e Apple): são da `motion`.
- **Os oito princípios de design da Apple**: corretos e gerais demais pra mudar o resultado.
- **Filosofia de gosto e "princípios do Sonner"**: motivação. O que era prático entrou nas regras.
- **Tabela antes/depois obrigatória na revisão**: formato sem ganho.
- **Resposta inicial fixa** de cada skill do Emil: teatro.
- **"Use a fonte do sistema por padrão"** (Apple): contradiz a direção visual do Gui.
- **Tabelas completas de props do Sonner**: os tipos do pacote respondem.
- **Shadow DOM, `next-themes`, `layout.tsx`, `viewport` do Next**: fora da stack.
- **Coluna "dono" do `break`**: aponta pra skills que ele não tem.
- **`user-select: none` em todo `a`** (mobile-native): contradiz a própria regra de não travar conteúdo.
- **Zustand, clsx, Virtuoso** (pick-ui-library): o `AGENTS.md` põe TanStack primeiro e o shadcn traz `cn`.
- **Regras gerais de acessibilidade, navegação e gráfico do ui-ux-pro-max**: continuam em `vendor/`; a
  `visual-direction` aponta pra elas.

## Corrigido

- **Teclado no iOS**: `mobile-native` dizia que `interactive-widget=resizes-content` faz o Android se comportar "como no
  iOS". O iOS não encolhe o layout quando o teclado abre, só a viewport visual. Vem do meu conhecimento, sem teste em
  aparelho.
- **Important no Tailwind 4**: `text-red-900!`; a skill antiga usava a forma da v3, `!text-red-900`.
- **OTP e paleta de comandos**: o Base UI já tem os dois, então `input-otp` e `cmdk` viraram segunda opção.
- **Toast**: a skill antiga só conhecia Sonner, mas o labs usa o `Toast` do Base UI
  (`m4core/frontend/labs/web/src/components/ui/toast.tsx`).

## Raciocínio de UX e microinterações

Entraram a pedido do Gui ("loucuras de UX da equipe do Linear"). Fontes lidas em 22/12/2026:

- [Invisible details, do Linear](https://linear.app/now/invisible-details): triângulo do submenu e menu que ensina atalho.
- [Invisible Details of Interaction Design, Rauno Freiberg](https://rauno.me/craft/interaction-design): menu de contexto sem animação de entrada, item que pisca, ação leve durante o gesto e destrutiva ao soltar. O arrasto do slider veio de um resumo, sem conferir no texto integral.
- [Web Interface Guidelines, Vercel](https://github.com/vercel-labs/web-interface-guidelines) (MIT): interface otimista, desfazer, atalho de envio, aceitar texto livre, estado na URL.
- [Linear's visual key feedback](https://unsung.aresluna.org/linears-visual-key-feedback), por resumo de busca: tecla pressionada acende no tooltip.
- Espiar com Espaço: visto em site de atalhos de terceiros.
- Sem fonte externa, escolha minha: foco no próximo item ao apagar, barra de seleção que não empurra a lista, dígito que se move, confirmação no botão de copiar, espera antes do indicador, e a exceção de registro clínico, pagamento e envio.
