# Material, profundidade e tipografia fina

## Quando usar vidro

Vidro é a camada funcional que flutua sobre conteúdo que rola: barra, toolbar, sheet. Sem conteúdo passando por baixo,
use superfície sólida.

- Nunca vidro claro sobre vidro claro: a leitura some.
- Peso indica hierarquia: material mais escuro separa estrutura (sidebar), mais claro chama pro que se clica.
- Superfície maior parece mais grossa: mais desfoque e sombra mais funda que um chip.
- Sombra acompanha o fundo: mais forte sobre texto, mais leve sobre área lisa.
- Texto sobre vidro usa contraste maior, peso um pouco acima e tracking levemente positivo. Cinza chapado se perde. Cor
  de marca vai em camada sólida.
- Só em elemento fixo ou sticky, porque desfoque em área que rola repinta a cada quadro.

```css
.barra {
  background: rgb(255 255 255 / 0.6);
  backdrop-filter: blur(20px) saturate(180%);
  border-top: 1px solid rgb(255 255 255 / 0.4); /* luz pegando na borda de cima */
}
@media (prefers-reduced-transparency: reduce) {
  .barra { background: white; backdrop-filter: none; }
}
@media (prefers-contrast: more) {
  .barra { background: white; border: 1px solid currentColor; }
}
```

`prefers-reduced-transparency` não existe em todo navegador, então o contraste tem que se sustentar sem ele.

## Profundidade

- Tarefa que bloqueia: superfície com véu escuro atrás. Painel paralelo: deslocamento e material, sem véu, pra não
  quebrar o fluxo.
- Sheets empilhados: cada camada de trás escurece e recua um pouco.
- No encontro do conteúdo com a barra flutuante, prefira uma máscara curta de desfoque ou gradiente a uma linha de 1px, e
  só onde há sobreposição de verdade.
- Todas as sombras supõem a mesma fonte de luz e levam a cor do fundo.

## Tipografia por tamanho

- Tracking muda com o corpo: negativo em título grande (perto de `-0.02em`), zero no texto, levemente positivo em texto
  miúdo e caixa alta. Um valor só pra tudo está errado em algum lugar.
- Altura de linha anda ao contrário do tamanho: por volta de 1,05 em título grande e 1,5 no corpo. Aumente quando o
  acento bater na linha de cima.
- Hierarquia sai de peso, tamanho e altura de linha juntos. Peso dá presença sem ocupar espaço.
- Fonte variável com eixo `opsz`: deixe `font-optical-sizing: auto`.
- Espaço em `rem`, pra o layout crescer junto quando a pessoa aumenta a fonte.

## Som e vibração

Só em momento que importa (concluiu, errou, encaixou), no mesmo quadro da mudança visual e no evento que a causou.
Retorno demais vira ruído.
