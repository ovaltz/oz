//! Do corte escolhido ao projeto pronto: o vídeo aparado no trecho, com a fala guardada, a
//! legenda e o formato 9:16. O mesmo projeto serve para exportar direto ou abrir no editor.

use std::path::Path;

use filmcraft_engine::Session;
use filmcraft_project::transcript::{Speaker, Transcript, Word};
use filmcraft_project::{ClipId, ItemId};
use filmcraft_time::{TICKS_PER_SECOND, Tick};
use oz_ponte::legendas::Estilo;
use serde_json::json;

use crate::cortes::Palavra;
use crate::{edicao, formatos, modelo, projeto, transcricao};

fn tick(seg: f64) -> Tick {
    Tick((seg * TICKS_PER_SECOND as f64).round() as i64)
}

/// Abre o vídeo num projeto novo, do tamanho e da taxa do próprio vídeo, começando no zero.
/// Devolve a sessão e a duração em segundos.
pub fn abrir_video(video: &str, nome: &str) -> Result<(Session, f64), String> {
    let mut s = projeto::novo(nome, projeto::Formato::Horizontal, 30.0)?;
    let r = s.execute("file.import", json!({"paths": [video]})).map_err(|e| e.to_string())?;
    let item = r["items"].as_array().and_then(|a| a.first()).and_then(|v| v.as_u64()).map(ItemId).ok_or("Não consegui ler esse vídeo.")?;
    let info = s.source(item).map(|f| f.info().clone()).ok_or("Não consegui ler esse vídeo.")?;
    let v = info.video.as_ref().ok_or("Esse arquivo não tem imagem.")?;
    if info.audio_streams.is_empty() {
        return Err("Esse vídeo não tem som; os cortes precisam da fala ou do áudio.".into());
    }
    let fps = (v.frame_rate.num as f64 / v.frame_rate.den.max(1) as f64).clamp(12.0, 60.0);
    // a sequência no tamanho do vídeo (a de 1920×1080 criada acima sai)
    let antiga = s.state.active_sequence;
    s.execute("file.newSequence", json!({"name": nome, "width": v.width, "height": v.height, "fps": fps, "video": 3, "audio": 3})).map_err(|e| e.to_string())?;
    if let Some(a) = antiga {
        let _ = s.execute("project.delete", json!({"items": [a.0]}));
    }
    edicao::colocar_item(&mut s, item, Tick::ZERO)?;
    let dur = s.project.item(item).map(|i| i.duration()).unwrap_or(Tick::ZERO);
    Ok((s, dur.0 as f64 / TICKS_PER_SECOND as f64))
}

/// O que ficou pronto.
pub struct Preparado {
    /// A sequência 9:16.
    pub formato: ItemId,
    pub legenda: Option<ClipId>,
    pub duracao: Tick,
}

/// Numa sessão com o vídeo inteiro começando no zero: guarda a fala do trecho, apara em
/// `inicio..fim`, cria a legenda (se pedida) e o formato 9:16.
pub fn preparar(s: &mut Session, inicio: f64, fim: f64, palavras: &[Palavra], legenda: Option<&Estilo>, pasta: &Path) -> Result<Preparado, String> {
    let principal = s.state.active_sequence.ok_or("sem sequência")?;
    let (a, b) = (tick(inicio.max(0.0)), tick(fim));
    if b <= a {
        return Err("o corte não tem duração".into());
    }
    // a fala do trecho, no tempo da mídia (a mídia começa no zero da timeline)
    let fala: Vec<Word> = palavras.iter().filter(|w| w.fim > inicio && w.inicio < fim).map(|w| Word { text: w.texto.clone(), start: tick(w.inicio), end: tick(w.fim), speaker: Some(0), confidence: 1.0 }).collect();
    if !fala.is_empty() {
        let item = transcricao::midias_com_audio(s).into_iter().next().map(|m| m.0);
        if let Some(item) = item {
            let tr = Transcript { language: "pt".into(), source: "oz-cortes".into(), speakers: vec![Speaker { name: "Pessoa".into() }], words: fala };
            transcricao::aplicar(s, &[(item, tr)])?;
        }
    }
    // apara: o que vem depois sai, o que vem antes sai fechando o buraco
    let _ = edicao::cortar(s, b, None);
    if a > Tick::ZERO {
        let _ = edicao::cortar(s, a, None);
    }
    let clipes = |s: &Session| -> Vec<modelo::Clipe> {
        s.project.sequence(principal).map(|q| modelo::trilhas(&s.project, q).into_iter().flat_map(|t| t.clipes).collect()).unwrap_or_default()
    };
    let depois: Vec<ClipId> = clipes(s).iter().filter(|c| c.inicio >= b).map(|c| c.id).collect();
    if !depois.is_empty() {
        edicao::apagar(s, &depois, false).map_err(|e| e.to_string())?;
    }
    let antes: Vec<ClipId> = clipes(s).iter().filter(|c| c.fim <= a).map(|c| c.id).collect();
    if !antes.is_empty() {
        edicao::apagar(s, &antes, true).map_err(|e| e.to_string())?;
    }
    let duracao = modelo::duracao(&s.project.sequence(principal).map(|q| modelo::trilhas(&s.project, q)).unwrap_or_default());

    let mut clipe_legenda = None;
    if let Some(estilo) = legenda {
        clipe_legenda = criar_legendas(s, estilo, pasta).ok().flatten();
    }
    let formato = formatos::criar(s, principal, projeto::Formato::Vertical)?;
    if let Some(c) = clipe_legenda {
        // a legenda refeita para a tela em pé
        let _ = formatos::ajustar_motion_no_formato(s, formato, c, pasta);
    }
    Ok(Preparado { formato, legenda: clipe_legenda, duracao })
}

/// Cria o motion de legendas com as palavras do projeto (mesmo caminho do editor).
pub fn criar_legendas(s: &mut Session, estilo: &Estilo, pasta: &Path) -> Result<Option<ClipId>, String> {
    let palavras = transcricao::palavras(s);
    if palavras.is_empty() {
        return Ok(None);
    }
    let seq = s.active_sequence().ok_or("sem sequência")?;
    let (w, h) = (seq.settings.width, seq.settings.height);
    let fps = (seq.settings.frame_rate.num, seq.settings.frame_rate.den);
    let Some((proj, comp, comeco)) = oz_ponte::legendas::motion_legendas(w, h, fps, &palavras, estilo) else { return Ok(None) };
    std::fs::create_dir_all(pasta).map_err(|e| e.to_string())?;
    let arquivo = projeto::livre(&pasta.join("Legendas.ozmotion"));
    let dados = oz_ponte::legendas::DadosLegendas { palavras: palavras.clone(), estilo: estilo.clone() };
    let extras = json!({ oz_ponte::legendas::CHAVE_EXTRA: dados });
    std::fs::write(&arquivo, oz_ponte::escrever_arquivo_com(&proj, comp, Some(extras))).map_err(|e| e.to_string())?;
    let r = s.execute("graphics.newFromFile", json!({"path": arquivo.to_string_lossy(), "time": comeco.0})).map_err(|e| e.to_string())?;
    Ok(r["clip"].as_u64().map(ClipId))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(t: &str, a: f64, b: f64) -> Palavra {
        Palavra { texto: t.into(), inicio: a, fim: b }
    }

    /// Uma mídia com som da demo do FilmCraft, sozinha numa sequência nova, começando no zero
    /// (como o `abrir_video` deixa um vídeo de verdade).
    fn sessao_com_video_no_zero() -> Session {
        let mut s = oz_motor::nova_sessao();
        s.execute("file.openDemoProject", json!({})).unwrap();
        let item = transcricao::midias_com_audio(&s).into_iter().max_by_key(|m| m.2.0).map(|m| m.0).expect("a demo tem mídia com som");
        s.execute("file.newSequence", json!({"name": "teste", "width": 1920, "height": 1080, "fps": 30.0, "video": 3, "audio": 3})).unwrap();
        edicao::colocar_item(&mut s, item, Tick::ZERO).unwrap();
        s
    }

    /// A demo do FilmCraft faz o papel do vídeo: apara no trecho, cria legenda e o 9:16.
    #[test]
    fn prepara_o_corte_aparado_com_legenda_e_formato_em_pe() {
        let mut s = sessao_com_video_no_zero();
        let pasta = std::env::temp_dir().join(format!("oz-cortes-teste-{}", std::process::id()));
        let fala = [p("Isso", 4.2, 4.5), p("foi", 4.6, 4.8), p("incrível.", 4.9, 5.6), p("fora", 20.0, 20.4)];
        let r = preparar(&mut s, 4.0, 7.0, &fala, Some(&Estilo::default()), &pasta).unwrap();
        let seg = r.duracao.0 as f64 / TICKS_PER_SECOND as f64;
        assert!((seg - 3.0).abs() < 0.2, "o projeto ficou com a duração do corte: {seg}");
        let (w, h) = s.project.sequence(r.formato).map(|q| (q.settings.width, q.settings.height)).unwrap();
        assert!(h > w, "formato em pé: {w}×{h}");
        // a fala do trecho anda junto com o corte (4,2 s vira ~0,2 s) e a de fora não entra
        let palavras = transcricao::palavras(&mut s);
        assert!(palavras.iter().any(|w| w.texto == "Isso" && w.inicio.0 < TICKS_PER_SECOND / 2), "{palavras:?}");
        assert!(!palavras.iter().any(|w| w.texto == "fora"));
        assert!(r.legenda.is_some(), "a legenda foi criada");
        let _ = std::fs::remove_dir_all(pasta);
    }

    #[test]
    fn corte_sem_duracao_e_recusado() {
        let mut s = oz_motor::nova_sessao();
        s.execute("file.openDemoProject", json!({})).unwrap();
        assert!(preparar(&mut s, 5.0, 5.0, &[], None, &std::env::temp_dir()).is_err());
    }
}
