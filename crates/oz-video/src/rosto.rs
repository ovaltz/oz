//! Crop 9:16 que segue o rosto: olha a sequência principal a cada meio segundo, acha o rosto de
//! quem aparece (SeetaFace, pelo `rustface`, no processador), suaviza o caminho e anima a janela
//! do formato para acompanhar. O detector não pode trocar de thread, então a análise anda aos
//! poucos, alguns quadros por vez, sem travar a tela.

use std::path::PathBuf;

use filmcraft_engine::Session;
use filmcraft_time::{TICKS_PER_SECOND, Tick};

/// O modelo (1,2 MB), baixado só quando a pessoa usa o "Seguir rosto" pela primeira vez.
const URL_MODELO: &str = "https://github.com/atomashpolskiy/rustface/raw/master/model/seeta_fd_frontal_v1.0.bin";
const SHA256_MODELO: &str = "c4619d066ed35e84d9a8e842860b0dff567aba0cbb139881075538761db3ff5d";
pub const MB_MODELO: f64 = 1.2;

/// Largura da imagem analisada (o rosto de quem fala continua com bem mais que 20 px).
const LARGURA_ANALISE: f32 = 480.0;

pub fn arquivo_modelo() -> PathBuf {
    crate::transcricao::pasta_modelos().join("rosto").join("seeta_fd_frontal_v1.0.bin")
}

pub fn modelo_baixado() -> bool {
    std::fs::metadata(arquivo_modelo()).is_ok_and(|m| m.len() > 1_000_000)
}

/// Baixa o modelo e confere o hash (bloqueia: chamar numa thread).
pub fn baixar_modelo() -> Result<(), String> {
    use sha2::Digest;
    let agente = crate::ia::agente_https();
    let mut r = agente.get(URL_MODELO).call().map_err(|e| format!("Não consegui baixar o detector de rosto: {e}"))?;
    if !r.status().is_success() {
        return Err(format!("Não consegui baixar o detector de rosto (código {}).", r.status().as_u16()));
    }
    let bytes = r.body_mut().with_config().limit(20 << 20).read_to_vec().map_err(|e| e.to_string())?;
    let hash: String = sha2::Sha256::digest(&bytes).iter().map(|b| format!("{b:02x}")).collect();
    if hash != SHA256_MODELO {
        return Err("O detector de rosto veio diferente do esperado; não foi instalado.".into());
    }
    let a = arquivo_modelo();
    if let Some(p) = a.parent() {
        std::fs::create_dir_all(p).map_err(|e| e.to_string())?;
    }
    let tmp = a.with_extension("baixando");
    std::fs::write(&tmp, &bytes).map_err(|e| e.to_string())?;
    std::fs::rename(tmp, a).map_err(|e| e.to_string())
}

/// Um rosto achado: centro e lado, em pixels da sequência.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rosto {
    pub centro: [f64; 2],
    pub lado: f64,
}

/// Qual rosto seguir: o maior, mas preferindo o que está perto do anterior (não pula de pessoa
/// a cada quadro quando há duas na cena).
pub fn escolher(rostos: &[Rosto], anterior: Option<[f64; 2]>, largura: f64) -> Option<Rosto> {
    rostos
        .iter()
        .copied()
        .max_by(|a, b| {
            let nota = |r: &Rosto| {
                let perto = anterior.map_or(1.0, |p| 1.0 / (1.0 + ((r.centro[0] - p[0]).powi(2) + (r.centro[1] - p[1]).powi(2)).sqrt() / largura * 4.0));
                r.lado * r.lado * perto
            };
            nota(a).total_cmp(&nota(b))
        })
}

/// O caminho final: buracos (sem rosto) seguram o último ponto, média móvel para tirar o
/// tremido e só os pontos que mudam de verdade (mais de 1,5% da largura) viram keyframe.
pub fn caminho(pontos: &[(Tick, Option<[f64; 2]>)], tamanho: (f64, f64)) -> Vec<(Tick, [f64; 2])> {
    let primeiro = pontos.iter().find_map(|(_, p)| *p).unwrap_or([tamanho.0 / 2.0, tamanho.1 / 2.0]);
    let mut ultimo = primeiro;
    let cheios: Vec<(Tick, [f64; 2])> = pontos
        .iter()
        .map(|(t, p)| {
            if let Some(p) = p {
                ultimo = *p;
            }
            (*t, ultimo)
        })
        .collect();
    let n = cheios.len();
    let suave: Vec<(Tick, [f64; 2])> = (0..n)
        .map(|i| {
            let (a, b) = (i.saturating_sub(2), (i + 2).min(n.saturating_sub(1)));
            let janela = &cheios[a..=b];
            let m = janela.iter().fold([0.0, 0.0], |s, (_, p)| [s[0] + p[0], s[1] + p[1]]);
            (cheios[i].0, [m[0] / janela.len() as f64, m[1] / janela.len() as f64])
        })
        .collect();
    let limiar = tamanho.0 * 0.015;
    let mut fora: Vec<(Tick, [f64; 2])> = Vec::new();
    for (k, (t, p)) in suave.iter().enumerate() {
        let longe = fora.last().is_none_or(|(_, q)| (p[0] - q[0]).abs() > limiar || (p[1] - q[1]).abs() > limiar);
        if longe || k + 1 == n {
            fora.push((*t, *p));
        }
    }
    fora
}

/// A análise em andamento.
pub struct Seguidor {
    detector: Box<dyn rustface::Detector>,
    tempos: Vec<Tick>,
    pontos: Vec<(Tick, Option<[f64; 2]>)>,
    tamanho: (f64, f64),
}

impl Seguidor {
    /// Prepara a análise da sequência aberta de `de` até `ate`, um quadro a cada `passo` s.
    pub fn novo(s: &Session, de: Tick, ate: Tick, passo: f64) -> Result<Self, String> {
        let q = s.active_sequence().ok_or("sem sequência aberta")?;
        let tamanho = (f64::from(q.settings.width), f64::from(q.settings.height));
        let caminho = arquivo_modelo();
        let mut detector = rustface::create_detector(&caminho.to_string_lossy()).map_err(|e| format!("Não consegui abrir o detector de rosto: {e}"))?;
        detector.set_min_face_size(20);
        detector.set_score_thresh(2.0);
        detector.set_pyramid_scale_factor(0.8);
        detector.set_slide_window_step(4, 4);
        let p = (passo * TICKS_PER_SECOND as f64) as i64;
        let tempos = (0..).map(|k| Tick(de.0 + k * p)).take_while(|t| *t < ate).collect();
        Ok(Seguidor { detector, tempos, pontos: Vec::new(), tamanho })
    }

    pub fn fracao(&self) -> f32 {
        self.pontos.len() as f32 / self.tempos.len().max(1) as f32
    }

    pub fn terminou(&self) -> bool {
        self.pontos.len() >= self.tempos.len()
    }

    /// Analisa até `n` quadros. Devolve `true` quando terminou.
    pub fn andar(&mut self, s: &Session, n: usize) -> bool {
        for _ in 0..n {
            let Some(t) = self.tempos.get(self.pontos.len()).copied() else { return true };
            let rostos = self.rostos_em(s, t);
            let anterior = self.pontos.iter().rev().find_map(|(_, p)| *p);
            let p = escolher(&rostos, anterior, self.tamanho.0).map(|r| r.centro);
            self.pontos.push((t, p));
        }
        self.terminou()
    }

    /// Os rostos do quadro `t` da sequência aberta, em pixels da sequência.
    pub fn rostos_em(&mut self, s: &Session, t: Tick) -> Vec<Rosto> {
        let escala = (LARGURA_ANALISE / self.tamanho.0 as f32).min(1.0);
        let Ok((img, _)) = s.try_render_program_with_offline_at(escala, t) else { return Vec::new() };
        let cinza: Vec<u8> = img.px.chunks(4).map(|c| ((0.299 * c[0] + 0.587 * c[1] + 0.114 * c[2]).clamp(0.0, 1.0) * 255.0) as u8).collect();
        if img.w < 24 || img.h < 24 {
            return Vec::new();
        }
        let k = self.tamanho.0 / img.w as f64;
        self.detector
            .detect(&rustface::ImageData::new(&cinza, img.w as u32, img.h as u32))
            .iter()
            .map(|f| {
                let b = f.bbox();
                Rosto { centro: [(f64::from(b.x()) + f64::from(b.width()) / 2.0) * k, (f64::from(b.y()) + f64::from(b.height()) / 2.0) * k], lado: f64::from(b.width()) * k }
            })
            .collect()
    }

    /// O caminho do rosto pronto para virar keyframes.
    pub fn resultado(&self) -> Vec<(Tick, [f64; 2])> {
        caminho(&self.pontos, self.tamanho)
    }

    /// Quantos quadros tiveram rosto.
    pub fn com_rosto(&self) -> usize {
        self.pontos.iter().filter(|(_, p)| p.is_some()).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::regua::tick;

    #[test]
    fn escolhe_o_maior_e_prefere_o_de_perto() {
        let a = Rosto { centro: [300.0, 400.0], lado: 120.0 };
        let b = Rosto { centro: [1500.0, 400.0], lado: 140.0 };
        assert_eq!(escolher(&[a, b], None, 1920.0), Some(b), "sem anterior: o maior");
        assert_eq!(escolher(&[a, b], Some([320.0, 400.0]), 1920.0), Some(a), "com anterior perto de A: fica em A");
        assert_eq!(escolher(&[], None, 1920.0), None);
    }

    #[test]
    fn caminho_segura_buracos_suaviza_e_economiza_keyframes() {
        let pts: Vec<(Tick, Option<[f64; 2]>)> = (0..20)
            .map(|k| {
                let t = tick(k as f64 * 0.5);
                // parado em 500 até 4 s, some 1 s, depois em 1400
                let p = match k {
                    0..=7 => Some([500.0 + if k % 2 == 0 { 3.0 } else { -3.0 }, 540.0]),
                    8..=9 => None,
                    _ => Some([1400.0, 540.0]),
                };
                (t, p)
            })
            .collect();
        let c = caminho(&pts, (1920.0, 1080.0));
        assert!(c.len() < 12, "parado não gera keyframe a cada quadro: {}", c.len());
        assert!((c[0].1[0] - 500.0).abs() < 5.0, "tremido de 3 px some");
        assert!((c.last().unwrap().1[0] - 1400.0).abs() < 1.0, "chega no fim");
        assert!(c.windows(2).all(|w| w[0].0 < w[1].0));
        // sem nenhum rosto: fica no meio
        let vazio = caminho(&[(Tick::ZERO, None), (tick(1.0), None)], (1920.0, 1080.0));
        assert_eq!(vazio[0].1, [960.0, 540.0]);
    }

    /// Baixa o detector de novo (rede) e confere o hash.
    #[test]
    #[ignore]
    fn baixa_o_detector_e_confere() {
        baixar_modelo().unwrap();
        assert!(modelo_baixado());
    }

    /// Com o modelo baixado e um vídeo de rosto andando (`OZ_ROSTO_MP4`): a janela 9:16 segue.
    #[test]
    #[ignore]
    fn segue_um_rosto_que_atravessa_a_tela() {
        use serde_json::json;
        let mp4 = std::env::var("OZ_ROSTO_MP4").expect("OZ_ROSTO_MP4");
        let mut s = oz_motor::nova_sessao();
        s.execute("file.newSequence", json!({"name": "Rosto", "width": 1920, "height": 1080, "fps": 30, "video": 1, "audio": 1})).unwrap();
        let principal = s.state.active_sequence.unwrap();
        crate::edicao::importar(&mut s, &mp4, Tick::ZERO).unwrap();
        let v = crate::formatos::criar(&mut s, principal, crate::projeto::Formato::Vertical).unwrap();
        let mut seg = Seguidor::novo(&s, Tick::ZERO, tick(6.0), 0.5).unwrap();
        while !seg.andar(&s, 3) {}
        eprintln!("COM ROSTO: {}/{}", seg.com_rosto(), seg.tempos.len());
        assert!(seg.com_rosto() >= 10, "achou o rosto na maioria dos quadros");
        let c = seg.resultado();
        let n = crate::formatos::seguir_caminho(&mut s, v, &c).unwrap();
        assert!(n >= 3, "{n} keyframes");
        let centro = |s: &Session, t: f64| {
            let [x0, _, x1, _] = crate::formatos::janela(s, v, tick(t)).unwrap();
            (x0 + x1) / 2.0
        };
        let (a, b) = (centro(&s, 0.5), centro(&s, 5.5));
        eprintln!("JANELA: {a:.0} -> {b:.0}");
        assert!(b - a > 600.0, "a janela foi da esquerda para a direita junto com o rosto: {a} -> {b}");
    }
}
