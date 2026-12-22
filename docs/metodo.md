# Modelo e critérios de validação

[Voltar à apresentação](../README.md)

## Experimento reproduzível

O campo escalar u evolui no quadrado unitário conforme a equação de difusão com coeficiente constante D.

$$
\frac{\partial u}{\partial t}=D\left(\frac{\partial^2 u}{\partial x^2}+\frac{\partial^2 u}{\partial y^2}\right)
$$

O exemplo usa 61 pontos por eixo, espaçamento h = 1/60 e número de difusão r = 0,20. As quatro bordas permanecem em zero. No interior, a condição inicial é

$$
u(x,y,0)=\exp\left(-40\left[(x-0.5)^2+(y-0.5)^2\right]\right).
$$

Cada linha do CSV representa um passo inteiro. Para comparar malhas em um mesmo instante adimensional, use $Dt=n r h^2$ no domínio unitário. O número de passos sozinho não determina um tempo em segundos.

## Atualização explícita

Com $r=D\Delta t/h^2$, o esquema aplica a regra

$$
u_{i,j}^{n+1}=(1-4r)u_{i,j}^{n}+r\left(u_{i-1,j}^{n}+u_{i+1,j}^{n}+u_{i,j-1}^{n}+u_{i,j+1}^{n}\right).
$$

Para $0\le r\le 1/4$, os pesos são não negativos e somam um. Cada novo valor fica entre os extremos da vizinhança anterior. O construtor recusa entradas fora desse intervalo. Como as bordas são fixas em zero, a soma do campo pode diminuir ao longo do tempo.

O cálculo lê o estado anterior e escreve no vetor seguinte. O custo por passo e a memória utilizada crescem linearmente com o número de pontos. Para soluções suaves, o erro de discretização é de primeira ordem no tempo e segunda ordem no espaço.

## Verificações automatizadas

Execute `cargo test --locked`. Os testes em [src/lib.rs](../src/lib.rs) verificam quatro propriedades.

1. **Entradas** — rejeição de dimensões insuficientes, coeficientes inválidos e valores iniciais não finitos.
2. **Impulso** — no limite r = 0,25, um impulso unitário central distribui exatamente 0,25 a cada vizinho direto no primeiro passo.
3. **Bordas e limites** — os contornos permanecem nulos e o campo de teste fica entre zero e um durante 100 passos.
4. **Modo senoidal** — a condição inicial $\sin(\pi x)\sin(\pi y)$ em uma malha de N pontos por eixo é multiplicada a cada passo pelo fator discreto

$$
g=1-8r\sin^2\left(\frac{\pi}{2(N-1)}\right).
$$

O teste compara todos os pontos após 100 passos com $g^{100}u^0$, com erro absoluto inferior a $10^{-12}$. Essa referência verifica a implementação da regra discreta. A precisão em relação à equação contínua requer um estudo de convergência.

## Usar a biblioteca

~~~rust
use ftcs_rust::Field;

fn main() {
    let mut campo = Field::new(41, 0.15, |x, y| x * (1.0-x) * y * (1.0-y)).unwrap();
    for _ in 0..200 {
        campo.step();
    }
    println!("{}", campo.values()[20 * 41 + 20]);
}
~~~

O vetor armazena linhas consecutivas. A posição (x, y) tem índice y × N + x. Os valores numéricos usam precisão dupla. O SVG arredonda a intensidade para 101 níveis apenas na visualização.
