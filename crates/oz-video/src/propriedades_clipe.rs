//! Posição, escala, rotação e opacidade de um clipe comum da timeline (vídeo, imagem, motion
//! como um todo). São os efeitos fixos "Motion" e "Opacity" que todo clipe do FilmCraft tem.
//! Tudo passa pelos comandos do FilmCraft (entra no desfazer); o arraste de um número junta os
//! passos com `begin`/`merge`.

use filmcraft_engine::Session;
use filmcraft_project::keyframe::ParamValue;
use filmcraft_project::{ClipId, TrackItem};
use filmcraft_time::Tick;
use oz_ponte::propriedades::{Prop, Valor};
use serde_json::json;

fn efeito_e_param(p: Prop) -> (&'static str, &'static str) {
    match p {
        Prop::Posicao => ("motion", "position"),
        Prop::Escala => ("motion", "scale"),
        Prop::Rotacao => ("motion", "rotation"),
        Prop::Opacidade => ("opacity", "opacity"),
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Estado {
    pub valor: Valor,
    pub animada: bool,
    pub key_no_cursor: bool,
}

fn achar(s: &Session, clip: ClipId) -> Option<&TrackItem> {
    s.active_sequence()?.find_item(clip).map(|(_, c)| c)
}

/// Tempo do clipe (o das keyframes dele) para um instante da timeline.
fn tempo_clipe(c: &TrackItem, t: Tick) -> Tick {
    Tick(c.source_in.0 + ((t.0 - c.start.0) as f64 * c.speed) as i64)
}

pub fn ler(s: &Session, clip: ClipId, prop: Prop, t: Tick) -> Option<Estado> {
    let c = achar(s, clip)?;
    let (ef, pa) = efeito_e_param(prop);
    let param = c.effects.iter().find(|e| e.effect == ef)?.param(pa)?;
    let tc = tempo_clipe(c, t);
    let (w, h) = s.active_sequence().map(|q| (q.settings.width as f64, q.settings.height as f64)).unwrap_or((1920.0, 1080.0));
    let valor = match param.value_at(tc) {
        // posição "automática" (NaN) é o centro do quadro
        ParamValue::Vec2(v) => Valor::XY(if v.x.is_nan() { w / 2.0 } else { v.x }, if v.y.is_nan() { h / 2.0 } else { v.y }),
        ParamValue::Float(f) => Valor::Um(f),
        _ => return None,
    };
    let meio_quadro = filmcraft_time::TICKS_PER_SECOND / 120;
    let key_no_cursor = param.keyframes.iter().any(|k| (k.time.0 - tc.0).abs() <= meio_quadro);
    Some(Estado { valor, animada: !param.keyframes.is_empty(), key_no_cursor })
}

/// Muda o valor no instante `t` (keyframe se animada; valor fixo se não). `comeco` = primeiro
/// passo de um gesto (os seguintes se juntam a ele no desfazer).
pub fn escrever(s: &mut Session, clip: ClipId, prop: Prop, t: Tick, valor: Valor, comeco: bool) -> Result<(), String> {
    let (ef, pa) = efeito_e_param(prop);
    let v = match valor {
        Valor::XY(x, y) => json!([x, y]),
        Valor::Um(f) => json!(f),
    };
    s.execute("effects.setParam", json!({"clip": clip.0, "effect": ef, "param": pa, "value": v, "time": t.0, "begin": comeco, "merge": true, "mask": null}))
        .map(|_| ())
        .map_err(|e| e.to_string())
}

/// Liga/desliga a animação (cronômetro). Ligar cria o primeiro keyframe em `t`.
pub fn animar(s: &mut Session, clip: ClipId, prop: Prop, t: Tick) -> Result<(), String> {
    let (ef, pa) = efeito_e_param(prop);
    s.set_playhead(t);
    // sem `"mask": null` o FilmCraft procura o parâmetro numa máscara e não faz nada
    s.execute("effects.toggleAnimation", json!({"clip": clip.0, "effect": ef, "param": pa, "mask": null})).map(|_| ()).map_err(|e| e.to_string())
}

/// Cria um keyframe em `t` com o valor atual, ou apaga o que estiver lá.
pub fn alternar_key(s: &mut Session, clip: ClipId, prop: Prop, t: Tick) -> Result<(), String> {
    let (ef, pa) = efeito_e_param(prop);
    s.execute("effects.addKeyframe", json!({"clip": clip.0, "effect": ef, "param": pa, "time": t.0, "mask": null})).map(|_| ()).map_err(|e| e.to_string())
}

/// Recorte do clipe (efeito Crop do FilmCraft): esquerda, topo, direita e base, em %.
pub fn ler_recorte(s: &Session, clip: ClipId) -> Option<[f64; 4]> {
    let c = achar(s, clip)?;
    let e = c.effects.iter().find(|e| e.effect == "crop")?;
    let v = |p: &str| e.param(p).and_then(|x| x.value.as_f64()).unwrap_or(0.0);
    Some([v("left"), v("top"), v("right"), v("bottom")])
}

/// Muda o recorte (põe o efeito Crop na primeira vez). `comeco` = primeiro passo de um gesto.
pub fn escrever_recorte(s: &mut Session, clip: ClipId, lados: [f64; 4], comeco: bool) -> Result<(), String> {
    let antes = match ler_recorte(s, clip) {
        Some(v) => v,
        None => {
            s.execute("effects.apply", json!({"clips": [clip.0], "effect": "crop"})).map_err(|e| e.to_string())?;
            [0.0; 4]
        }
    };
    let inicio = achar(s, clip).map(|c| c.start).unwrap_or_default();
    // só os lados que mudaram: o FilmCraft junta no desfazer os passos seguidos do mesmo
    // parâmetro (um arraste de borda vira um passo só); vários lados de uma vez, num grupo
    let mudados: Vec<(&str, f64)> = ["left", "top", "right", "bottom"].into_iter().zip(lados).zip(antes).filter(|((_, v), a)| (v - a).abs() > 1e-9).map(|((n, v), _)| (n, v)).collect();
    let escrever = |s: &mut Session| -> filmcraft_engine::Result<()> {
        for (nome, v) in &mudados {
            s.execute("effects.setParam", json!({"clip": clip.0, "effect": "crop", "param": nome, "value": v.clamp(0.0, 100.0), "time": inicio.0, "begin": comeco, "merge": true, "mask": null}))?;
        }
        Ok(())
    };
    if mudados.len() > 1 {
        s.edit_group("Recorte", |s| escrever(s)).map_err(|e| e.to_string())
    } else {
        escrever(s).map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests_publicos {
    use super::*;
    use crate::modelo;

    pub fn demo_com_clipe() -> (Session, ClipId, Tick) {
        let mut s = oz_motor::nova_sessao();
        s.execute("file.openDemoProject", json!({})).unwrap();
        let t = modelo::trilhas(&s.project, s.active_sequence().unwrap());
        // o primeiro clipe da V1 está no centro, sem mudanças (o da V2 da demo é um vídeo no canto)
        let c = t.iter().find(|t| t.sigla == "V1").unwrap().clipes[0].clone();
        let meio = Tick((c.inicio.0 + c.fim.0) / 2);
        (s, c.id, meio)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::tests_publicos::demo_com_clipe;
    use crate::regua::tick;

    #[test]
    fn le_valores_padrao() {
        let (s, c, t) = demo_com_clipe();
        let q = s.active_sequence().unwrap();
        let centro = (q.settings.width as f64 / 2.0, q.settings.height as f64 / 2.0);
        assert_eq!(ler(&s, c, Prop::Posicao, t).unwrap().valor, Valor::XY(centro.0, centro.1), "posição automática = centro");
        assert_eq!(ler(&s, c, Prop::Escala, t).unwrap().valor, Valor::Um(100.0));
        assert_eq!(ler(&s, c, Prop::Opacidade, t).unwrap().valor, Valor::Um(100.0));
    }

    #[test]
    fn mudar_escala_muda_o_quadro_e_o_desfazer_junta_o_gesto() {
        let (mut s, c, t) = demo_com_clipe();
        let antes = s.try_render_program_with_offline_at(0.1, t).unwrap().0;
        // um gesto: três passos de arraste
        escrever(&mut s, c, Prop::Escala, t, Valor::Um(80.0), true).unwrap();
        escrever(&mut s, c, Prop::Escala, t, Valor::Um(60.0), false).unwrap();
        escrever(&mut s, c, Prop::Escala, t, Valor::Um(50.0), false).unwrap();
        assert_eq!(ler(&s, c, Prop::Escala, t).unwrap().valor, Valor::Um(50.0));
        let depois = s.try_render_program_with_offline_at(0.1, t).unwrap().0;
        assert_ne!(antes.px, depois.px, "o quadro mudou");
        s.execute("edit.undo", json!({})).unwrap();
        assert_eq!(ler(&s, c, Prop::Escala, t).unwrap().valor, Valor::Um(100.0), "um Ctrl+Z desfaz o gesto inteiro");
    }

    #[test]
    fn animar_opacidade_entre_dois_pontos() {
        let (mut s, c, t) = demo_com_clipe();
        let (t1, t2) = (Tick(t.0 - tick(0.5).0), Tick(t.0 + tick(0.5).0));
        animar(&mut s, c, Prop::Opacidade, t1).unwrap();
        assert!(ler(&s, c, Prop::Opacidade, t1).unwrap().animada);
        escrever(&mut s, c, Prop::Opacidade, t1, Valor::Um(0.0), true).unwrap();
        escrever(&mut s, c, Prop::Opacidade, t2, Valor::Um(100.0), true).unwrap();
        let Valor::Um(meio) = ler(&s, c, Prop::Opacidade, t).unwrap().valor else { panic!() };
        assert!((meio - 50.0).abs() < 5.0, "no meio: {meio}");
        assert!(ler(&s, c, Prop::Opacidade, t2).unwrap().key_no_cursor);
        alternar_key(&mut s, c, Prop::Opacidade, t2).unwrap();
        assert!(!ler(&s, c, Prop::Opacidade, t2).unwrap().key_no_cursor, "apagou o keyframe");
    }

    #[test]
    fn posicao_move_o_clipe() {
        let (mut s, c, t) = demo_com_clipe();
        escrever(&mut s, c, Prop::Posicao, t, Valor::XY(100.0, 200.0), true).unwrap();
        assert_eq!(ler(&s, c, Prop::Posicao, t).unwrap().valor, Valor::XY(100.0, 200.0));
    }
}

#[cfg(test)]
mod tests_recorte {
    use super::*;

    #[test]
    fn recorte_vai_e_desfaz_num_passo() {
        let mut s = oz_motor::nova_sessao();
        s.execute("file.openDemoProject", json!({})).unwrap();
        let clip = s.active_sequence().unwrap().video_tracks[0].items[0].id;
        let undo0 = s.history.undo.len();
        escrever_recorte(&mut s, clip, [10.0, 0.0, 0.0, 0.0], true).unwrap();
        escrever_recorte(&mut s, clip, [20.0, 0.0, 0.0, 0.0], false).unwrap();
        escrever_recorte(&mut s, clip, [25.0, 0.0, 0.0, 0.0], false).unwrap();
        assert!(s.history.undo.len() - undo0 <= 2, "o efeito e um passo do arraste");
        assert_eq!(ler_recorte(&s, clip).unwrap()[0], 25.0);
        s.execute("edit.undo", json!({})).unwrap();
        assert!(ler_recorte(&s, clip).is_none_or(|r| r[0] == 0.0));
    }
}
