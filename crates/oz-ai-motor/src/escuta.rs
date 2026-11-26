//! Mensagem de voz do chat: a tela grava pelo microfone e manda um WAV; aqui ele vira texto com o
//! Whisper (o mesmo transcritor do OZ Vídeo, em Rust puro, no processador). O modelo é baixado
//! uma vez; se o OZ Vídeo já baixou um, ele é reaproveitado.

use std::path::{Path, PathBuf};

use filmcraft_speech::{Options, Transcriber};

/// Modelos aceitos, do melhor para o mais leve. Sem nenhum, baixa o último (o padrão).
pub const MODELOS: [&str; 2] = ["whisper-small", "whisper-base"];
/// Modelo baixado quando não há nenhum (bom equilíbrio para português).
pub const MODELO_PADRAO: &str = "whisper-base";
/// Mensagem de voz mais curta que isso é clique sem querer.
pub const MINIMO_SEGUNDOS: f32 = 0.4;
/// Mensagem de voz mais longa é cortada (memória e tempo sob controle).
pub const MAXIMO_SEGUNDOS: f32 = 300.0;

/// Procura um modelo já baixado nas pastas, na ordem de `MODELOS`.
pub fn achar_modelo(pastas: &[PathBuf]) -> Option<(PathBuf, &'static str)> {
    for id in MODELOS {
        let m = filmcraft_speech::models::find(id)?;
        if let Some(p) = pastas.iter().find(|p| filmcraft_speech::models::installed(p, m)) {
            return Some((p.clone(), id));
        }
    }
    None
}

/// Tamanho do download do modelo padrão, em MB (para avisar a pessoa).
pub fn tamanho_padrao_mb() -> u64 {
    filmcraft_speech::models::find(MODELO_PADRAO)
        .map(|m| m.size().div_ceil(1_000_000))
        .unwrap_or(0)
}

/// Baixa o modelo padrão na pasta (cada arquivo conferido pela impressão digital).
pub fn baixar_padrao(pasta: &Path, mut progresso: impl FnMut(u64, u64) -> bool) -> Result<(), String> {
    let m = filmcraft_speech::models::find(MODELO_PADRAO).ok_or("modelo de fala desconhecido")?;
    filmcraft_speech::models::download(pasta, m, &mut |feito, total, _| progresso(feito, total))
        .map_err(|e| format!("não consegui baixar o modelo de fala: {e}"))
}

pub fn carregar(pasta: &Path, id: &str) -> Result<std::sync::Arc<dyn Transcriber>, String> {
    filmcraft_speech::load(pasta, id).map_err(|e| format!("não consegui abrir o modelo de fala: {e}"))
}

/// Lê um WAV PCM de 16 bits (qualquer taxa, mono ou estéreo) e devolve mono a 16 kHz.
pub fn ler_wav(bytes: &[u8]) -> Result<Vec<f32>, String> {
    let erro = || "o áudio gravado veio num formato que não entendo".to_string();
    if bytes.len() < 12 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return Err(erro());
    }
    let u16_em = |i: usize| u16::from_le_bytes([bytes[i], bytes[i + 1]]);
    let u32_em = |i: usize| u32::from_le_bytes([bytes[i], bytes[i + 1], bytes[i + 2], bytes[i + 3]]);
    let (mut canais, mut taxa, mut bits) = (0u16, 0u32, 0u16);
    let mut dados: Option<&[u8]> = None;
    let mut i = 12;
    while i + 8 <= bytes.len() {
        let id = &bytes[i..i + 4];
        let tam = u32_em(i + 4) as usize;
        let ini = i + 8;
        let fim = ini.saturating_add(tam).min(bytes.len());
        if id == b"fmt " && fim - ini >= 16 {
            if u16_em(ini) != 1 {
                return Err(erro());
            }
            canais = u16_em(ini + 2);
            taxa = u32_em(ini + 4);
            bits = u16_em(ini + 14);
        } else if id == b"data" {
            dados = Some(&bytes[ini..fim]);
        }
        i = ini.saturating_add(tam).saturating_add(tam & 1);
    }
    let dados = dados.ok_or_else(erro)?;
    if canais == 0 || taxa == 0 || bits != 16 {
        return Err(erro());
    }
    let c = canais as usize;
    let mono: Vec<f32> = dados
        .chunks_exact(2 * c)
        .map(|q| {
            (0..c)
                .map(|k| i16::from_le_bytes([q[2 * k], q[2 * k + 1]]) as f32 / 32768.0)
                .sum::<f32>()
                / c as f32
        })
        .collect();
    Ok(reamostrar(&mono, taxa, filmcraft_speech::SAMPLE_RATE))
}

/// Troca a taxa de amostragem por interpolação linear (fala não precisa de mais que isso).
pub fn reamostrar(a: &[f32], de: u32, para: u32) -> Vec<f32> {
    if de == para || a.is_empty() {
        return a.to_vec();
    }
    let n = ((a.len() as u64 * para as u64) / de as u64) as usize;
    let passo = de as f64 / para as f64;
    (0..n)
        .map(|j| {
            let x = j as f64 * passo;
            let k = x as usize;
            let f = (x - k as f64) as f32;
            let p = a[k.min(a.len() - 1)];
            let q = a[(k + 1).min(a.len() - 1)];
            p + (q - p) * f
        })
        .collect()
}

/// Transcreve a fala (mono, 16 kHz) e devolve o texto. `idioma` None = descobre sozinho.
pub fn transcrever(tr: &dyn Transcriber, audio: &[f32], idioma: Option<&str>) -> Result<String, String> {
    let taxa = filmcraft_speech::SAMPLE_RATE as f32;
    if (audio.len() as f32) < MINIMO_SEGUNDOS * taxa {
        return Err("A gravação ficou curta demais. Segure para falar e solte no fim.".into());
    }
    let audio = &audio[..audio.len().min((MAXIMO_SEGUNDOS * taxa) as usize)];
    let opts = Options {
        language: idioma.map(str::to_string),
        diarize: false,
        ..Options::default()
    };
    let mut t = tr
        .transcribe(audio, &opts, &mut |_, _| true)
        .map_err(|e| format!("não consegui entender o áudio: {e}"))?;
    t.normalize();
    let texto = t.text().split_whitespace().collect::<Vec<_>>().join(" ");
    if texto.is_empty() {
        return Err("Não deu para ouvir nada. Confira o microfone e fale mais perto.".into());
    }
    Ok(texto)
}

#[cfg(test)]
mod tests {
    use super::*;
    use filmcraft_project::transcript::{Speaker, Transcript, Word};

    fn wav(taxa: u32, canais: u16, amostras: &[i16]) -> Vec<u8> {
        let dados: Vec<u8> = amostras.iter().flat_map(|s| s.to_le_bytes()).collect();
        let mut v = b"RIFF".to_vec();
        v.extend((36 + dados.len() as u32).to_le_bytes());
        v.extend(b"WAVEfmt ");
        v.extend(16u32.to_le_bytes());
        v.extend(1u16.to_le_bytes());
        v.extend(canais.to_le_bytes());
        v.extend(taxa.to_le_bytes());
        v.extend((taxa * canais as u32 * 2).to_le_bytes());
        v.extend((canais * 2).to_le_bytes());
        v.extend(16u16.to_le_bytes());
        v.extend(b"data");
        v.extend((dados.len() as u32).to_le_bytes());
        v.extend(dados);
        v
    }

    #[test]
    fn le_wav_mono_16k() {
        let a = ler_wav(&wav(16_000, 1, &[0, 16384, -16384, 32767])).unwrap();
        assert_eq!(a.len(), 4);
        assert!((a[1] - 0.5).abs() < 1e-6 && (a[2] + 0.5).abs() < 1e-6);
    }

    #[test]
    fn le_wav_estereo_48k_e_converte() {
        let um_segundo: Vec<i16> = (0..48_000 * 2).map(|i| if i % 2 == 0 { 1000 } else { 3000 }).collect();
        let a = ler_wav(&wav(48_000, 2, &um_segundo)).unwrap();
        assert_eq!(a.len(), 16_000);
        assert!((a[100] - 2000.0 / 32768.0).abs() < 1e-5);
    }

    #[test]
    fn recusa_lixo() {
        assert!(ler_wav(b"nada").is_err());
        assert!(ler_wav(&wav(16_000, 1, &[])).unwrap().is_empty());
        let mut v = wav(16_000, 1, &[1]);
        v[20] = 3; // formato float: não é PCM 16
        assert!(ler_wav(&v).is_err());
    }

    fn fixo(palavras: &[&str]) -> filmcraft_speech::FixedTranscriber {
        let words = palavras
            .iter()
            .enumerate()
            .map(|(i, p)| Word {
                text: (*p).into(),
                start: filmcraft_speech::seconds_tick(i as f64 * 0.1),
                end: filmcraft_speech::seconds_tick(i as f64 * 0.1 + 0.1),
                speaker: None,
                confidence: 1.0,
            })
            .collect();
        filmcraft_speech::FixedTranscriber {
            transcript: Transcript {
                language: "pt".into(),
                source: "teste".into(),
                speakers: vec![Speaker { name: "Pessoa".into() }],
                words,
            },
            id: "teste".into(),
        }
    }

    #[test]
    fn transcreve_e_junta_o_texto() {
        let audio = vec![0.0; 16_000];
        let t = transcrever(&fixo(&["faz", "um", "urso"]), &audio, Some("pt")).unwrap();
        assert_eq!(t, "faz um urso");
    }

    #[test]
    fn gravacao_curta_ou_muda_vira_aviso() {
        assert!(transcrever(&fixo(&["oi"]), &[0.0; 1000], None).unwrap_err().contains("curta"));
        assert!(transcrever(&fixo(&[]), &vec![0.0; 16_000], None).unwrap_err().contains("ouvir"));
    }

    #[test]
    fn sem_modelo_baixado_nao_acha() {
        let d = tempfile::tempdir().unwrap();
        assert_eq!(achar_modelo(&[d.path().to_path_buf()]), None);
        assert!(tamanho_padrao_mb() > 10);
    }
}
