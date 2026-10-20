//! Som no play. Uma thread por reprodução: ela abre a saída de som (cpal/WASAPI), mixa a
//! sequência um pouco à frente com a mesma mixagem da exportação do FilmCraft e entrega para a
//! placa de som. "Parar" sinaliza e ESPERA a thread soltar o dispositivo (join): abrir o mesmo
//! dispositivo duas vezes ao mesmo tempo já derrubou outro app da suíte.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

use filmcraft_engine::Session;
use filmcraft_time::{TICKS_PER_SECOND, Tick};

/// O que a thread precisa para mixar sozinha: uma cópia do projeto e o acesso às mídias.
pub struct FonteSom {
    projeto: Arc<filmcraft_project::Project>,
    seq: filmcraft_project::ItemId,
    provedor: filmcraft_engine::media_pool::PoolProvider,
    pub taxa: u32,
}

impl FonteSom {
    pub fn da_sessao(s: &Session) -> Option<Self> {
        let seq = s.state.active_sequence?;
        let taxa = s.project.sequence(seq)?.settings.sample_rate.max(8000);
        Some(Self { projeto: s.project.clone(), seq, provedor: s.media.provider(s.project.clone(), s.services.clone()), taxa })
    }

    /// `quadros` amostras estéreo a partir da amostra `inicio` (na taxa da sequência), intercaladas
    /// (esquerda, direita, esquerda…).
    pub fn mixar(&self, inicio: i64, quadros: usize) -> Vec<f32> {
        let Some(seq) = self.projeto.sequence(self.seq) else { return vec![0.0; quadros * 2] };
        let buf = filmcraft_engine::render::audio::mix_sequence(&self.projeto, seq, inicio, quadros, &self.provedor);
        let (e, d) = (buf.channels.first(), buf.channels.get(1).or(buf.channels.first()));
        let mut out = Vec::with_capacity(quadros * 2);
        for i in 0..quadros {
            out.push(e.and_then(|c| c.get(i)).copied().unwrap_or(0.0));
            out.push(d.and_then(|c| c.get(i)).copied().unwrap_or(0.0));
        }
        out
    }
}

/// Amostra da sequência que corresponde a um instante.
pub fn amostra(t: Tick, taxa: u32) -> i64 {
    (t.0 as i128 * i128::from(taxa) / i128::from(TICKS_PER_SECOND)) as i64
}

/// Converte áudio estéreo intercalado de uma frequência para outra (interpolação linear).
pub fn converter(estereo: &[f32], de: u32, para: u32) -> Vec<f32> {
    if de == para || estereo.len() < 4 {
        return estereo.to_vec();
    }
    let n = estereo.len() / 2;
    let m = ((n as u64 * u64::from(para)) / u64::from(de)).max(1) as usize;
    let mut out = Vec::with_capacity(m * 2);
    for j in 0..m {
        let pos = j as f64 * f64::from(de) / f64::from(para);
        let i = (pos.floor() as usize).min(n - 1);
        let k = (i + 1).min(n - 1);
        let f = (pos - i as f64) as f32;
        for c in 0..2 {
            out.push(estereo[i * 2 + c] * (1.0 - f) + estereo[k * 2 + c] * f);
        }
    }
    out
}

/// Uma reprodução tocando. Soltar (`drop`) para: sinaliza e espera a thread terminar.
pub struct Reproducao {
    parar: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Reproducao {
    pub fn iniciar(fonte: FonteSom, inicio: Tick) -> Result<Self, String> {
        let parar = Arc::new(AtomicBool::new(false));
        let p = parar.clone();
        let (pronto_tx, pronto_rx) = std::sync::mpsc::channel::<Result<(), String>>();
        let thread = std::thread::Builder::new()
            .name("oz-video-som".into())
            .spawn(move || tocar(fonte, inicio, p, pronto_tx))
            .map_err(|e| e.to_string())?;
        // espera a saída de som abrir (ou falhar) antes de devolver
        match pronto_rx.recv_timeout(std::time::Duration::from_secs(5)) {
            Ok(Ok(())) => Ok(Self { parar, thread: Some(thread) }),
            Ok(Err(e)) => {
                let _ = thread.join();
                Err(e)
            }
            Err(_) => {
                parar.store(true, Ordering::Relaxed);
                let _ = thread.join();
                Err("a saída de som não respondeu".into())
            }
        }
    }
}

impl Drop for Reproducao {
    fn drop(&mut self) {
        self.parar.store(true, Ordering::Relaxed);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

/// Fila de som estéreo intercalado, dividida entre a thread e o callback da placa de som.
type Fila = Arc<Mutex<VecDeque<f32>>>;

/// Corpo da thread: abre a saída, mantém ~0,3 s mixado à frente, fecha ao parar.
fn tocar(fonte: FonteSom, inicio: Tick, parar: Arc<AtomicBool>, pronto: std::sync::mpsc::Sender<Result<(), String>>) {
    use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
    let abrir = || -> Result<(cpal::Stream, u32, Fila), String> {
        let host = cpal::default_host();
        let dispositivo = host.default_output_device().ok_or("nenhuma saída de som")?;
        let config = dispositivo.default_output_config().map_err(|e| e.to_string())?;
        let taxa = config.sample_rate().0;
        let canais = usize::from(config.channels()).max(1);
        let fila: Fila = Arc::new(Mutex::new(VecDeque::new()));
        let f = fila.clone();
        let erro = |e: cpal::StreamError| eprintln!("som: {e}");
        let stream = match config.sample_format() {
            cpal::SampleFormat::F32 => dispositivo.build_output_stream(
                &config.config(),
                move |saida: &mut [f32], _| preencher(saida, canais, &f, |v| v),
                erro,
                None,
            ),
            cpal::SampleFormat::I16 => dispositivo.build_output_stream(
                &config.config(),
                move |saida: &mut [i16], _| preencher(saida, canais, &f, |v| (v.clamp(-1.0, 1.0) * 32767.0) as i16),
                erro,
                None,
            ),
            outro => return Err(format!("formato de som não suportado: {outro:?}")),
        }
        .map_err(|e| e.to_string())?;
        stream.play().map_err(|e| e.to_string())?;
        Ok((stream, taxa, fila))
    };
    let (stream, taxa_saida, fila) = match abrir() {
        Ok(x) => {
            let _ = pronto.send(Ok(()));
            x
        }
        Err(e) => {
            let _ = pronto.send(Err(e));
            return;
        }
    };
    let bloco = (fonte.taxa / 20) as usize; // 50 ms por vez
    let alvo = (taxa_saida as usize * 2) * 3 / 10; // 0,3 s à frente (estéreo)
    let mut posicao = amostra(inicio, fonte.taxa);
    while !parar.load(Ordering::Relaxed) {
        let falta = fila.lock().map(|f| f.len() < alvo).unwrap_or(false);
        if falta {
            let mix = converter(&fonte.mixar(posicao, bloco), fonte.taxa, taxa_saida);
            posicao += bloco as i64;
            if let Ok(mut f) = fila.lock() {
                f.extend(mix);
            }
        } else {
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
    }
    drop(stream);
}

/// Callback da placa de som: tira da fila (estéreo) e espalha nos canais do dispositivo.
fn preencher<T: Copy>(saida: &mut [T], canais: usize, fila: &Mutex<VecDeque<f32>>, conv: impl Fn(f32) -> T) {
    let Ok(mut f) = fila.try_lock() else {
        saida.iter_mut().for_each(|s| *s = conv(0.0));
        return;
    };
    for quadro in saida.chunks_mut(canais) {
        let (e, d) = (f.pop_front().unwrap_or(0.0), f.pop_front().unwrap_or(0.0));
        for (c, s) in quadro.iter_mut().enumerate() {
            *s = conv(match c {
                0 => e,
                1 => d,
                _ => 0.0,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn mixa_a_trilha_sonora_da_demo() {
        let mut s = oz_motor::nova_sessao();
        s.execute("file.openDemoProject", json!({})).unwrap();
        let f = FonteSom::da_sessao(&s).unwrap();
        let mix = f.mixar(amostra(crate::regua::tick(6.0), f.taxa), 4800);
        assert_eq!(mix.len(), 9600, "estéreo intercalado");
        assert!(mix.iter().any(|v| v.abs() > 0.001), "tem som");
    }

    #[test]
    fn converte_frequencia_mantendo_a_duracao() {
        let um_segundo: Vec<f32> = (0..48_000).flat_map(|i| [i as f32, -(i as f32)]).collect();
        let c = converter(&um_segundo, 48_000, 44_100);
        assert_eq!(c.len(), 44_100 * 2);
        assert_eq!(converter(&um_segundo, 48_000, 48_000).len(), um_segundo.len());
        // o meio continua no meio
        assert!((c[44_100] - 24_000.0).abs() < 2.0, "{}", c[44_100]);
    }

    #[test]
    fn amostra_do_instante() {
        assert_eq!(amostra(crate::regua::tick(2.0), 48_000), 96_000);
    }

    #[test]
    fn preencher_espalha_estereo_nos_canais() {
        let fila = Mutex::new(VecDeque::from(vec![0.5, -0.5, 0.25, -0.25]));
        let mut saida = [9.0f32; 8]; // 2 quadros de 4 canais
        preencher(&mut saida, 4, &fila, |v| v);
        assert_eq!(saida, [0.5, -0.5, 0.0, 0.0, 0.25, -0.25, 0.0, 0.0]);
        let mut mais = [9.0f32; 4];
        preencher(&mut mais, 2, &fila, |v| v);
        assert_eq!(mais, [0.0; 4], "fila vazia toca silêncio");
    }
}

/// Teste na placa de som de verdade (toca ~1,5 s). Não roda no `cargo test` normal:
/// `cargo test -p oz-video placa_de_som -- --ignored`.
#[cfg(test)]
mod placa {
    use super::*;
    use serde_json::json;

    #[test]
    #[ignore = "toca som na placa de verdade"]
    fn placa_de_som_abre_para_e_reabre_rapido_sem_travar() {
        let mut s = oz_motor::nova_sessao();
        s.execute("file.openDemoProject", json!({})).unwrap();
        for i in 0..3 {
            let inicio = std::time::Instant::now();
            let r = Reproducao::iniciar(FonteSom::da_sessao(&s).unwrap(), crate::regua::tick(6.0)).expect("abre a saída de som");
            std::thread::sleep(std::time::Duration::from_millis(400));
            drop(r);
            eprintln!("rodada {i}: abriu, tocou e fechou em {:?}", inicio.elapsed());
        }
    }
}
