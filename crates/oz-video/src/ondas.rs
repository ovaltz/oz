//! Onda de áudio de cada arquivo, para desenhar dentro dos clipes de áudio da timeline. Os picos
//! são lidos uma vez por arquivo (e por trilha de som dele), numa thread, e guardados; a tela pede
//! e desenha o que já chegou.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use filmcraft_engine::Session;
use filmcraft_project::ItemId;

/// Amostras por segundo lidas para a onda.
const TAXA: u32 = 48_000;
/// Amostras por ponto da onda (48 000 / 256 = 187,5 pontos por segundo).
const POR_PONTO: usize = 256;
pub const PONTOS_POR_SEG: f64 = TAXA as f64 / POR_PONTO as f64;

type Chave = (ItemId, usize);

#[derive(Default)]
pub struct Ondas {
    prontas: Arc<Mutex<HashMap<Chave, Arc<Vec<f32>>>>>,
    pedidas: Arc<Mutex<Vec<Chave>>>,
}

impl Ondas {
    /// Picos (0 a 1) da trilha de som `stream` do item; `None` enquanto calcula (já fica pedida, e
    /// a tela é redesenhada quando chega).
    pub fn pedir(&self, s: &Session, item: ItemId, stream: usize, ctx: &egui::Context) -> Option<Arc<Vec<f32>>> {
        let chave = (item, stream);
        if let Some(p) = self.prontas.lock().unwrap_or_else(|e| e.into_inner()).get(&chave) {
            return Some(p.clone());
        }
        let src = s.source(item)?;
        {
            let mut pedidas = self.pedidas.lock().unwrap_or_else(|e| e.into_inner());
            if pedidas.contains(&chave) {
                return None;
            }
            pedidas.push(chave);
        }
        let (prontas, pedidas, ctx) = (self.prontas.clone(), self.pedidas.clone(), ctx.clone());
        std::thread::spawn(move || {
            let picos = picos(&*src, stream);
            prontas.lock().unwrap_or_else(|e| e.into_inner()).insert(chave, Arc::new(picos));
            pedidas.lock().unwrap_or_else(|e| e.into_inner()).retain(|c| *c != chave);
            ctx.request_repaint();
        });
        None
    }

    /// Esquece tudo (outro projeto aberto: os ids dos itens mudam).
    pub fn limpar(&self) {
        self.prontas.lock().unwrap_or_else(|e| e.into_inner()).clear();
    }
}

/// Pico de cada pedaço de [`POR_PONTO`] amostras, do maior canal.
pub fn picos(src: &dyn filmcraft_media::MediaSource, stream: usize) -> Vec<f32> {
    let total = src.info().duration.to_units_floor(i64::from(TAXA)).max(0) as usize;
    let mut out = Vec::with_capacity(total / POR_PONTO + 1);
    let bloco = TAXA as usize * 4;
    let mut ini = 0usize;
    while ini < total {
        let n = bloco.min(total - ini);
        let Ok(buf) = src.audio_stream(stream, ini as i64, n, TAXA) else { break };
        let len = buf.channels.iter().map(Vec::len).max().unwrap_or(0);
        for a in (0..len).step_by(POR_PONTO) {
            let b = (a + POR_PONTO).min(len);
            let pico = buf.channels.iter().flat_map(|c| c.get(a..b.min(c.len())).unwrap_or(&[])).fold(0f32, |m, v| m.max(v.abs()));
            out.push(pico.min(1.0));
        }
        ini += n;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn onda_do_audio_do_exemplo_chega_pela_thread() {
        let mut s = oz_motor::nova_sessao();
        s.execute("file.openDemoProject", serde_json::json!({})).unwrap();
        let seq = s.active_sequence().unwrap();
        let clipe = seq.audio_tracks.iter().flat_map(|t| &t.items).next().expect("o exemplo tem som");
        let (item, stream) = (clipe.item, clipe.audio_stream);
        let ondas = Ondas::default();
        let ctx = egui::Context::default();
        assert!(ondas.pedir(&s, item, stream, &ctx).is_none(), "primeiro pedido calcula fora");
        let inicio = std::time::Instant::now();
        let picos = loop {
            if let Some(p) = ondas.pedir(&s, item, stream, &ctx) {
                break p;
            }
            assert!(inicio.elapsed().as_secs() < 30);
            std::thread::sleep(std::time::Duration::from_millis(20));
        };
        let dur = s.source(item).unwrap().info().duration;
        let esperado = (filmcraft_time::Tick(dur.0).0 as f64 / filmcraft_time::TICKS_PER_SECOND as f64 * PONTOS_POR_SEG) as usize;
        assert!(picos.len().abs_diff(esperado) <= 2, "{} pontos, esperado {esperado}", picos.len());
        assert!(picos.iter().any(|v| *v > 0.01), "tem som");
    }
}
