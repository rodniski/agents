# Roteador

Laboratório que mede as skills deste repo e procura uma arrumação melhor. Uma rede pequena em [Burn](https://burn.dev) responde a duas perguntas, e uma busca usa as respostas pra testar cenários de fusão.

1. **Conteúdo:** de qual skill veio este trecho de `SKILL.md`? Quando a rede erra entre duas, elas repetem conteúdo.
2. **Gatilho:** qual skill este pedido chama? Quando a rede erra, as duas disputam o mesmo pedido.

Toda medida vem de redes que não viram aquele texto no treino (cinco dobras, quatro sementes).

## Rodar

```bash
npm install
node dados.mjs                            # lê ~/.agents/skills e gera embeddings (baixa o multilingual-e5-base)
cargo run --release                       # GPU; use ROTEADOR_CPU=1 pra rodar no processador
cargo test --release
```

O resultado sai no terminal e em `dados/resultado.json`. A primeira compilação leva uns 12 minutos.

Sem `ROTEADOR_CPU`, ele treina na GPU por Vulkan. No Windows com o toolchain `windows-gnu`, o `build.rs` impede o ligador de descartar os registros da GPU; sem isso o Burn quebra com `Expected type ... to implement dyn SizedType`.

## Dados

- `frases.txt`: frases de gatilho escritas por um agente. São o treino do gatilho, então a confusão entre duas skills também reflete como elas foram escritas.
- `dados/reais.json` (opcional, **fora do git**): pedidos reais no formato `[{"texto": "...", "skills": ["animate"]}]`, em ordem de data, com `"nenhuma"` quando não cabe skill. Serve só de prova.

## O que ele não diz

- Se uma skill deve ser cortada. Uso baixo não quer dizer pouco valor, e na primeira versão a busca propôs cortar a de segurança.
- O que o Claude escolheria. A rede aprende a skill certa segundo as frases.
- Nada sobre as regras do `AGENTS.md`.
