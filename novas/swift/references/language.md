# Linguagem

## Conteúdo
- Recursos por versão
- `some` e `any`
- Protocolos
- Tipos não copiáveis e ownership
- Macros e Regex

## Recursos por versão

"Desde" é a versão do compilador. APIs de runtime também exigem sistema mínimo; confira no SDK.

| Em vez de | Escreva | Desde |
|---|---|---|
| ternário aninhado, closure chamada na hora | `if`/`switch` como expressão | 5.9 |
| `ObservableObject` com `@Published` | `@Observable` | 5.9 |
| sobrecargas para 1, 2, 3 argumentos | parameter packs (`each T`) | 5.9 |
| consultar um objeto em busca de mudança | `Observations { }`, uma `AsyncSequence` | 6.2 |
| `userInfo` com chave em texto | `MainActorMessage` / `AsyncMessage` | 6.2 |
| `@MainActor` repetido no módulo de UI | main actor por padrão | 6.2 |
| `Process` com pipes | pacote `swift-subprocess` (1.0) | 6.2 |
| parser binário com ponteiro | pacote Swift Binary Parsing (`ParserSpan`) | 6.2 |
| `withUnsafeBufferPointer` | `.span` | 6.2 |
| `@unchecked Sendable` por causa de `weak var` | `weak let` | 6.3 |
| `Modulo.Tipo` quando um tipo tem o nome do módulo | `Modulo::Tipo` | 6.3 |
| `@_cdecl` | `@c` | 6.3 |
| lista de plataformas Apple com a mesma versão | `@available(anyAppleOS 26, *)`, só a partir da 26 | 6.4 |
| `Task { await limpar() }` dentro de `defer` | `defer { await limpar() }` | 6.4 |
| conferência manual para concluir a limpeza | `withTaskCancellationShield` | 6.4 |
| extensão que declara `Sendable` indisponível | `~Sendable` | 6.4 |
| silenciar um aviso no módulo todo | `@diagnose(Grupo, as: ignored, reason: "...")` | 6.4 |

`Dictionary.mapKeyedValues` e `withDeadline` são do 6.5: não use em toolchain 6.4.

## `some` e `any`

- `some P`: um tipo fixo, escolhido na compilação; preserva os tipos associados e permite especialização.
- `any P`: caixa cujo conteúdo varia; serve para coleção heterogênea.
- Num `any P`, chamar método que **recebe** o tipo associado não compila; método que **devolve** funciona, com o tipo
  apagado. Passe o valor a uma função que aceita `some P`: o compilador abre a caixa, e lá dentro o tipo é fixo.
- `some Collection<Item>` esconde o tipo concreto e mantém o elemento. No seu protocolo, declare como tipo associado
  primário só o que o cliente fornece.

## Protocolos

- Escreva tipos concretos, note a repetição, depois extraia o protocolo.
- Se toda conformidade usaria a mesma implementação padrão, basta uma extensão com restrição.
- Método declarado **no protocolo** é ponto de customização. Método só **na extensão** é estático: a versão do tipo não o
  sobrescreve, e quem tem `any P` ou um genérico `P` chama a da extensão. Para permitir customização, declare-o no
  protocolo.
- Se só parte das operações do protocolo faz sentido para o tipo, envolva o valor numa `struct` genérica.
- `as!` costuma indicar relação de tipos perdida; procure um genérico ou tipo associado.

## Tipos não copiáveis e ownership

`~Copyable` expressa dono único: descritor de arquivo, transação, recurso aberto. Usar duas vezes vira erro de compilação,
e a `struct` pode ter `deinit`. Marque o método que encerra com `consuming`. `borrowing` só lê; `inout` empresta para
escrita. Parâmetro de tipo não copiável precisa declarar qual dos três usa.

## Macros e Regex

- Macro serve quando o código repetido pode ser derivado pelo compilador. Teste a expansão com `assertMacroExpansion` e
  emita diagnóstico próprio quando ela não se aplica.
- Dentro de um `Regex`, use os parsers do Foundation (`.date(...)`, `.currency(...)`) e informe o locale.
- Regex que retrocede pela entrada inteira: `Local` ou `NegativeLookahead`.
