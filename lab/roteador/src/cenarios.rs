//! Busca de cenários: cada cenário diz em qual grupo cada skill fica.
//! Corte não entra: frase e histórico não medem o valor de uma skill rara, como a de segurança.
//! Têmpera simulada em paralelo, com pesos e frases sorteados a cada rodada. A força de uma
//! sugestão é a fração das rodadas em que ela aparece no melhor cenário.

use rand::rngs::SmallRng;
use rand::{Rng, SeedableRng};
use rayon::prelude::*;

pub struct Mundo {
    pub n: usize,
    /// Probabilidade fora da amostra de cada frase pra cada classe (a última é "nenhuma").
    pub prob: Vec<Vec<f32>>,
    pub dona: Vec<usize>,
    /// Peso de uso de cada skill, somando 1.
    pub uso: Vec<f32>,
    pub kb: Vec<f32>,
    pub desc_kb: Vec<f32>,
    /// Semelhança entre duas skills, de 0 a 1: a maior entre conteúdo repetido e gatilho confundido.
    pub parecido: Vec<Vec<f32>>,
}

/// O quanto cada custo pesa, na mesma unidade do erro (0,01 = um ponto percentual).
#[derive(Clone, Copy)]
pub struct Pesos {
    pub descricao: f32,
    pub carga: f32,
    pub mistura: f32,
}

pub struct Rodada {
    pub grupo: Vec<usize>,
    pub custo: f32,
    pub avaliados: u64,
}

pub fn custo(m: &Mundo, g: &[usize], peso_frase: &[f32], p: Pesos) -> f32 {
    let mut soma = vec![0f32; m.n];
    let mut erro = 0.0;
    for (f, &w) in peso_frase.iter().enumerate() {
        if w == 0.0 {
            continue;
        }
        soma.fill(0.0);
        for s in 0..m.n {
            soma[g[s]] += m.prob[f][s];
        }
        let (mut melhor, mut nota) = (m.n, m.prob[f][m.n]);
        for (k, &v) in soma.iter().enumerate() {
            if v > nota {
                (melhor, nota) = (k, v);
            }
        }
        let certo = if m.dona[f] == m.n { m.n } else { g[m.dona[f]] };
        if melhor != certo {
            erro += w;
        }
    }
    let (mut desc, mut kb, mut mistura) = (vec![0f32; m.n], vec![0f32; m.n], 0.0);
    for s in 0..m.n {
        desc[g[s]] = desc[g[s]].max(m.desc_kb[s]);
        kb[g[s]] += m.kb[s];
        for t in 0..s {
            if g[t] == g[s] {
                mistura += 1.0 - m.parecido[s][t];
            }
        }
    }
    let carga: f32 = (0..m.n).map(|s| m.uso[s] * kb[g[s]]).sum();
    erro + p.descricao * desc.iter().sum::<f32>() + p.carga * carga + p.mistura * mistura
}

fn rodada(m: &Mundo, semente: u64, passos: usize) -> Rodada {
    let mut r = SmallRng::seed_from_u64(semente);
    // Preferências sorteadas: sugestão boa é a que sobrevive a gostos diferentes.
    let p = Pesos {
        descricao: 10f32.powf(r.random_range(-3.0..-2.0)),
        carga: 10f32.powf(r.random_range(-3.7..-2.7)),
        mistura: 10f32.powf(r.random_range(-2.5..-1.5)),
    };
    // Reamostra as frases (bootstrap). Metade do peso é das skills, metade é de "nenhuma".
    let nf = m.dona.len();
    let mut vezes = vec![0f32; nf];
    (0..nf).for_each(|_| vezes[r.random_range(0..nf)] += 1.0);
    let mut total = vec![0f32; m.n + 1];
    (0..nf).for_each(|f| total[m.dona[f]] += vezes[f]);
    let peso: Vec<f32> = (0..nf)
        .map(|f| {
            let d = m.dona[f];
            let classe = if d == m.n { 0.5 } else { 0.5 * m.uso[d] };
            if vezes[f] > 0.0 { classe * vezes[f] / total[d] } else { 0.0 }
        })
        .collect();

    let mut g: Vec<usize> = (0..m.n).collect();
    let mut atual = custo(m, &g, &peso, p);
    let (mut melhor, mut menor) = (g.clone(), atual);
    for i in 0..passos {
        let calor = 0.02 * (1.0 - i as f32 / passos as f32).powi(2) + 1e-5;
        let s = r.random_range(0..m.n);
        let antes = g[s];
        g[s] = match r.random_range(0..10) {
            0..=3 => match (0..m.n).find(|k| !g.contains(k)) {
                Some(k) => k,
                None => continue,
            },
            _ => g[r.random_range(0..m.n)],
        };
        if g[s] == antes {
            continue;
        }
        let novo = custo(m, &g, &peso, p);
        if novo <= atual || r.random::<f32>() < ((atual - novo) / calor).exp() {
            atual = novo;
            if novo < menor {
                (melhor, menor) = (g.clone(), novo);
            }
        } else {
            g[s] = antes;
        }
    }
    Rodada { grupo: melhor, custo: menor, avaliados: passos as u64 }
}

pub fn buscar(m: &Mundo, rodadas: u64, passos: usize) -> Vec<Rodada> {
    (0..rodadas).into_par_iter().map(|s| rodada(m, s, passos)).collect()
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Duas skills que a rede não distingue, uma distinta. Fundir as gêmeas tem que ganhar; fundir as diferentes, não.
    fn mundo() -> Mundo {
        Mundo {
            n: 3,
            prob: vec![vec![0.4, 0.5, 0.0, 0.1], vec![0.5, 0.4, 0.0, 0.1], vec![0.0, 0.0, 0.9, 0.1], vec![0.1, 0.1, 0.1, 0.7]],
            dona: vec![0, 1, 2, 3],
            uso: vec![0.34, 0.33, 0.33],
            kb: vec![5.0; 3],
            desc_kb: vec![0.3; 3],
            parecido: vec![vec![0.0, 0.9, 0.0], vec![0.9, 0.0, 0.0], vec![0.0; 3]],
        }
    }

    #[test]
    fn fundir_gemeas_ganha_e_fundir_estranhas_perde() {
        let (m, p) = (mundo(), Pesos { descricao: 0.003, carga: 0.0005, mistura: 0.01 });
        let w = [0.17, 0.165, 0.165, 0.5];
        let hoje = custo(&m, &[0, 1, 2], &w, p);
        assert!(custo(&m, &[0, 0, 2], &w, p) < hoje);
        assert!(custo(&m, &[0, 1, 0], &w, p) > custo(&m, &[0, 0, 2], &w, p));
        assert!(custo(&m, &[0, 1, 0], &w, p) > hoje);
        // Isola o custo de misturar: juntar diferentes tem que pesar mais que juntar gêmeas.
        let mistura = |g: &[usize]| custo(&m, g, &w, p) - custo(&m, g, &w, Pesos { mistura: 0.0, ..p });
        assert!(mistura(&[0, 1, 0]) > 5.0 * mistura(&[0, 0, 2]));
    }
}
