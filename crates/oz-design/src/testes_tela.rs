//! Testes da tela com mouse e teclado simulados (egui_kittest): desenham, clicam e apertam
//! teclas como a pessoa faria, sem abrir janela de verdade.

use egui::{Key, Modifiers, Pos2, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;

use super::*;
use crate::preferencias::Preferencias;

fn abrir() -> Harness<'static, OzDesign> {
    // passo de 1/60 s, como uma tela de verdade (o padrão do simulador é 0,25 s: lento demais
    // para dois cliques)
    let mut h = Harness::builder().with_size(vec2(1440.0, 900.0)).with_step_dt(1.0 / 60.0).build_eframe(|cc| OzDesign::new(cc));
    // os testes não mexem nas preferências do PC
    h.state_mut().preferencias = Preferencias::default();
    h.state_mut().arquivo_preferencias = None;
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

/// Rola até o botão de nome `nome` (se o painel estiver comprido) e clica nele.
fn apertar(h: &mut Harness<'_, OzDesign>, nome: &str) {
    h.get_by_label(nome).scroll_to_me();
    h.run_steps(40); // a rolagem é animada: espera ela terminar antes de clicar
    h.get_by_label(nome).click();
    h.run_steps(1);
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

/// Dois retângulos que se cruzam, os dois selecionados.
fn dois_retangulos(h: &mut Harness<'_, OzDesign>) -> (u64, u64) {
    let app = h.state_mut();
    let a = app.executar("shape.rectangle", json!({"x": 100, "y": 100, "width": 300, "height": 200})).unwrap()["id"].as_u64().unwrap();
    let b = app.executar("shape.rectangle", json!({"x": 250, "y": 400, "width": 200, "height": 150})).unwrap()["id"].as_u64().unwrap();
    app.executar("select.set", json!({"ids": [a, b]}));
    h.run_steps(2);
    (a, b)
}

fn caixa_de(h: &mut Harness<'_, OzDesign>, id: u64) -> [f64; 4] {
    let app = h.state_mut();
    app.executar("select.set", json!({"ids": [id]}));
    app.doc.selecao().caixa.unwrap()
}

#[test]
fn alinhar_a_esquerda_e_centralizar_na_prancheta() {
    let mut h = abrir();
    let (a, b) = dois_retangulos(&mut h);
    apertar(&mut h, "Alinhar à esquerda");
    h.run_steps(2);
    assert!((caixa_de(&mut h, a)[0] - caixa_de(&mut h, b)[0]).abs() < 0.01, "as duas formas na mesma esquerda");
    // um objeto sozinho alinha na prancheta (1080 de largura)
    h.state_mut().executar("select.set", json!({"ids": [b]}));
    h.run_steps(2);
    apertar(&mut h, "Centralizar na horizontal");
    h.run_steps(2);
    let [x, _, l, _] = caixa_de(&mut h, b);
    assert!((x + l / 2.0 - 540.0).abs() < 0.01, "centro da forma no centro da prancheta: x {x}, l {l}");
}

#[test]
fn unir_junta_duas_formas_numa_so() {
    let mut h = abrir();
    let app = h.state_mut();
    let a = app.executar("shape.rectangle", json!({"x": 100, "y": 100, "width": 300, "height": 200})).unwrap()["id"].as_u64().unwrap();
    let b = app.executar("shape.ellipse", json!({"x": 300, "y": 150, "width": 200, "height": 200})).unwrap()["id"].as_u64().unwrap();
    app.executar("select.set", json!({"ids": [a, b]}));
    h.run_steps(2);
    apertar(&mut h, "Unir");
    h.run_steps(2);
    let obj = objetos(&h);
    assert_eq!(obj.len(), 1, "virou uma forma só: {obj:?}");
    let [x, _, l, _] = h.state().doc.selecao().caixa.unwrap();
    assert!((x - 100.0).abs() < 0.5 && (x + l - 500.0).abs() < 0.5, "a forma unida cobre as duas");
}

#[test]
fn gradiente_liga_muda_para_radial_e_volta_para_cor() {
    let mut h = abrir();
    desenhar_retangulo(&mut h);
    apertar(&mut h, "Gradiente");
    h.run_steps(2);
    let g = h.state().doc.selecao().gradiente.clone().expect("preenchimento em gradiente");
    assert!(!g.radial);
    assert_eq!(g.paradas.len(), 2);
    assert_eq!(g.paradas[1].1, "#000000");
    apertar(&mut h, "Radial");
    h.run_steps(2);
    assert!(h.state().doc.selecao().gradiente.as_ref().unwrap().radial);
    apertar(&mut h, "Cor");
    h.run_steps(2);
    let sel = h.state().doc.selecao().clone();
    assert!(sel.gradiente.is_none());
    assert_eq!(sel.preenchimento.as_deref(), Some(g.paradas[0].1.as_str()), "volta para a primeira cor do gradiente");
}

#[test]
fn texto_mostra_fonte_e_tamanho_e_muda_pelo_painel() {
    let mut h = abrir();
    let app = h.state_mut();
    let t = app.executar("text.create", json!({"x": 100, "y": 200, "text": "Olá", "size": 40})).unwrap()["id"].clone();
    app.executar("select.set", json!({"ids": [t]}));
    let estilo = app.doc.selecao().texto.clone().expect("estilo do texto");
    assert_eq!(estilo.tamanho, 40.0);
    assert!(!estilo.fonte.is_empty());
    let fontes = app.doc.fontes();
    assert!(fontes.len() > 3, "fontes do motor: {fontes:?}");
    let outra = fontes.iter().find(|f| **f != estilo.fonte).unwrap().clone();
    // o que o painel manda ao escolher fonte e tamanho
    app.executar("text.setStyle", json!({"font": outra, "size": 72}));
    let novo = app.doc.selecao().texto.clone().unwrap();
    assert_eq!((novo.fonte.as_str(), novo.tamanho), (outra.as_str(), 72.0));
    h.run_steps(2);
}

#[test]
fn clicar_sem_arrastar_com_uma_forma_pede_o_tamanho() {
    let mut h = abrir();
    tecla(&mut h, Key::M);
    let p = na_tela(&h, 300.0, 200.0);
    clicar(&mut h, p);
    match &h.state().janela {
        Some(Janela::Forma { tipo, x, y, .. }) => {
            assert_eq!(tipo, "rectangle");
            assert!((x - 300.0).abs() < 2.0 && (y - 200.0).abs() < 2.0);
        }
        outra => panic!("esperava a janela de tamanho, veio {outra:?}"),
    }
    apertar(&mut h, "OK");
    h.run_steps(2);
    assert!(h.state().janela.is_none());
    let [x, y, l, a] = h.state().doc.selecao().caixa.expect("forma criada e selecionada");
    assert!((x - 300.0).abs() < 2.0 && (y - 200.0).abs() < 2.0 && (l - 200.0).abs() < 0.01 && (a - 200.0).abs() < 0.01);
    // estrela com Alt: centrada no clique, com as pontas pedidas
    h.state_mut().criar_forma("star", 500.0, 500.0, false, 100.0, 40.0, 7);
    assert_eq!(objetos(&h).len(), 2);
    let [x, y, l, a] = h.state().doc.selecao().caixa.unwrap();
    assert!((x + l / 2.0 - 500.0).abs() < 15.0 && (y + a / 2.0 - 500.0).abs() < 15.0, "estrela em volta do ponto");
}

#[test]
fn arrastar_da_regua_cria_guia() {
    let mut h = abrir();
    let area = h.state().area_visor;
    // da régua de cima até a altura 300 do documento
    let de = Pos2::new(area.center().x, area.top() - REGUA / 2.0);
    let para = Pos2::new(area.center().x, na_tela(&h, 0.0, 300.0).y);
    arrastar(&mut h, de, para);
    let guias = h.state_mut().executar("guide.list", json!({})).unwrap();
    let guias = guias.as_array().unwrap();
    assert_eq!(guias.len(), 1, "{guias:?}");
    assert_eq!(guias[0]["vertical"], false);
    assert!((guias[0]["pos"].as_f64().unwrap() - 300.0).abs() < 3.0, "{guias:?}");
    // Ctrl+R esconde as réguas e o visor ganha o espaço
    ctrl(&mut h, Key::R);
    assert!(!h.state().reguas);
    assert!(h.state().area_visor.top() < area.top());
}

#[test]
fn passo_da_regua_fica_legivel_em_qualquer_zoom() {
    for zoom in [0.05, 0.3, 1.0, 2.7, 16.0] {
        let p = passo_regua(zoom);
        assert!(p * zoom >= 70.0 && p * zoom < 70.0 * 5.0, "zoom {zoom}: passo {p}");
    }
    assert_eq!(passo_regua(1.0), 100.0);
}

#[test]
fn pranchetas_novas_ficam_ao_lado_e_viram_a_ativa() {
    let mut h = abrir();
    assert_eq!(h.state().doc.pranchetas()[0].0, "Prancheta 1");
    apertar(&mut h, "+");
    h.run_steps(2);
    let todas = h.state().doc.pranchetas();
    assert_eq!(todas.len(), 2);
    assert_eq!(todas[1].0, "Prancheta 2");
    assert!(todas[1].1[0] > todas[0].1[0] + 1000.0, "à direita da primeira: {todas:?}");
    assert_eq!(todas[1].1[2], 1080.0, "mesmo tamanho da ativa");
    assert_eq!(h.state().prancheta, 1);
    // a vista foi para a nova
    let app = h.state();
    let [x, y, l, a] = todas[1].1;
    assert!(app.area_visor.contains(app.vista.unwrap().tela(app.area_visor, Point::new(x + l / 2.0, y + a / 2.0))));
    // ferramenta Prancheta pelo atalho
    h.key_press_modifiers(Modifiers::SHIFT, Key::O);
    h.run_steps(2);
    assert_eq!(h.state().ferramenta, "artboard");
    assert_eq!(h.state().doc.sessao.tool_options()["active"], 1, "a ferramenta começa na prancheta ativa");
    // clicar na primeira com a ferramenta Prancheta torna ela a ativa (vista com as duas)
    let area = h.state().area_visor;
    h.state_mut().vista = Some(crate::visor::Vista::ajustar(area, [0.0, 0.0, 2300.0, 1080.0]));
    h.run_steps(1);
    let p = na_tela(&h, 500.0, 500.0);
    clicar(&mut h, p);
    assert_eq!(h.state().prancheta, 0);
    // apagar volta para uma
    h.state_mut().executar("artboard.delete", json!({"index": 1}));
    assert_eq!(h.state().doc.pranchetas().len(), 1);
}

#[test]
fn fundo_branco_por_padrao_e_trocavel_no_menu() {
    let mut h = abrir();
    assert_eq!(h.state().preferencias.fundo, egui::Color32::WHITE);
    // o que o menu Exibir › Cor do fundo faz
    h.state_mut().mudar_fundo(egui::Color32::from_rgb(0x53, 0x53, 0x53));
    h.run_steps(2);
    assert_eq!(h.state().preferencias.fundo, egui::Color32::from_rgb(0x53, 0x53, 0x53));
    assert!(!h.state().preferencias.fundo_claro(), "guias e nomes trocam de cor no fundo escuro");
}

fn pasta_teste(nome: &str) -> std::path::PathBuf {
    let p = std::env::temp_dir().join("oz-design-tela").join(nome);
    let _ = std::fs::remove_dir_all(&p);
    std::fs::create_dir_all(&p).unwrap();
    p
}

#[test]
fn colocar_imagem_no_centro_pedido() {
    let mut h = abrir();
    // uma imagem PNG de 100×50 feita pelo próprio motor
    let pasta = pasta_teste("colocar");
    let png = pasta.join("foto.png");
    let mut outro = crate::documento::Documento::novo("img", 100.0, 50.0).unwrap();
    let r = outro.executar("shape.rectangle", json!({"x": 0, "y": 0, "width": 100, "height": 50})).unwrap()["id"].clone();
    outro.executar("paint.setFill", json!({"color": "#ff0000", "ids": [r]})).unwrap();
    outro.executar("document.export", json!({"format": "png", "path": png.to_string_lossy()})).unwrap();
    assert!(h.state_mut().colocar(&png, Point::new(500.0, 400.0)));
    let obj = objetos(&h);
    assert_eq!(obj.len(), 1, "{obj:?}");
    assert_eq!(obj[0].0, "Image");
    let [x, y, l, a] = h.state().doc.selecao().caixa.unwrap();
    assert!((x + l / 2.0 - 500.0).abs() < 1.0 && (y + a / 2.0 - 400.0).abs() < 1.0, "centro em (500, 400): {x} {y} {l} {a}");
    // o .ozdesign leva a imagem junto (embutida)
    let caminho = pasta.join("com-imagem.ozdesign");
    assert!(h.state_mut().salvar_em(&caminho));
    std::fs::remove_file(&png).unwrap();
    h.state_mut().abrir_de(&caminho);
    assert_eq!(objetos(&h)[0].0, "Image", "a imagem continua lá mesmo sem o arquivo original");
}

#[test]
fn exportar_so_a_prancheta_ativa() {
    let mut h = abrir();
    h.state_mut().nova_prancheta();
    h.state_mut().novo_documento(300.0, 200.0);
    h.state_mut().nova_prancheta();
    let app = h.state_mut();
    app.executar("artboard.setProps", json!({"index": 1, "width": 120, "height": 80}));
    app.ir_para_prancheta(1);
    let pasta = pasta_teste("exportar");
    let png = pasta.join("so-a-segunda.png");
    assert!(app.exportar_para(&png, "png", Alcance::Ativa, 2.0, true));
    let bytes = std::fs::read(&png).expect("arquivo exportado");
    let w = u32::from_be_bytes(bytes[16..20].try_into().unwrap());
    let a = u32::from_be_bytes(bytes[20..24].try_into().unwrap());
    assert_eq!((w, a), (240, 160), "só a prancheta 2, em 2×");
    // todas as pranchetas: um arquivo por prancheta
    let todas = pasta.join("todas.png");
    assert!(app.exportar_para(&todas, "png", Alcance::Todas, 1.0, false));
    let arquivos: Vec<_> = std::fs::read_dir(&pasta).unwrap().filter_map(|e| e.ok()).map(|e| e.file_name().to_string_lossy().to_string()).filter(|n| n.starts_with("todas")).collect();
    assert_eq!(arquivos.len(), 2, "{arquivos:?}");
}

#[test]
fn mascara_mesclagem_e_contorno() {
    let mut h = abrir();
    let (a, b) = dois_retangulos(&mut h);
    // contorno: pontas redondas, cantos chanfrados, tracejado
    let app = h.state_mut();
    app.executar("select.set", json!({"ids": [a]}));
    app.executar("stroke.set", json!({"cap": "round", "join": "bevel", "dash": [12.0, 6.0]}));
    let o = app.doc.selecao().contorno_opcoes.clone();
    assert_eq!((o["cap"].as_str(), o["join"].as_str()), (Some("round"), Some("bevel")));
    assert_eq!(o["dash"], json!([12.0, 6.0]));
    // mesclagem
    app.executar("transparency.set", json!({"blend": "Multiply"}));
    assert_eq!(app.doc.selecao().mesclagem, "Multiply");
    // máscara: a de cima recorta a de baixo
    app.executar("select.set", json!({"ids": [a, b]}));
    h.key_press_modifiers(Modifiers::COMMAND, Key::Num7);
    h.run_steps(2);
    let obj = objetos(&h);
    assert_eq!(obj.len(), 1, "virou um grupo com máscara: {obj:?}");
    assert_eq!(obj[0].0, "Clip Group");
    h.key_press_modifiers(Modifiers::COMMAND | Modifiers::ALT, Key::Num7);
    h.run_steps(2);
    assert_eq!(objetos(&h)[0].0, "Group", "soltar a máscara deixa um grupo comum");
}

/// BUG-0006: soltar o botão sem o app saber onde o mouse está (fora da janela) terminava o
/// desenho no centro do visor.
#[test]
fn soltar_fora_da_janela_termina_onde_o_mouse_estava() {
    let mut h = abrir();
    tecla(&mut h, Key::M);
    let (de, para) = (na_tela(&h, 100.0, 100.0), na_tela(&h, 300.0, 250.0));
    h.hover_at(de);
    h.run_steps(1);
    h.drag_at(de);
    h.run_steps(1);
    for i in 1..=6 {
        h.hover_at(de + (para - de) * (i as f32 / 6.0));
        h.run_steps(1);
    }
    // o mouse sai da janela e o botão é solto lá fora
    h.remove_cursor();
    h.run_steps(1);
    h.event(egui::Event::PointerButton { pos: para, button: egui::PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE });
    h.run_steps(2);
    let [x, y, l, a] = h.state().doc.selecao().caixa.expect("retângulo desenhado");
    assert!((x - 100.0).abs() < 3.0 && (y - 100.0).abs() < 3.0 && (l - 200.0).abs() < 3.0 && (a - 150.0).abs() < 3.0, "termina no último ponto arrastado: {x} {y} {l} {a}");
}

/// BUG-0006: o painel de propriedades alargava com o conteúdo (opções de contorno) e o visor
/// mudava de tamanho no meio de um arraste.
#[test]
fn visor_nao_muda_de_tamanho_quando_o_painel_muda_de_conteudo() {
    let mut h = abrir();
    let antes = h.state().area_visor;
    let (a, _) = dois_retangulos(&mut h);
    h.state_mut().executar("select.set", json!({"ids": [a]}));
    h.run_steps(3);
    assert_eq!(h.state().area_visor, antes, "o visor ficou do mesmo tamanho");
}

#[test]
fn amostras_pintam_e_guardam_cores() {
    let mut h = abrir();
    desenhar_retangulo(&mut h);
    let n = h.state().doc.estado().amostras.len();
    assert!(n > 20, "o documento novo já tem as amostras padrão: {n}");
    let vermelho = h.state().doc.estado().amostras.iter().find(|a| a.nome == "Red").cloned().expect("amostra Red");
    apertar(&mut h, "Red");
    h.run_steps(2);
    assert_eq!(h.state().doc.selecao().preenchimento, vermelho.cor);
    // cor nova vira amostra
    h.state_mut().executar("paint.setFill", json!({"color": "#123456"}));
    h.run_steps(2);
    apertar(&mut h, "Nova amostra");
    h.run_steps(2);
    let amostras = &h.state().doc.estado().amostras;
    assert_eq!(amostras.len(), n + 1);
    assert!(amostras.iter().any(|a| a.cor.as_deref() == Some("#123456")));
}

#[test]
fn conta_gotas_copia_a_cor_de_outra_forma() {
    let mut h = abrir();
    let app = h.state_mut();
    let a = app.executar("shape.rectangle", json!({"x": 100, "y": 100, "width": 200, "height": 200})).unwrap()["id"].clone();
    app.executar("paint.setFill", json!({"color": "#ff3b30", "ids": [a]}));
    let b = app.executar("shape.rectangle", json!({"x": 500, "y": 100, "width": 200, "height": 200})).unwrap()["id"].clone();
    app.executar("select.set", json!({"ids": [b]}));
    h.run_steps(2);
    tecla(&mut h, Key::I);
    assert_eq!(h.state().ferramenta, "eyedropper");
    let p = na_tela(&h, 200.0, 200.0);
    clicar(&mut h, p);
    assert_eq!(h.state().doc.selecao().preenchimento.as_deref(), Some("#ff3b30"));
}

#[test]
fn efeitos_aplicar_mudar_esconder_e_tirar() {
    let mut h = abrir();
    desenhar_retangulo(&mut h);
    let app = h.state_mut();
    let catalogo = app.doc.catalogo_efeitos();
    assert!(catalogo.len() > 50, "o motor tem o catálogo inteiro: {}", catalogo.len());
    assert!(catalogo.iter().any(|(id, nome, grupo)| id == "stylize.dropShadow" && nome == "Sombra projetada" && grupo == "Estilizar"));
    app.aplicar_efeito("stylize.dropShadow");
    let e = app.doc.selecao().efeitos.clone();
    assert_eq!(e.len(), 1);
    assert_eq!(e[0].parametros["opacity"], 75.0);
    // arrastar a opacidade é um passo só do desfazer
    for o in [70.0, 60.0, 50.0] {
        app.mudar_efeito(0, "opacity", json!(o), true);
    }
    app.fechar_grupo();
    assert_eq!(app.doc.selecao().efeitos[0].parametros["opacity"], 50.0);
    app.desfazer();
    assert_eq!(app.doc.selecao().efeitos[0].parametros["opacity"], 75.0);
    h.run_steps(2);
    // o painel mostra o efeito; o olho esconde, o × tira
    apertar(&mut h, "Mostrar Sombra projetada");
    h.run_steps(2);
    assert!(!h.state().doc.selecao().efeitos[0].visivel);
    apertar(&mut h, "Tirar Sombra projetada");
    h.run_steps(2);
    assert!(h.state().doc.selecao().efeitos.is_empty());
}

#[test]
fn atalhos_com_e_sem_shift_e_o_grupo_lembra_a_ultima() {
    let mut h = abrir();
    for (k, shift, id) in [(Key::M, true, "shapeBuilder"), (Key::M, false, "rectangle"), (Key::R, false, "rotate"), (Key::O, false, "reflect"), (Key::B, false, "paintbrush"), (Key::N, false, "pencil"), (Key::E, true, "eraser"), (Key::C, false, "scissors"), (Key::G, false, "gradient"), (Key::S, false, "scale"), (Key::O, true, "artboard")] {
        h.key_press_modifiers(if shift { Modifiers::SHIFT } else { Modifiers::NONE }, k);
        h.run_steps(2);
        assert_eq!(h.state().ferramenta, id, "{k:?} shift={shift}");
    }
    // o grupo do Girar agora mostra o Refletir? Não: o último usado no grupo foi o Refletir
    let g = grupo_de("rotate").unwrap();
    assert_eq!(h.state().mostradas[g], "reflect");
    // todas as ferramentas da faixa existem no motor (nenhuma cai na de "ainda não tem")
    for fe in todas_ferramentas().filter(|f| f.id != MAO) {
        h.state_mut().escolher_ferramenta(fe.id);
        assert_eq!(h.state().doc.sessao.tool_id(), fe.id, "{} existe no motor", fe.nome);
    }
}

#[test]
fn pincel_desenha_e_girar_gira() {
    let mut h = abrir();
    tecla(&mut h, Key::B);
    let (a, b) = (na_tela(&h, 200.0, 300.0), na_tela(&h, 700.0, 500.0));
    arrastar(&mut h, a, b);
    let obj = objetos(&h);
    assert_eq!(obj.len(), 1, "o pincel fez um traço: {obj:?}");
    // Girar: seleciona e arrasta em volta do centro
    let id = obj[0].1;
    h.state_mut().executar("select.set", json!({"ids": [id]}));
    let antes = h.state().doc.selecao().caixa.unwrap();
    tecla(&mut h, Key::R);
    let (c, d) = (na_tela(&h, 800.0, 400.0), na_tela(&h, 450.0, 800.0));
    arrastar(&mut h, c, d);
    let depois = h.state().doc.selecao().caixa.unwrap();
    assert!((antes[2] - depois[2]).abs() > 5.0 || (antes[3] - depois[3]).abs() > 5.0, "girou: {antes:?} → {depois:?}");
}

#[test]
fn simbolo_criar_colocar_copias_e_desvincular() {
    let mut h = abrir();
    desenhar_retangulo(&mut h);
    h.state_mut().aba_simbolos = true;
    h.run_steps(2);
    apertar(&mut h, "Novo símbolo");
    h.run_steps(2);
    assert_eq!(h.state().doc.estado().simbolos, vec![("Símbolo 1".to_string(), 1)]);
    assert_eq!(objetos(&h)[0].0, "Symbol", "a arte virou a primeira cópia do símbolo");
    apertar(&mut h, "Símbolo 1");
    h.run_steps(2);
    assert_eq!(h.state().doc.estado().simbolos[0].1, 2, "duas cópias");
    assert_eq!(objetos(&h).len(), 2);
    // desvincular uma cópia: vira arte comum e o símbolo fica com uma
    h.state_mut().executar("symbol.breakLink", json!({}));
    assert_eq!(h.state().doc.estado().simbolos[0].1, 1);
}

#[test]
fn dois_cliques_numa_copia_edita_o_simbolo_e_todas_mudam() {
    let mut h = abrir();
    desenhar_retangulo(&mut h);
    h.state_mut().novo_simbolo();
    h.state_mut().colocar_simbolo("Símbolo 1");
    // a cópia nova está no centro da vista; a primeira continua em (100..500, 100..400)
    tecla(&mut h, Key::V);
    let p = na_tela(&h, 300.0, 250.0);
    h.hover_at(p);
    h.run_steps(1);
    for _ in 0..2 {
        h.drag_at(p);
        h.run_steps(1);
        h.drop_at(p);
        h.run_steps(1);
    }
    h.run_steps(2);
    assert_eq!(h.state().editando_simbolo.as_ref().map(|e| e.0.as_str()), Some("Símbolo 1"), "dois cliques entram no símbolo");
    // pinta de vermelho e conclui com Esc
    h.state_mut().executar("paint.setFill", json!({"color": "#ff0000"}));
    tecla(&mut h, Key::Escape);
    assert!(h.state().editando_simbolo.is_none());
    assert_eq!(h.state().doc.estado().simbolos[0].1, 2, "as duas cópias continuam ligadas ao símbolo");
    // as duas cópias saem vermelhas na exportação
    let pasta = pasta_teste("simbolo");
    let png = pasta.join("p.png");
    assert!(h.state_mut().exportar_para(&png, "png", Alcance::Ativa, 0.25, false));
    let img = image_rgba(&png);
    let (cx, cy) = (h.state().vista.unwrap().centro.x, h.state().vista.unwrap().centro.y);
    for (x, y) in [(300.0, 250.0), (cx, cy)] {
        let px = img.1[((y * 0.25) as usize * img.0 + (x * 0.25) as usize) * 4..][..3].to_vec();
        assert_eq!(px, vec![255, 0, 0], "cópia em ({x}, {y}) vermelha");
    }
}

/// (largura, pixels RGBA) de um PNG.
fn image_rgba(caminho: &std::path::Path) -> (usize, Vec<u8>) {
    let dados = std::fs::read(caminho).unwrap();
    let decoder = png::Decoder::new(std::io::Cursor::new(dados));
    let mut leitor = decoder.read_info().unwrap();
    let mut buf = vec![0; leitor.output_buffer_size().unwrap()];
    let info = leitor.next_frame(&mut buf).unwrap();
    assert_eq!(info.color_type, png::ColorType::Rgba);
    (info.width as usize, buf)
}

#[test]
fn editando_texto_ctrl_a_copia_e_cola() {
    let mut h = abrir();
    tecla(&mut h, Key::T);
    let p = na_tela(&h, 200.0, 300.0);
    clicar(&mut h, p);
    h.event(egui::Event::Text("Olá mundo".into()));
    h.run_steps(2);
    assert!(h.state().doc.sessao.tool_wants_text(), "editando o texto");
    ctrl(&mut h, Key::A);
    assert_eq!(h.state_mut().texto_escolhido().as_deref(), Some("Olá mundo"), "Ctrl+A escolhe o texto todo");
    // colar de outro programa substitui o escolhido
    h.event(egui::Event::Paste("Oi".into()));
    h.run_steps(2);
    let id = h.state().doc.sessao.tool_options()["editing"].as_u64().unwrap();
    let r = h.state_mut().executar("text.getRange", json!({"id": id})).unwrap();
    assert_eq!(r["text"], "Oi");
}

#[test]
fn dois_cliques_na_bolinha_viram_caixa_de_texto() {
    let mut h = abrir();
    let id = h.state_mut().executar("text.create", json!({"x": 200, "y": 300, "text": "Título", "size": 60})).unwrap()["id"].as_u64().unwrap();
    h.state_mut().executar("select.set", json!({"ids": [id]}));
    tecla(&mut h, Key::V);
    let tipo = |h: &Harness<'_, OzDesign>| {
        let st = h.state().doc.sessao.doc().unwrap();
        match &st.doc.node(vectorcraft_doc::NodeId(id)).unwrap().kind {
            vectorcraft_doc::NodeKind::Text(t) => matches!(t.kind, vectorcraft_doc::TextKind::Area { .. }),
            _ => panic!("não é texto"),
        }
    };
    assert!(!tipo(&h), "começa como texto de linha");
    let bolinha = {
        let app = h.state();
        let st = app.doc.sessao.doc().unwrap();
        let caixa = app.doc.sessao.transform_box(&st.selection.objects).unwrap();
        let w = vectorcraft_tools::typewidget::TypeWidget::of(&st.doc, &st.selection, &caixa, app.vista.unwrap().zoom).expect("bolinha do texto");
        app.vista.unwrap().tela(app.area_visor, w.at)
    };
    h.hover_at(bolinha);
    h.run_steps(1);
    for _ in 0..2 {
        h.drag_at(bolinha);
        h.run_steps(1);
        h.drop_at(bolinha);
        h.run_steps(1);
    }
    h.run_steps(2);
    assert!(tipo(&h), "dois cliques na bolinha: virou caixa de texto");
}

#[test]
fn cantos_arredondados_pelo_painel() {
    let mut h = abrir();
    desenhar_retangulo(&mut h);
    assert_eq!(h.state().doc.selecao().cantos, Some((0.0, "round".to_string())), "retângulo novo: cantos vivos");
    let app = h.state_mut();
    for r in [10.0, 25.0, 40.0] {
        app.comecar_grupo("Cantos");
        app.executar("object.setLiveShape", json!({"radius": r, "kind": "round"}));
    }
    app.fechar_grupo();
    assert_eq!(app.doc.selecao().cantos, Some((40.0, "round".to_string())));
    h.run_steps(2);
    apertar(&mut h, "Chanfrado");
    h.run_steps(2);
    assert_eq!(h.state().doc.selecao().cantos.as_ref().map(|c| c.1.as_str()), Some("chamfer"));
    h.state_mut().desfazer();
    h.state_mut().desfazer();
    assert_eq!(h.state().doc.selecao().cantos, Some((0.0, "round".to_string())), "dois Ctrl+Z: tipo e o arraste inteiro do raio");
}

#[test]
fn hex_digitado_aceita_com_e_sem_cerquilha_e_tres_digitos() {
    assert_eq!(super::ler_hex("#3366CC"), Some([0x33, 0x66, 0xcc]));
    assert_eq!(super::ler_hex(" 3366cc "), Some([0x33, 0x66, 0xcc]));
    assert_eq!(super::ler_hex("#f80"), Some([0xff, 0x88, 0x00]));
    assert_eq!(super::ler_hex("#12345"), None);
    assert_eq!(super::ler_hex("azul"), None);
}

#[test]
fn cor_pelo_hex_e_pelo_cmyk() {
    let mut h = abrir();
    desenhar_retangulo(&mut h);
    apertar(&mut h, "Cor do preenchimento");
    h.run_steps(2);
    h.get_by_role_and_label(egui::accesskit::Role::TextInput, "HEX").click();
    h.run_steps(1);
    h.get_by_role_and_label(egui::accesskit::Role::TextInput, "HEX").type_text("#3366CC");
    h.run_steps(1);
    h.key_press(Key::Enter);
    h.run_steps(2);
    let sel = h.state().doc.selecao().clone();
    assert_eq!(sel.preenchimento.as_deref().map(str::to_lowercase), Some("#3366cc".into()), "o HEX digitado pinta o preenchimento");
    assert!(!sel.preenchimento_cmyk.unwrap().1, "feita em RGB");
    let (tinta, _) = sel.preenchimento_cmyk.unwrap();
    assert!(tinta[0] > 40.0 && tinta[0] <= 100.0, "azul em CMYK, de 0 a 100: {tinta:?}");
    // CMYK de verdade: a cor fica guardada em tintas, e o painel mostra os mesmos números
    h.state_mut().executar("paint.setFill", json!({"color": {"c": 0, "m": 100, "y": 100, "k": 0}}));
    h.run_steps(2);
    let (tinta, em_cmyk) = h.state().doc.selecao().preenchimento_cmyk.unwrap();
    assert!(em_cmyk, "cor feita em CMYK");
    assert_eq!(tinta, [0.0, 100.0, 100.0, 0.0]);
    assert!(!h.state().doc.estado().cmyk, "documento novo é RGB");
}

#[test]
fn novo_documento_de_grafica_tem_cmyk_sangria_e_margens() {
    let mut h = abrir();
    h.state_mut().janela = Some(Janela::Novo(NovoDialogo::default()));
    h.run_steps(2);
    apertar(&mut h, "A4\n210 × 297 mm");
    h.run_steps(1);
    apertar(&mut h, "Criar");
    h.run_steps(2);
    let app = h.state();
    assert!(app.janela.is_none(), "a janela fecha");
    let estado = app.doc.estado();
    assert!(estado.cmyk, "A4 é de gráfica: CMYK");
    let tres_mm = documento::mm(3.0);
    assert!(estado.sangria.iter().all(|b| (b - tres_mm).abs() < 0.01), "3 mm de sangria: {:?}", estado.sangria);
    let [_, _, l, a] = app.doc.pranchetas()[0].1;
    assert!((l - documento::mm(210.0)).abs() < 0.01 && (a - documento::mm(297.0)).abs() < 0.01, "A4 em pontos: {l} × {a}");
    let guias = h.state_mut().doc.sessao.execute("guide.list", &json!({})).unwrap();
    let guias = guias.as_array().cloned().unwrap_or_default();
    assert_eq!(guias.len(), 4, "margens = quatro guias: {guias:?}");
    assert!(guias.iter().all(|g| g["artboard"].as_u64() == Some(0)), "guias da prancheta");
    assert!(!h.state().doc.sujo(), "documento novo não tem mudança para salvar");
}

#[test]
fn novo_documento_troca_px_e_mm_sem_mudar_o_tamanho() {
    let mut n = NovoDialogo::do_formato(4);
    let antes = n.config();
    n.trocar_unidade(false);
    assert!((n.largura - 595.3).abs() < 0.1, "A4 em px: {}", n.largura);
    assert!((n.config().largura - antes.largura).abs() < 0.1);
    assert!(!NovoDialogo::do_formato(0).config().cmyk, "post é de tela: RGB");
}

#[test]
fn pdf_de_documento_com_sangria_sai_maior_que_a_prancheta() {
    let mut h = abrir();
    let mut c = documento::NovoDoc::tela(200.0, 100.0);
    c.sangria = 9.0;
    h.state_mut().novo_documento_com(c);
    h.run_steps(1);
    let pasta = pasta_teste("sangria");
    let caminho = pasta.join("com sangria.pdf");
    assert!(h.state_mut().exportar_para(&caminho, "pdf", Alcance::Ativa, 1.0, false));
    let pdf = std::fs::read(&caminho).unwrap();
    let texto = String::from_utf8_lossy(&pdf);
    assert!(texto.contains("/BleedBox") && texto.contains("/TrimBox"), "PDF com caixa de sangria e de corte");
}

#[test]
fn janela_exportar_escolhe_o_formato_pelo_cartao() {
    let mut h = abrir();
    h.state_mut().exportar("png");
    h.run_steps(2);
    apertar(&mut h, "PDF");
    h.run_steps(1);
    assert!(matches!(&h.state().janela, Some(Janela::Exportar { formato, .. }) if formato == "pdf"), "PDF escolhido");
    apertar(&mut h, "Cancelar");
    h.run_steps(1);
    assert!(h.state().janela.is_none(), "Cancelar fecha");
}

#[test]
fn paineis_reorganizados_continuam_funcionando_e_voltam_ao_padrao() {
    use crate::layout::{self, Painel};
    let mut h = abrir();
    // a pessoa juntou Propriedades, Camadas e Pranchetas numa pilha de abas à esquerda
    let mut d = egui_dock::DockState::new(vec![Painel::Visor]);
    d.main_surface_mut().split_left(egui_dock::NodeIndex::root(), 0.3, vec![Painel::Propriedades, Painel::Camadas, Painel::Pranchetas]);
    h.state_mut().dock = d;
    h.state_mut().vista = None;
    h.run_steps(3);
    let id = desenhar_retangulo(&mut h);
    assert!(h.state().doc.selecao().ids.contains(&id), "o visor no lugar novo desenha e seleciona");
    assert!(h.query_by_label("Cor do preenchimento").is_some(), "propriedades aparecem na aba ativa");
    h.state_mut().restaurar_layout = true;
    h.run_steps(2);
    let folhas = h.state().dock.iter_all_nodes().filter(|(_, n)| n.is_leaf()).count();
    assert_eq!(folhas, 4, "de volta: um lugar para cada painel");
    let padrao: Vec<_> = layout::padrao().iter_all_tabs().map(|(_, p)| *p).collect();
    let agora: Vec<_> = h.state().dock.iter_all_tabs().map(|(_, p)| *p).collect();
    assert_eq!(agora, padrao);
}
