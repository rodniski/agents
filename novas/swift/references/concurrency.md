# Concorrência

## Conteúdo
- Actor e reentrância
- Tasks estruturadas
- Task solta
- Cancelamento
- Callbacks e delegates
- SwiftUI
- Migração para Swift 6

## Actor e reentrância

Um actor garante exclusão mútua, não transação. Em cada `await`, outro trabalho pode entrar no mesmo actor.

- Mude estado em método síncrono: ele roda até o fim sem interrupção. Métodos `async` compõem esses passos e deixam o
  estado consistente em todo `await`.
- Erro clássico: consultar o cache, `await` no download, gravar no cache. Duas tasks erram o cache, baixam duas vezes, e a
  segunda sobrescreve a primeira. Guarde a `Task` em andamento no dicionário, ou confira o cache de novo depois do
  `await`.
- Actor não é fila FIFO: prioriza o trabalho mais urgente. Para ordem garantida, use uma única task ou `AsyncStream`.
- Trocar de actor em loop custa caro. Mande o lote inteiro: `updateUI(articles)`, não uma chamada por item.
- `isolated deinit` (6.2) permite que classe `@MainActor` ou actor toque o próprio estado ao morrer.

## Tasks estruturadas

`async let` e task group não sobrevivem ao escopo, são aguardados e herdam cancelamento, prioridade e task-local.

- Limite a largura: inicie N filhos e acrescente um a cada resultado. Um filho por item numa lista sem limite esgota
  memória e rede.
- Filhos sem resultado, em grande número ou por tempo indefinido: `withDiscardingTaskGroup` libera cada um ao terminar.
  Na versão `withThrowingDiscardingTaskGroup`, o primeiro erro cancela os irmãos.
- Num `withThrowingTaskGroup`, o erro de um filho só cancela o grupo quando sai do corpo. Consuma os resultados com
  `for try await`.
- Trabalho trivial, como ler um `UserDefaults`, não merece task.

## Task solta

- `Task {}` herda prioridade e task-local. Herda o isolamento do main actor quando criada em código `@MainActor`. Dentro
  de um `actor`, só herda se a closure capturar `self`.
- Uma `Task {}` que lança erro o engole se ninguém ler o resultado. O Swift 6.4 avisa; nas versões anteriores, trate com
  `do`/`catch` dentro dela.
- Uma operação de ponta a ponta fica em uma task. Passos com ordem não se dividem em várias.
- `Task.immediate` (6.2) começa a executar já no contexto de quem chama, até a primeira suspensão.

## Cancelamento

- Cancelar só levanta uma flag. Confira `Task.isCancelled` ou `try Task.checkCancellation()` antes de cada passo caro,
  inclusive em função síncrona chamada pela task.
- Trabalho suspenso, sem código seu rodando: `withTaskCancellationHandler`. O handler roda na hora do cancelamento, em
  paralelo com o corpo. O estado que os dois tocam precisa de `Mutex` ou `Atomic`; um actor não serve, porque o handler é
  síncrono e a ordem não é garantida.
- Limpeza que precisa terminar mesmo cancelada: `withTaskCancellationShield` (6.4). `defer` aceita `await` a partir do
  6.4.

## Callbacks e delegates

- `withCheckedContinuation` exige retomar **exatamente uma vez** em todo caminho. Nunca retomar deixa a task parada para
  sempre; retomar duas vezes derruba o app. Num delegate, guarde a continuation e limpe a referência ao retomar.
- O 6.4 traz `Continuation`, criada com `withContinuation(of:)`. Ela não é copiável: retomar duas vezes vira erro de
  compilação, e descartá-la sem retomar derruba o app com mensagem clara, em vez de travar em silêncio.
- Sequência de eventos: `AsyncStream`. Crie a fonte dentro da closure, use `yield` no handler e limpe em `onTermination`.
- Delegate com protocolo seu: anote o protocolo com `@MainActor`.
- Delegate de terceiros que chama sempre na main thread: use conformidade isolada (`extension Tela: @MainActor Delegate`,
  6.2) ou `@preconcurrency` na conformidade. Também funciona um método `nonisolated` com `MainActor.assumeIsolated {}`.
- `assumeIsolated` verifica e derruba o app se a premissa for falsa; não troca de thread. Se o callback pode vir de
  qualquer thread, envie os valores `Sendable` com `Task { @MainActor in }`.
- `@preconcurrency import` silencia avisos de módulo ainda não migrado. Remova quando o módulo migrar.

## SwiftUI

- `View` já é `@MainActor`, com tudo que contém. Não repita a anotação.
- Algumas closures rodam fora da main thread; o sinal é `@Sendable` na assinatura: `visualEffect`, `Shape.path(in:)`,
  `Layout`, `onGeometryChange`. Capture o valor, não `self`:

```swift
.visualEffect { [pulse] effect, _ in
  effect.blur(radius: pulse ? 2 : 0)
}
```

- Callbacks de ação são síncronos para o visual mudar no mesmo frame do gesto. Faça o `withAnimation` direto no callback
  e abra `Task` só para o trabalho demorado.
- Separe interface e trabalho assíncrono por um estado: a view inicia a task, a camada async muda o estado de forma
  síncrona no fim, a view reage. A lógica fica testável sem SwiftUI.

## Migração para Swift 6

1. Compile com o compilador novo, ainda em modo Swift 5.
2. Ligue Approachable Concurrency e, em módulo de app, main actor por padrão. Isso elimina boa parte dos erros. Em pacote,
   `swift package migrate --to-feature NonisolatedNonsendingByDefault` ajusta o código. Revise o que deve continuar fora
   da main thread e marque com `@concurrent`.
3. Um target por vez, ligue a checagem completa de concorrência. Comece pela camada de UI: o SDK já a anota bastante.
4. Corrija primeiro a causa que se repete: `var` global que devia ser `let`, função livre que pertence ao main actor,
   `struct` pública sem `Sendable`. Uma linha derruba dezenas de avisos.
5. Passe o target para o modo Swift 6 e vá ao próximo.

Refatoração grande fica para depois, em mudança separada. Se der problema, você reverte uma sem perder a outra.
