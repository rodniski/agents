//! Rede roteadora: texto → vetor de 64 posições → semelhança com um protótipo aprendido por classe.

use burn::nn::{Dropout, DropoutConfig, Gelu, LayerNorm, LayerNormConfig, Linear, LinearConfig};
use burn::optim::{AdamWConfig, GradientsParams};
use burn::prelude::*;
use burn::tensor::activation::{log_softmax, softmax};
use burn::tensor::{Device, Tensor, TensorData};

const OCULTA: usize = 128;
const VETOR: usize = 64;
const ESCALA: f32 = 12.0;

#[derive(Module, Debug)]
pub struct Roteador {
    entrada: Linear,
    norma: LayerNorm,
    ativacao: Gelu,
    sorteio: Dropout,
    saida: Linear,
    prototipos: Linear,
}

fn l2(x: Tensor<2>, dim: usize) -> Tensor<2> {
    let n = x.clone().powf_scalar(2.0).sum_dim(dim).sqrt().clamp_min(1e-6);
    x / n
}

impl Roteador {
    fn novo(dim: usize, classes: usize, d: &Device) -> Self {
        Self {
            entrada: LinearConfig::new(dim, OCULTA).init(d),
            norma: LayerNormConfig::new(OCULTA).init(d),
            ativacao: Gelu::new(),
            sorteio: DropoutConfig::new(0.25).init(),
            saida: LinearConfig::new(OCULTA, VETOR).init(d),
            prototipos: LinearConfig::new(VETOR, classes).with_bias(false).init(d),
        }
    }

    /// Cosseno com cada protótipo, já na escala do softmax.
    fn notas(&self, x: Tensor<2>, treino: bool) -> Tensor<2> {
        let mut h = self.ativacao.forward(self.norma.forward(self.entrada.forward(x)));
        if treino {
            h = self.sorteio.forward(h);
        }
        l2(self.saida.forward(h), 1).matmul(l2(self.prototipos.weight.val(), 0)).mul_scalar(ESCALA)
    }
}

fn tensor(linhas: &[&[f32]], d: &Device) -> Tensor<2> {
    let dim = linhas[0].len();
    let plano: Vec<f32> = linhas.iter().flat_map(|l| l.iter().copied()).collect();
    Tensor::from_data(TensorData::new(plano, [linhas.len(), dim]), d)
}

/// Treina do zero e devolve a probabilidade de cada classe pra cada linha de `teste`.
/// Classe com poucos exemplos pesa mais, pra uma skill de 88 KB não engolir uma de 1 KB.
pub fn treinar_e_prever(x: &[&[f32]], y: &[usize], teste: &[&[f32]], classes: usize, epocas: usize, d: &Device) -> Vec<Vec<f32>> {
    let mut conta = vec![0f32; classes];
    y.iter().for_each(|&c| conta[c] += 1.0);
    let presentes = conta.iter().filter(|&&c| c > 0.0).count() as f32;
    let mut alvo = vec![0f32; y.len() * classes];
    for (i, &c) in y.iter().enumerate() {
        alvo[i * classes + c] = 1.0 / (conta[c] * presentes);
    }
    let alvo = Tensor::<2>::from_data(TensorData::new(alvo, [y.len(), classes]), d);
    let x = tensor(x, d);
    let mut rede = Roteador::novo(x.dims()[1], classes, d);
    let mut otimizador = AdamWConfig::new().with_weight_decay(1e-2).init();
    for e in 0..epocas {
        let perda = (log_softmax(rede.notas(x.clone(), true), 1) * alvo.clone()).sum().neg();
        let g = GradientsParams::from_grads(perda.backward(), &rede);
        let taxa = if e < epocas * 2 / 3 { 3e-3 } else { 8e-4 };
        rede = otimizador.step(taxa, rede, g);
    }
    let p: Vec<f32> = softmax(rede.notas(tensor(teste, d), false), 1).into_data().try_to_vec().expect("saída f32");
    p.chunks(classes).map(<[f32]>::to_vec).collect()
}
