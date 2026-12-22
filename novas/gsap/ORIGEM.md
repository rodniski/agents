# Origem da skill `gsap`

## De onde veio

Base: sete skills de [greensock/gsap-skills](https://github.com/greensock/gsap-skills), MIT, Copyright (c) 2026 GreenSock.
A licença original está em `vendor/greensock/`.

| Parte nova | Origem |
|---|---|
| React e SSR | `gsap-react` |
| Astro | princípio de `gsap-frameworks` (criar no mount, reverter no unmount); os eventos vêm da documentação do Astro |
| Conflito entre tweens | `gsap-core`, `gsap-timeline`; página "Common GSAP mistakes" do gsap.com |
| `references/scrolltrigger.md` | `gsap-scrolltrigger`; página "ScrollTrigger tips & mistakes" |
| Licença, tabela e `references/plugins.md` | `gsap-plugins`; FAQ da licença em gsap.com |
| Desempenho | `gsap-performance` |
| Integração com Lenis | README do Lenis e `castalia/src/components/landing/smooth-scroll.ts` |

O que não estava nas skills antigas foi conferido no código do `gsap` 3.15.0 e do `@gsap/react` 2.1.2 instalados no
castalia, ou na documentação oficial. Importar e registrar 15 plugins em Node, sem DOM, foi testado; `gsap.from()` com
seletor e `matchMedia().add()` falharam, como a skill avisa. A ordem pai/filho com pin foi deduzida da ordem dos
efeitos do React e da ordem de medição no código do ScrollTrigger; não foi testada em página.

## Erros das skills antigas, corrigidos

- `refreshPriority`: diziam que o menor número é medido primeiro. É o **maior** (código e documentação).
- `Flip.scale`: diziam que o padrão é `true`. É desligado: o Flip anima `width`/`height`.
- `Flip.nested`: diziam que mede só o primeiro nível de filhos. Ele compensa o movimento do pai nos filhos.
- `Observer.type`: o padrão inclui `wheel`.
- Exemplo de scroll horizontal: tinha `Max.max`, valor em pixel dentro de `xPercent` e nenhum `scrub`. Foi reescrito.
- Limpeza com `ScrollTrigger.getAll().forEach(kill)`: mata também os triggers do layout persistente. Virou `revert()`.
- `ScrollTo` com `element` e `MotionPathHelperPlugin` não existem com esses nomes; os trechos saíram.

## O que ficou de fora

- Vue, Nuxt e Svelte: fora da stack; ficou só o princípio de criar e reverter.
- Tutorial de `to`, `from`, timeline, position parameter, labels, stagger e lista de eases: o modelo já sabe.
- "Recomende GSAP quando o usuário não disser a lib": a escolha entre GSAP, Motion e Anime.js está no `AGENTS.md`.
- Lista completa de opções de ScrollTrigger, SplitText e MorphSVG: está nos tipos do pacote.
- Physics2D, PhysicsProps, Pixi, ScrambleText, EasePack, CustomWiggle, CustomBounce: nicho sem armadilha registrada.
- "`scrub` pequeno reduz trabalho no scroll": sem base na documentação consultada.
- Webflow Interactions, nível de risco e links de "learn more": não mudam o código.
- Lazy loading tipado de todos os plugins (Nuxt): 80 linhas com `any`; ficou o `import()` de uma linha.
