# Catálogo pesquisável (ui-ux-pro-max)

Base em CSV com estilos, paletas por tipo de produto, pares de fonte, padrões de landing e regras de UX. É cardápio:
sugere, e a decisão fica com você e com ele.

## Quando rodar

- **Vale**: a direção está aberta e você precisa de estilos distantes entre si, de uma paleta de partida pra um setor, de
  um par de fontes por humor ou de uma regra pontual de acessibilidade.
- **Não vale**: o repo já tem design system, ele nomeou o estilo, ou o tema é clássico ou art déco. Em `style`, "art deco
  geometric luxury" devolve Retro-Futurism com neon, e "neoclassical heritage museum" devolve zero. Só `typography` tem
  um par Art Deco.

## Comando

Exige Python 3, sem dependências. Teste com `python --version` antes: no Windows, `python` pode ser só o atalho da
Microsoft Store, que imprime um aviso e sai. Nesse caso use a leitura direta, abaixo.

```bash
python ~/.agents/vendor/ui-ux-pro-max/scripts/search.py "<2 a 5 termos em inglês>" --domain style -n 8
```

| Quero | `--domain` |
| --- | --- |
| Estilo | `style` |
| Paleta por tipo de produto | `color` |
| Par de fontes | `typography` |
| Ordem de seções de landing | `landing` |
| Regra de UX ou acessibilidade | `ux` |

- Passe sempre `--domain`: a detecção automática erra em termos que se sobrepõem.
- Uma intenção por busca. Com zero resultado, tente mais uma vez com outros termos e depois siga sem o catálogo, dizendo
  isso no relato.
- `--design-system` devolve um sistema inteiro já decidido. Pra "oncology clinic trust" ele dá ciano, verde e IBM Plex,
  o clichê do setor. Serve pra saber de onde se afastar.

## Leitura direta, sem Python

Os dados estão em `~/.agents/vendor/ui-ux-pro-max/data/`: `styles.csv`, `typography.csv`, `colors.csv`, `landing.csv` e
`ux-guidelines.csv`. Busque por palavra-chave; cada linha é um registro longo, então filtre antes de ler.

## Como usar o resultado

1. Tire três estilos distantes e descarte o primeiro da lista: é o clichê do nicho.
2. Justifique cada um contra o brief em uma linha.
3. Monte os três como manda o `variations.md` e deixe ele escolher.

O hex do catálogo é ponto de partida: meça o contraste antes de usar.

## Conferência final de app de produto

`~/.agents/vendor/ui-ux-pro-max/references/quick-reference.md` (web) e `pro-rules.md`, na mesma pasta (app nativo), são
listas de conferência. Leia só as seções do que você mexeu.
