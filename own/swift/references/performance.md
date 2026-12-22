# Desempenho, memória e código unsafe

## Conteúdo
- Medir
- Algoritmo primeiro
- Custos de baixo nível
- ARC e tempo de vida
- Unsafe

## Medir

Meça com o Instruments (Time Profiler, Allocations, Hangs), em Release, de preferência sobre um teste que isole o trecho.

| No perfil aparece | Significa |
|---|---|
| `platform_memmove` | cópia acidental de buffer |
| `swift_retain` / `swift_release` | tráfego de contagem de referência |
| `swift_beginAccess` | checagem de exclusividade em tempo de execução |
| milhões de alocações curtas | arrays intermediários |

## Algoritmo primeiro

- `remove(at:)` em loop é O(n²); `removeAll(where:)` é O(n).
- Fatiar `Data` a cada byte lido é O(n²); `popFirst()` é O(1).
- `map`, `filter` e `flatMap` encadeados alocam um array por etapa. Em trecho quente, escreva direto numa saída já
  dimensionada.
- Se dá para acelerar sem concorrência, faça isso antes de criar task.

## Custos de baixo nível

- `final` em classe sem herança torna a chamada estática e permite inlining.
- `struct` grande com três campos de referência custa três retains por cópia; uma classe custa um. Se ela é muito copiada,
  use copy-on-write.
- `any P` guarda até 3 palavras inline; acima disso, aloca no heap. `[Modelo]` é denso e especializável; `[any P]` não.
- `InlineArray` (6.2) serve para tamanho fixo em trecho quente. Copiá-lo copia todos os elementos: evite se ele circula.
- `Span` (6.2) substitui `withUnsafeBufferPointer` com a mesma velocidade, e o compilador impede que escape.
- Depois de medir: `@inline(always)` e `@specialized(where T == ...)` (6.3); `UniqueArray`, `UniqueBox`, `Ref` e acessores
  `borrow`/`mutate` (6.4).
- Função sem nada para aguardar fica síncrona: `async` tem custo de chamada maior.

## ARC e tempo de vida

- A vida garantida de um objeto acaba no **último uso**, não na chave que fecha o escopo. O otimizador pode liberá-lo
  antes, e isso muda entre versões. Não dependa do momento em que o `deinit` roda.
- Consequência: ler uma referência `weak` depois do último uso da forte pode dar `nil`. Se a lógica supõe o objeto vivo,
  `if let` esconde o erro. Mantenha uma referência forte até o fim, ou use `withExtendedLifetime` como remendo. Isso não
  vale para `weak` em delegate e closure, onde `nil` é um estado esperado.
- Ciclo: primeiro tente desfazê-lo, movendo o dado comum para um terceiro tipo que os dois referenciam. `weak` vem depois.
- Efeito observável (métrica, evento) vai em `defer` ou num método explícito, não no `deinit`.
- O ajuste **Optimize Object Lifetimes** do Xcode encurta as vidas e revela esses erros.

## Unsafe

- Violar a pré-condição de API unsafe é comportamento indefinido, não um crash garantido.
- Se for inevitável (interop com C): região mínima, ponteiro de **buffer** com contagem, nada escapa da closure, e rode com
  Address Sanitizer.
- `.bytes` de um `Span` é marcado `@unsafe` desde o 6.3: se o tipo tem padding, parte dos bytes pode não estar
  inicializada. É seguro para tipos sem padding, como `UInt8`.
- Módulo crítico: ligue a checagem estrita com `-strict-memory-safety`. Cada uso unsafe passa a aparecer no código.
