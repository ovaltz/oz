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
