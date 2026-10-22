//! Análise de qualidade: nota por categoria (sem "nota de viralidade"), só o que dá para medir.
//!
//! - Áudio: volume integrado (LUFS, EBU R128) contra o padrão do destino e picos acima de -1 dBTP.
//! - Falas vazias: silêncios mais longos que o limite do destino.
//! - Ritmo: quanto demora até a primeira fala.
//! - Legendas: quanto da fala tem legenda e se algum bloco pisca rápido demais para ler.
//! - Vícios de linguagem: "né", "éé", "tipo,", "tá ligado"… (pela transcrição).
//! - Saltos de volume ao longo do vídeo e música que não abaixa quando alguém fala.
//!
//! Cada problema aponta o trecho e, quando dá, traz a correção (cortar o silêncio, ajustar o
//! volume, gerar legendas). Tudo roda no PC.

use filmcraft_engine::Session;
use filmcraft_project::ClipId;
use filmcraft_time::{TICKS_PER_SECOND, Tick};
use oz_ponte::legendas::Palavra;
use serde_json::json;

use crate::som::FonteSom;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Destino {
    /// Shorts, Reels, TikTok.
    Curto,
    /// YouTube, vídeo longo.
    Longo,
}

impl Destino {
    pub fn nome(self) -> &'static str {
        match self {
            Destino::Curto => "Shorts / Reels / TikTok",
            Destino::Longo => "Vídeo longo",
        }
    }
    /// Volume alvo das plataformas (as duas normalizam perto de -14 LUFS).
    pub fn alvo_lufs(self) -> f64 {
        -14.0
    }
    /// Silêncio mais longo que isso é "fala vazia".
    pub fn pausa_max(self) -> f64 {
        match self {
            Destino::Curto => 0.7,
            Destino::Longo => 1.5,
        }
    }
    /// Demora máxima até a primeira fala.
    pub fn primeira_fala_max(self) -> f64 {
        match self {
            Destino::Curto => 1.5,
            Destino::Longo => 6.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Categoria {
    Audio,
    FalasVazias,
    Ritmo,
    Legendas,
    Vicios,
}

impl Categoria {
    pub fn nome(self) -> &'static str {
        match self {
            Categoria::Audio => "Áudio",
            Categoria::FalasVazias => "Falas vazias",
            Categoria::Ritmo => "Ritmo",
            Categoria::Legendas => "Legendas",
            Categoria::Vicios => "Vícios",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Correcao {
    /// Tira o trecho e fecha o buraco (todas as trilhas).
    CortarTrecho(Tick, Tick),
    /// Ajusta o volume de todos os clipes de áudio (dB).
    AjustarVolume(f64),
    GerarLegendas,
    /// Liga o "abaixa sozinha na fala" na música.
    AbaixarNaFala(ClipId),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Problema {
    pub categoria: Categoria,
    pub texto: String,
    pub inicio: Tick,
    pub fim: Tick,
    pub correcao: Option<Correcao>,
}

/// O que foi medido no áudio (a parte pesada, feita numa thread).
#[derive(Clone, Debug, PartialEq)]
pub struct Medicao {
    pub lufs: f64,
    pub pico_dbtp: f64,
    /// Silêncios achados no próprio áudio (usados quando não há transcrição).
    pub silencios: Vec<(Tick, Tick)>,
    pub duracao: Tick,
    /// Nível (dBFS, RMS) de cada meio segundo, para achar saltos de volume.
    pub niveis: Vec<f32>,
}

/// O resto da timeline que a análise usa além do áudio e da fala.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Extras {
    /// Cada bloco de legenda na tela: (aparece, some), no tempo da timeline.
    pub blocos_legenda: Vec<(Tick, Tick)>,
    /// Músicas: clipe, começo, fim e se já abaixa na fala.
    pub musicas: Vec<(ClipId, Tick, Tick, bool)>,
}

/// Bloco de legenda que fica menos que isso na tela não dá tempo de ler.
pub const BLOCO_MIN: f64 = 0.3;
/// Diferença de nível entre trechos seguidos (2 s) que conta como salto de volume.
pub const SALTO_DB: f32 = 8.0;

#[derive(Clone, Debug, PartialEq)]
pub struct Relatorio {
    pub notas: Vec<(Categoria, Option<u8>)>,
    pub problemas: Vec<Problema>,
}

fn seg(t: Tick) -> f64 {
    t.0 as f64 / TICKS_PER_SECOND as f64
}

fn tick(s: f64) -> Tick {
    Tick((s * TICKS_PER_SECOND as f64) as i64)
}

/// Mede o áudio mixado da sequência inteira: volume integrado, pico real e silêncios.
pub fn medir(fonte: &FonteSom, duracao: Tick, pausa_min: f64) -> Medicao {
    let taxa = fonte.taxa;
    let mut medidor = filmcraft_audio_dsp::loudness::LoudnessMeter::new(f64::from(taxa), 2);
    let total = crate::som::amostra(duracao, taxa);
    let janela = (taxa / 20) as usize; // 50 ms
    let limiar = 10f32.powf(-45.0 / 20.0); // -45 dBFS
    let mut silencios = Vec::new();
    let mut silencio_desde: Option<i64> = None;
    let mut niveis = Vec::new();
    let (mut energia, mut blocos) = (0.0f64, 0usize);
    let mut pos = 0i64;
    while pos < total {
        let n = (taxa as usize).min((total - pos) as usize);
        let mix = fonte.mixar(pos, n);
        medidor.process_interleaved(&mix);
        for (k, bloco) in mix.chunks(janela * 2).enumerate() {
            let quadrado = bloco.iter().map(|v| v * v).sum::<f32>() / bloco.len().max(1) as f32;
            let rms = quadrado.sqrt();
            // 10 blocos de 50 ms = meio segundo
            energia += f64::from(quadrado);
            blocos += 1;
            if blocos == 10 {
                niveis.push((10.0 * (energia / 10.0).max(1e-12).log10()) as f32);
                (energia, blocos) = (0.0, 0);
            }
            let inicio_bloco = pos + (k * janela) as i64;
            match (rms < limiar, silencio_desde) {
                (true, None) => silencio_desde = Some(inicio_bloco),
                (false, Some(a)) => {
                    empurrar_silencio(&mut silencios, a, inicio_bloco, taxa, pausa_min);
                    silencio_desde = None;
                }
                _ => {}
            }
        }
        pos += n as i64;
    }
    if let Some(a) = silencio_desde {
        empurrar_silencio(&mut silencios, a, total, taxa, pausa_min);
    }
    Medicao { lufs: medidor.integrated(), pico_dbtp: medidor.true_peak_dbtp(), silencios, duracao, niveis }
}

fn empurrar_silencio(v: &mut Vec<(Tick, Tick)>, a: i64, b: i64, taxa: u32, pausa_min: f64) {
    let para_tick = |n: i64| Tick((n as i128 * i128::from(TICKS_PER_SECOND) / i128::from(taxa)) as i64);
    let (ta, tb) = (para_tick(a), para_tick(b));
    if seg(tb) - seg(ta) >= pausa_min {
        v.push((ta, tb));
    }
}

/// Silêncios entre as palavras (mais preciso que pelo áudio quando há transcrição).
pub fn silencios_da_fala(palavras: &[Palavra], duracao: Tick, pausa_min: f64) -> Vec<(Tick, Tick)> {
    let mut v = Vec::new();
    let mut ant = Tick::ZERO;
    for p in palavras {
        if seg(p.inicio) - seg(ant) >= pausa_min {
            v.push((ant, p.inicio));
        }
        ant = ant.max(p.fim);
    }
    if !palavras.is_empty() && seg(duracao) - seg(ant) >= pausa_min {
        v.push((ant, duracao));
    }
    v
}

/// Saltos de volume: compara a média de cada 2 s com os 2 s seguintes (só trechos com som).
pub fn saltos_de_volume(niveis: &[f32]) -> Vec<(Tick, f32)> {
    const SOM: f32 = -45.0;
    let media = |v: &[f32]| {
        let com_som: Vec<f32> = v.iter().copied().filter(|n| *n > SOM).collect();
        (com_som.len() >= 3).then(|| 10.0 * (com_som.iter().map(|n| 10f32.powf(n / 10.0)).sum::<f32>() / com_som.len() as f32).log10())
    };
    let mut out = Vec::new();
    let mut k = 0;
    while k + 8 <= niveis.len() {
        if let (Some(a), Some(b)) = (media(&niveis[k..k + 4]), media(&niveis[k + 4..k + 8]))
            && (b - a).abs() >= SALTO_DB
        {
            out.push((tick((k + 4) as f64 * 0.5), b - a));
            k += 8;
            continue;
        }
        k += 2;
    }
    out
}

/// Vícios de linguagem na transcrição: (primeira palavra, última palavra, como foi dito).
pub fn vicios(palavras: &[Palavra]) -> Vec<(usize, usize, String)> {
    let limpa = |t: &str| t.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase();
    let sozinhos = ["né", "éé", "ééé", "eee", "ee", "ahn", "ãh", "ãã", "hã", "hum", "humm", "hmm", "uhm", "uh", "hein"];
    let mut out = Vec::new();
    let mut i = 0;
    while i < palavras.len() {
        let w = limpa(&palavras[i].texto);
        let prox = palavras.get(i + 1).map(|p| limpa(&p.texto));
        let par = matches!((w.as_str(), prox.as_deref()), ("tipo", Some("assim")) | ("tá" | "ta", Some("ligado")));
        if par {
            out.push((i, i + 1, format!("{} {}", w, prox.unwrap_or_default())));
            i += 2;
            continue;
        }
        // "tipo," com vírgula é muleta; "tipo" no meio da frase é palavra de verdade
        let tipo_muleta = w == "tipo" && palavras[i].texto.trim_end().ends_with(',');
        if sozinhos.contains(&w.as_str()) || tipo_muleta {
            out.push((i, i, w));
        }
        i += 1;
    }
    out
}

/// Junta medição, transcrição e legendas existentes num relatório com notas e problemas.
#[cfg(test)]
pub fn avaliar(m: &Medicao, palavras: &[Palavra], legendas: &[(Tick, Tick)], destino: Destino) -> Relatorio {
    avaliar_completo(m, palavras, legendas, &Extras::default(), destino)
}

/// `avaliar` com o resto da timeline (blocos de legenda e músicas).
pub fn avaliar_completo(m: &Medicao, palavras: &[Palavra], legendas: &[(Tick, Tick)], extras: &Extras, destino: Destino) -> Relatorio {
    let mut problemas = Vec::new();

    // Áudio
    let mut nota_audio = 100.0;
    if m.lufs.is_finite() {
        let dif = destino.alvo_lufs() - m.lufs;
        if dif.abs() > 2.0 {
            nota_audio -= (dif.abs() * 6.0).min(50.0);
            // sobe o volume sem passar de -1 dBTP no pico
            let ganho = filmcraft_audio_dsp::loudness::normalize_gain_db_peak_limited(m.lufs, destino.alvo_lufs(), m.pico_dbtp, -1.0);
            let texto = if dif > 0.0 { format!("Volume baixo: {:.1} LUFS (o padrão é {:.0}).", m.lufs, destino.alvo_lufs()) } else { format!("Volume alto: {:.1} LUFS (o padrão é {:.0}).", m.lufs, destino.alvo_lufs()) };
            problemas.push(Problema { categoria: Categoria::Audio, texto, inicio: Tick::ZERO, fim: m.duracao, correcao: (ganho.abs() >= 0.5).then_some(Correcao::AjustarVolume((ganho * 10.0).round() / 10.0)) });
        }
    } else {
        nota_audio = 0.0;
        problemas.push(Problema { categoria: Categoria::Audio, texto: "Sem som.".into(), inicio: Tick::ZERO, fim: m.duracao, correcao: None });
    }
    if m.pico_dbtp > -1.0 {
        nota_audio -= 20.0;
        problemas.push(Problema {
            categoria: Categoria::Audio,
            texto: format!("Pico estourado: {:.1} dBTP (o limite é -1).", m.pico_dbtp),
            inicio: Tick::ZERO,
            fim: m.duracao,
            correcao: Some(Correcao::AjustarVolume(((-1.0 - m.pico_dbtp) * 10.0).floor() / 10.0)),
        });
    }

    let saltos = saltos_de_volume(&m.niveis);
    for (t, d) in &saltos {
        nota_audio -= 6.0;
        let texto = if *d > 0.0 { format!("O volume sobe de repente ({d:+.0} dB).") } else { format!("O volume cai de repente ({d:+.0} dB).") };
        problemas.push(Problema { categoria: Categoria::Audio, texto, inicio: Tick((t.0 - tick(1.0).0).max(0)), fim: Tick(t.0 + tick(1.0).0), correcao: None });
    }
    // música por baixo da fala sem abaixar
    if let (Some(a), Some(b)) = (palavras.first().map(|p| p.inicio), palavras.last().map(|p| p.fim)) {
        for (clip, ini, fim, abaixa) in &extras.musicas {
            let junto = palavras.iter().filter(|p| p.inicio < *fim && p.fim > *ini).count();
            if !abaixa && *ini < b && *fim > a && junto >= 3 {
                nota_audio -= 10.0;
                problemas.push(Problema {
                    categoria: Categoria::Audio,
                    texto: "A música não abaixa quando alguém fala (briga com a voz).".into(),
                    inicio: (*ini).max(a),
                    fim: (*fim).min(b),
                    correcao: Some(Correcao::AbaixarNaFala(*clip)),
                });
            }
        }
    }

    // Falas vazias
    let silencios = if palavras.is_empty() { m.silencios.clone() } else { silencios_da_fala(palavras, m.duracao, destino.pausa_max()) };
    let vazio: f64 = silencios.iter().map(|(a, b)| seg(*b) - seg(*a)).sum();
    let nota_vazias = (100.0 - vazio / seg(m.duracao).max(1.0) * 250.0).max(0.0);
    for (a, b) in &silencios {
        problemas.push(Problema {
            categoria: Categoria::FalasVazias,
            texto: format!("Silêncio de {:.1} s.", seg(*b) - seg(*a)),
            inicio: *a,
            fim: *b,
            // corta o silêncio deixando um respiro de 0,15 s de cada lado
            correcao: (seg(*b) - seg(*a) > 0.4).then(|| Correcao::CortarTrecho(Tick(a.0 + tick(0.15).0), Tick(b.0 - tick(0.15).0))),
        });
    }

    // Ritmo
    let primeira = palavras.first().map(|p| seg(p.inicio)).or_else(|| m.silencios.first().filter(|(a, _)| a.0 == 0).map(|(_, b)| seg(*b)));
    let nota_ritmo = match primeira {
        Some(t) if t > destino.primeira_fala_max() => {
            problemas.push(Problema {
                categoria: Categoria::Ritmo,
                texto: format!("A primeira fala só começa em {t:.1} s (ideal até {:.1} s).", destino.primeira_fala_max()),
                inicio: Tick::ZERO,
                fim: tick(t),
                correcao: None,
            });
            Some((100.0 - (t - destino.primeira_fala_max()) * 15.0).max(0.0))
        }
        Some(_) => Some(100.0),
        None => None,
    };

    // Legendas
    let nota_legendas = if palavras.is_empty() {
        None
    } else {
        let com = palavras.iter().filter(|p| legendas.iter().any(|(a, b)| *a <= p.inicio && p.fim <= *b)).count();
        let frac = com as f64 / palavras.len() as f64;
        if frac < 0.95 {
            problemas.push(Problema {
                categoria: Categoria::Legendas,
                texto: format!("{:.0}% da fala está sem legenda.", (1.0 - frac) * 100.0),
                inicio: palavras[0].inicio,
                fim: palavras.last().map_or(Tick::ZERO, |p| p.fim),
                correcao: Some(Correcao::GerarLegendas),
            });
        }
        let rapidos: Vec<&(Tick, Tick)> = extras.blocos_legenda.iter().filter(|(a, b)| seg(*b) - seg(*a) < BLOCO_MIN).collect();
        if let Some((a, b)) = rapidos.first() {
            problemas.push(Problema {
                categoria: Categoria::Legendas,
                texto: format!("{} bloco(s) de legenda ficam menos de {BLOCO_MIN:.1} s na tela: não dá tempo de ler (junte mais palavras por vez).", rapidos.len()),
                inicio: *a,
                fim: *b,
                correcao: None,
            });
        }
        let parte_rapida = rapidos.len() as f64 / extras.blocos_legenda.len().max(1) as f64;
        Some(frac * 100.0 - parte_rapida * 40.0)
    };

    // Vícios de linguagem
    let achados = vicios(palavras);
    for (i, j, dito) in &achados {
        problemas.push(Problema {
            categoria: Categoria::Vicios,
            texto: format!("\"{dito}\""),
            inicio: palavras[*i].inicio,
            fim: palavras[*j].fim,
            correcao: Some(Correcao::CortarTrecho(palavras[*i].inicio, palavras[*j].fim)),
        });
    }
    let minutos = (seg(m.duracao) / 60.0).max(0.25);
    let nota_vicios = (!palavras.is_empty()).then(|| 100.0 - achados.len() as f64 / minutos * 12.0);

    let n = |v: f64| Some(v.round().clamp(0.0, 100.0) as u8);
    Relatorio {
        notas: vec![
            (Categoria::Audio, n(nota_audio)),
            (Categoria::FalasVazias, n(nota_vazias)),
            (Categoria::Ritmo, nota_ritmo.and_then(n)),
            (Categoria::Legendas, nota_legendas.and_then(n)),
            (Categoria::Vicios, nota_vicios.and_then(n)),
        ],
        problemas,
    }
}

/// Aplica uma correção (as que mexem na timeline; "gerar legendas" é a tela que faz).
pub fn corrigir(s: &mut Session, c: &Correcao, clipes_de_audio: &[ClipId]) -> Result<(), String> {
    let exec = |s: &mut Session, cmd: &str, p: serde_json::Value| s.execute(cmd, p).map(|_| ()).map_err(|e| e.to_string());
    match c {
        Correcao::CortarTrecho(a, b) => {
            exec(s, "markers.markIn", json!({"time": a.0, "target": "program"}))?;
            exec(s, "markers.markOut", json!({"time": b.0, "target": "program"}))?;
            let r = exec(s, "sequence.extract", json!({}));
            let _ = exec(s, "markers.clearInOut", json!({"target": "program"}));
            r
        }
        Correcao::AjustarVolume(db) => {
            let ids: Vec<u64> = clipes_de_audio.iter().map(|c| c.0).collect();
            if ids.is_empty() {
                return Err("nenhum clipe de áudio".into());
            }
            exec(s, "clip.audioGain", json!({"clips": ids, "mode": "adjust", "db": db}))
        }
        Correcao::GerarLegendas => Ok(()),
        Correcao::AbaixarNaFala(clip) => crate::edicao::abaixar_na_fala(s, *clip, true, -12.0).map(|_| ()).map_err(|e| e.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(t: &str, a: f64, b: f64) -> Palavra {
        Palavra { texto: t.into(), inicio: tick(a), fim: tick(b) }
    }

    fn medicao(lufs: f64, pico: f64, dur: f64) -> Medicao {
        Medicao { lufs, pico_dbtp: pico, silencios: vec![], duracao: tick(dur), niveis: vec![] }
    }

    #[test]
    fn vicios_de_linguagem_com_corte() {
        let falas = [p("Então,", 0.0, 0.3), p("né,", 0.3, 0.5), p("tipo,", 0.6, 0.8), p("o", 0.9, 1.0), p("tipo", 1.0, 1.2), p("certo", 1.2, 1.5), p("tá", 1.6, 1.7), p("ligado?", 1.7, 2.0), p("éé", 2.1, 2.5)];
        let v = vicios(&falas);
        let ditos: Vec<&str> = v.iter().map(|(_, _, d)| d.as_str()).collect();
        assert_eq!(ditos, ["né", "tipo", "tá ligado", "éé"], "o 'tipo' sem vírgula é palavra de verdade");
        let r = avaliar(&medicao(-14.0, -3.0, 30.0), &falas, &[], Destino::Curto);
        let tl = r.problemas.iter().find(|p| p.texto.contains("tá ligado")).unwrap();
        assert_eq!(tl.correcao, Some(Correcao::CortarTrecho(tick(1.6), tick(2.0))), "corta as duas palavras");
        assert!(r.notas[4].1.unwrap() < 100);
        let limpo = avaliar(&medicao(-14.0, -3.0, 30.0), &[p("oi", 0.0, 0.3), p("gente", 0.3, 0.6)], &[], Destino::Curto);
        assert_eq!(limpo.notas[4], (Categoria::Vicios, Some(100)));
    }

    #[test]
    fn salto_de_volume_e_musica_sem_abaixar() {
        // 4 s em -30 dB e depois 4 s em -15 dB
        let mut m = medicao(-14.0, -3.0, 8.0);
        m.niveis = [vec![-30.0; 8], vec![-15.0; 8]].concat();
        let saltos = saltos_de_volume(&m.niveis);
        assert_eq!(saltos.len(), 1, "{saltos:?}");
        assert!((seg(saltos[0].0) - 4.0).abs() < 1.1 && saltos[0].1 > 10.0, "{saltos:?}");
        assert!(saltos_de_volume(&[-20.0; 16]).is_empty(), "nível constante não salta");
        assert!(saltos_de_volume(&[[-20.0; 8], [-60.0; 8]].concat()).is_empty(), "silêncio depois não é salto");
        let falas = [p("oi", 1.0, 1.3), p("tudo", 1.4, 1.7), p("bem", 1.8, 2.1)];
        let musica = ClipId(77);
        let extras = Extras { musicas: vec![(musica, Tick::ZERO, tick(8.0), false)], ..Default::default() };
        let r = avaliar_completo(&m, &falas, &[], &extras, Destino::Curto);
        assert!(r.problemas.iter().any(|p| p.correcao == Some(Correcao::AbaixarNaFala(musica))));
        assert!(r.problemas.iter().any(|p| p.texto.contains("sobe de repente")));
        let ok = Extras { musicas: vec![(musica, Tick::ZERO, tick(8.0), true)], ..Default::default() };
        assert!(!avaliar_completo(&m, &falas, &[], &ok, Destino::Curto).problemas.iter().any(|p| matches!(p.correcao, Some(Correcao::AbaixarNaFala(_)))));
    }

    #[test]
    fn legenda_que_pisca_rapido_demais() {
        let falas = [p("oi", 0.0, 0.1), p("gente", 0.1, 0.2), p("vamos", 0.2, 1.0)];
        let extras = Extras { blocos_legenda: vec![(tick(0.0), tick(0.1)), (tick(0.1), tick(0.2)), (tick(0.2), tick(1.0))], ..Default::default() };
        let r = avaliar_completo(&medicao(-14.0, -3.0, 2.0), &falas, &[(tick(0.0), tick(1.0))], &extras, Destino::Curto);
        let p = r.problemas.iter().find(|p| p.categoria == Categoria::Legendas).expect("aviso de legenda rápida");
        assert!(p.texto.starts_with("2 bloco"), "{}", p.texto);
        assert!(r.notas[3].1.unwrap() < 100);
    }

    #[test]
    fn audio_no_padrao_e_sem_pico_tira_100() {
        let r = avaliar(&medicao(-14.3, -2.0, 30.0), &[], &[], Destino::Curto);
        assert_eq!(r.notas[0], (Categoria::Audio, Some(100)));
        assert!(r.problemas.iter().all(|p| p.categoria != Categoria::Audio));
    }

    #[test]
    fn volume_baixo_sugere_subir_sem_estourar() {
        let r = avaliar(&medicao(-24.0, -12.0, 30.0), &[], &[], Destino::Curto);
        let p = r.problemas.iter().find(|p| p.categoria == Categoria::Audio).unwrap();
        let Some(Correcao::AjustarVolume(db)) = p.correcao else { panic!("{p:?}") };
        assert!(db > 0.0 && db <= 11.0, "sobe até o pico chegar a -1 dBTP: {db}");
        assert!(r.notas[0].1.unwrap() < 100);
    }

    #[test]
    fn pico_estourado_vira_problema() {
        let r = avaliar(&medicao(-14.0, 0.5, 30.0), &[], &[], Destino::Curto);
        assert!(r.problemas.iter().any(|p| p.texto.contains("Pico")));
    }

    #[test]
    fn silencios_entre_palavras_e_corte_com_respiro() {
        let falas = [p("oi", 0.2, 0.5), p("tudo", 0.6, 0.9), p("bem", 2.3, 2.7)];
        let r = avaliar(&medicao(-14.0, -3.0, 3.0), &falas, &[], Destino::Curto);
        let vazios: Vec<&Problema> = r.problemas.iter().filter(|p| p.categoria == Categoria::FalasVazias).collect();
        assert_eq!(vazios.len(), 1, "só a pausa de 1,4 s (as outras são curtas)");
        let Some(Correcao::CortarTrecho(a, b)) = vazios[0].correcao else { panic!() };
        assert!((seg(a) - 1.05).abs() < 0.01 && (seg(b) - 2.15).abs() < 0.01, "{} {}", seg(a), seg(b));
        // vídeo longo aceita pausas maiores
        let longo = avaliar(&medicao(-14.0, -3.0, 3.0), &falas, &[], Destino::Longo);
        assert!(longo.problemas.iter().all(|p| p.categoria != Categoria::FalasVazias));
    }

    #[test]
    fn primeira_fala_atrasada_e_legenda_faltando() {
        let falas = [p("oi", 3.0, 3.3), p("gente", 3.35, 3.8)];
        let r = avaliar(&medicao(-14.0, -3.0, 10.0), &falas, &[], Destino::Curto);
        assert!(r.problemas.iter().any(|p| p.categoria == Categoria::Ritmo));
        assert_eq!(r.notas[3], (Categoria::Legendas, Some(0)));
        assert!(r.problemas.iter().any(|p| p.correcao == Some(Correcao::GerarLegendas)));
        let com_legenda = avaliar(&medicao(-14.0, -3.0, 10.0), &falas, &[(tick(2.9), tick(4.0))], Destino::Curto);
        assert_eq!(com_legenda.notas[3], (Categoria::Legendas, Some(100)));
    }

    #[test]
    fn mede_a_demo_e_cortar_trecho_encurta_a_timeline() {
        let mut s = oz_motor::nova_sessao();
        s.execute("file.openDemoProject", json!({})).unwrap();
        let t = crate::modelo::trilhas(&s.project, s.active_sequence().unwrap());
        let dur = crate::modelo::duracao(&t);
        let m = medir(&FonteSom::da_sessao(&s).unwrap(), dur, 0.7);
        assert!(m.lufs.is_finite() && m.lufs < 0.0, "{}", m.lufs);
        corrigir(&mut s, &Correcao::CortarTrecho(tick(2.0), tick(4.0)), &[]).unwrap();
        let depois = crate::modelo::duracao(&crate::modelo::trilhas(&s.project, s.active_sequence().unwrap()));
        assert!((seg(dur) - seg(depois) - 2.0).abs() < 0.1, "{} -> {}", seg(dur), seg(depois));
    }

    #[test]
    fn ajustar_volume_muda_a_medicao() {
        let mut s = oz_motor::nova_sessao();
        s.execute("file.openDemoProject", json!({})).unwrap();
        let t = crate::modelo::trilhas(&s.project, s.active_sequence().unwrap());
        let dur = Tick(tick(5.0).0.min(crate::modelo::duracao(&t).0));
        let audio: Vec<ClipId> = t.iter().filter(|t| t.sigla.starts_with('A')).flat_map(|t| t.clipes.iter().map(|c| c.id)).collect();
        let antes = medir(&FonteSom::da_sessao(&s).unwrap(), dur, 0.7).lufs;
        corrigir(&mut s, &Correcao::AjustarVolume(-6.0), &audio).unwrap();
        let depois = medir(&FonteSom::da_sessao(&s).unwrap(), dur, 0.7).lufs;
        assert!((antes - depois - 6.0).abs() < 1.0, "{antes} -> {depois}");
    }
}
