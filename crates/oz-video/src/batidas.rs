//! Detecção de batida de uma música: envelope de "ataques" (fluxo espectral), estimativa do BPM
//! (autocorrelação do envelope com preferência perto de 120) e as batidas (programação dinâmica
//! que equilibra "cair num ataque forte" com "manter o passo do BPM").
//!
//! A ideia segue os algoritmos clássicos descritos na biblioteca librosa (ISC) e no artigo de
//! D. Ellis (2007) sobre beat tracking por programação dinâmica; o código é nosso, em Rust, sem
//! dependência nova (a FFT é uma radix-2 simples, suficiente para janelas de 1024).
//!
//! Sem interface: [`analisar`] trabalha em amostras; [`Tarefa`] lê o áudio de um clipe pelo
//! FilmCraft numa thread, com progresso e cancelar. As funções de timeline (marcar, cortar)
//! passam pelos comandos do FilmCraft e entram no desfazer como um passo só.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::{Receiver, TryRecvError};
use std::sync::Arc;

use filmcraft_engine::Session;
use filmcraft_project::ClipId;
use filmcraft_time::{Tick, TICKS_PER_SECOND};
use serde_json::json;

/// Taxa em que o áudio é lido para a análise (metade de 44,1 kHz basta para ritmo).
pub const TAXA: u32 = 22_050;
/// Tamanho da janela da FFT (46 ms a 22 050 Hz).
const JANELA: usize = 1024;
/// Passo entre janelas (11,6 ms): a precisão da batida.
const PASSO: usize = 256;
/// BPM preferido quando o envelope é ambíguo (metade/dobro).
const BPM_CENTRO: f64 = 120.0;
const BPM_MIN: f64 = 40.0;
const BPM_MAX: f64 = 220.0;
/// Quanto a programação dinâmica insiste no passo regular (maior = mais rígido).
const RIGIDEZ: f64 = 100.0;

/// O que a análise encontra. Tempos em segundos a partir do começo do áudio analisado.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Resultado {
    pub bpm: f64,
    pub batidas: Vec<f64>,
    /// Ataques (picos do envelope), mais densos que as batidas.
    pub ataques: Vec<f64>,
}

// ---------------------------------------------------------------- FFT

/// FFT complexa in-place, radix-2 (n potência de 2).
fn fft(re: &mut [f32], im: &mut [f32]) {
    let n = re.len();
    let mut j = 0usize;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j |= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut len = 2;
    while len <= n {
        let ang = -2.0 * std::f64::consts::PI / len as f64;
        let (wr, wi) = (ang.cos() as f32, ang.sin() as f32);
        for ini in (0..n).step_by(len) {
            let (mut cr, mut ci) = (1f32, 0f32);
            for k in 0..len / 2 {
                let (a, b) = (ini + k, ini + k + len / 2);
                let tr = re[b] * cr - im[b] * ci;
                let ti = re[b] * ci + im[b] * cr;
                re[b] = re[a] - tr;
                im[b] = im[a] - ti;
                re[a] += tr;
                im[a] += ti;
                let ncr = cr * wr - ci * wi;
                ci = cr * wi + ci * wr;
                cr = ncr;
            }
        }
        len <<= 1;
    }
}

// ---------------------------------------------------------------- análise

/// Quadros do envelope por segundo.
pub fn quadros_por_seg(taxa: u32) -> f64 {
    taxa as f64 / PASSO as f64
}

/// Envelope de ataques: para cada quadro, a soma do quanto cada faixa de frequência cresceu
/// (em escala logarítmica) desde o quadro anterior. O quadro `i` fica centrado em `i * PASSO`.
pub fn envelope(amostras: &[f32], progresso: &dyn Fn(f32), cancelar: &AtomicBool) -> Vec<f32> {
    if amostras.is_empty() {
        return Vec::new();
    }
    let n_quadros = amostras.len() / PASSO + 1;
    let hann: Vec<f32> = (0..JANELA).map(|k| (0.5 - 0.5 * (2.0 * std::f64::consts::PI * k as f64 / JANELA as f64).cos()) as f32).collect();
    let bins = JANELA / 2 + 1;
    let mut anterior = vec![0f32; bins];
    let mut atual = vec![0f32; bins];
    let (mut re, mut im) = (vec![0f32; JANELA], vec![0f32; JANELA]);
    let mut env = Vec::with_capacity(n_quadros);
    for q in 0..n_quadros {
        if q % 512 == 0 {
            if cancelar.load(Ordering::Relaxed) {
                return Vec::new();
            }
            progresso(q as f32 / n_quadros as f32);
        }
        let centro = (q * PASSO) as isize;
        for k in 0..JANELA {
            let idx = centro - (JANELA / 2) as isize + k as isize;
            re[k] = if idx >= 0 && (idx as usize) < amostras.len() { amostras[idx as usize] * hann[k] } else { 0.0 };
            im[k] = 0.0;
        }
        fft(&mut re, &mut im);
        for b in 0..bins {
            let mag = (re[b] * re[b] + im[b] * im[b]).sqrt();
            atual[b] = (1.0 + 100.0 * mag).ln();
        }
        let fluxo: f32 = if q == 0 { 0.0 } else { atual.iter().zip(&anterior).map(|(a, b)| (a - b).max(0.0)).sum::<f32>() / bins as f32 };
        env.push(fluxo);
        std::mem::swap(&mut anterior, &mut atual);
    }
    // tira a "maré" lenta (volume geral subindo) com uma média móvel de ~0,25 s
    let raio = 11usize;
    let mut acum = vec![0f64; env.len() + 1];
    for (i, v) in env.iter().enumerate() {
        acum[i + 1] = acum[i] + *v as f64;
    }
    let media: Vec<f32> = (0..env.len()).map(|i| {
        let (a, b) = (i.saturating_sub(raio), (i + raio + 1).min(env.len()));
        ((acum[b] - acum[a]) / (b - a) as f64) as f32
    }).collect();
    env.iter().zip(media).map(|(v, m)| (v - m).max(0.0)).collect()
}

/// BPM pela autocorrelação do envelope, preferindo valores perto de 120 (resolve metade/dobro).
pub fn estimar_bpm(env: &[f32], qps: f64) -> f64 {
    let lag_min = (60.0 * qps / BPM_MAX).floor().max(1.0) as usize;
    let lag_max = ((60.0 * qps / BPM_MIN).ceil() as usize).min(env.len().saturating_sub(1));
    if lag_max <= lag_min + 2 {
        return BPM_CENTRO;
    }
    let ac: Vec<f64> = (0..=lag_max + 1).map(|l| {
        if l >= env.len() {
            return 0.0;
        }
        env.iter().zip(&env[l..]).map(|(a, b)| *a as f64 * *b as f64).sum::<f64>() / (env.len() - l) as f64
    }).collect();
    let peso = |lag: f64| {
        let bpm = 60.0 * qps / lag;
        (-0.5 * (bpm / BPM_CENTRO).log2().powi(2)).exp()
    };
    let melhor = (lag_min..=lag_max).max_by(|a, b| (ac[*a] * peso(*a as f64)).total_cmp(&(ac[*b] * peso(*b as f64)))).unwrap_or(lag_min);
    // refinamento parabólico entre os vizinhos
    let mut lag = melhor as f64;
    if melhor > lag_min && melhor < lag_max {
        let (y0, y1, y2) = (ac[melhor - 1], ac[melhor], ac[melhor + 1]);
        let d = y0 - 2.0 * y1 + y2;
        if d.abs() > 1e-12 {
            lag += (0.5 * (y0 - y2) / d).clamp(-0.5, 0.5);
        }
    }
    60.0 * qps / lag
}

/// Picos do envelope (ataques): máximo local em ±3 quadros e acima da média + meio desvio.
pub fn picos(env: &[f32]) -> Vec<usize> {
    if env.is_empty() {
        return Vec::new();
    }
    let media = env.iter().map(|v| *v as f64).sum::<f64>() / env.len() as f64;
    let desvio = (env.iter().map(|v| (*v as f64 - media).powi(2)).sum::<f64>() / env.len() as f64).sqrt();
    let limiar = (media + 0.5 * desvio) as f32;
    let mut out: Vec<usize> = Vec::new();
    for i in 0..env.len() {
        let (a, b) = (i.saturating_sub(3), (i + 4).min(env.len()));
        if env[i] > limiar && env[a..b].iter().all(|v| *v <= env[i]) && out.last().is_none_or(|u| i - u > 3) {
            out.push(i);
        }
    }
    out
}

/// Batidas por programação dinâmica: cada quadro soma a força do ataque com a melhor batida
/// anterior a ~1 período de distância (penalizando desvios do período). Devolve quadros.
pub fn rastrear(env: &[f32], qps: f64, bpm: f64) -> Vec<usize> {
    let n = env.len();
    if n == 0 || bpm <= 0.0 {
        return Vec::new();
    }
    let periodo = 60.0 * qps / bpm;
    // suaviza o envelope com uma gaussiana estreita (largura ~ período/32)
    let raio = periodo.round() as isize;
    let janela: Vec<f64> = (-raio..=raio).map(|k| (-0.5 * (32.0 * k as f64 / periodo).powi(2)).exp()).collect();
    let mut local: Vec<f64> = (0..n as isize).map(|i| {
        janela.iter().enumerate().map(|(j, w)| {
            let idx = i + j as isize - raio;
            if idx >= 0 && (idx as usize) < n { w * env[idx as usize] as f64 } else { 0.0 }
        }).sum()
    }).collect();
    let desvio = (local.iter().map(|v| v * v).sum::<f64>() / n as f64).sqrt();
    if desvio <= 1e-12 {
        return Vec::new();
    }
    for v in &mut local {
        *v /= desvio;
    }
    let (de, ate) = ((periodo / 2.0).round().max(1.0) as usize, (2.0 * periodo).round() as usize);
    let mut soma = vec![0f64; n];
    let mut volta = vec![usize::MAX; n];
    let maximo = local.iter().cloned().fold(0.0, f64::max);
    let mut comecou = false;
    for i in 0..n {
        let mut melhor = f64::NEG_INFINITY;
        let mut de_onde = usize::MAX;
        if i >= de {
            for j in i.saturating_sub(ate)..=(i - de) {
                let pena = RIGIDEZ * ((i - j) as f64 / periodo).ln().powi(2);
                let v = soma[j] - pena;
                if v > melhor {
                    melhor = v;
                    de_onde = j;
                }
            }
        }
        // só começa a encadear depois do primeiro ataque de verdade
        if !comecou && local[i] > 0.01 * maximo {
            comecou = true;
        }
        if comecou && de_onde != usize::MAX && melhor > 0.0 {
            soma[i] = local[i] + melhor;
            volta[i] = de_onde;
        } else {
            soma[i] = local[i];
        }
    }
    // última batida: o último máximo local de `soma` acima da metade da mediana dos máximos
    let maximos: Vec<usize> = (1..n.saturating_sub(1)).filter(|&i| soma[i] > soma[i - 1] && soma[i] >= soma[i + 1]).collect();
    if maximos.is_empty() {
        return Vec::new();
    }
    let mut vals: Vec<f64> = maximos.iter().map(|&i| soma[i]).collect();
    vals.sort_by(|a, b| a.total_cmp(b));
    let mediana = vals[vals.len() / 2];
    let Some(&ultima) = maximos.iter().rev().find(|&&i| soma[i] >= 0.5 * mediana) else { return Vec::new() };
    let mut batidas = vec![ultima];
    let mut i = ultima;
    while volta[i] != usize::MAX {
        i = volta[i];
        batidas.push(i);
    }
    batidas.reverse();
    // tira batidas fracas nas pontas (silêncio antes/depois da música)
    let forca: Vec<f64> = batidas.iter().map(|&b| local[b]).collect();
    let rms = (forca.iter().map(|v| v * v).sum::<f64>() / forca.len() as f64).sqrt();
    let limiar = 0.3 * rms;
    let ini = forca.iter().position(|v| *v >= limiar).unwrap_or(0);
    let fim = forca.iter().rposition(|v| *v >= limiar).map_or(batidas.len(), |p| p + 1);
    batidas[ini..fim].to_vec()
}

/// Análise completa de amostras mono. `progresso` recebe 0..1.
pub fn analisar(amostras: &[f32], taxa: u32, progresso: &dyn Fn(f32), cancelar: &AtomicBool) -> Option<Resultado> {
    let env = envelope(amostras, &|p| progresso(p * 0.85), cancelar);
    if cancelar.load(Ordering::Relaxed) {
        return None;
    }
    let qps = quadros_por_seg(taxa);
    let bpm = estimar_bpm(&env, qps);
    progresso(0.9);
    let batidas = rastrear(&env, qps, bpm);
    let ataques = picos(&env);
    progresso(1.0);
    let seg = |q: &usize| *q as f64 / qps;
    Some(Resultado { bpm, batidas: batidas.iter().map(seg).collect(), ataques: ataques.iter().map(seg).collect() })
}

/// Só uma batida a cada `n` (1 = todas).
pub fn a_cada(batidas: &[f64], n: usize) -> Vec<f64> {
    batidas.iter().step_by(n.max(1)).copied().collect()
}

// ---------------------------------------------------------------- clipe e thread

/// Análise rodando numa thread, com progresso (0 a 1000) e cancelar.
pub struct Tarefa {
    pub clipe: ClipId,
    progresso: Arc<AtomicU32>,
    cancelar: Arc<AtomicBool>,
    rx: Receiver<Result<Resultado, String>>,
}

pub enum Estado {
    Andando(f32),
    Pronto(Result<Resultado, String>),
}

impl Tarefa {
    /// Começa a analisar o som do clipe (só o trecho que aparece na timeline). Os tempos do
    /// resultado ficam em segundos **da timeline** a partir do começo do clipe (já com a
    /// velocidade do clipe).
    pub fn comecar(s: &Session, clipe: ClipId, ctx: Option<egui::Context>) -> Result<Tarefa, String> {
        let q = s.active_sequence().ok_or("sem sequência aberta")?;
        let (_, it) = q.find_item(clipe).ok_or("clipe não encontrado")?;
        let src = s.source(it.item).ok_or("o arquivo do clipe não está disponível")?;
        let stream = it.audio_stream;
        let velocidade = if it.speed.abs() > 1e-6 { it.speed.abs() } else { 1.0 };
        let ini = (it.source_in.0 as f64 / TICKS_PER_SECOND as f64 * TAXA as f64).max(0.0) as i64;
        let total = (it.duration.0 as f64 / TICKS_PER_SECOND as f64 * velocidade * TAXA as f64) as usize;
        let progresso = Arc::new(AtomicU32::new(0));
        let cancelar = Arc::new(AtomicBool::new(false));
        let (tx, rx) = std::sync::mpsc::channel();
        let (p2, c2) = (progresso.clone(), cancelar.clone());
        std::thread::Builder::new()
            .name("oz-batidas".into())
            .spawn(move || {
                let marcar = |f: f32| {
                    p2.store((f.clamp(0.0, 1.0) * 1000.0) as u32, Ordering::Relaxed);
                    if let Some(c) = &ctx {
                        c.request_repaint();
                    }
                };
                // lê em blocos de 4 s, mistura os canais em mono
                let mut mono = Vec::with_capacity(total);
                let bloco = TAXA as usize * 4;
                let mut lido = 0usize;
                while lido < total {
                    if c2.load(Ordering::Relaxed) {
                        let _ = tx.send(Err("Cancelado.".into()));
                        return;
                    }
                    let n = bloco.min(total - lido);
                    let Ok(buf) = src.audio_stream(stream, ini + lido as i64, n, TAXA) else { break };
                    let canais = buf.channels.len().max(1) as f32;
                    let len = buf.channels.iter().map(Vec::len).max().unwrap_or(0);
                    if len == 0 {
                        break;
                    }
                    for k in 0..len {
                        mono.push(buf.channels.iter().map(|c| c.get(k).copied().unwrap_or(0.0)).sum::<f32>() / canais);
                    }
                    lido += n;
                    marcar(0.4 * lido as f32 / total.max(1) as f32);
                }
                if mono.is_empty() {
                    let _ = tx.send(Err("O clipe não tem som para analisar.".into()));
                    return;
                }
                let r = analisar(&mono, TAXA, &|f| marcar(0.4 + 0.6 * f), &c2).ok_or_else(|| "Cancelado.".to_string()).map(|mut r| {
                    for t in r.batidas.iter_mut().chain(r.ataques.iter_mut()) {
                        *t /= velocidade;
                    }
                    r
                });
                let _ = tx.send(r);
                if let Some(c) = &ctx {
                    c.request_repaint();
                }
            })
            .map_err(|e| e.to_string())?;
        Ok(Tarefa { clipe, progresso, cancelar, rx })
    }

    pub fn estado(&self) -> Estado {
        match self.rx.try_recv() {
            Ok(r) => Estado::Pronto(r),
            Err(TryRecvError::Empty) => Estado::Andando(self.progresso.load(Ordering::Relaxed) as f32 / 1000.0),
            Err(TryRecvError::Disconnected) => Estado::Pronto(Err("A análise parou sem resposta.".into())),
        }
    }

    pub fn cancelar(&self) {
        self.cancelar.store(true, Ordering::Relaxed);
    }
}

// ---------------------------------------------------------------- timeline

/// Instantes da timeline das batidas (segundos a partir do começo do clipe), cada um no quadro
/// mais perto e só os que caem dentro do clipe.
pub fn na_timeline(s: &Session, clipe: ClipId, batidas: &[f64]) -> Vec<Tick> {
    let Some(q) = s.active_sequence() else { return Vec::new() };
    let Some((_, it)) = q.find_item(clipe) else { return Vec::new() };
    let fr = q.settings.frame_rate;
    let mut v: Vec<Tick> = batidas
        .iter()
        .map(|b| fr.snap_nearest(Tick(it.start.0 + (b * TICKS_PER_SECOND as f64).round() as i64)))
        .filter(|t| t.0 >= it.start.0 && t.0 < it.end().0)
        .collect();
    v.dedup();
    v
}

/// Põe um marcador em cada instante (pula onde já tem um), num passo só do Ctrl+Z. Devolve
/// quantos foram criados.
pub fn marcar(s: &mut Session, instantes: &[Tick]) -> Result<usize, String> {
    let meio = s.active_sequence().map_or(0, |q| q.settings.frame_rate.frame_duration().0 / 2);
    let existentes: Vec<Tick> = crate::edicao::marcadores(s).into_iter().map(|(t, _)| t).collect();
    let novos: Vec<Tick> = instantes.iter().copied().filter(|t| !existentes.iter().any(|m| (m.0 - t.0).abs() <= meio)).collect();
    if novos.is_empty() {
        return Ok(0);
    }
    s.edit_group("Marcar batidas", |s| {
        for t in &novos {
            s.execute("markers.add", json!({"time": t.0}))?;
        }
        Ok(())
    })
    .map_err(|e| e.to_string())?;
    Ok(novos.len())
}

/// Corta o clipe em cada instante que cai dentro dele (com pelo menos um quadro de cada lado),
/// num passo só do Ctrl+Z. Os clipes ligados (som do vídeo) são cortados junto. Devolve quantos
/// cortes fez.
pub fn cortar(s: &mut Session, clipe: ClipId, instantes: &[Tick]) -> Result<usize, String> {
    let q = s.active_sequence().ok_or("sem sequência aberta")?;
    let quadro = q.settings.frame_rate.frame_duration().0;
    let (_, it) = q.find_item(clipe).ok_or("clipe não encontrado")?;
    let (ini, fim) = (it.start.0, it.end().0);
    let trilha = crate::edicao::trilha_do_clipe(s, clipe).ok_or("clipe não encontrado")?;
    let mut dentro: Vec<Tick> = instantes.iter().copied().filter(|t| t.0 >= ini + quadro && t.0 <= fim - quadro).collect();
    dentro.sort();
    dentro.dedup();
    if dentro.is_empty() {
        return Ok(0);
    }
    s.edit_group("Cortar na batida", |s| {
        for t in &dentro {
            // o pedaço que contém `t` agora (os cortes anteriores criam clipes novos)
            let alvo = s.active_sequence().and_then(|q| {
                crate::modelo::trilhas(&s.project, q).into_iter().find(|tr| tr.sigla == trilha).and_then(|tr| tr.clipes.into_iter().find(|c| c.inicio.0 < t.0 && c.fim.0 > t.0).map(|c| c.id))
            });
            if let Some(c) = alvo {
                s.execute("timeline.razor", json!({"time": t.0, "clip": c.0}))?;
            }
        }
        Ok(())
    })
    .map_err(|e| e.to_string())?;
    Ok(dentro.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Cliques curtos (ruído decaindo em 15 ms) a cada `60/bpm` s, mais ruído de fundo.
    fn cliques(bpm: f64, segundos: f64, ruido: f32, atraso: f64) -> (Vec<f32>, Vec<f64>) {
        let n = (segundos * TAXA as f64) as usize;
        let mut semente = 12345u32;
        let mut aleat = move || {
            semente = semente.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (semente >> 8) as f32 / (1u32 << 24) as f32 * 2.0 - 1.0
        };
        let mut v: Vec<f32> = (0..n).map(|_| aleat() * ruido).collect();
        let periodo = 60.0 / bpm;
        let mut tempos = Vec::new();
        let mut t = atraso;
        while t < segundos - 0.05 {
            tempos.push(t);
            let i0 = (t * TAXA as f64) as usize;
            for k in 0..(0.015 * TAXA as f64) as usize {
                if let Some(x) = v.get_mut(i0 + k) {
                    *x += aleat() * 0.8 * (-(k as f32) / 60.0).exp();
                }
            }
            t += periodo;
        }
        (v, tempos)
    }

    fn rodar(v: &[f32]) -> Resultado {
        analisar(v, TAXA, &|_| {}, &AtomicBool::new(false)).unwrap()
    }

    fn confere_batidas(r: &Resultado, tempos: &[f64]) {
        assert!(r.batidas.len() + 2 >= tempos.len(), "{} batidas para {} cliques", r.batidas.len(), tempos.len());
        for b in &r.batidas {
            let perto = tempos.iter().map(|t| (t - b).abs()).fold(f64::MAX, f64::min);
            assert!(perto < 0.05, "batida em {b:.3}s longe de um clique ({perto:.3}s)");
        }
    }

    #[test]
    fn fft_de_um_seno_cai_no_bin_certo() {
        let n = 64;
        let mut re: Vec<f32> = (0..n).map(|i| (2.0 * std::f32::consts::PI * 5.0 * i as f32 / n as f32).cos()).collect();
        let mut im = vec![0f32; n];
        fft(&mut re, &mut im);
        let mag: Vec<f32> = (0..n / 2).map(|k| (re[k] * re[k] + im[k] * im[k]).sqrt()).collect();
        let pico = mag.iter().enumerate().max_by(|a, b| a.1.total_cmp(b.1)).unwrap().0;
        assert_eq!(pico, 5);
        assert!((mag[5] - n as f32 / 2.0).abs() < 0.01);
    }

    #[test]
    fn cliques_a_120_bpm() {
        let (v, tempos) = cliques(120.0, 12.0, 0.0, 0.3);
        let r = rodar(&v);
        assert!((r.bpm - 120.0).abs() < 2.0, "bpm {}", r.bpm);
        confere_batidas(&r, &tempos);
        assert!(r.ataques.len() >= tempos.len() - 1, "ataques {}", r.ataques.len());
    }

    #[test]
    fn cliques_com_ruido() {
        let (v, tempos) = cliques(120.0, 12.0, 0.08, 0.1);
        let r = rodar(&v);
        assert!((r.bpm - 120.0).abs() < 3.0, "bpm {}", r.bpm);
        confere_batidas(&r, &tempos);
    }

    #[test]
    fn outros_andamentos() {
        for bpm in [90.0, 140.0] {
            let (v, tempos) = cliques(bpm, 14.0, 0.02, 0.2);
            let r = rodar(&v);
            assert!((r.bpm - bpm).abs() < 3.0, "esperado {bpm}, veio {}", r.bpm);
            confere_batidas(&r, &tempos);
        }
    }

    #[test]
    fn silencio_nao_inventa_batida() {
        let r = rodar(&vec![0.0; TAXA as usize * 4]);
        assert!(r.batidas.is_empty());
    }

    #[test]
    fn cancelar_para_a_analise() {
        let (v, _) = cliques(120.0, 6.0, 0.0, 0.0);
        assert!(analisar(&v, TAXA, &|_| {}, &AtomicBool::new(true)).is_none());
    }

    #[test]
    fn a_cada_n() {
        let b = [0.0, 0.5, 1.0, 1.5, 2.0];
        assert_eq!(a_cada(&b, 2), vec![0.0, 1.0, 2.0]);
        assert_eq!(a_cada(&b, 4), vec![0.0, 2.0]);
        assert_eq!(a_cada(&b, 1).len(), 5);
    }

    #[test]
    fn clipe_do_exemplo_analisa_marca_e_corta() {
        let mut s = oz_motor::nova_sessao();
        s.execute("file.openDemoProject", json!({})).unwrap();
        let q = s.active_sequence().unwrap();
        let musica = q.audio_tracks.iter().flat_map(|t| &t.items).next().expect("tem som").id;
        let tarefa = Tarefa::comecar(&s, musica, None).unwrap();
        let inicio = std::time::Instant::now();
        let r = loop {
            match tarefa.estado() {
                Estado::Pronto(r) => break r.unwrap(),
                Estado::Andando(p) => assert!((0.0..=1.0).contains(&p)),
            }
            assert!(inicio.elapsed().as_secs() < 60);
            std::thread::sleep(std::time::Duration::from_millis(20));
        };
        assert!(r.bpm >= BPM_MIN && r.bpm <= BPM_MAX, "bpm {}", r.bpm);
        // marcar: grade sintética de 0,5 s dentro do clipe (o exemplo pode não ter ritmo claro)
        let grade: Vec<f64> = (0..8).map(|k| 0.25 + k as f64 * 0.5).collect();
        let ts = na_timeline(&s, musica, &grade);
        assert!(!ts.is_empty());
        let undo0 = s.history.undo.len();
        let n = marcar(&mut s, &ts).unwrap();
        assert_eq!(n, ts.len());
        assert_eq!(s.history.undo.len(), undo0 + 1, "marcar é um passo só");
        assert_eq!(marcar(&mut s, &ts).unwrap(), 0, "não duplica");
        // cortar o primeiro clipe de vídeo nesses instantes
        let video = s.active_sequence().unwrap().video_tracks[0].items[0].clone();
        let dentro = ts.iter().filter(|t| t.0 > video.start.0 && t.0 < video.end().0).count();
        let undo1 = s.history.undo.len();
        let cortes = cortar(&mut s, video.id, &ts).unwrap();
        assert!(cortes >= dentro.saturating_sub(1) && cortes > 0, "{cortes} cortes, {dentro} dentro");
        assert_eq!(s.history.undo.len(), undo1 + 1, "cortar é um passo só");
        let pedacos = s.active_sequence().unwrap().video_tracks[0].items.iter().filter(|i| i.start.0 >= video.start.0 && i.end().0 <= video.end().0).count();
        assert_eq!(pedacos, cortes + 1);
        s.execute("edit.undo", json!({})).unwrap();
        let depois = s.active_sequence().unwrap().video_tracks[0].items.iter().filter(|i| i.start.0 >= video.start.0 && i.end().0 <= video.end().0).count();
        assert_eq!(depois, 1, "um Ctrl+Z desfaz todos os cortes");
    }
}
