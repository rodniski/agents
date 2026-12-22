---
name: swift
description: "Escreve, revisa e migra Swift moderno: concorrência do Swift 6 (@concurrent, nonisolated, actor, Sendable), Swift Testing, generics, ARC e desempenho. Use em código Swift ou SwiftUI, erro de data race ou isolamento, app iOS travando, vazamento de memória, retain cycle, migração para Swift 6 ou teste em Swift. Visual e animação da tela ficam com interface e motion."
---

# Swift

Comece pelo mais simples, estático e sequencial que funcione. Concorrência, referência compartilhada, `any` e ponteiro
entram quando você puder apontar o motivo.

## Antes de escrever

O mesmo código `async` roda em lugares diferentes conforme a configuração do target. Descubra:

1. **Versão do compilador** (`swift --version`) e **modo de linguagem** (`SWIFT_VERSION` ou `swiftLanguageModes`). São
   coisas distintas: um compilador 6.x pode compilar em modo Swift 5.
2. **Approachable Concurrency** (`SWIFT_APPROACHABLE_CONCURRENCY`) ou, em pacote,
   `.enableUpcomingFeature("NonisolatedNonsendingByDefault")`.
3. **Isolamento padrão** (`SWIFT_DEFAULT_ACTOR_ISOLATION` ou `.defaultIsolation(MainActor.self)`).
4. **Deployment target**: ter o recurso no compilador não garante a API no sistema do usuário.

## Situação

| O pedido | O que fazer |
|---|---|
| Erro de data race, `Sendable` ou isolamento | "Onde o código roda" e "Corrigir um data race" abaixo |
| Actor, task group, cancelamento, callback antigo, SwiftUI com async | leia `references/concurrency.md` |
| Migrar para Swift 6 | "Migração" em `references/concurrency.md` |
| Escrever ou migrar teste | leia `references/testing.md` |
| Tela travando, lentidão, memória, ponteiro, `deinit` | leia `references/performance.md` |
| Sintaxe nova, `some`/`any`, protocolo, `~Copyable`, "isso já existe?" | leia `references/language.md` |

## Onde o código roda

`async` diz que a função pode suspender. Não diz que ela sai da thread principal. Quem decide é o isolamento da
declaração:

| Declaração | Onde roda |
|---|---|
| `@MainActor func f() async` | main actor |
| método `async` de um `actor` | no próprio actor |
| `nonisolated func f() async`, **com** `NonisolatedNonsendingByDefault` | no actor de quem chamou |
| `nonisolated func f() async`, **sem** a flag | no pool concorrente, mesmo em Swift 6.2+ e em modo Swift 6 |
| `nonisolated(nonsending) func f() async` | no actor de quem chamou, com ou sem a flag |
| `@concurrent func f() async` | sempre no pool concorrente |
| `func f() async` sem anotação | `@MainActor` se o módulo usa main actor por padrão; senão, vale como `nonisolated` |
| função síncrona `nonisolated` | onde foi chamada |

- Approachable Concurrency liga essa flag. Ligue-a em todo target. Em app e módulo de UI, use também main actor por
  padrão. Biblioteca de uso geral fica `nonisolated` e deixa o cliente escolher.
- Ligar a flag em projeto existente **muda o comportamento**: trabalho pesado que saía da main thread passa a rodar no
  actor de quem chama. Marque essas funções com `@concurrent`.
- Em API pública de pacote, escreva `nonisolated(nonsending)` ou `@concurrent` por extenso; o leitor não vê suas flags.
- `@concurrent` só vale em função `async` e já implica `nonisolated`. Não combina com `@MainActor`. O que entra e sai
  dela cruza isolamento, então precisa ser `Sendable` ou poder ser transferido.

```swift
nonisolated struct PhotoProcessor {
  @concurrent
  func process(_ data: Data) async -> ProcessedPhoto {
    async let sticker = extractSticker(data)
    async let colors = extractColors(data)
    return await ProcessedPhoto(sticker: sticker, colors: colors)
  }
}
```

## Quanta concorrência usar

Suba um degrau só quando o anterior não bastar:

1. Tudo síncrono no main actor. Basta para boa parte dos apps.
2. `async`/`await` para esperar rede e disco. A API do sistema já trabalha fora da main thread por você.
3. `@concurrent` no **seu** cálculo pesado, depois de o Instruments mostrar a travada.
4. `actor` para tirar **estado** do main actor, quando as tasks vivem voltando a ele para ler e escrever.

- Todo `await` quebra a atomicidade: o estado pode mudar enquanto a função está suspensa. Confira de novo o que você
  tinha verificado antes dele.
- Não segure lock nem bloqueie com `DispatchSemaphore` atravessando um `await`.
- Prefira `async let` (número fixo) e task group (número dinâmico). `Task {}` serve para trabalho que nasce de um evento
  síncrono, e o cancelamento passa a ser seu. `Task.detached` não herda isolamento, prioridade nem task-local, e quase
  nunca é a resposta para sair da main thread: use `@concurrent`.

## Corrigir um data race

Desça a lista e pare no primeiro que resolver:

1. **Não compartilhe.** Crie o objeto dentro da task que o usa. Resolve a maioria dos casos.
2. **Copie.** Transforme em `struct` ou `enum` `Sendable`.
3. **Transfira.** Um objeto não `Sendable` pode cruzar isolamento se quem enviou não tocar mais nele. Faça todas as
   mutações antes de enviar.
4. **Isole** no main actor ou num `actor`.
5. **Sincronize** com `Mutex` ou `Atomic` do módulo `Synchronization`, guardados em `let`.
6. `@unchecked Sendable` e `nonisolated(unsafe)` só quando existe sincronização real que o compilador não enxerga.
   Escreva ao lado qual é.

Global ou `static var`: vire `let`; se não der, `@MainActor`; depois `Mutex`; por último, `nonisolated(unsafe)`.

Classe de modelo costuma ficar sem `Sendable`, de propósito: o erro do compilador impede que metade dela mude na main
thread e metade fora. Se ela precisa sair do main actor, marque-a `nonisolated`, não `Sendable`.

Tipo **público** não ganha `Sendable` por inferência, salvo `@frozen`. Escreva a conformidade: é uma promessa ao cliente.

## Padrões do dia a dia

- `struct` e `enum` por padrão. `class` quando houver identidade, estado compartilhado ou recurso com ciclo de vida.
- Estados mutuamente exclusivos em um `enum` com valor associado, não em vários opcionais e booleanos.
- `struct` que guarda classe mutável não tem semântica de valor: as cópias dividem o objeto. Torne-o imutável ou use
  copy-on-write com `isKnownUniquelyReferenced`.
- Erro recuperável usa `throw`; erro de programação usa `precondition`. Em API pública, `throws` sem tipo: o tipo do erro
  vira contrato.
- `some P` por padrão; `any P` para guardar tipos diferentes juntos.
- `Logger` no lugar de `print`. Interpolação não numérica sai oculta no log; use `privacy: .public` só no que não é dado
  pessoal, e `.private(mask: .hash)` para correlacionar sem expor. Dado de paciente nunca é `.public`.

## Pronto quando

- O target compila sem aviso novo de concorrência, nas flags reais do projeto.
- Cada `@unchecked Sendable`, `nonisolated(unsafe)`, `assumeIsolated` e `!` novo tem a invariante escrita ao lado.
- Cada `@concurrent` ou `actor` criado por desempenho aponta a medição que o justificou.
- Cada `Task {}` guardada tem um ponto onde é cancelada.
- API mais nova que o deployment target está atrás de `#available`, com alternativa.
- Os testes do comportamento alterado passam. Sem Mac disponível para compilar, diga o que não foi verificado.
