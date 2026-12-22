# FTCS em Rust · Difusão 2D

Como verificar se uma simulação de difusão evolui de forma previsível? Esta demonstração acompanha um pico central em uma malha uniforme, registra a evolução passo a passo e compara o cálculo com uma solução discreta conhecida.

![Mapas de difusão nos passos 0, 100 e 400, na mesma escala de zero a um](docs/diffusion.svg)

O pico se espalha pela malha e sua intensidade diminui. A escala de cores permanece fixa nos três mapas. Os dados são sintéticos e adimensionais.

| Passo | Valor máximo |
| ---: | ---: |
| 0 | 1,000000 |
| 100 | 0,528971 |
| 400 | 0,219252 |

## O que a demonstração permite avaliar

- **Implementação numérica** — esquema explícito FTCS (*Forward Time, Centered Space*) com verificação do limite de estabilidade.
- **Uso de memória** — dois vetores contíguos trocam de função a cada passo, sem novas alocações no cálculo da difusão.
- **Reprodutibilidade** — quatro testes automatizados e saídas em formatos abertos. A biblioteca usa somente a biblioteca padrão do Rust.

## Executar localmente

Com [Rust e Cargo](https://www.rust-lang.org/tools/install) instalados, execute em um terminal com Git.

~~~sh
git clone https://github.com/HelpAStranger/ftcs-rust.git
cd ftcs-rust
cargo run --release --locked
cargo test --locked
~~~

O programa cria ou substitui dois arquivos na pasta de execução. Abra **diffusion.svg** no navegador para comparar os mapas. Importe **profile.csv** em uma planilha para inspecionar o valor central e o máximo nos 401 instantes, incluindo o estado inicial.

## Guia de avaliação técnica

| Pergunta | Onde verificar |
| --- | --- |
| Como a solução evolui e quais são os limites do método? | [Modelo e critérios de validação](docs/metodo.md) |
| Como a malha é atualizada e testada? | [Biblioteca e testes](src/lib.rs) |
| Como gerar os dados e a visualização? | [Exemplo executável](src/main.rs) |

O escopo público é um problema matemático de referência com coeficiente uniforme e bordas fixas. Os resultados caracterizam exclusivamente esse exemplo. Uma aplicação industrial exigiria calibração e validação independentes.

Para conversar sobre uma avaliação técnica ou parceria, consulte o [perfil do autor](https://github.com/HelpAStranger).
