//! Testes da tela com mouse e teclado simulados (egui_kittest): desenham, clicam e apertam
//! teclas como a pessoa faria, sem abrir janela de verdade.

use egui::{Key, Modifiers, Pos2, vec2};
use egui_kittest::Harness;

use super::*;

fn abrir() -> Harness<'static, OzDesign> {
    let mut h = Harness::builder().with_size(vec2(1440.0, 900.0)).build_eframe(|cc| OzDesign::new(cc));
    h.run_steps(4);
    h
}

/// Arrasta de `de` até `para` em alguns passos, como uma mão faria.
fn arrastar(h: &mut Harness<'_, OzDesign>, de: Pos2, para: Pos2) {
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

fn clicar(h: &mut Harness<'_, OzDesign>, em: Pos2) {
    h.hover_at(em);
    h.run_steps(1);
    h.drag_at(em);
    h.run_steps(1);
    h.drop_at(em);
    h.run_steps(2);
}

fn tecla(h: &mut Harness<'_, OzDesign>, k: Key) {
    h.key_press(k);
    h.run_steps(2);
}

fn ctrl(h: &mut Harness<'_, OzDesign>, k: Key) {
    h.key_press_modifiers(Modifiers::COMMAND, k);
    h.run_steps(2);
}

/// Ponto da tela onde fica o ponto (x, y) do documento.
fn na_tela(h: &Harness<'_, OzDesign>, x: f64, y: f64) -> Pos2 {
    let app = h.state();
    app.vista.unwrap().tela(app.area_visor, Point::new(x, y))
}

/// Objetos da primeira camada: (tipo, id).
fn objetos(h: &Harness<'_, OzDesign>) -> Vec<(String, u64)> {
    h.state().doc.camadas()[0].filhos.iter().map(|n| (n.tipo.clone(), n.id)).collect()
}

/// Desenha um retângulo de (100, 100) a (500, 400) no documento, com a ferramenta Retângulo.
fn desenhar_retangulo(h: &mut Harness<'_, OzDesign>) -> u64 {
    tecla(h, Key::M);
    assert_eq!(h.state().ferramenta, "rectangle");
    let (a, b) = (na_tela(h, 100.0, 100.0), na_tela(h, 500.0, 400.0));
    arrastar(h, a, b);
    let obj = objetos(h);
    assert_eq!(obj.len(), 1, "um retângulo desenhado: {obj:?}");
    assert_eq!(obj[0].0, "Rectangle");
    obj[0].1
}

#[test]
fn abre_com_documento_novo_e_visor_ajustado() {
    let h = abrir();
    let app = h.state();
    assert_eq!(app.doc.prancheta(), [0.0, 0.0, 1080.0, 1080.0]);
    assert_eq!(app.doc.camadas()[0].nome, "Camada 1");
    let (topo, base) = (na_tela(&h, 0.0, 0.0), na_tela(&h, 1080.0, 1080.0));
    assert!(app.area_visor.contains(topo) && app.area_visor.contains(base), "prancheta inteira no visor");
    assert!(!app.doc.sujo());
}

#[test]
fn desenhar_retangulo_arrastando_no_visor() {
    let mut h = abrir();
    desenhar_retangulo(&mut h);
    let caixa = h.state().doc.selecao().caixa.expect("o retângulo novo fica selecionado");
    for (v, esperado) in caixa.iter().zip([100.0, 100.0, 400.0, 300.0]) {
        assert!((v - esperado).abs() < 3.0, "caixa {caixa:?}, esperava ~[100, 100, 400, 300]");
    }
    assert!(h.state().doc.sujo(), "desenhar é mudança não salva");
}

#[test]
fn clicar_seleciona_e_clicar_fora_tira_a_selecao() {
    let mut h = abrir();
    let id = desenhar_retangulo(&mut h);
    tecla(&mut h, Key::V);
    let fora = na_tela(&h, 800.0, 800.0);
    clicar(&mut h, fora);
    assert!(h.state().doc.selecao().ids.is_empty(), "clicar no vazio tira a seleção");
    let dentro = na_tela(&h, 300.0, 250.0);
    clicar(&mut h, dentro);
    assert_eq!(h.state().doc.selecao().ids, vec![id]);
}

#[test]
fn arrastar_com_a_selecao_move_e_desfazer_volta() {
    let mut h = abrir();
    desenhar_retangulo(&mut h);
    tecla(&mut h, Key::V);
    let (de, para) = (na_tela(&h, 300.0, 250.0), na_tela(&h, 400.0, 350.0));
    arrastar(&mut h, de, para);
    let caixa = h.state().doc.selecao().caixa.unwrap();
    assert!((caixa[0] - 200.0).abs() < 3.0 && (caixa[1] - 200.0).abs() < 3.0, "andou 100 para a direita e para baixo: {caixa:?}");
    ctrl(&mut h, Key::Z);
    let caixa = h.state().doc.selecao().caixa.unwrap();
    assert!((caixa[0] - 100.0).abs() < 3.0, "Ctrl+Z desfaz o arraste inteiro de uma vez: {caixa:?}");
}

#[test]
fn delete_apaga_e_ctrl_z_traz_de_volta() {
    let mut h = abrir();
    desenhar_retangulo(&mut h);
    tecla(&mut h, Key::Delete);
    assert!(objetos(&h).is_empty());
    ctrl(&mut h, Key::Z);
    assert_eq!(objetos(&h).len(), 1);
    h.key_press_modifiers(Modifiers::COMMAND | Modifiers::SHIFT, Key::Z);
    h.run_steps(2);
    assert!(objetos(&h).is_empty(), "Ctrl+Shift+Z refaz");
}

#[test]
fn atalhos_escolhem_as_ferramentas() {
    let mut h = abrir();
    for (k, id) in [(Key::P, "pen"), (Key::L, "ellipse"), (Key::T, "type"), (Key::A, "directSelection"), (Key::H, MAO), (Key::V, "selection")] {
        tecla(&mut h, k);
        assert_eq!(h.state().ferramenta, id);
    }
}

#[test]
fn caneta_desenha_triangulo_fechado() {
    let mut h = abrir();
    tecla(&mut h, Key::P);
    for (x, y) in [(200.0, 200.0), (600.0, 200.0), (400.0, 600.0), (200.0, 200.0)] {
        let p = na_tela(&h, x, y);
        clicar(&mut h, p);
    }
    let obj = objetos(&h);
    assert_eq!(obj.len(), 1, "{obj:?}");
    assert_eq!(obj[0].0, "Path");
}

#[test]
fn roda_escolhe_a_ferramenta_apontada() {
    let mut h = abrir();
    let centro = h.state().area_visor.center();
    h.hover_at(centro);
    h.run_steps(1);
    h.key_down(Key::Q);
    h.run_steps(2);
    assert!(h.state().roda.is_some(), "segurar Q abre a roda");
    // posição 2 (direita): Caneta
    h.hover_at(centro + vec2(70.0, 0.0));
    h.run_steps(1);
    h.key_up(Key::Q);
    h.run_steps(2);
    assert!(h.state().roda.is_none());
    assert_eq!(h.state().ferramenta, RODA[2]);
}

#[test]
fn ctrl_roda_aproxima_no_ponteiro() {
    let mut h = abrir();
    let p = na_tela(&h, 200.0, 300.0);
    let zoom = h.state().vista.unwrap().zoom;
    h.hover_at(p);
    h.run_steps(1);
    h.event_modifiers(egui::Event::Zoom(2.0), Modifiers::COMMAND);
    h.run_steps(2);
    let v = h.state().vista.unwrap();
    assert!((v.zoom / zoom - 2.0).abs() < 0.01, "zoom dobrou: {} → {}", zoom, v.zoom);
    let volta = na_tela(&h, 200.0, 300.0);
    assert!((volta - p).length() < 1.0, "o ponto sob o mouse ficou parado");
}

#[test]
fn mudar_cor_e_numeros_do_painel_e_um_passo_so() {
    let mut h = abrir();
    desenhar_retangulo(&mut h);
    let app = h.state_mut();
    // o que o painel faz durante um arraste: vários valores seguidos, um grupo só
    app.comecar_grupo("Posição e tamanho");
    for x in [110.0, 130.0, 160.0] {
        app.executar("object.setBounds", json!({"x": x, "reference": 0}));
    }
    app.fechar_grupo();
    app.executar("paint.setFill", json!({"color": "#0a84ff"}));
    assert_eq!(app.doc.selecao().preenchimento.as_deref(), Some("#0a84ff"));
    assert!((app.doc.selecao().caixa.unwrap()[0] - 160.0).abs() < 0.01);
    app.desfazer();
    app.desfazer();
    assert!((app.doc.selecao().caixa.unwrap()[0] - 100.0).abs() < 0.01, "dois Ctrl+Z: cor e o arraste inteiro");
}

#[test]
fn salvar_reabrir_e_perguntar_antes_de_perder_mudancas() {
    let mut h = abrir();
    desenhar_retangulo(&mut h);
    let pasta = std::env::temp_dir().join("oz-design-tela");
    std::fs::create_dir_all(&pasta).unwrap();
    let caminho = pasta.join("cartaz");
    assert!(h.state_mut().salvar_em(&caminho));
    let salvo = pasta.join("cartaz.ozdesign");
    assert!(salvo.exists(), "a extensão .ozdesign entra sozinha");
    assert!(!h.state().doc.sujo());
    h.run_steps(2);

    // mudança nova + Ctrl+N: pergunta antes
    tecla(&mut h, Key::Delete);
    ctrl(&mut h, Key::N);
    assert_eq!(h.state().janela, Some(Janela::SalvarMudancas(Depois::Novo)));
    h.state_mut().janela = None;

    // reabrir o salvo traz o retângulo
    h.state_mut().abrir_de(&salvo);
    h.run_steps(2);
    assert_eq!(objetos(&h).len(), 1);
    assert_eq!(h.state().doc.nome(), "cartaz");
}

#[test]
fn novo_documento_com_formato_pronto() {
    let mut h = abrir();
    h.state_mut().novo_documento(1080.0, 1920.0);
    h.run_steps(3);
    let app = h.state();
    assert_eq!(app.doc.prancheta(), [0.0, 0.0, 1080.0, 1920.0]);
    let (topo, base) = (na_tela(&h, 0.0, 0.0), na_tela(&h, 1080.0, 1920.0));
    assert!(app.area_visor.contains(topo) && app.area_visor.contains(base), "a vista se ajusta ao formato novo");
}
