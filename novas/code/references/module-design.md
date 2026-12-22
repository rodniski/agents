# Desenhar ou refatorar módulo

A meta é o módulo **profundo**. Quem chama ganha muito por cada coisa que precisa aprender, e quem mantém encontra
mudança, bug e conhecimento num lugar só.

## Avalie o que existe

- **Teste da remoção.** Imagine o módulo apagado. Se a complexidade some junto, ele era só passagem: elimine. Se ela
  reaparece em cada chamador, ele se paga.
- **A interface é a superfície de teste.** Querer testar por dentro indica que o módulo tem a forma errada.
- **Profundidade é da interface.** Por dentro ele pode ser feito de peças pequenas e trocáveis, com seams internos só
  pros próprios testes. Não exponha um seam interno porque um teste usa.
- **Linha de código não mede profundidade.** Meça quanto comportamento o chamador ganha por item da interface.

Pra afinar uma interface: dá pra ter menos métodos, parâmetros mais simples ou esconder mais coisa dentro?

## Quando abrir um seam

**Um adapter é um seam hipotético; dois são um seam real.** Abra um port quando produção e teste, ou dois fornecedores,
de fato ocupam o lugar. Clean Architecture não muda a conta: um port pro serviço do outro lado da rede tem gRPC em
produção e memória no teste, então se paga; uma `interface` Go em volta de um cálculo puro é só indireção.

O tipo da dependência decide como o módulo é testado:

| Dependência | O que fazer |
|---|---|
| No processo: cálculo puro, estado em memória | Junte os módulos rasos e teste direto pela interface nova, sem adapter |
| Tem substituto local (PGLite pra Postgres, disco em memória) | Rode o substituto na suíte. O seam é interno e não aparece na interface |
| Sua, do outro lado da rede (gRPC de domínio, gateway de platform) | Defina um port. A lógica fica no módulo e o transporte entra como adapter |
| De terceiro, fora do seu controle | Injete como port e use um mock no teste |

O legado (Tasy/Oracle) entra sempre pelo serviço de platform que fala com ele, nunca por um adapter próprio.

## Aprofundar sem empilhar

1. Liste os módulos rasos do grupo, os chamadores e a dependência de cada um, pela tabela acima.
2. Escreva a interface nova: tipos, invariantes, ordem, erros. Mostre um chamador real usando.
3. Escreva os testes nessa interface e mova a lógica pra trás dela.
4. Apague os testes dos módulos rasos que a interface nova já cobre. Manter os dois dobra o custo de mudar.

## Desenhar duas vezes

A primeira ideia raramente é a melhor. Pra uma interface comum, esboce duas diferentes de verdade e escolha.

Quando o Gui pedir alternativas ou o erro custar caro (contrato proto, módulo com muitos chamadores), use três
subagentes em paralelo, seguindo as regras de subagente do `AGENTS.md`. Antes, mostre a ele as restrições e um esboço que
as torne concretas, e siga sem esperar. Todos recebem os arquivos, o acoplamento atual, o tipo de cada dependência e o
vocabulário do `SKILL.md`; cada um recebe uma restrição diferente:

1. Interface mínima, de 1 a 3 pontos de entrada.
2. Flexibilidade máxima, com muitos usos e extensão.
3. O chamador mais comum em primeiro lugar, com o caso padrão trivial.
4. Um quarto, com ports e adapters, só se houver dependência do outro lado da rede.

Peça de volta: interface completa, exemplo de uso, o que fica escondido, adapters e onde o desenho é fraco. Compare por
profundidade, por onde a mudança se concentra e pela posição do seam. Feche com **uma** recomendação, ou um híbrido, e o
motivo.
