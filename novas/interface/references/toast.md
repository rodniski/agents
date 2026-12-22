# Toast

## Sumário

- Qual lib
- Quando um toast serve
- Base UI Toast
- Sonner: chamadas, estilo, problemas

## Qual lib

Use a que o repo já tem; não misture duas. Em projeto novo com shadcn sobre Base UI, comece pelo `Toast` do Base UI, que
já está instalado. Sonner entra se o repo já o usa ou se você precisa dele pronto, sem escrever a pilha.

## Quando um toast serve

- Serve pra confirmar algo que terminou fora do olhar e pra oferecer desfazer.
- Erro de campo fica no campo. Erro que impede continuar fica na tela. Se a pessoa precisa ler ou decidir, não é toast.
- O toast não rouba o foco. Um que tenha ação precisa durar o bastante pra ser lido e alcançado pelo teclado.

## Base UI Toast

A doc da versão instalada está em `node_modules/@base-ui/react/docs/react/components/toast.md`.

- `Toast.createToastManager()` passado em `<Toast.Provider toastManager={...}>` permite chamar de fora do React, com
  `add`, `update`, `close` e `promise`. O gerenciador externo não expõe a lista reativa `toasts`; ela vem do
  `useToastManager()`.
- A pilha é CSS seu, com `--toast-index`, `--toast-offset-y`, `--toast-frontmost-height` e `--toast-swipe-movement-x/y`.
  Parta do exemplo da doc.
- `data-base-ui-swipe-ignore` num elemento interno impede que arrastar sobre ele descarte o toast.
- `F6` leva o foco do teclado até a área dos toasts.

## Sonner

Um `<Toaster />` na raiz, fora de dialog e portal. `toast()` só funciona no cliente: numa server function, devolva o
resultado e chame no cliente.

| Quero | Chamada |
| --- | --- |
| Carregando que vira sucesso | `toast.promise(p, { loading, success, error })` |
| Atualizar um existente | `toast.success('Pronto', { id })` com o mesmo `id` |
| Ação que não fecha | `event.preventDefault()` dentro do `onClick` da `action` |
| Ficar até fechar | `{ duration: Infinity }` (o padrão é 4000ms) |
| JSX próprio, sem estilo | `toast.custom((id) => <Meu id={id} />)` |
| Dois lugares de toast | `id` em cada `Toaster` e `{ toasterId }` na chamada |
| Saber que fechou | `onDismiss` (pessoa) e `onAutoClose` (tempo) são separados |

**Estilo**: suba só o necessário. Primeiro as props do `Toaster` (`richColors`, `toastOptions.style`); depois
`classNames` por parte, que perde pro CSS injetado e exige important (`text-red-900!` no Tailwind 4). Passou de duas ou
três classes com important, vá direto pra `toast.custom()`.

| Sintoma | Causa e conserto |
| --- | --- |
| Não aparece | Nenhum `Toaster` montado, montado por página, ou `toast()` chamado no servidor |
| Aparece duas vezes | Dois `Toaster`, ou `toast()` em efeito sob StrictMode. Chame no evento ou passe `id` fixo |
| Sem estilo nenhum (Astro, View Transitions) | O CSS injetado se perdeu: `import 'sonner/dist/styles.css'` no layout |
| Atrás do modal ou cortado | Ancestral com `transform`, `filter` ou `overflow`. Mova o `Toaster` pra raiz |
| Ignora o tema escuro | `theme` começa em `'light'`: passe `"system"` ou o tema resolvido |
| Sucesso e erro cinzas | É o padrão: ligue `richColors` |
| Nunca fecha | Promise que não resolve, `duration: Infinity` ou `dismissible: false` |
| Colado na borda no celular | `mobileOffset` (abaixo de 600px, padrão 16px) |
