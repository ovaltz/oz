//! Testes da tela com mouse e teclado simulados (egui_kittest): arrastam, clicam e apertam
//! teclas como a pessoa faria, sem abrir janela de verdade.

use egui::{Key, Modifiers, Pos2};
use egui_kittest::Harness;

use super::*;

fn abrir() -> Harness<'static, OzVideo> {
    let mut h = Harness::builder().with_size(egui::vec2(1440.0, 900.0)).build_eframe(|cc| OzVideo::new(cc));
    h.run_steps(4);
    h
}

/// Um clipe de vídeo sozinho na V2 e a área dele na tela.
fn clipe_v2(h: &Harness<'_, OzVideo>) -> (Clipe, Rect) {
    let app = h.state();
    let (_, linha) = app.linhas_tela.iter().find(|(s, _)| s == "V2").expect("trilha V2 na tela");
    let c = app.trilhas.iter().find(|t| t.sigla == "V2").unwrap().clipes[0].clone();
    let r = Rect::from_x_y_ranges(app.regua.x(c.inicio)..=app.regua.x(c.fim), linha.y_range());
    (c, r)
}

fn achar(h: &Harness<'_, OzVideo>, id: ClipId) -> Option<Clipe> {
    h.state().clipe(id).cloned()
}

/// Arrasta de `de` até `para` em alguns passos, como uma mão faria.
fn arrastar(h: &mut Harness<'_, OzVideo>, de: Pos2, para: Pos2) {
    h.hover_at(de);
    h.run_steps(1);
    h.drag_at(de);
    h.run_steps(1);
    for i in 1..=6 {
        h.hover_at(de + (para - de) * (i as f32 / 6.0));
        h.run_steps(1);
    }
    h.drop_at(para);
    h.run_steps(2);
}

fn clicar(h: &mut Harness<'_, OzVideo>, em: Pos2) {
    h.hover_at(em);
    h.run_steps(1);
    h.drag_at(em);
    h.run_steps(1);
    h.drop_at(em);
    h.run_steps(2);
}

#[test]
fn arrastar_o_meio_do_clipe_move() {
    let mut h = abrir();
    let (c, r) = clipe_v2(&h);
    let px_seg = h.state().regua.px_por_seg;
    // 1,3 s para a direita (longe de bordas de outros clipes, para o ímã não interferir)
    let dx = 1.3 * px_seg;
    arrastar(&mut h, r.center(), r.center() + egui::vec2(dx, 0.0));
    let d = achar(&h, c.id).expect("o clipe continua lá");
    let andou = regua::seg(d.inicio) - regua::seg(c.inicio);
    assert!(andou > 0.5, "o clipe deveria andar para a direita: andou {andou:.2} s");
    assert_eq!(d.fim.0 - d.inicio.0, c.fim.0 - c.inicio.0, "mover não muda a duração");
}

#[test]
fn arrastar_a_borda_do_fim_apara() {
    let mut h = abrir();
    let (c, r) = clipe_v2(&h);
    let px_seg = h.state().regua.px_por_seg;
    let borda = Pos2::new(r.right() - 2.0, r.center().y);
    arrastar(&mut h, borda, borda - egui::vec2(0.7 * px_seg, 0.0));
    let d = achar(&h, c.id).unwrap();
    assert_eq!(d.inicio, c.inicio, "aparar o fim não mexe no começo");
    assert!(d.fim < c.fim, "o fim deveria vir para a esquerda: {:?} -> {:?}", c.fim, d.fim);
}

#[test]
fn navalha_corta_onde_clica_e_ctrl_z_desfaz() {
    let mut h = abrir();
    let (_, r) = clipe_v2(&h);
    let antes = h.state().trilhas.iter().find(|t| t.sigla == "V2").unwrap().clipes.len();
    h.key_press(Key::C);
    h.run_steps(1);
    assert!(h.state().ferramenta == Ferramenta::Navalha);
    clicar(&mut h, r.center());
    let depois = h.state().trilhas.iter().find(|t| t.sigla == "V2").unwrap().clipes.len();
    assert_eq!(depois, antes + 1, "a navalha divide o clipe em dois");
    h.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    h.run_steps(2);
    let desfeito = h.state().trilhas.iter().find(|t| t.sigla == "V2").unwrap().clipes.len();
    assert_eq!(desfeito, antes, "Ctrl+Z junta de novo");
}

#[test]
fn delete_apaga_o_clipe_selecionado() {
    let mut h = abrir();
    let (c, r) = clipe_v2(&h);
    clicar(&mut h, r.center());
    assert_eq!(h.state().selecionado, Some(c.id), "clicar seleciona");
    h.key_press(Key::Delete);
    h.run_steps(2);
    assert!(achar(&h, c.id).is_none(), "Delete apaga");
    assert_eq!(h.state().selecionado, None);
}

#[test]
fn arrastar_keyframe_no_motion_grava_e_ctrl_z_volta() {
    let mut h = abrir();
    let motion = h.state().trilhas.iter().flat_map(|t| &t.clipes).find(|c| c.tipo == Tipo::Motion).unwrap().id;
    h.state_mut().abrir_motion(motion);
    h.run_steps(3);
    let (camada, linha, k) = {
        let app = h.state();
        let m = app.motion.as_ref().unwrap();
        let (i, f) = m.faixas.iter().enumerate().find(|(_, f)| f.keyframes.len() >= 2).expect("camada animada");
        (i, app.camadas_tela[i], f.keyframes[1])
    };
    let arquivo = h.state().motion.as_ref().unwrap().arquivo.clone();
    let antes = std::fs::read_to_string(&arquivo).unwrap();
    let x = h.state().regua.x(k);
    let px_seg = h.state().regua.px_por_seg;
    arrastar(&mut h, Pos2::new(x, linha.center().y), Pos2::new(x + 0.4 * px_seg, linha.center().y));

    let novo = h.state().motion.as_ref().unwrap().faixas[camada].keyframes.clone();
    assert!(!novo.contains(&k), "o keyframe saiu do lugar: {novo:?}");
    assert!(novo.iter().any(|t| t.0 > k.0), "e foi para a direita: {novo:?}");
    assert_ne!(std::fs::read_to_string(&arquivo).unwrap(), antes, "o .ozmotion foi gravado");

    h.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    h.run_steps(2);
    assert!(h.state().motion.as_ref().unwrap().faixas[camada].keyframes.contains(&k), "Ctrl+Z volta o keyframe");
}
