# Testes

Teste novo usa Swift Testing. XCTest continua necessário para automação de UI (`XCUIApplication`), métrica de desempenho
(`XCTMetric`) e teste em Objective-C. Os dois convivem no mesmo target.

## Escrever

- `#expect(a == b)` registra a falha e segue. `try #require(...)` para o teste e desembrulha opcional.
- A suite é uma `struct`, criada de novo para cada teste. Prepare no `init`. Use `class` ou `actor` só se precisar de
  `deinit`.
- Mesmo teste, várias entradas: `@Test(arguments:)`, em vez de `for`. Cada caso roda e falha sozinho. Duas coleções geram
  **todas as combinações**; para pares, use `zip(a, b)`.
- Os testes rodam em paralelo e em ordem aleatória. Se um depende do outro, corrija a dependência; `.serialized` é para
  recurso que não aceita paralelo.
- Falha conhecida fora do seu controle: `withKnownIssue {}` continua rodando e avisa quando for consertada. `.disabled`
  apenas pula.
- Callback que dispara N vezes: `confirmation(expectedCount:)`. A contagem precisa fechar antes de a closure terminar; ela
  não espera depois. Callback único: `withCheckedContinuation`.
- `precondition` e `fatalError`: `await #expect(processExitsWith: .failure) {}` (6.2). Roda em processo separado e só em
  macOS, Linux, FreeBSD e Windows, não em iOS.
- Versão mínima do sistema: `@available` na função, não `#available` dentro dela.
- Nome legível: `` @Test func `recusa cartão vencido`() `` (6.2).

## Helpers de XCTest em teste novo

Antes do Swift 6.4, um `XCTFail` chamado de dentro de um `@Test` pode ser ignorado, e o teste passa. No 6.4, a
interoperabilidade tem modos:

| Modo | O que acontece com a falha do XCTest |
|---|---|
| `none` | é ignorada; desliga a interoperabilidade |
| `limited` | vira aviso; é o padrão de projeto existente |
| `complete` | vira erro; é o padrão de projeto novo |
| `strict` | derruba o teste, para forçar a troca da API |

Ajuste com `SWIFT_TESTING_XCTEST_INTEROP_MODE=complete`. No helper, troque `XCTFail` por `Issue.record`.
