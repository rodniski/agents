# Origem da skill `swift`

## De onde veio

Base: `write-swift`, de [emilkowalski/skills](https://github.com/emilkowalski/skills), MIT, Copyright (c) 2026 Emil
Kowalski. A licença original está em `vendor/emilkowalski/`.

| Parte nova | Seção antiga |
|---|---|
| `SKILL.md` | abertura, 1 a 5, 13 |
| `references/concurrency.md` | 3 a 6, 16 |
| `references/testing.md` | 11 |
| `references/performance.md` | 9, 10, 14 |
| `references/language.md` | 1, 7, 12, 15 |

Versões e regras foram conferidas nas propostas do Swift Evolution e no CHANGELOG do compilador, em 22/12/2026. Os
exemplos não foram compilados: esta máquina é Windows.

## Erros e trechos vencidos, corrigidos

- **`async` no 6.2.** A antiga dizia que função `async` não sai mais do actor atual, sem condição. Isso só vale com a flag
  `NonisolatedNonsendingByDefault` (SE-0461). Sem ela, `nonisolated async` continua indo para o pool concorrente. Agora há
  uma tabela por declaração e flag.
- **"Sem anotação, fica no actor de quem chama."** Depende do isolamento padrão do módulo e do tipo que contém a função.
- **Swift 6.4 "não lançado".** Saiu em 15/09/2026; a versão atual é 6.4.4. Os alertas foram retirados.
- `mapKeyedValues` é do 6.5, não do 6.4. `weak let` é do 6.3, não do 6.4. Raw identifiers são do 6.2, não do 6.0.
- `Continuation` não verifica tudo em compilação: esquecer de retomar é falha em execução.
- `withDiscardingTaskGroup` só cancela irmãos por erro na versão `Throwing`.
- `.bytes` como troca segura: é `@unsafe` desde o 6.3.
- `if let` em `weak` como pior opção: só vale para tempo de vida mal entendido, não para delegate e closure.
- `private` descrito como "do arquivo": isso é `fileprivate`. O trecho saiu.

## O que ficou de fora

- Resposta inicial obrigatória ("I'm ready to help you..."): formato teatral.
- Tabela final de 24 linhas: repetia o corpo.
- Nomes de API, controle de acesso, property wrappers e result builders: o modelo já faz.
- Tipos de macro e papéis: documentação estável; ficou só quando usar e como testar.
- Níveis de `Logger`, `log collect` e comandos do LLDB: consulta de manual.
- Interop com C++: fora da stack.
- Explicação de stack, heap e alocador de tasks: não muda o código que se escreve.
