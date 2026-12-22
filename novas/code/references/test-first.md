# Teste primeiro

## Antes do primeiro teste

Escolha o seam: a interface pública que já existe e alcança o comportamento. Diga ao Gui, numa linha, quais seams vai
testar e quais comportamentos importam. Siga se o pedido ou o repo já deixam isso claro. Pare e pergunte quando o teste
exigir uma interface pública nova ou quando duas escolhas levarem a contratos diferentes.

Não dá pra testar tudo. Concentre no caminho crítico e na lógica complexa, em vez de cobrir cada caso de borda.

Se a própria forma da interface estiver em dúvida, resolva isso antes pela situação de desenho do `SKILL.md`.

## O ciclo

1. **Vermelho.** Um teste, um comportamento. Rode e confira o motivo da falha: tem que ser a verificação do
   comportamento. Erro de compilação ou de import ainda não conta.
2. **Verde.** Só o código que faz esse teste passar, sem adiantar o próximo nem abrir opção que ninguém pediu.
3. **Próxima fatia.** Escolha o teste seguinte com o que este ensinou.

Trabalhe em fatias verticais, um teste e uma implementação por vez. Escrever todos os testes antes trava a estrutura
quando você ainda não entende o problema, e eles acabam verificando a forma imaginada das coisas.

Cada fatia é um tracer bullet: o caso mais simples, de ponta a ponta. Numa feature com contrato novo, isso é proto,
domínio, BFF e tela, cada um no mínimo.

Refatorar fica fora do ciclo. Termine as fatias, deixe tudo verde e trate na revisão, com os testes intactos.

## Dependência fácil de trocar

- Receba a dependência por parâmetro ou construtor. Criar o cliente dentro da função prende o teste a ele.
- Exponha uma função por operação (`getUser`, `createOrder`), como o cliente que o `buf` gera. Um
  `call(endpoint, options)` genérico obriga o mock a ter `if` dentro e perde o tipo de cada resposta.
- Devolva o resultado em vez de alterar o argumento; dá pra verificar sem espiar estado.

## Fix com teste primeiro

Se a causa ainda não é conhecida, comece pela situação de bug do `SKILL.md`: o caso reduzido vira o primeiro vermelho.
