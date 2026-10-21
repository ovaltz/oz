//! O que a timeline principal desenha, tirado da sequência do FilmCraft.
//! Sem interface: só a lista de trilhas e clipes, para poder ser testada sozinha.

use filmcraft_project::{ClipId, ItemKind, MediaRef, Project, Sequence, TrackKind};
use filmcraft_time::Tick;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tipo {
    Video,
    Audio,
    Motion,
}

impl Tipo {
    pub fn rotulo(self) -> &'static str {
        match self {
            Tipo::Video => "VÍDEO",
            Tipo::Audio => "ÁUDIO",
            Tipo::Motion => "MOTION",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Clipe {
    pub id: ClipId,
    /// O item do projeto (a mídia) que o clipe mostra.
    pub item: filmcraft_project::ItemId,
    pub nome: String,
    pub tipo: Tipo,
    pub inicio: Tick,
    pub fim: Tick,
    /// O "source in": quanto do começo da mídia foi cortado.
    pub corte_inicio: Tick,
    /// Arquivo `.ozmotion`, quando o clipe é um motion.
    pub arquivo_motion: Option<String>,
    /// Velocidade (1.0 = normal).
    pub velocidade: f64,
    /// Qual trilha de som do arquivo o clipe toca.
    pub trilha_som: usize,
    /// Ligado (o olho da camada); desligado não aparece nem toca.
    pub ativo: bool,
    /// Música que abaixa sozinha quando há fala (ducking do Essential Sound).
    pub abaixa_na_fala: bool,
    /// Quanto abaixa (dB, negativo).
    pub quanto_abaixa: f64,
    /// Faz parte de um grupo (Ctrl+G).
    pub agrupado: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Trilha {
    /// "V1", "V2", "A1"…
    pub sigla: String,
    pub clipes: Vec<Clipe>,
    /// Transições da trilha (início, fim) na timeline.
    pub transicoes: Vec<(Tick, Tick)>,
}

/// Trilhas na ordem da tela: vídeo de cima para baixo (V3, V2, V1), depois áudio (A1, A2…).
pub fn trilhas(projeto: &Project, seq: &Sequence) -> Vec<Trilha> {
    let video = seq.video_tracks.iter().enumerate().rev().map(|(i, t)| (format!("V{}", i + 1), t));
    let audio = seq.audio_tracks.iter().enumerate().map(|(i, t)| (format!("A{}", i + 1), t));
    video
        .chain(audio)
        .map(|(sigla, t)| Trilha {
            sigla,
            clipes: t
                .items
                .iter()
                .map(|c| {
                    let arquivo_motion = caminho_motion(projeto, c.item);
                    let tipo = if arquivo_motion.is_some() {
                        Tipo::Motion
                    } else if t.kind == TrackKind::Audio {
                        Tipo::Audio
                    } else {
                        Tipo::Video
                    };
                    Clipe {
                        id: c.id,
                        item: c.item,
                        nome: c.name.clone(),
                        tipo,
                        inicio: c.start,
                        fim: Tick(c.start.0 + c.duration.0),
                        corte_inicio: c.source_in,
                        arquivo_motion,
                        velocidade: c.speed,
                        trilha_som: c.audio_stream,
                        ativo: c.enabled,
                        abaixa_na_fala: c.essential.as_ref().is_some_and(|e| e.ducking.enabled),
                        quanto_abaixa: c.essential.as_ref().map_or(-15.0, |e| e.ducking.reduce_db),
                        agrupado: c.group.is_some(),
                    }
                })
                .collect(),
            transicoes: t.transitions.iter().map(|tr| (tr.start, tr.end())).collect(),
        })
        .collect()
}

pub fn caminho_motion(projeto: &Project, item: filmcraft_project::ItemId) -> Option<String> {
    let ItemKind::Media(m) = &projeto.item(item)?.kind else { return None };
    let MediaRef::File { path } = &m.media else { return None };
    let e_motion = path.rsplit('.').next().is_some_and(|e| e.eq_ignore_ascii_case(oz_ponte::EXTENSAO));
    e_motion.then(|| path.clone())
}

/// Duração da sequência: o fim do último clipe.
pub fn duracao(trilhas: &[Trilha]) -> Tick {
    trilhas.iter().flat_map(|t| t.clipes.iter().map(|c| c.fim)).max().unwrap_or(Tick::ZERO)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn demo_com_motion_mostra_o_motion_como_clipe_roxo() {
        let mut s = oz_motor::nova_sessao();
        s.execute("file.openDemoProject", json!({})).unwrap();
        let p = effectcraft_engine::demo::demo_project();
        let comp = p.comps().next().map(|(id, _)| *id).unwrap();
        let arq = std::env::temp_dir().join(format!("oz-video-modelo-{}.ozmotion", std::process::id()));
        std::fs::write(&arq, oz_ponte::escrever_arquivo(&p, comp)).unwrap();
        s.execute("graphics.newFromFile", json!({"path": arq.to_string_lossy(), "time": 0})).unwrap();

        let seq = s.active_sequence().unwrap();
        let t = trilhas(&s.project, seq);
        assert!(t.first().unwrap().sigla.starts_with('V'), "vídeo vem primeiro, de cima para baixo");
        assert!(t.iter().any(|t| t.sigla == "A1"));
        let motions: Vec<&Clipe> = t.iter().flat_map(|t| &t.clipes).filter(|c| c.tipo == Tipo::Motion).collect();
        assert_eq!(motions.len(), 1);
        assert!(motions[0].arquivo_motion.as_deref().unwrap().ends_with(".ozmotion"));
        assert!(t.iter().flat_map(|t| &t.clipes).any(|c| c.tipo == Tipo::Video));
        assert!(duracao(&t) > Tick::ZERO);
        let _ = std::fs::remove_file(arq);
    }
}
