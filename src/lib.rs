//! Difusão 2D em uma malha quadrada com fronteiras fixas em zero.

/// Campo escalar com duas malhas para a atualização explícita.
pub struct Field {
    n: usize,
    current: Vec<f64>,
    next: Vec<f64>,
    r: f64,
}

impl Field {
    /// Inicializa o interior com uma função de posição normalizada.
    /// O número de difusão é r = D Δt / h².
    pub fn new(n: usize, r: f64, initial: impl Fn(f64, f64) -> f64) -> Result<Self, &'static str> {
        if n < 3 || n.checked_mul(n).is_none() {
            return Err("Dimensão de malha inválida");
        }
        if !(0.0..=0.25).contains(&r) {
            return Err("O número de difusão deve estar entre 0 e 0,25");
        }
        let mut current = vec![0.0; n * n];
        let h = 1.0 / (n - 1) as f64;
        for y in 1..n - 1 {
            for x in 1..n - 1 {
                let value = initial(x as f64 * h, y as f64 * h);
                if !value.is_finite() {
                    return Err("Valor inicial não finito");
                }
                current[y * n + x] = value;
            }
        }
        Ok(Self {
            n,
            current,
            next: vec![0.0; n * n],
            r,
        })
    }

    /// Valores em ordem de linhas, incluindo as bordas.
    pub fn values(&self) -> &[f64] {
        &self.current
    }

    /// Avança um passo sem alocar memória adicional.
    pub fn step(&mut self) {
        let n = self.n;
        let u = &self.current;
        for y in 1..n - 1 {
            for x in 1..n - 1 {
                let i = y * n + x;
                self.next[i] = (1.0 - 4.0 * self.r) * u[i]
                    + self.r * (u[i - 1] + u[i + 1] + u[i - n] + u[i + n]);
            }
        }
        std::mem::swap(&mut self.current, &mut self.next);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_invalid_inputs() {
        for r in [-0.1, 0.251, f64::NAN] {
            assert!(Field::new(5, r, |_, _| 0.0).is_err());
        }
        assert!(Field::new(2, 0.2, |_, _| 0.0).is_err());
        assert!(Field::new(5, 0.2, |_, _| f64::INFINITY).is_err());
    }

    #[test]
    fn impulse_at_stability_limit() {
        let mut f =
            Field::new(5, 0.25, |x, y| if x == 0.5 && y == 0.5 { 1.0 } else { 0.0 }).unwrap();
        f.step();
        for (i, v) in f.values().iter().enumerate() {
            assert_eq!(
                *v,
                if [7, 11, 13, 17].contains(&i) {
                    0.25
                } else {
                    0.0
                }
            );
        }
    }

    #[test]
    fn fixed_edges_and_bounded_interior() {
        let mut f = Field::new(25, 0.2, |x, y| x * y).unwrap();
        for _ in 0..100 {
            f.step();
            for (i, v) in f.values().iter().enumerate() {
                assert!((0.0..=1.0).contains(v));
                if matches!(i % 25, 0 | 24) || matches!(i / 25, 0 | 24) {
                    assert_eq!(*v, 0.0);
                }
            }
        }
    }

    #[test]
    fn matches_discrete_sine_mode() {
        use std::f64::consts::PI;
        let n = 33;
        let r = 0.2;
        let mut f = Field::new(n, r, |x, y| (PI * x).sin() * (PI * y).sin()).unwrap();
        let initial = f.values().to_vec();
        let factor = 1.0 - 8.0 * r * (PI / (2.0 * (n - 1) as f64)).sin().powi(2);
        for _ in 0..100 {
            f.step();
        }
        for (v, u) in f.values().iter().zip(initial) {
            assert!((v - u * factor.powi(100)).abs() < 1e-12);
        }
    }
}
