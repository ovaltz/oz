//! Prontos de um clique para o clipe: stop motion, bordas arredondadas, distorção engraçada,
//! preto e branco forte (vídeo) e voz de rádio, voz impactante (áudio). Cada um põe efeitos do
//! FilmCraft já ajustados, num passo só do Ctrl+Z; depois tudo continua editável nos Efeitos.
//!
//! As ideias são as de sempre em edição de Reels; os valores e os nomes são nossos.

use filmcraft_engine::Session;
use filmcraft_project::ClipId;
use filmcraft_time::TICKS_PER_SECOND;
use serde_json::{Value, json};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Receita {
    StopMotion,
    BordasArredondadas,
    DistorcaoEngracada,
    PretoEBrancoForte,
    VozDeRadio,
    VozImpactante,
}

impl Receita {
    pub const VIDEO: [Receita; 4] = [Receita::StopMotion, Receita::BordasArredondadas, Receita::DistorcaoEngracada, Receita::PretoEBrancoForte];
    pub const AUDIO: [Receita; 2] = [Receita::VozDeRadio, Receita::VozImpactante];

    pub fn nome(self) -> &'static str {
        match self {
            Receita::StopMotion => "Stop motion",
            Receita::BordasArredondadas => "Bordas arredondadas",
            Receita::DistorcaoEngracada => "Distorção engraçada",
            Receita::PretoEBrancoForte => "Preto e branco forte",
            Receita::VozDeRadio => "Voz de rádio",
            Receita::VozImpactante => "Voz impactante",
        }
    }

    pub fn dica(self) -> &'static str {
        match self {
            Receita::StopMotion => "Segura cada imagem: o vídeo anda a 8 quadros por segundo",
            Receita::BordasArredondadas => "Cantos arredondados com uma margem fina, bom para vídeo dentro de vídeo",
            Receita::DistorcaoEngracada => "A imagem ondula e entorta o tempo todo",
            Receita::PretoEBrancoForte => "Sem cor, com contraste alto",
            Receita::VozDeRadio => "Corta graves e agudos e comprime: som de rádio ou telefone",
            Receita::VozImpactante => "Mais grave e mais brilho, comprimida e mais alta",
        }
    }

    /// Os efeitos que a receita põe (para tirar depois).
    fn efeitos(self) -> &'static [&'static str] {
        match self {
            Receita::StopMotion => &["posterize_time"],
            Receita::BordasArredondadas => &["rounded_crop"],
            Receita::DistorcaoEngracada => &["turbulent_displace"],
            Receita::PretoEBrancoForte => &["lumetri"],
            Receita::VozDeRadio => &["highpass", "lowpass", "dynamics", "amplify"],
            Receita::VozImpactante => &["bass", "treble", "dynamics", "amplify"],
        }
    }
}

fn param(s: &mut Session, clip: ClipId, efeito: &str, nome: &str, v: Value, tempo: i64) -> filmcraft_engine::Result<()> {
    s.execute("effects.setParam", json!({"clip": clip.0, "effect": efeito, "param": nome, "value": v, "time": tempo, "begin": true, "merge": false, "mask": null})).map(|_| ())
}

fn por(s: &mut Session, clip: ClipId, efeito: &str) -> filmcraft_engine::Result<()> {
    s.execute("effects.apply", json!({"clips": [clip.0], "effect": efeito})).map(|_| ())
}

/// Já tem algum efeito desta receita no clipe.
pub fn tem(s: &Session, clip: ClipId, r: Receita) -> bool {
    s.active_sequence().and_then(|q| q.find_item(clip)).is_some_and(|(_, it)| it.effects.iter().any(|e| r.efeitos().contains(&e.effect.as_str())))
}

/// Aplica a receita no clipe (um passo só no Ctrl+Z). Se já tinha, troca pelos valores da receita.
pub fn aplicar(s: &mut Session, clip: ClipId, r: Receita) -> Result<(), String> {
    let (inicio, fim) = s.active_sequence().and_then(|q| q.find_item(clip)).map(|(_, it)| (it.start.0, it.end().0)).ok_or("clipe não encontrado")?;
    s.edit_group(r.nome(), |s| {
        tirar_efeitos(s, clip, r)?;
        match r {
            Receita::StopMotion => {
                por(s, clip, "posterize_time")?;
                param(s, clip, "posterize_time", "rate", json!(8.0), inicio)?;
            }
            Receita::BordasArredondadas => {
                por(s, clip, "rounded_crop")?;
                for lado in ["left", "top", "right", "bottom"] {
                    param(s, clip, "rounded_crop", lado, json!(3.0), inicio)?;
                }
                param(s, clip, "rounded_crop", "radius", json!(70.0), inicio)?;
                param(s, clip, "rounded_crop", "feather", json!(1.5), inicio)?;
            }
            Receita::DistorcaoEngracada => {
                por(s, clip, "turbulent_displace")?;
                param(s, clip, "turbulent_displace", "amount", json!(70.0), inicio)?;
                param(s, clip, "turbulent_displace", "size", json!(180.0), inicio)?;
                // a "evolução" anda o clipe todo: a imagem não para de ondular
                s.execute("effects.toggleAnimation", json!({"clip": clip.0, "effect": "turbulent_displace", "param": "evolution"}))?;
                let voltas = 360.0 * ((fim - inicio) as f64 / TICKS_PER_SECOND as f64).max(0.5);
                param(s, clip, "turbulent_displace", "evolution", json!(0.0), inicio)?;
                param(s, clip, "turbulent_displace", "evolution", json!(voltas), fim)?;
            }
            Receita::PretoEBrancoForte => {
                por(s, clip, "lumetri")?;
                param(s, clip, "lumetri", "saturation", json!(0.0), inicio)?;
                param(s, clip, "lumetri", "contrast", json!(55.0), inicio)?;
                param(s, clip, "lumetri", "exposure", json!(0.15), inicio)?;
            }
            Receita::VozDeRadio => {
                por(s, clip, "highpass")?;
                param(s, clip, "highpass", "cutoff", json!(450.0), inicio)?;
                por(s, clip, "lowpass")?;
                param(s, clip, "lowpass", "cutoff", json!(3200.0), inicio)?;
                por(s, clip, "dynamics")?;
                param(s, clip, "dynamics", "threshold", json!(-28.0), inicio)?;
                param(s, clip, "dynamics", "ratio", json!(8.0), inicio)?;
                por(s, clip, "amplify")?;
                param(s, clip, "amplify", "gain", json!(5.0), inicio)?;
            }
            Receita::VozImpactante => {
                por(s, clip, "bass")?;
                param(s, clip, "bass", "boost", json!(6.0), inicio)?;
                por(s, clip, "treble")?;
                param(s, clip, "treble", "boost", json!(3.0), inicio)?;
                por(s, clip, "dynamics")?;
                param(s, clip, "dynamics", "threshold", json!(-24.0), inicio)?;
                param(s, clip, "dynamics", "ratio", json!(4.0), inicio)?;
                por(s, clip, "amplify")?;
                param(s, clip, "amplify", "gain", json!(3.0), inicio)?;
            }
        }
        Ok(())
    })
    .map_err(|e| e.to_string())
}

fn tirar_efeitos(s: &mut Session, clip: ClipId, r: Receita) -> filmcraft_engine::Result<()> {
    loop {
        let i = s.active_sequence().and_then(|q| q.find_item(clip)).and_then(|(_, it)| it.effects.iter().rposition(|e| r.efeitos().contains(&e.effect.as_str())));
        let Some(i) = i else { return Ok(()) };
        s.execute("effects.remove", json!({"clip": clip.0, "index": i}))?;
    }
}

/// Tira a receita do clipe (um passo só no Ctrl+Z).
pub fn tirar(s: &mut Session, clip: ClipId, r: Receita) -> Result<(), String> {
    s.edit_group(r.nome(), |s| tirar_efeitos(s, clip, r)).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cada_receita_poe_os_efeitos_num_passo_e_tirar_limpa() {
        let mut s = oz_motor::nova_sessao();
        s.execute("file.openDemoProject", json!({})).unwrap();
        let q = s.active_sequence().unwrap();
        let (v, a) = (q.video_tracks[0].items[0].id, q.audio_tracks[0].items[0].id);
        for (clip, lista) in [(v, &Receita::VIDEO[..]), (a, &Receita::AUDIO[..])] {
            for r in lista {
                let n = s.history.undo.len();
                aplicar(&mut s, clip, *r).unwrap_or_else(|e| panic!("{}: {e}", r.nome()));
                assert_eq!(s.history.undo.len(), n + 1, "{}: um passo só", r.nome());
                assert!(tem(&s, clip, *r), "{}", r.nome());
                // aplicar de novo não empilha
                aplicar(&mut s, clip, *r).unwrap();
                let it = s.active_sequence().unwrap().find_item(clip).unwrap().1.clone();
                for e in r.efeitos() {
                    assert_eq!(it.effects.iter().filter(|x| x.effect == *e).count(), 1, "{}: {e} uma vez", r.nome());
                }
                tirar(&mut s, clip, *r).unwrap();
                assert!(!tem(&s, clip, *r), "{}: tirou", r.nome());
            }
        }
    }

    #[test]
    fn stop_motion_segura_a_imagem() {
        let mut s = oz_motor::nova_sessao();
        s.execute("file.openDemoProject", json!({})).unwrap();
        let v = s.active_sequence().unwrap().video_tracks[0].items[0].id;
        let ini = s.active_sequence().unwrap().find_item(v).unwrap().1.start;
        let quadro = |s: &mut Session, q: i64| s.try_render_program_with_offline_at(0.1, filmcraft_time::Tick(ini.0 + TICKS_PER_SECOND + q * TICKS_PER_SECOND / 30)).unwrap().0.px;
        let antes = (0..4).filter(|q| quadro(&mut s, *q) == quadro(&mut s, q + 1)).count();
        assert_eq!(antes, 0, "sem a receita o vídeo muda a cada quadro");
        aplicar(&mut s, v, Receita::StopMotion).unwrap();
        // a 8 q/s cada imagem fica ~4 quadros de 30: dois quadros vizinhos dentro do mesmo degrau são iguais
        let iguais = (0..4).filter(|q| quadro(&mut s, *q) == quadro(&mut s, q + 1)).count();
        assert!(iguais >= 2, "{iguais}");
    }
}
