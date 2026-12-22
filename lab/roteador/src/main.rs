//! Laboratório das skills: mede repetição de conteúdo, acerto de gatilho e busca a melhor arrumação.
//! Uso: `cargo run --release` (GPU por Vulkan) ou `ROTEADOR_CPU=1 cargo run --release`.

mod cenarios;
mod rede;

use std::{collections::HashMap, fs, time::Instant};

use anyhow::{Context, Result, ensure};
use burn::tensor::{Device, DeviceKind};
use cenarios::Mundo;
use rede::treinar_e_prever;
use serde::Deserialize;
use serde_json::json;

const DIM_EMB: usize = 768;
const DIM_HASH: usize = 4096;
const DOBRAS: usize = 5;
const SEMENTES: usize = 4;

#[derive(Deserialize)]
struct Skill {
    nome: String,
    kb: f32,
    desc_kb: f32,
}
#[derive(Deserialize)]
struct Texto {
    tipo: String,
    skills: Vec<String>,
    texto: String,
}
#[derive(Deserialize)]
struct Dados {
    skills: Vec<Skill>,
    textos: Vec<Texto>,
}

/// Entrada só com palavras: hash com sinal de palavras, pares e pedaços de 4 letras. Serve de comparação.
fn palavras(t: &str) -> Vec<f32> {
    let limpo: String = t
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' => 'a',
            'é' | 'ê' => 'e',
            'í' => 'i',
            'ó' | 'ô' | 'õ' => 'o',
            'ú' => 'u',
            'ç' => 'c',
            c if c.is_ascii_alphanumeric() => c,
            _ => ' ',
        })
        .collect();
    let mut v = vec![0f32; DIM_HASH];
    let mut soma = |chave: &str, peso: f32| {
        let h = chave.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3));
        v[(h % DIM_HASH as u64) as usize] += if h >> 63 == 0 { peso } else { -peso };
    };
    let ws: Vec<&str> = limpo.split_whitespace().collect();
    for w in &ws {
        soma(w, 1.5);
        let marcado = format!("^{w}$");
        for i in 0..marcado.len().saturating_sub(3) {
            soma(&marcado[i..i + 4], 0.6);
        }
    }
    ws.windows(2).for_each(|p| soma(&p.join("_"), 1.5));
    let n = v.iter().map(|x| x * x).sum::<f32>().sqrt().max(1e-6);
    v.iter_mut().for_each(|x| *x /= n);
    v
}

fn maior(p: &[f32]) -> usize {
    p.iter().enumerate().max_by(|a, b| a.1.total_cmp(b.1)).map_or(0, |x| x.0)
}

/// Probabilidade de cada texto prevista só por redes que nunca viram aquele texto.
fn fora_da_amostra(x: &[&[f32]], y: &[usize], classes: usize, epocas: usize, d: &Device) -> Vec<Vec<f32>> {
    let mut saida = vec![vec![0f32; classes]; x.len()];
    // Dobras estratificadas: cada classe se espalha pelas cinco.
    let mut conta = vec![0usize; classes];
    let dobra: Vec<usize> = y.iter().map(|&c| { conta[c] += 1; (conta[c] * 7 + c) % DOBRAS }).collect();
    for k in 0..DOBRAS {
        let (tr, te): (Vec<usize>, Vec<usize>) = (0..x.len()).partition(|&i| dobra[i] != k);
        let (xt, yt): (Vec<&[f32]>, Vec<usize>) = tr.iter().map(|&i| (x[i], y[i])).unzip();
        let xe: Vec<&[f32]> = te.iter().map(|&i| x[i]).collect();
        for _ in 0..SEMENTES {
            for (p, &i) in treinar_e_prever(&xt, &yt, &xe, classes, epocas, d).iter().zip(&te) {
                saida[i].iter_mut().zip(p).for_each(|(s, v)| *s += v / SEMENTES as f32);
            }
        }
    }
    saida
}

fn main() -> Result<()> {
    let inicio = Instant::now();
    let dados: Dados = serde_json::from_str(&fs::read_to_string("dados/textos.json").context("rode `node dados.mjs` antes")?)?;
    let bruto = fs::read("dados/embeddings.f32")?;
    let emb: Vec<f32> = bruto.chunks_exact(4).map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]])).collect();
    ensure!(emb.len() == dados.textos.len() * DIM_EMB, "embeddings não batem com os textos");
    let hash: Vec<Vec<f32>> = dados.textos.iter().map(|t| palavras(&t.texto)).collect();
    let n = dados.skills.len();
    let indice: HashMap<&str, usize> = dados.skills.iter().enumerate().map(|(i, s)| (s.nome.as_str(), i)).chain([("nenhuma", n)]).collect();
    let nome = |i: usize| if i == n { "nenhuma" } else { dados.skills[i].nome.as_str() };
    let de = |tipo: &str| -> Vec<usize> { (0..dados.textos.len()).filter(|&i| dados.textos[i].tipo == tipo).collect() };
    let classe = |i: usize| indice[dados.textos[i].skills[0].as_str()];
    let e = |i: usize| &emb[i * DIM_EMB..(i + 1) * DIM_EMB];
    let h = |i: usize| hash[i].as_slice();
    let d = if std::env::var("ROTEADOR_CPU").is_ok() { Device::flex() } else { Device::vulkan(DeviceKind::DefaultDevice) }.autodiff();
    println!("dispositivo: {d:?}");

    // 1. Conteúdo: de qual skill veio este trecho?
    let trechos = de("trecho");
    let y: Vec<usize> = trechos.iter().map(|&i| classe(i)).collect();
    let conteudo = fora_da_amostra(&trechos.iter().map(|&i| e(i)).collect::<Vec<_>>(), &y, n, 220, &d);
    let acerto_conteudo = conteudo.iter().zip(&y).filter(|(p, c)| maior(p) == **c).count() as f32 / y.len() as f32;
    // Repetição A↔B: quanto da certeza sobre os trechos de A vaza pra B, e o contrário.
    let mut vaza = vec![vec![0f32; n]; n];
    let mut conta = vec![0f32; n];
    for (p, &c) in conteudo.iter().zip(&y) {
        conta[c] += 1.0;
        vaza[c].iter_mut().zip(p).for_each(|(s, v)| *s += v);
    }
    // O +4 segura skill de um trecho só, que senão vira "100% repetida" por acaso.
    let bruta = |a: usize, b: usize| (vaza[a][b] / (conta[a] + 4.0) + vaza[b][a] / (conta[b] + 4.0)) / 2.0;
    let teto = (0..n).flat_map(|a| (0..a).map(move |b| (a, b))).map(|(a, b)| bruta(a, b)).fold(1e-6, f32::max);
    let repete: Vec<Vec<f32>> = (0..n).map(|a| (0..n).map(|b| if a == b { 0.0 } else { bruta(a, b) / teto }).collect()).collect();
    println!("conteúdo: {} trechos, acerto {:.1}% [{:?}]", y.len(), acerto_conteudo * 100.0, inicio.elapsed());

    // 2. Gatilho: qual skill este pedido chama?
    let frases = de("frase");
    let yf: Vec<usize> = frases.iter().map(|&i| classe(i)).collect();
    let acerto = |ps: &[Vec<f32>]| ps.iter().zip(&yf).filter(|(p, c)| maior(p) == **c).count() as f32 / yf.len() as f32;
    let top3 = |ps: &[Vec<f32>]| ps.iter().zip(&yf).filter(|(p, c)| p.iter().filter(|v| **v > p[**c]).count() < 3).count() as f32 / yf.len() as f32;
    let com_emb = fora_da_amostra(&frases.iter().map(|&i| e(i)).collect::<Vec<_>>(), &yf, n + 1, 180, &d);
    let com_hash = fora_da_amostra(&frases.iter().map(|&i| h(i)).collect::<Vec<_>>(), &yf, n + 1, 180, &d);
    // Sem rede: a frase vai pra descrição mais parecida (não sabe dizer "nenhuma", então só conta skill).
    let descs = de("desc");
    let ponto = |a: &[f32], b: &[f32]| a.iter().zip(b).map(|(x, y)| x * y).sum::<f32>();
    let so_desc = {
        let casos: Vec<usize> = frases.iter().copied().filter(|&i| classe(i) != n).collect();
        casos.iter().filter(|&&i| classe(descs[maior(&descs.iter().map(|&j| ponto(e(i), e(j))).collect::<Vec<_>>())]) == classe(i)).count() as f32 / casos.len() as f32
    };
    println!("gatilho (fora da amostra): rede+embedding {:.1}% (top3 {:.1}%), rede+palavras {:.1}%, descrição mais parecida {:.1}% [{:?}]",
        acerto(&com_emb) * 100.0, top3(&com_emb) * 100.0, acerto(&com_hash) * 100.0, so_desc * 100.0, inicio.elapsed());

    // 3. Prova: pedidos reais do histórico, que não entram em nenhum treino.
    let reais = de("real");
    let mut prova = json!(null);
    let mut uso = vec![0.5f32; n];
    if !reais.is_empty() {
        let xf: Vec<&[f32]> = frases.iter().map(|&i| e(i)).collect();
        let xr: Vec<&[f32]> = reais.iter().map(|&i| e(i)).collect();
        let mut p = vec![vec![0f32; n + 1]; reais.len()];
        for _ in 0..12 {
            for (s, v) in p.iter_mut().zip(treinar_e_prever(&xf, &yf, &xr, n + 1, 180, &d)) {
                s.iter_mut().zip(v).for_each(|(s, v)| *s += v / 12.0);
            }
        }
        // Quase todo pedido real não pede skill. A folga pra "nenhuma" sai da metade antiga e é cobrada só na nova.
        let aceitas = |k: usize| -> Vec<usize> { dados.textos[reais[k]].skills.iter().map(|s| indice[s.as_str()]).collect() };
        let escolha = |k: usize, folga: f32| { let mut q = p[k].clone(); q[n] *= folga; maior(&q) };
        // (skill certa, pedem skill, ficou quieta, não pedem)
        let placar = |ks: std::ops::Range<usize>, folga: f32| ks.fold([0usize; 4], |mut t, k| {
            let (a, m) = (aceitas(k), escolha(k, folga));
            let base = if a == [n] { 2 } else { 0 };
            t[base] += a.contains(&m) as usize;
            t[base + 1] += 1;
            t
        });
        let meio = reais.len() / 2;
        let equilibrio = |t: [usize; 4]| t[0] as f32 / t[1].max(1) as f32 + t[2] as f32 / t[3].max(1) as f32;
        let folga = (0..40).map(|i| 1.15f32.powi(i)).max_by(|a, b| equilibrio(placar(0..meio, *a)).total_cmp(&equilibrio(placar(0..meio, *b)))).unwrap_or(1.0);
        let (cru, antiga, nova) = (placar(0..reais.len(), 1.0), placar(0..meio, folga), placar(meio..reais.len(), folga));
        let (mut perto, mut desc_ok, mut casos) = (0, 0, vec![]);
        for k in (0..reais.len()).filter(|&k| aceitas(k) != [n]) {
            let a = aceitas(k);
            a.iter().for_each(|&s| uso[s] += 1.0 / a.len() as f32);
            let mut ordem: Vec<usize> = (0..n).collect();
            ordem.sort_by(|x, y| p[k][*y].total_cmp(&p[k][*x]));
            perto += ordem[..3].iter().any(|s| a.contains(s)) as usize;
            desc_ok += a.contains(&classe(descs[maior(&descs.iter().map(|&j| ponto(e(reais[k]), e(j))).collect::<Vec<_>>())])) as usize;
            casos.push(json!({"aceitas": dados.textos[reais[k]].skills, "previu": nome(escolha(k, folga)), "top3": ordem[..3].iter().map(|&s| nome(s)).collect::<Vec<_>>()}));
        }
        println!("prova real [certas, pedem, quieta, não pedem]: sem folga {cru:?}; folga {folga:.2} na metade antiga {antiga:?}, na nova {nova:?}; top3 {perto}, só descrição {desc_ok} [{:?}]", inicio.elapsed());
        prova = json!({"cru": cru, "folga": folga, "antiga": antiga, "nova": nova, "top3": perto, "so_descricao": desc_ok, "casos": casos});
    }
    let soma: f32 = uso.iter().sum();
    // Metade uso visto, metade igual pra todas: um mês é pouco pra aposentar alguém.
    uso.iter_mut().for_each(|u| *u = 0.5 * *u / soma + 0.5 / n as f32);
    let confunde = |a: usize, b: usize| {
        let l = |x: usize, y: usize| { let v: Vec<f32> = com_emb.iter().zip(&yf).filter(|(_, c)| **c == x).map(|(p, _)| p[y]).collect(); v.iter().sum::<f32>() / v.len().max(1) as f32 };
        (l(a, b) + l(b, a)) / 2.0
    };
    let teto_g = (0..n).flat_map(|a| (0..a).map(move |b| (a, b))).map(|(a, b)| confunde(a, b)).fold(1e-6, f32::max);
    let parecido: Vec<Vec<f32>> = (0..n).map(|a| (0..n).map(|b| if a == b { 0.0 } else { repete[a][b].max(confunde(a, b) / teto_g) }).collect()).collect();

    // 4. Cenários.
    let mundo = Mundo { n, prob: com_emb.clone(), dona: yf.clone(), uso, kb: dados.skills.iter().map(|s| s.kb).collect(), desc_kb: dados.skills.iter().map(|s| s.desc_kb).collect(), parecido };
    let (rodadas, passos) = (512u64, std::env::var("ROTEADOR_PASSOS").ok().and_then(|v| v.parse().ok()).unwrap_or(40_000));
    let r = cenarios::buscar(&mundo, rodadas, passos);
    let total: u64 = r.iter().map(|x| x.avaliados).sum();
    let fr = |c: usize| c as f32 / rodadas as f32;
    let mut pares = vec![];
    for a in 0..n {
        for b in 0..a {
            let junto = fr(r.iter().filter(|x| x.grupo[a] == x.grupo[b]).count());
            pares.push((junto, repete[a][b], a, b));
        }
    }
    let linha = |&(j, c, a, b): &(f32, f32, usize, usize)| json!({"a": nome(a), "b": nome(b), "forca": j, "conteudo": c, "gatilho": confunde(a, b)});
    pares.sort_by(|x, y| y.0.total_cmp(&x.0));
    println!("\ncenários avaliados: {total} [{:?}]\nfusões mais fortes (força | conteúdo repetido | gatilho confundido)", inicio.elapsed());
    for p in pares.iter().take(16) {
        println!("  {:>4.0}% | {:.2} | {:.2} | {} + {}", p.0 * 100.0, p.1, confunde(p.2, p.3), nome(p.2), nome(p.3));
    }
    let fusoes: Vec<_> = pares.iter().filter(|p| p.0 >= 0.1).map(linha).collect();
    pares.sort_by(|x, y| y.1.total_cmp(&x.1));
    println!("mais conteúdo repetido");
    pares.iter().take(12).for_each(|p| println!("  {:.2} | {} + {}", p.1, nome(p.2), nome(p.3)));
    let repetidas: Vec<_> = pares.iter().take(40).map(linha).collect();
    let por_skill: Vec<_> = (0..n).map(|s| {
        let meus: Vec<&Vec<f32>> = com_emb.iter().zip(&yf).filter(|(_, c)| **c == s).map(|(p, _)| p).collect();
        json!({"nome": nome(s), "gatilho": meus.iter().filter(|p| maior(p) == s).count() as f32 / meus.len() as f32, "frases": meus.len()})
    }).collect();
    let custo_medio = r.iter().map(|x| x.custo).sum::<f32>() / r.len() as f32;
    fs::write("dados/resultado.json", serde_json::to_string_pretty(&json!({
        "conteudo": {"trechos": y.len(), "acerto": acerto_conteudo},
        "gatilho": {"frases": yf.len(), "rede_embedding": acerto(&com_emb), "top3": top3(&com_emb), "rede_palavras": acerto(&com_hash), "so_descricao": so_desc},
        "prova": prova, "cenarios": total, "custo_medio": custo_medio, "segundos": inicio.elapsed().as_secs_f32(),
        "fusoes": fusoes, "repetidas": repetidas, "skills": por_skill
    }))?)?;
    Ok(())
}
