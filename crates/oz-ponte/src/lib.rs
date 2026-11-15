//! Ponte entre os dois motores do OZ Vídeo.
//!
//! Um **motion** é uma composição do EffectCraft (camadas, keyframes, máscaras…).
//! Na timeline do FilmCraft ele entra como um clipe comum: esta crate faz a
//! composição se apresentar como uma fonte de mídia (`MediaSource`) do FilmCraft,
//! com transparência, desenhando cada quadro na hora em que a timeline pede.
//!
//! O motion fica salvo num arquivo `.ozmotion`:
//!
//! ```json
//! { "ozMotion": 1, "comp": 7, "projeto": { ...projeto do EffectCraft... } }
//! ```
//!
//! Os dois motores contam o tempo na mesma unidade (254.016.000.000 ticks por
//! segundo), então a conversão de tempo é direta.
#![recursion_limit = "256"]

pub mod adaptar;
pub mod amostra;
pub mod animador_texto;
pub mod after;
pub mod barras;
pub mod camadas;
pub mod criar;
pub mod curva;
pub mod efeitos;
pub mod estilos_texto;
pub mod formas;
pub mod legendas;
pub mod mascaras;
pub mod extras_motion;
pub mod mola;
pub mod propriedades;
pub mod rascunho;
pub mod redimensionar;
pub mod roteiro_motion;
pub mod selecao;
pub mod timeline_motion;

use std::sync::Arc;

use effectcraft_project::{ItemId as EcItemId, Project as EcProject};
use filmcraft_frame::{AudioBuffer, VideoFrame};
use filmcraft_media::{FrameRequest, MediaError, MediaInfo, MediaKind, MediaSource, Result, SharedSource, VideoStreamInfo};
use filmcraft_time::{FrameRate, Tick};

/// Extensão dos arquivos de motion.
pub const EXTENSAO: &str = "ozmotion";
/// Versão do formato `.ozmotion`.
pub const VERSAO_FORMATO: u64 = 1;

/// Um motion pronto para a timeline: o projeto do EffectCraft e qual composição dele é o motion.
pub struct FonteMotion {
    projeto: Arc<EcProject>,
    comp: EcItemId,
    info: MediaInfo,
    /// Cópia para a prévia em rascunho (feita na primeira vez que é pedida).
    rascunho: std::sync::OnceLock<EcProject>,
}

impl FonteMotion {
    pub fn new(nome: &str, projeto: Arc<EcProject>, comp: EcItemId) -> Result<Self> {
        let c = projeto.comp(comp).ok_or_else(|| MediaError::Decode(format!("o motion não tem a composição {}", comp.0)))?;
        let info = MediaInfo {
            name: nome.to_string(),
            kind: MediaKind::Movie,
            duration: Tick(c.duration.0),
            video: Some(VideoStreamInfo {
                width: c.width,
                height: c.height,
                frame_rate: FrameRate::new(c.frame_rate.num, c.frame_rate.den),
                par: (1, 1),
                codec: "OZ Motion".into(),
                pixel_format: "RGBA 32-bit float".into(),
                color: filmcraft_color::ColorInfo::SRGB_FULL,
                has_alpha: true,
                bitrate: None,
                hdr: None,
            }),
            audio_streams: Vec::new(),
            container: "OZ Motion".into(),
            start_timecode: None,
            file_size: None,
        };
        Ok(Self { projeto, comp, info, rascunho: std::sync::OnceLock::new() })
    }

    /// O projeto do EffectCraft que guarda o motion.
    pub fn projeto(&self) -> &EcProject {
        &self.projeto
    }

    /// A composição do projeto que é o motion.
    pub fn comp(&self) -> EcItemId {
        self.comp
    }

    /// Lê um arquivo `.ozmotion`.
    pub fn from_bytes(nome: &str, bytes: &[u8]) -> Result<Self> {
        let (projeto, comp) = ler_arquivo(bytes)?;
        Self::new(nome, Arc::new(projeto), comp)
    }

    /// Desenha o quadro do tempo `t` (tempo do motion, 0 = começo do clipe) já no formato do FilmCraft.
    /// No modo rascunho da prévia ([`rascunho::ativo`]) sai sem desfoque de movimento e sem os
    /// efeitos pesados; exportando, sempre completo.
    pub fn quadro(&self, t: Tick, escala: f32) -> VideoFrame {
        self.quadro_com(t, escala, rascunho::ativo())
    }

    /// Como [`quadro`](Self::quadro), escolhendo se é rascunho.
    pub fn quadro_com(&self, t: Tick, escala: f32, rascunho: bool) -> VideoFrame {
        let escala = f64::from(escala.clamp(0.05, 1.0));
        let projeto: &EcProject = if rascunho { self.rascunho.get_or_init(|| rascunho::versao_rascunho(&self.projeto)) } else { &self.projeto };
        let img = effectcraft_render::render_frame(projeto, self.comp, effectcraft_time::Tick(t.0), escala);
        let mut dados = Vec::with_capacity(img.data.len() * 4);
        for px in &img.data {
            dados.extend_from_slice(&para_linear_premultiplicado(*px));
        }
        let mut f = VideoFrame::rgba_f32(img.width, img.height, dados);
        f.pts = t;
        f
    }
}

impl MediaSource for FonteMotion {
    fn info(&self) -> &MediaInfo {
        &self.info
    }

    fn video_frame(&self, req: FrameRequest) -> Result<Arc<VideoFrame>> {
        Ok(Arc::new(self.quadro(req.time, req.scale)))
    }

    fn audio(&self, _start: i64, _frames: usize, _sample_rate: u32) -> Result<AudioBuffer> {
        Err(MediaError::NoStream("audio"))
    }
}

/// O EffectCraft entrega RGBA pré-multiplicado com as cores em sRGB (o espaço de trabalho
/// padrão dele não é linear). O compositor do FilmCraft trabalha em RGBA pré-multiplicado
/// **linear**. Então: tira a pré-multiplicação, converte cada cor de sRGB para linear e
/// pré-multiplica de novo.
pub fn para_linear_premultiplicado([r, g, b, a]: [f32; 4]) -> [f32; 4] {
    if a <= 0.0 {
        return [0.0; 4];
    }
    let a = a.min(1.0);
    let lin = |c: f32| filmcraft_color::srgb_to_linear((c / a).clamp(0.0, 1.0)) * a;
    [lin(r), lin(g), lin(b), a]
}

/// Lê o conteúdo de um `.ozmotion`: o projeto do EffectCraft e o id da composição.
pub fn ler_arquivo(bytes: &[u8]) -> Result<(EcProject, EcItemId)> {
    let erro = |m: String| MediaError::Decode(format!("arquivo de motion inválido: {m}"));
    let v: serde_json::Value = serde_json::from_slice(bytes).map_err(|e| erro(e.to_string()))?;
    let versao = v["ozMotion"].as_u64().ok_or_else(|| erro("falta \"ozMotion\"".into()))?;
    if versao > VERSAO_FORMATO {
        return Err(erro(format!("versão {versao} é mais nova que este OZ Vídeo")));
    }
    let comp = v["comp"].as_u64().map(EcItemId).ok_or_else(|| erro("falta \"comp\"".into()))?;
    let projeto = EcProject::from_json(&v["projeto"].to_string()).map_err(|e| erro(e.to_string()))?;
    if projeto.comp(comp).is_none() {
        return Err(erro(format!("a composição {} não existe no projeto", comp.0)));
    }
    Ok((projeto, comp))
}

/// Monta o conteúdo de um `.ozmotion`.
pub fn escrever_arquivo(projeto: &EcProject, comp: EcItemId) -> String {
    escrever_arquivo_com(projeto, comp, None)
}

/// `.ozmotion` com dados extras do OZ Vídeo (por exemplo, as palavras e o estilo de uma legenda,
/// para refazer com outro preset). Campos extras são opcionais: quem não conhece, ignora.
pub fn escrever_arquivo_com(projeto: &EcProject, comp: EcItemId, extras: Option<serde_json::Value>) -> String {
    let projeto: serde_json::Value = serde_json::from_str(&projeto.to_json_compact()).unwrap_or_default();
    let mut v = serde_json::json!({ "ozMotion": VERSAO_FORMATO, "comp": comp.0, "projeto": projeto });
    if let Some(e) = extras {
        v["oz"] = e;
    }
    v.to_string()
}

/// Os dados extras de um `.ozmotion` (`None` se não houver).
pub fn ler_extras(bytes: &[u8]) -> Option<serde_json::Value> {
    let v: serde_json::Value = serde_json::from_slice(bytes).ok()?;
    let e = v.get("oz")?.clone();
    (!e.is_null()).then_some(e)
}

/// Abridor para registrar no FilmCraft (`MediaPool::register_opener`): reconhece os arquivos
/// `.ozmotion` e devolve a fonte; para qualquer outro arquivo responde "não é comigo".
pub fn abridor(nome: &str, bytes: Arc<[u8]>) -> Option<Result<SharedSource>> {
    let e_motion = nome.rsplit('.').next().is_some_and(|ext| ext.eq_ignore_ascii_case(EXTENSAO));
    if !e_motion {
        return None;
    }
    Some(FonteMotion::from_bytes(nome, &bytes).map(|f| Arc::new(f) as SharedSource))
}

#[cfg(test)]
mod tests;
