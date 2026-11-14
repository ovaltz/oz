//! Transcrição (Whisper do FilmCraft, no processador) em segundo plano, e o modelo baixado só
//! depois que a pessoa confirma. O resultado volta para o FilmCraft por `transcript.set` (entra
//! no desfazer); as palavras no tempo da timeline vêm de `transcript.inspect`, que já respeita
//! os cortes.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::{Receiver, channel};
use std::sync::Arc;

use filmcraft_engine::Session;
use filmcraft_project::{ItemId, ItemKind};
use filmcraft_speech::{Options, Transcriber};
use filmcraft_time::Tick;
use oz_ponte::legendas::Palavra;
use serde_json::json;

/// Pasta dos modelos de transcrição do OZ Vídeo.
pub fn pasta_modelos() -> PathBuf {
    std::env::var("APPDATA").map(|a| PathBuf::from(a).join("oz-video").join("modelos")).unwrap_or_else(|_| std::env::temp_dir().join("oz-video-modelos"))
}

#[derive(Clone, Debug, PartialEq)]
pub struct Modelo {
    pub id: &'static str,
    pub nome: &'static str,
    pub megabytes: u64,
    pub baixado: bool,
    pub descricao: &'static str,
}

pub fn modelos() -> Vec<Modelo> {
    let pasta = pasta_modelos();
    filmcraft_speech::models::catalogue()
        .iter()
        .filter(|m| m.multilingual)
        .map(|m| Modelo {
            id: m.id,
            nome: match m.id {
                "whisper-tiny" => "Rápido",
                "whisper-base" => "Equilibrado",
                "whisper-small" => "Preciso",
                _ => m.name,
            },
            megabytes: m.size().div_ceil(1_000_000),
            baixado: filmcraft_speech::models::installed(&pasta, m),
            descricao: match m.id {
                "whisper-tiny" => "Mais rápido, erra mais",
                "whisper-base" => "Bom para a maioria dos vídeos",
                "whisper-small" => "Mais lento, acerta mais",
                _ => "",
            },
        })
        .collect()
}

/// Um trabalho rodando numa thread (download ou transcrição): progresso de 0 a 1000 e o resultado.
pub struct Trabalho<T> {
    pub progresso: Arc<AtomicU32>,
    pub cancelar: Arc<AtomicBool>,
    pub resultado: Receiver<Result<T, String>>,
}

impl<T> Trabalho<T> {
    pub fn fracao(&self) -> f32 {
        self.progresso.load(Ordering::Relaxed) as f32 / 1000.0
    }
}

fn rodar<T: Send + 'static>(f: impl FnOnce(&AtomicU32, &AtomicBool) -> Result<T, String> + Send + 'static) -> Trabalho<T> {
    let progresso = Arc::new(AtomicU32::new(0));
    let cancelar = Arc::new(AtomicBool::new(false));
    let (tx, rx) = channel();
    let (p, c) = (progresso.clone(), cancelar.clone());
    std::thread::spawn(move || {
        let _ = tx.send(f(&p, &c));
    });
    Trabalho { progresso, cancelar, resultado: rx }
}

/// Baixa o modelo (só chamar depois da confirmação da pessoa).
pub fn baixar(id: &str) -> Trabalho<()> {
    let id = id.to_string();
    rodar(move |prog, cancelar| {
        let m = filmcraft_speech::models::find(&id).ok_or("modelo desconhecido")?;
        filmcraft_speech::models::download(&pasta_modelos(), m, &mut |feito, total, _| {
            prog.store((feito as f64 / total.max(1) as f64 * 1000.0) as u32, Ordering::Relaxed);
            !cancelar.load(Ordering::Relaxed)
        })
        .map_err(|e| e.to_string())
    })
}

/// O áudio de cada mídia usada na sequência ativa (16 kHz, mono), pronto para mandar à thread.
pub(crate) fn midias_com_audio(s: &Session) -> Vec<(ItemId, filmcraft_media::SharedSource, Tick)> {
    let Some(seq) = s.active_sequence() else { return Vec::new() };
    let mut itens: Vec<ItemId> = seq.audio_tracks.iter().chain(&seq.video_tracks).flat_map(|t| t.items.iter().map(|c| c.item)).collect();
    itens.sort();
    itens.dedup();
    itens
        .into_iter()
        .filter_map(|i| {
            let ItemKind::Media(m) = &s.project.item(i)?.kind else { return None };
            let src = s.source(i)?;
            src.info().has_audio().then(|| (i, src, m.duration()))
        })
        .collect()
}

/// Transcreve, numa thread, o áudio de todas as mídias da sequência.
pub fn transcrever(s: &Session, transcritor: Arc<dyn Transcriber>, idioma: Option<String>) -> Result<Trabalho<Vec<(ItemId, filmcraft_project::transcript::Transcript)>>, String> {
    let midias = midias_com_audio(s);
    if midias.is_empty() {
        return Err("A sequência não tem áudio para transcrever.".into());
    }
    Ok(rodar(move |prog, cancelar| {
        let n = midias.len() as f32;
        let mut feitos = Vec::new();
        for (k, (item, src, dur)) in midias.into_iter().enumerate() {
            let sr = filmcraft_speech::SAMPLE_RATE;
            let len = dur.to_units_floor(i64::from(sr)).max(0) as usize;
            let buf = src.audio(0, len, sr).map_err(|e| e.to_string())?;
            let audio = filmcraft_speech::downmix(&buf.channels);
            let opts = Options { language: idioma.clone(), diarize: false, ..Options::default() };
            let mut tr = transcritor
                .transcribe(&audio, &opts, &mut |f, _| {
                    prog.store((((k as f32 + f) / n) * 1000.0) as u32, Ordering::Relaxed);
                    !cancelar.load(Ordering::Relaxed)
                })
                .map_err(|e| e.to_string())?;
            tr.normalize();
            feitos.push((item, tr));
        }
        Ok(feitos)
    }))
}

/// Transcreve só alguns trechos (em segundos) da primeira mídia com som da sequência, numa
/// thread. Devolve as palavras no tempo da mídia, em segundos. Usado pelos Cortes: numa live de
/// horas só as janelas em volta dos momentos são ouvidas.
pub fn transcrever_trechos(s: &Session, transcritor: Arc<dyn Transcriber>, idioma: Option<String>, trechos: Vec<(f64, f64)>) -> Result<Trabalho<Vec<crate::cortes::Palavra>>, String> {
    let (_, src, dur) = midias_com_audio(s).into_iter().next().ok_or("O vídeo não tem áudio para transcrever.")?;
    let dur = dur.0 as f64 / filmcraft_time::TICKS_PER_SECOND as f64;
    let total: f64 = trechos.iter().map(|(a, b)| (b.min(dur) - a.max(0.0)).max(0.0)).sum::<f64>().max(0.001);
    Ok(rodar(move |prog, cancelar| {
        let sr = filmcraft_speech::SAMPLE_RATE;
        let mut palavras = Vec::new();
        let mut feito = 0.0;
        for (a, b) in trechos {
            let (a, b) = (a.max(0.0), b.min(dur));
            if b <= a {
                continue;
            }
            // pedaços de até 10 minutos: memória sob controle e progresso que anda
            let mut de = a;
            while de < b {
                let ate = (de + 600.0).min(b);
                let buf = src.audio((de * f64::from(sr)) as i64, ((ate - de) * f64::from(sr)) as usize, sr).map_err(|e| e.to_string())?;
                let audio = filmcraft_speech::downmix(&buf.channels);
                let opts = Options { language: idioma.clone(), diarize: false, ..Options::default() };
                let base = feito;
                let mut tr = transcritor
                    .transcribe(&audio, &opts, &mut |f, _| {
                        prog.store((((base + f64::from(f) * (ate - de)) / total) * 1000.0) as u32, Ordering::Relaxed);
                        !cancelar.load(Ordering::Relaxed)
                    })
                    .map_err(|e| e.to_string())?;
                if cancelar.load(Ordering::Relaxed) {
                    return Err("cancelado".into());
                }
                tr.normalize();
                let seg = |t: Tick| t.0 as f64 / filmcraft_time::TICKS_PER_SECOND as f64;
                palavras.extend(tr.words.iter().map(|w| crate::cortes::Palavra { texto: w.text.clone(), inicio: de + seg(w.start), fim: de + seg(w.end) }));
                feito += ate - de;
                de = ate;
            }
        }
        palavras.sort_by(|x, y| x.inicio.total_cmp(&y.inicio));
        // janelas que se sobrepõem ouvem a mesma fala duas vezes: fica uma
        palavras.dedup_by(|b, a| b.inicio < a.fim - 0.05);
        prog.store(1000, Ordering::Relaxed);
        Ok(palavras)
    }))
}

/// Carrega o modelo baixado.
pub fn carregar(id: &str) -> Result<Arc<dyn Transcriber>, String> {
    filmcraft_speech::load(&pasta_modelos(), id).map_err(|e| e.to_string())
}

/// Guarda as transcrições no projeto (um passo de desfazer por mídia).
pub fn aplicar(s: &mut Session, feitos: &[(ItemId, filmcraft_project::transcript::Transcript)]) -> Result<(), String> {
    for (item, tr) in feitos {
        let t = serde_json::to_value(tr).map_err(|e| e.to_string())?;
        s.execute("transcript.set", json!({"item": item.0, "transcript": t})).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// As palavras faladas na sequência, no tempo da timeline (já com os cortes).
pub fn palavras(s: &mut Session) -> Vec<Palavra> {
    let Ok(r) = s.execute("transcript.inspect", json!({})) else { return Vec::new() };
    r["words"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|w| Some(Palavra { texto: w["text"].as_str()?.to_string(), inicio: Tick(w["start"].as_i64()?), fim: Tick(w["end"].as_i64()?) }))
        .collect()
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use filmcraft_project::transcript::{Speaker, Transcript, Word};

    /// Um transcritor que "ouve" sempre as mesmas palavras (sem baixar modelo).
    pub fn transcritor_fixo(palavras: &[(&str, f64, f64)]) -> Arc<dyn Transcriber> {
        let s = |x: f64| Tick((x * filmcraft_time::TICKS_PER_SECOND as f64) as i64);
        let words = palavras.iter().map(|(t, a, b)| Word { text: (*t).into(), start: s(*a), end: s(*b), speaker: Some(0), confidence: 1.0 }).collect();
        Arc::new(filmcraft_speech::FixedTranscriber { transcript: Transcript { language: "pt".into(), source: "teste".into(), speakers: vec![Speaker { name: "Pessoa".into() }], words }, id: "teste".into() })
    }

    fn esperar<T>(t: Trabalho<T>) -> Result<T, String> {
        t.resultado.recv_timeout(std::time::Duration::from_secs(120)).map_err(|e| e.to_string())?
    }

    #[test]
    fn transcreve_em_segundo_plano_e_as_palavras_chegam_no_tempo_da_timeline() {
        let mut s = oz_motor::nova_sessao();
        s.execute("file.openDemoProject", json!({})).unwrap();
        let t = transcritor_fixo(&[("Olá", 0.5, 0.9), ("mundo", 1.0, 1.4)]);
        let feitos = esperar(transcrever(&s, t, Some("pt".into())).unwrap()).unwrap();
        assert!(!feitos.is_empty());
        aplicar(&mut s, &feitos).unwrap();
        let p = palavras(&mut s);
        assert!(p.iter().any(|w| w.texto == "Olá"), "{p:?}");
        assert!(p.windows(2).all(|w| w[0].inicio <= w[1].inicio), "em ordem de tempo");
    }

    #[test]
    fn transcreve_so_os_trechos_e_devolve_segundos_da_midia() {
        let mut s = oz_motor::nova_sessao();
        s.execute("file.openDemoProject", json!({})).unwrap();
        let t = transcritor_fixo(&[("Olá", 0.5, 0.9), ("mundo", 1.0, 1.4)]);
        let p = esperar(transcrever_trechos(&s, t, Some("pt".into()), vec![(2.0, 5.0), (10.0, 14.0)]).unwrap()).unwrap();
        // o transcritor fixo "ouve" as mesmas palavras em cada trecho: voltam deslocadas
        assert!(p.iter().any(|w| w.texto == "Olá" && (w.inicio - 2.5).abs() < 1e-6), "{p:?}");
        assert!(p.iter().any(|w| w.texto == "mundo" && (w.inicio - 11.0).abs() < 1e-6), "{p:?}");
        assert!(p.windows(2).all(|w| w[0].inicio <= w[1].inicio));
    }

    #[test]
    fn catalogo_tem_os_tres_modelos_com_tamanho() {
        let m = modelos();
        let ids: Vec<&str> = m.iter().map(|m| m.id).collect();
        assert!(ids.contains(&"whisper-tiny") && ids.contains(&"whisper-base") && ids.contains(&"whisper-small"), "{ids:?}");
        assert!(m.iter().all(|m| m.megabytes > 100));
    }
}

/// Testes de verdade (rede e modelo): rodar à mão com `--ignored`.
#[cfg(test)]
mod tests_reais {
    use super::*;

    /// Baixa o modelo "Equilibrado" para a pasta do app (`%APPDATA%/oz-video/modelos`).
    #[test]
    #[ignore]
    fn baixar_o_modelo_equilibrado() {
        let t = baixar("whisper-base");
        let r = t.resultado.recv().unwrap();
        assert!(r.is_ok(), "{r:?}");
        assert!(modelos().iter().any(|m| m.id == "whisper-base" && m.baixado));
    }

    /// Transcreve um áudio de verdade (caminho em `OZ_FALA_WAV`) com o modelo baixado, e a
    /// análise acha os vícios de linguagem.
    #[test]
    #[ignore]
    fn transcreve_uma_fala_de_verdade_e_acha_os_vicios() {
        let wav = std::env::var("OZ_FALA_WAV").expect("OZ_FALA_WAV");
        let mut s = oz_motor::nova_sessao();
        s.execute("file.newSequence", json!({"name": "Fala", "width": 1920, "height": 1080, "fps": 30, "video": 1, "audio": 1})).unwrap();
        crate::edicao::importar(&mut s, &wav, Tick::ZERO).unwrap();
        let tr = carregar("whisper-base").unwrap();
        let inicio = std::time::Instant::now();
        let feitos = transcrever(&s, tr, Some("pt".into())).unwrap().resultado.recv().unwrap().unwrap();
        aplicar(&mut s, &feitos).unwrap();
        let p = palavras(&mut s);
        let texto: Vec<String> = p.iter().map(|w| w.texto.clone()).collect();
        eprintln!("TRANSCRITO em {:.1} s: {}", inicio.elapsed().as_secs_f64(), texto.join(" "));
        assert!(p.len() > 10, "{texto:?}");
        assert!(texto.join(" ").to_lowercase().contains("edição"), "{texto:?}");
        let vicios = crate::analise::vicios(&p);
        eprintln!("VÍCIOS: {vicios:?}");
    }
}
