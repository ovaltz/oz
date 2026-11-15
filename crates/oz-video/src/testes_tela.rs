//! Testes da tela com mouse e teclado simulados (egui_kittest): arrastam, clicam e apertam
//! teclas como a pessoa faria, sem abrir janela de verdade.

use egui::{Key, Modifiers, Pos2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use filmcraft_time::Tick;

use super::*;

/// Janela mais alta: o painel da esquerda (com a barra de categorias) mostra a mídia importada.
fn abrir_alto() -> Harness<'static, OzVideo> {
    let mut h = Harness::builder().with_size(egui::vec2(1440.0, 1300.0)).build_eframe(|cc| OzVideo::new(cc));
    h.run_steps(4);
    esperar_visor(&mut h);
    h
}

fn abrir() -> Harness<'static, OzVideo> {
    let mut h = Harness::builder().with_size(egui::vec2(1440.0, 900.0)).build_eframe(|cc| OzVideo::new(cc));
    h.run_steps(4);
    esperar_visor(&mut h);
    h
}

/// O visor é montado nas threads do servidor de quadros: espera o quadro pedido chegar.
fn esperar_visor(h: &mut Harness<'_, OzVideo>) {
    let inicio = std::time::Instant::now();
    // com todos os testes rodando juntos a máquina fica carregada: espera com folga
    while (h.state().visor_tela.is_none() || (h.state().visor_chave.is_none() && h.state().visor_gpu.is_none())) && inicio.elapsed().as_secs() < 60 {
        std::thread::sleep(std::time::Duration::from_millis(10));
        h.run_steps(1);
    }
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

fn abrir_motion(h: &mut Harness<'static, OzVideo>) {
    let motion = h.state().trilhas.iter().flat_map(|t| &t.clipes).find(|c| c.tipo == Tipo::Motion).unwrap().clone();
    // o cursor dentro do trecho do motion, para o painel deixar editar
    h.state_mut().cursor = Tick((motion.inicio.0 + motion.fim.0) / 2);
    h.state_mut().abrir_motion(motion.id);
    h.run_steps(3);
}

fn estado_rotacao(h: &Harness<'_, OzVideo>) -> propriedades::Estado {
    let app = h.state();
    let m = app.motion.as_ref().unwrap();
    propriedades::ler(m.fonte.projeto(), m.fonte.comp(), app.camada_sel.unwrap(), Prop::Rotacao, &m.mapa, app.cursor).unwrap()
}

#[test]
fn painel_liga_a_animacao_e_cria_keyframe() {
    use egui_kittest::kittest::Queryable;
    // o painel do texto é alto (palavras, estilos, cores, sombra, entradas): janela alta para o losango caber
    // dentro da área visível do inspetor
    let mut h = Harness::builder().with_size(egui::vec2(1920.0, 2000.0)).build_eframe(|cc| OzVideo::new(cc));
    h.run_steps(4);
    esperar_visor(&mut h);
    abrir_motion(&mut h);
    assert_eq!(h.state().camada_sel, Some(0), "abre com o primeiro elemento escolhido");
    let antes = estado_rotacao(&h);
    assert!(!antes.animada);
    h.get_by_label("Animar rotação").click();
    h.run_steps(3);
    let depois = estado_rotacao(&h);
    assert!(depois.animada, "cronômetro ligado");
    assert!(depois.key_no_cursor, "o primeiro keyframe nasce no cursor");
    h.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    h.run_steps(2);
    assert!(!estado_rotacao(&h).animada, "Ctrl+Z desliga de novo");
}

#[test]
fn ctrl_m_abre_a_janela_de_exportar_e_esc_fecha() {
    use egui_kittest::kittest::Queryable;
    let mut h = abrir();
    h.key_press_modifiers(Modifiers::COMMAND, Key::M);
    h.run_steps(2);
    assert!(matches!(h.state().exportacao, Some(JanelaExport::Configurando(_))));
    let _ = h.get_by_label("EXPORTAR");
    h.key_press(Key::Escape);
    h.run_steps(2);
    assert!(h.state().exportacao.is_none());
}

#[test]
fn botao_exportar_exporta_e_mostra_pronto() {
    use egui_kittest::kittest::Queryable;
    let mut h = abrir();
    h.get_by_label("Exportar").click();
    h.run_steps(2);
    // trecho curto e pequeno, para o teste ser rápido
    let saida = std::env::temp_dir().join(format!("oz-video-tela-{}.mp4", std::process::id()));
    let pedido = exportar::Pedido { caminho: saida.to_string_lossy().to_string(), tipo: exportar::TipoArquivo::Mp4, sequencia: None, placa_de_video: false, trecho: Some((0.0, 0.5)), escala: 0.25, tamanho: None, ajuste: exportar::Ajuste::Encaixar };
    let job = exportar::iniciar(&mut h.state_mut().sessao, &pedido).unwrap();
    h.state_mut().exportacao = Some(JanelaExport::Andando { job });
    let inicio = std::time::Instant::now();
    while matches!(h.state().exportacao, Some(JanelaExport::Andando { .. })) {
        assert!(inicio.elapsed().as_secs() < 120, "exportação travou");
        h.run_steps(1);
        std::thread::sleep(std::time::Duration::from_millis(30));
    }
    assert!(matches!(h.state().exportacao, Some(JanelaExport::Pronto { .. })), "termina mostrando Pronto");
    h.run_steps(2);
    let _ = h.get_by_label("Mostrar na pasta");
    let _ = std::fs::remove_file(saida);
}

#[test]
fn tela_de_entrada_cria_projeto_vertical() {
    use egui_kittest::kittest::Queryable;
    let mut h = abrir();
    h.state_mut().tela = Tela::Entrada;
    h.run_steps(2);
    assert_eq!(h.state().escolha.formato, projeto::Formato::Horizontal, "começa no horizontal");
    h.state_mut().escolha.formato = projeto::Formato::Vertical;
    h.state_mut().escolha.nome = "Corte".into();
    h.get_by_label("Criar projeto").click();
    h.run_steps(3);
    let app = h.state();
    assert!(app.tela == Tela::Editor);
    assert_eq!(app.nome_projeto, "Corte");
    let seq = app.sessao.active_sequence().unwrap();
    assert_eq!((seq.settings.width, seq.settings.height), (1080, 1920));
    assert!(app.trilhas.iter().all(|t| t.clipes.is_empty()), "projeto vazio");
}

#[test]
fn mudanca_nao_salva_pergunta_antes_de_sair() {
    use egui_kittest::kittest::Queryable;
    let mut h = abrir();
    let (c, _) = clipe_v2(&h);
    edicao::mover(&mut h.state_mut().sessao, c.id, Tick(c.inicio.0 + regua::tick(1.0).0), None).unwrap();
    h.run_steps(1);
    assert!(projeto::tem_mudancas(&h.state().sessao));
    h.key_press_modifiers(Modifiers::COMMAND, Key::N);
    h.run_steps(2);
    assert_eq!(h.state().pendente, Some(Pendente::IrParaEntrada), "pergunta antes");
    assert!(h.state().tela == Tela::Editor);
    h.get_by_label("Não salvar").click();
    h.run_steps(2);
    assert!(h.state().tela == Tela::Entrada, "foi para o início sem salvar");
    assert!(h.state().pendente.is_none());
}

fn texto_da_camada(h: &Harness<'_, OzVideo>) -> String {
    let app = h.state();
    let m = app.motion.as_ref().expect("motion aberto");
    oz_ponte::criar::ler_texto(m.fonte.projeto(), m.fonte.comp(), app.camada_sel.unwrap()).unwrap().texto
}

#[test]
fn tecla_t_cria_texto_digitar_troca_e_ctrl_z_volta() {
    let mut h = abrir();
    let motions_antes = h.state().trilhas.iter().flat_map(|t| &t.clipes).filter(|c| c.tipo == Tipo::Motion).count();
    h.key_press(Key::T);
    h.run_steps(4);
    let app = h.state();
    assert_eq!(app.trilhas.iter().flat_map(|t| &t.clipes).filter(|c| c.tipo == Tipo::Motion).count(), motions_antes + 1, "um motion novo na timeline");
    assert!(app.motion.is_some(), "abre o motion do texto para editar");
    assert_eq!(app.camada_sel, Some(0));
    assert_eq!(texto_da_camada(&h), "Seu texto");

    // a caixa já vem focada e com tudo selecionado: digitar substitui
    h.event(egui::Event::Text("Bem-vindo".into()));
    h.run_steps(2);
    h.event(egui::Event::Text(" à live".into()));
    h.run_steps(2);
    assert_eq!(texto_da_camada(&h), "Bem-vindo à live");
    assert_eq!(h.state().motion.as_ref().unwrap().faixas[0].nome, "Bem-vindo à live", "a camada ganha o nome do texto");

    h.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    h.run_steps(2);
    assert_eq!(texto_da_camada(&h), "Seu texto", "um Ctrl+Z desfaz a digitação inteira");
}

#[test]
fn painel_do_clipe_anima_a_opacidade() {
    use egui_kittest::kittest::Queryable;
    let mut h = abrir();
    // um clipe da V1 sob o cursor, selecionado clicando nele
    let (c, linha) = {
        let app = h.state();
        let (_, linha) = app.linhas_tela.iter().find(|(s, _)| s == "V1").unwrap();
        let c = app.trilhas.iter().find(|t| t.sigla == "V1").unwrap().clipes.iter().find(|c| c.inicio <= app.cursor && app.cursor < c.fim).unwrap().clone();
        (c, *linha)
    };
    let x = h.state().regua.x(Tick((c.inicio.0 + c.fim.0) / 2));
    clicar(&mut h, Pos2::new(x, linha.center().y));
    assert_eq!(h.state().selecionado, Some(c.id));
    let _ = h.get_by_label_contains("TRANSFORMAÇÃO");
    let t = h.state().cursor;
    assert!(!propriedades_clipe::ler(&h.state().sessao, c.id, Prop::Opacidade, t).unwrap().animada);
    h.get_by_label("Animar opacidade").click();
    h.run_steps(2);
    assert!(propriedades_clipe::ler(&h.state().sessao, c.id, Prop::Opacidade, t).unwrap().animada, "cronômetro ligado no clipe");
    h.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    h.run_steps(2);
    assert!(!propriedades_clipe::ler(&h.state().sessao, c.id, Prop::Opacidade, t).unwrap().animada, "Ctrl+Z desliga");
}

#[test]
fn legendas_automaticas_criam_um_motion_na_timeline() {
    use egui_kittest::kittest::Queryable;
    let mut h = abrir();
    h.state_mut().transcritor_teste = Some(crate::transcricao::tests::transcritor_fixo(&[("Bem", 1.0, 1.3), ("vindos", 1.35, 1.8), ("à", 1.85, 1.95), ("live", 2.0, 2.4)]));
    let antes = h.state().trilhas.iter().flat_map(|t| &t.clipes).filter(|c| c.tipo == Tipo::Motion).count();
    h.get_by_label("Ver todos").click();
    h.run_steps(2);
    assert!(h.state().legendas.is_some(), "abre a janela");
    h.get_by_label("Gerar legendas").click();
    let inicio = std::time::Instant::now();
    while h.state().legendas.is_some() {
        assert!(inicio.elapsed().as_secs() < 60, "a transcrição de teste travou");
        h.run_steps(1);
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    let primeira = crate::transcricao::palavras(&mut h.state_mut().sessao)[0].inicio;
    let app = h.state();
    let motions: Vec<&Clipe> = app.trilhas.iter().flat_map(|t| &t.clipes).filter(|c| c.tipo == Tipo::Motion).collect();
    assert_eq!(motions.len(), antes + 1, "um motion de legendas novo");
    assert!(app.aviso.as_deref().unwrap_or("").contains("blocos"), "{:?}", app.aviso);
    let leg = motions.iter().find(|c| c.nome.starts_with("Legendas")).expect("clipe Legendas");
    assert!((leg.inicio.0 - primeira.0).abs() < regua::tick(0.05).0, "começa na primeira palavra da timeline");
}

/// Leva o cursor para o meio do vídeo do canto (V2) e devolve o clipe e a caixa dele na tela.
fn pip_no_visor(h: &mut Harness<'static, OzVideo>) -> (ClipId, Vec<Pos2>, Pos2) {
    let c = h.state().trilhas.iter().find(|t| t.sigla == "V2").unwrap().clipes[0].clone();
    h.state_mut().cursor = Tick((c.inicio.0 + c.fim.0) / 2);
    h.run_steps(3);
    esperar_visor(h);
    let app = h.state();
    let r = app.visor_tela.expect("visor desenhado");
    let seq = app.sessao.active_sequence().unwrap();
    let (sw, sh) = (f64::from(seq.settings.width), f64::from(seq.settings.height));
    let tela = |p: [f64; 2]| Pos2::new(r.left() + (p[0] / sw) as f32 * r.width(), r.top() + (p[1] / sh) as f32 * r.height());
    let caixa = alcas::caixas(&app.sessao, &app.trilhas, app.cursor).into_iter().find(|k| k.clip == c.id).unwrap();
    (c.id, caixa.cantos.iter().map(|k| tela(*k)).collect(), tela(caixa.centro()))
}

#[test]
fn arrastar_no_visor_move_o_video() {
    let mut h = abrir();
    let (id, _, centro) = pip_no_visor(&mut h);
    let t = h.state().cursor;
    let antes = propriedades_clipe::ler(&h.state().sessao, id, Prop::Posicao, t).unwrap().valor;
    arrastar(&mut h, centro, centro - egui::vec2(120.0, 60.0));
    assert_eq!(h.state().selecionado, Some(id), "arrastar seleciona");
    let (Valor::XY(x0, y0), Valor::XY(x1, y1)) = (antes, propriedades_clipe::ler(&h.state().sessao, id, Prop::Posicao, t).unwrap().valor) else { panic!() };
    assert!(x1 < x0 - 50.0 && y1 < y0 - 20.0, "andou para cima e para a esquerda: ({x0},{y0}) -> ({x1},{y1})");
    h.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    h.run_steps(2);
    assert_eq!(propriedades_clipe::ler(&h.state().sessao, id, Prop::Posicao, t).unwrap().valor, antes, "um Ctrl+Z volta o arraste inteiro");
}

#[test]
fn puxar_o_canto_no_visor_muda_a_escala() {
    let mut h = abrir();
    let (id, cantos, centro) = pip_no_visor(&mut h);
    clicar(&mut h, centro);
    assert_eq!(h.state().selecionado, Some(id));
    let t = h.state().cursor;
    let Valor::Um(antes) = propriedades_clipe::ler(&h.state().sessao, id, Prop::Escala, t).unwrap().valor else { panic!() };
    // canto de baixo à direita, puxado para longe do centro
    let canto = cantos[2];
    arrastar(&mut h, canto, canto + (canto - centro) * 0.5);
    let Valor::Um(depois) = propriedades_clipe::ler(&h.state().sessao, id, Prop::Escala, t).unwrap().valor else { panic!() };
    assert!(depois > antes * 1.3, "aumentou: {antes} -> {depois}");
}

#[test]
fn girar_pela_alca_de_cima_e_shift_trava_em_15_graus() {
    let mut h = abrir();
    let (id, cantos, centro) = pip_no_visor(&mut h);
    clicar(&mut h, centro);
    assert_eq!(h.state().selecionado, Some(id));
    let t = h.state().cursor;
    let alca = super::alca_de_girar(&cantos).expect("alça de girar");
    // um quarto de volta no sentido horário: a alça sai de cima e vai para a direita do centro
    let v = alca - centro;
    let destino = centro + egui::vec2(-v.y, v.x) + egui::vec2(0.0, 3.0);
    arrastar(&mut h, alca, destino);
    let Valor::Um(rot) = propriedades_clipe::ler(&h.state().sessao, id, Prop::Rotacao, t).unwrap().valor else { panic!() };
    assert!((rot - 90.0).abs() < 4.0, "girou 90° no horário: {rot}");
    // a imagem girou para o mesmo lado da mão: o lado de cima agora aponta para a direita
    let (_, cantos2, centro2) = pip_no_visor(&mut h);
    let meio_cima = cantos2[0] + (cantos2[1] - cantos2[0]) / 2.0;
    assert!(meio_cima.x > centro2.x + 10.0, "o lado de cima foi para a direita: {meio_cima:?} x {centro2:?}");
    h.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    h.run_steps(2);
    let Valor::Um(volta) = propriedades_clipe::ler(&h.state().sessao, id, Prop::Rotacao, t).unwrap().valor else { panic!() };
    assert!(volta.abs() < 1e-6, "um Ctrl+Z volta o giro inteiro: {volta}");
    // com Shift, de 15 em 15
    h.event(egui::Event::ModifiersChanged(Modifiers::SHIFT));
    let alvo = centro + egui::Vec2::angled(-std::f32::consts::FRAC_PI_2 + 0.5) * v.length();
    arrastar(&mut h, alca, alvo);
    h.event(egui::Event::ModifiersChanged(Modifiers::NONE));
    let Valor::Um(rot) = propriedades_clipe::ler(&h.state().sessao, id, Prop::Rotacao, t).unwrap().valor else { panic!() };
    assert!((rot / 15.0 - (rot / 15.0).round()).abs() < 1e-9 && rot > 0.0, "travado em múltiplo de 15: {rot}");
}

/// Centro (na tela) da caixa da camada escolhida do motion aberto.
fn centro_da_camada_na_tela(h: &Harness<'_, OzVideo>) -> Pos2 {
    let app = h.state();
    let m = app.motion.as_ref().unwrap();
    let r = app.visor_tela.expect("visor desenhado");
    let (mapa, _, _) = app.mapa_tela_motion(r).unwrap();
    let t = effectcraft_time::Tick(m.mapa.video_para_motion(app.cursor).0);
    let (_, cantos) = oz_ponte::timeline_motion::caixas_camadas(m.fonte.projeto(), m.fonte.comp(), t).into_iter().find(|(i, _)| Some(*i) == app.camada_sel).expect("caixa da camada");
    let c = alcas::Caixa { clip: m.clip, cantos }.centro();
    let v = mapa.apply(filmcraft_geom::Vec2::new(c[0], c[1]));
    Pos2::new(v.x as f32, v.y as f32)
}

fn posicao_da_camada(h: &Harness<'_, OzVideo>) -> Valor {
    let app = h.state();
    let m = app.motion.as_ref().unwrap();
    propriedades::ler(m.fonte.projeto(), m.fonte.comp(), app.camada_sel.unwrap(), Prop::Posicao, &m.mapa, app.cursor).unwrap().valor
}

#[test]
fn arrastar_o_texto_no_visor_move_a_camada_nas_duas_vistas() {
    let mut h = abrir();
    h.key_press(Key::T);
    h.run_steps(4);
    // tira o foco da caixa de texto para o arraste não ir para ela
    h.state_mut().focar_texto = false;
    for vista in [Vista::VideoCompleto, Vista::SoMotion] {
        h.state_mut().vista = vista;
        h.run_steps(3);
        esperar_visor(&mut h);
        let antes = posicao_da_camada(&h);
        let c = centro_da_camada_na_tela(&h);
        arrastar(&mut h, c, c + egui::vec2(80.0, -40.0));
        let (Valor::XY(x0, y0), Valor::XY(x1, y1)) = (antes, posicao_da_camada(&h)) else { panic!() };
        assert!(x1 > x0 + 30.0 && y1 < y0 - 10.0, "andou para a direita e para cima ({x0},{y0}) -> ({x1},{y1})");
        h.key_press_modifiers(Modifiers::COMMAND, Key::Z);
        h.run_steps(2);
        assert_eq!(posicao_da_camada(&h), antes, "Ctrl+Z volta o arraste inteiro");
    }
}

#[test]
fn trocar_o_preset_da_legenda_refaz_as_camadas_e_ctrl_z_volta() {
    let mut h = abrir();
    h.state_mut().transcritor_teste = Some(crate::transcricao::tests::transcritor_fixo(&[("um", 1.0, 1.2), ("dois", 1.25, 1.5), ("três", 1.55, 1.8), ("quatro", 1.85, 2.1)]));
    h.state_mut().abrir_legendas();
    h.run_steps(2);
    let novo = h.state_mut().comecar_transcricao();
    h.state_mut().legendas = Some(novo);
    let inicio = std::time::Instant::now();
    while h.state().legendas.is_some() {
        assert!(inicio.elapsed().as_secs() < 60);
        h.run_steps(1);
    }
    let clip = h.state().selecionado.expect("a legenda nova fica selecionada");
    h.state_mut().abrir_motion(clip);
    h.run_steps(2);
    let blocos_antes = h.state().motion.as_ref().unwrap().faixas.len();
    assert!(h.state().motion.as_ref().unwrap().legendas.is_some(), "o motion sabe que é legenda");

    let uma = oz_ponte::legendas::presets().into_iter().find(|p| p.id == "uma-palavra").unwrap().estilo;
    h.state_mut().trocar_estilo_legenda(uma.clone());
    h.run_steps(2);
    let m = h.state().motion.as_ref().unwrap();
    assert!(m.faixas.len() > blocos_antes, "uma palavra por vez = mais camadas ({} -> {})", blocos_antes, m.faixas.len());
    assert_eq!(m.legendas.as_ref().unwrap().estilo, uma);
    // o arquivo guardou o estilo novo
    let bytes = std::fs::read(&m.arquivo).unwrap();
    let extras = oz_ponte::ler_extras(&bytes).unwrap();
    assert_eq!(extras["legendas"]["estilo"]["palavras_por_bloco"], 1);

    h.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    h.run_steps(2);
    assert_eq!(h.state().motion.as_ref().unwrap().faixas.len(), blocos_antes, "Ctrl+Z volta o estilo anterior");
}

#[test]
fn botao_de_entrada_escala_muda_a_animacao_do_texto() {
    use egui_kittest::kittest::Queryable;
    let mut h = abrir();
    h.key_press(Key::T);
    h.run_steps(4);
    // o botão de entrada vem antes do nome da propriedade "Escala" no painel
    h.get_all_by_role_and_label(egui::accesskit::Role::Button, "Escala").next().unwrap().click();
    h.run_steps(2);
    let app = h.state();
    let m = app.motion.as_ref().unwrap();
    let l = &m.fonte.projeto().comp(m.fonte.comp()).unwrap().layers[0];
    let escala_no_comeco = l.props.prop("transform/scale").unwrap().value_at(l.layer_time(l.in_point));
    assert_eq!(escala_no_comeco, effectcraft_keyframe::Value::Vec3([0.0, 0.0, 100.0]), "começa do zero");
}

#[test]
fn analise_mede_e_mostra_as_cinco_notas() {
    use egui_kittest::kittest::Queryable;
    let mut h = abrir();
    // com falas (transcritor de teste) para ter ritmo e legendas
    let feitos = {
        let t = crate::transcricao::tests::transcritor_fixo(&[("Oi", 3.0, 3.3), ("gente", 3.35, 3.8), ("tudo", 6.0, 6.3), ("bem", 6.35, 6.6)]);
        crate::transcricao::transcrever(&h.state().sessao, t, None).unwrap().resultado.recv().unwrap().unwrap()
    };
    crate::transcricao::aplicar(&mut h.state_mut().sessao, &feitos).unwrap();
    h.get_by_label("Análise").click();
    let inicio = std::time::Instant::now();
    loop {
        h.run_steps(1);
        if matches!(h.state().analise.as_ref().map(|j| &j.estado), Some(EstadoAnalise::Pronta(_))) {
            break;
        }
        assert!(inicio.elapsed().as_secs() < 120, "a análise não terminou");
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    let Some(EstadoAnalise::Pronta(rel)) = h.state().analise.as_ref().map(|j| &j.estado) else { unreachable!() };
    assert_eq!(rel.notas.len(), 5);
    assert!(rel.notas.iter().all(|(_, n)| n.is_some()), "{:?}", rel.notas);
    assert!(rel.problemas.iter().any(|p| p.categoria == analise::Categoria::Legendas), "fala sem legenda");
    h.run_steps(1);
    let _ = h.get_by_label("Análise de qualidade");
}

/// Segura Q com o ponteiro em `centro`, aponta para a posição `i` da roda e solta.
fn usar_roda(h: &mut Harness<'_, OzVideo>, centro: Pos2, i: usize) {
    h.hover_at(centro);
    h.run_steps(1);
    h.key_down(Key::Q);
    h.run_steps(2);
    assert!(h.state().roda.is_some(), "segurar Q abre a roda");
    let [x, y] = roda::ponto_da_posicao([centro.x, centro.y], i, 82.0);
    h.hover_at(Pos2::new(x, y));
    h.run_steps(2);
    h.key_up(Key::Q);
    h.run_steps(3);
    assert!(h.state().roda.is_none(), "soltar fecha a roda");
}

#[test]
fn roda_na_timeline_troca_para_a_navalha() {
    let mut h = abrir();
    assert!(h.state().ferramenta == Ferramenta::Selecao);
    usar_roda(&mut h, Pos2::new(700.0, 400.0), 1); // cima-direita = Navalha
    assert!(h.state().ferramenta == Ferramenta::Navalha);
}

#[test]
fn roda_no_motion_aplica_a_entrada_escala() {
    let mut h = abrir();
    h.key_press(Key::T);
    h.run_steps(4);
    soltar_foco_teste(&mut h);
    usar_roda(&mut h, Pos2::new(700.0, 400.0), 1); // cima-direita = Escala (entradas)
    let app = h.state();
    let m = app.motion.as_ref().unwrap();
    let l = &m.fonte.projeto().comp(m.fonte.comp()).unwrap().layers[0];
    assert_eq!(l.props.prop("transform/scale").unwrap().value_at(l.layer_time(l.in_point)), effectcraft_keyframe::Value::Vec3([0.0, 0.0, 100.0]));
}

/// Tira o foco da caixa de texto (como clicar fora).
fn soltar_foco_teste(h: &mut Harness<'_, OzVideo>) {
    let ctx = h.ctx.clone();
    soltar_foco(&ctx);
    h.run_steps(1);
}

/// BUG-0004: só mostrar o painel não pode criar keyframe.
#[test]
fn mostrar_o_painel_nao_cria_keyframe() {
    let mut h = abrir();
    h.key_press(Key::T);
    h.run_steps(10);
    let app = h.state();
    let m = app.motion.as_ref().unwrap();
    let e = propriedades::ler(m.fonte.projeto(), m.fonte.comp(), 0, Prop::Opacidade, &m.mapa, app.cursor).unwrap();
    assert_eq!(e.quantos_keys, 4, "a opacidade do texto tem só os 4 keyframes de entrada e saída");
    assert!(app.desfazer_motion.is_empty(), "nada foi editado");
}

#[test]
fn formato_9_16_cria_mostra_a_janela_arrasta_e_abre() {
    use egui_kittest::kittest::Queryable;
    let mut h = abrir();
    let principal = h.state().sessao.state.active_sequence.unwrap();
    h.get_by_label("+ 9:16").click();
    h.run_steps(1);
    h.run_steps(3);
    let vertical = h.state().formatos_derivados().first().map(|f| f.seq).expect("formato 9:16 criado");
    assert!(h.state().janela_formato, "já mostra a janela");
    assert_eq!(h.state().sessao.state.active_sequence, Some(principal), "continua na principal");

    // arrasta a janela no visor
    let t = h.state().cursor;
    let antes = formatos::janela(&h.state().sessao, vertical, t).unwrap();
    let r = h.state().visor_tela.unwrap();
    let seq_w = f64::from(h.state().sessao.active_sequence().unwrap().settings.width);
    let centro_x = r.left() + ((antes[0] + antes[2]) / 2.0 / seq_w) as f32 * r.width();
    let de = Pos2::new(centro_x, r.center().y);
    arrastar(&mut h, de, de + egui::vec2(-120.0, 0.0));
    let depois = formatos::janela(&h.state().sessao, vertical, t).unwrap();
    assert!(depois[0] < antes[0] - 100.0, "a janela foi para a esquerda: {} -> {}", antes[0], depois[0]);
    h.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    h.run_steps(2);
    let desfeito = formatos::janela(&h.state().sessao, vertical, t).unwrap();
    assert!((desfeito[0] - antes[0]).abs() < 2.0, "Ctrl+Z volta a janela: {} vs {}", desfeito[0], antes[0]);

    // abre o 9:16
    h.get_by_label("9:16").click();
    h.run_steps(3);
    assert_eq!(h.state().sessao.state.active_sequence, Some(vertical));
    let seq = h.state().sessao.active_sequence().unwrap();
    assert_eq!((seq.settings.width, seq.settings.height), (1080, 1920));
}

#[test]
fn aviso_quando_a_tarja_sai_do_9_16() {
    let mut h = abrir();
    // cursor onde a tarja da demo aparece (ela fica à esquerda, metade fora do 9:16 central)
    h.state_mut().cursor = regua::tick(6.0);
    h.state_mut().criar_formato(projeto::Formato::Vertical);
    h.run_steps(3);
    let app = h.state();
    let v = app.formatos_derivados()[0].seq;
    let j = formatos::janela(&app.sessao, v, app.cursor).unwrap();
    let avisos = app.avisos_de_formato(j);
    assert!(avisos.iter().any(|a| a.texto.starts_with("Tarja") && !a.inteiro), "{avisos:?}");
    assert!(!avisos.iter().any(|a| a.texto.starts_with("Aurora")), "o vídeo de fundo não conta: {avisos:?}");
}

#[test]
fn reposicionar_so_no_9_16_pelo_aviso_e_o_aviso_some() {
    use egui_kittest::kittest::Queryable;
    let mut h = abrir();
    // o vídeo de cima (V2), pequeno no canto: fica fora do 9:16 central
    h.state_mut().cursor = regua::tick(6.5);
    let t = h.state().cursor;
    let pip = h.state().trilhas.iter().find(|tr| tr.sigla == "V2").and_then(|tr| tr.clipes.iter().find(|c| c.inicio <= t && t < c.fim)).unwrap().id;
    crate::propriedades_clipe::escrever(&mut h.state_mut().sessao, pip, oz_ponte::propriedades::Prop::Escala, t, oz_ponte::propriedades::Valor::Um(30.0), true).unwrap();
    crate::propriedades_clipe::escrever(&mut h.state_mut().sessao, pip, oz_ponte::propriedades::Prop::Posicao, t, oz_ponte::propriedades::Valor::XY(1700.0, 200.0), true).unwrap();
    h.state_mut().recarregar();
    h.state_mut().criar_formato(projeto::Formato::Vertical);
    h.run_steps(3);
    let v = h.state().formatos_derivados()[0].seq;
    h.get_by_label("Reposicionar só no 9:16").click();
    h.run_steps(3);
    assert_eq!(formatos::ajustes_do_formato(&h.state().sessao, v).len(), 1, "cópia só no 9:16");
    let app = h.state();
    let j = formatos::janela(&app.sessao, v, app.cursor).unwrap();
    assert!(!app.avisos_de_formato(j).iter().any(|a| a.clip == pip), "com o ajuste o aviso some");
}

#[test]
fn caixa_seleciona_varios_keyframes_que_andam_juntos_e_delete_apaga() {
    let mut h = abrir();
    let motion = h.state().trilhas.iter().flat_map(|t| &t.clipes).find(|c| c.tipo == Tipo::Motion).unwrap().id;
    h.state_mut().abrir_motion(motion);
    h.run_steps(3);
    let (i, linha, keys) = {
        let app = h.state();
        let m = app.motion.as_ref().unwrap();
        let (i, f) = m.faixas.iter().enumerate().find(|(_, f)| f.keyframes.len() >= 2).unwrap();
        (i, app.camadas_tela[i], f.keyframes.clone())
    };
    let x = |h: &Harness<'_, OzVideo>, t: Tick| h.state().regua.x(t);
    // caixa de um pouco antes do 1º até um pouco depois do último losango da camada
    let (x0, x1) = (x(&h, keys[0]) - 8.0, x(&h, *keys.last().unwrap()) + 8.0);
    arrastar(&mut h, Pos2::new(x0, linha.top() + 2.0), Pos2::new(x1, linha.bottom() - 2.0));
    assert_eq!(h.state().keys_sel.len(), keys.len(), "a caixa pegou todos: {:?}", h.state().keys_sel);

    // arrasta um deles: todos andam o mesmo tanto
    let px = h.state().regua.px_por_seg;
    let de = Pos2::new(x(&h, keys[0]), linha.center().y);
    arrastar(&mut h, de, de + egui::vec2(0.3 * px, 0.0));
    let novos = h.state().motion.as_ref().unwrap().faixas[i].keyframes.clone();
    let delta = novos[0].0 - keys[0].0;
    assert!(delta > 0, "andou para a direita");
    for (a, b) in keys.iter().zip(&novos) {
        assert!((b.0 - a.0 - delta).abs() < regua::tick(0.02).0, "todos andaram junto: {keys:?} -> {novos:?}");
    }
    h.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    h.run_steps(2);
    assert_eq!(h.state().motion.as_ref().unwrap().faixas[i].keyframes, keys, "um Ctrl+Z volta o grupo");

    // seleciona de novo e apaga
    arrastar(&mut h, Pos2::new(x0, linha.top() + 2.0), Pos2::new(x1, linha.bottom() - 2.0));
    h.key_press(Key::Delete);
    h.run_steps(2);
    assert!(h.state().motion.as_ref().unwrap().faixas[i].keyframes.is_empty(), "Delete apagou os selecionados");
}

#[test]
fn exportar_renomeia_no_titulo_e_escolhe_proporcao_arquivo_e_resolucao() {
    use egui_kittest::kittest::Queryable;
    let mut h = abrir();
    h.key_press_modifiers(Modifiers::COMMAND, Key::M);
    h.run_steps(2);
    let nome_antes = match &h.state().exportacao { Some(JanelaExport::Configurando(c)) => c.nome.clone(), _ => panic!() };
    // clicar no nome deixa editar
    h.get_by_label(&nome_antes).click();
    h.run_steps(2);
    assert!(matches!(&h.state().exportacao, Some(JanelaExport::Configurando(c)) if c.editando_nome));
    h.key_press_modifiers(Modifiers::COMMAND, Key::A);
    h.event(egui::Event::Text("Meu corte".into()));
    h.key_press(Key::Enter);
    h.run_steps(2);
    let Some(JanelaExport::Configurando(c)) = &h.state().exportacao else { panic!() };
    assert_eq!(c.nome, "Meu corte");
    assert!(!c.editando_nome);
    // 9:16 (ainda não existe), MOV, 720p
    h.get_by_label_contains("9:16 ·").click();
    h.get_by_label("MOV · ProRes").click();
    h.get_by_label("720p").click();
    h.run_steps(2);
    let Some(JanelaExport::Configurando(c)) = &h.state().exportacao else { panic!() };
    assert!(matches!(c.formato, EscolhaFormato::Novo(projeto::Formato::Vertical)));
    assert_eq!((c.tipo, c.resolucao), (exportar::TipoArquivo::Mov, exportar::Resolucao::P720));
    let _ = h.get_by_label("720×1280 · 24 FPS · MOV · ProRes");

    // exportar cria o 9:16 e começa com o nome escolhido (o teste para logo em seguida)
    let mut cfg = c.clone();
    cfg.pasta = std::env::temp_dir();
    let r = h.state_mut().comecar_exportacao(&cfg);
    let JanelaExport::Andando { job } = r else { panic!("não começou") };
    assert_eq!(h.state().formatos_derivados().len(), 1, "o 9:16 foi criado");
    exportar::cancelar(&mut h.state_mut().sessao, job);
}

#[test]
fn resolucao_personalizada_pelo_botao() {
    use egui_kittest::kittest::Queryable;
    let mut h = abrir();
    h.key_press_modifiers(Modifiers::COMMAND, Key::M);
    h.run_steps(2);
    h.get_by_label("Personalizada").click();
    h.run_steps(2);
    let Some(JanelaExport::Configurando(c)) = &h.state().exportacao else { panic!() };
    assert_eq!(c.resolucao, exportar::Resolucao::Personalizada { largura: 1920, altura: 1080 }, "começa do tamanho escolhido");
    assert!(c.manter_proporcao);
    // sem mudar a proporção, não pergunta o ajuste
    assert!(h.query_by_label("Encaixar (barras)").is_none());
    // proporção diferente: aparece a escolha do ajuste
    if let Some(JanelaExport::Configurando(c)) = &mut h.state_mut().exportacao {
        c.resolucao = exportar::Resolucao::Personalizada { largura: 1080, altura: 1080 };
    }
    h.run_steps(2);
    let _ = h.get_by_label("Encaixar (barras)");
}

#[test]
fn configuracoes_trocam_para_processador_memoria_e_pasta() {
    use egui_kittest::kittest::Queryable;
    let mut h = abrir();
    h.state_mut().abrir_configuracoes();
    h.run_steps(2);
    assert!(h.state().janela_config.is_some());
    h.get_by_label("Processador (CPU)").click();
    h.run_steps(2);
    let pasta = std::env::temp_dir().join(format!("oz-video-cache-tela-{}", std::process::id()));
    if let Some(j) = &mut h.state_mut().janela_config {
        j.editando.ram_mb = configuracoes::RAM_MIN_MB;
        j.editando.pasta_cache = Some(pasta.clone());
    }
    h.run_steps(1);
    h.get_by_label("Salvar configurações").click();
    h.run_steps(2);
    let app = h.state();
    assert!(app.janela_config.is_none(), "salvar fecha a janela");
    assert_eq!(app.config.render, configuracoes::Render::Cpu);
    assert!(app.previa.is_none(), "no processador não há prévia de GPU");
    assert_eq!(app.sessao.prefs.playback.hardware_decoding, "off");
    assert_eq!(app.sessao.prefs.memory.frame_cache_mb, configuracoes::RAM_MIN_MB);
    assert_eq!(app.sessao.media_cache_dir(), Some(pasta.clone()));
    assert!(app.pasta_de_motions_novos().starts_with(&pasta), "motions provisórios vão para o cache escolhido");
    // exportar já vem sem a placa de vídeo
    h.key_press_modifiers(Modifiers::COMMAND, Key::M);
    h.run_steps(2);
    let Some(JanelaExport::Configurando(c)) = &h.state().exportacao else { panic!() };
    assert!(!c.placa);
}

fn texto_aberto(h: &Harness<'_, OzVideo>) -> (oz_ponte::criar::Texto, Option<oz_ponte::criar::Sombra>) {
    let app = h.state();
    let m = app.motion.as_ref().unwrap();
    let i = app.camada_sel.unwrap();
    (oz_ponte::criar::ler_texto(m.fonte.projeto(), m.fonte.comp(), i).unwrap(), oz_ponte::criar::ler_sombra(m.fonte.projeto(), m.fonte.comp(), i))
}

#[test]
fn painel_de_texto_liga_contorno_sombra_e_alinha() {
    use egui_kittest::kittest::Queryable;
    // janela alta: o inspetor em cartões passa de 900 px
    let mut h = Harness::builder().with_size(egui::vec2(1440.0, 1600.0)).build_eframe(|cc| OzVideo::new(cc));
    h.run_steps(4);
    esperar_visor(&mut h);
    h.key_press(Key::T);
    h.run_steps(4);
    h.state_mut().focar_texto = false;
    h.run_steps(1);
    let (t, s) = texto_aberto(&h);
    assert_eq!((t.contorno, s, t.alinhamento), (0.0, None, oz_ponte::criar::Alinhamento::Centro));
    h.get_by_label("Contorno").click();
    h.run_steps(2);
    h.get_by_label("Sombra").click();
    h.run_steps(2);
    h.get_by_label("Esquerda").click();
    h.run_steps(2);
    let (t, s) = texto_aberto(&h);
    assert!(t.contorno > 0.0, "contorno ligado");
    assert!(s.is_some(), "sombra ligada");
    assert_eq!(t.alinhamento, oz_ponte::criar::Alinhamento::Esquerda);
    let _ = h.get_by_label("Suavidade");
    // cada clique é um passo do Ctrl+Z
    h.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    h.run_steps(2);
    assert_eq!(texto_aberto(&h).0.alinhamento, oz_ponte::criar::Alinhamento::Centro);
    h.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    h.run_steps(2);
    assert!(texto_aberto(&h).1.is_none(), "Ctrl+Z tira a sombra");
}

#[test]
fn preset_entra_pela_aba_e_motion_vira_preset_de_pack_novo() {
    use egui_kittest::kittest::Queryable;
    // janela alta: com o trilho e o espaço entre os painéis, o cartão fica abaixo da área visível em 900 px
    let mut h = Harness::builder().with_size(egui::vec2(1440.0, 1300.0)).build_eframe(|cc| OzVideo::new(cc));
    h.run_steps(4);
    esperar_visor(&mut h);
    let _ = std::fs::remove_dir_all(&h.state().raiz_packs);
    h.state_mut().recarregar_packs();
    let motions_antes = h.state().trilhas.iter().flat_map(|t| &t.clipes).filter(|c| c.tipo == Tipo::Motion).count();
    h.state_mut().mostrar_aba(AbaEsquerda::Presets);
    h.run_steps(2);
    h.get_by_label("Título com contorno").click();
    h.run_steps(3);
    let app = h.state();
    let motions: Vec<&Clipe> = app.trilhas.iter().flat_map(|t| &t.clipes).filter(|c| c.tipo == Tipo::Motion).collect();
    assert_eq!(motions.len(), motions_antes + 1, "o preset entrou na timeline; aviso: {:?}", app.aviso);
    let novo = motions.iter().find(|c| app.selecionado == Some(c.id)).expect("o preset entra selecionado");
    assert!((regua::seg(novo.inicio) - regua::seg(app.cursor)).abs() <= 1.0 / app.fps, "no cursor (encaixado no quadro)");
    let arq = novo.arquivo_motion.clone().unwrap();
    assert!(!arq.contains("oz-video-packs-tela"), "o projeto usa uma cópia, não o arquivo do pack");

    // salvar esse motion num pack novo
    h.state_mut().abrir_salvar_preset(arq, "Meu título".into());
    h.run_steps(2);
    if let Some(j) = &mut h.state_mut().janela_preset {
        j.novo_pack = "Pack do teste".into();
    }
    h.run_steps(1);
    h.get_by_label("Salvar preset").click();
    h.run_steps(2);
    let app = h.state();
    assert!(app.janela_preset.is_none());
    let meu = app.packs.iter().find(|p| p.nome == "Pack do teste").expect("pack criado");
    assert_eq!(meu.presets.iter().map(|p| p.nome.as_str()).collect::<Vec<_>>(), ["Meu título"]);
    let _ = std::fs::remove_dir_all(&app.raiz_packs);
}

#[test]
fn f2_renomeia_o_clipe_e_a_camada_do_motion() {
    let mut h = abrir();
    let (c, _) = clipe_v2(&h);
    h.state_mut().selecionar(c.id);
    h.run_steps(2);
    h.key_press(Key::F2);
    h.run_steps(2);
    h.key_press_modifiers(Modifiers::COMMAND, Key::A);
    h.event(egui::Event::Text("Floresta".into()));
    h.run_steps(1);
    h.key_press(Key::Enter);
    h.run_steps(3);
    assert_eq!(achar(&h, c.id).unwrap().nome, "Floresta");

    abrir_motion(&mut h);
    h.state_mut().camada_sel = Some(0);
    h.run_steps(2);
    h.key_press(Key::F2);
    h.run_steps(2);
    h.key_press_modifiers(Modifiers::COMMAND, Key::A);
    h.event(egui::Event::Text("Tarja nova".into()));
    h.run_steps(1);
    h.key_press(Key::Enter);
    h.run_steps(3);
    assert_eq!(h.state().motion.as_ref().unwrap().faixas[0].nome, "Tarja nova");
    assert!(h.state().motion.is_some(), "Enter não fecha o motion");
}

#[test]
fn zoom_da_timeline_do_visor_e_qualidade_da_previa() {
    let mut h = abrir();
    // timeline: Ctrl + = aproxima, Ctrl + − afasta, Ctrl + 0 volta a caber tudo
    let antes = h.state().regua.px_por_seg;
    h.key_press_modifiers(Modifiers::COMMAND, Key::Equals);
    h.run_steps(2);
    assert!(h.state().regua.px_por_seg > antes * 1.3);
    h.key_press_modifiers(Modifiers::COMMAND, Key::Num0);
    h.run_steps(3);
    assert!((h.state().regua.px_por_seg - antes).abs() < 0.5, "ajustar volta ao vídeo inteiro");

    // visor: Ctrl + roda (zoom do egui) em cima da imagem aumenta, e o ponto do ponteiro fica parado
    let r = h.state().visor_tela.unwrap();
    let pt = r.center() + egui::vec2(r.width() * 0.25, 0.0);
    h.hover_at(pt);
    h.run_steps(1);
    h.event(egui::Event::Zoom(2.0));
    h.run_steps(2);
    let depois = h.state().visor_tela.unwrap();
    assert!((depois.width() / r.width() - 2.0).abs() < 0.05, "dobrou: {} -> {}", r.width(), depois.width());
    let fracao = |r: Rect| (pt.x - r.left()) / r.width();
    assert!((fracao(depois) - fracao(r)).abs() < 0.01, "o ponto embaixo do ponteiro não andou");
    h.state_mut().zoom_visor = None;
    h.run_steps(2);

    // qualidade: 1/4 pede quadros de um quarto do tamanho
    h.state_mut().config.qualidade = configuracoes::Qualidade::Quarto;
    h.state_mut().visor_chave = None;
    h.run_steps(2);
    esperar_visor(&mut h);
    let seq_w = h.state().sessao.active_sequence().unwrap().settings.width as usize;
    let w = h.state().visor.as_ref().unwrap().size()[0];
    assert!(w.abs_diff(seq_w / 4) <= 2, "{w} contra {}", seq_w / 4);
}


#[test]
fn nivel_rapido_muda_o_motion_sem_abrir_e_ctrl_z_volta() {
    use egui_kittest::kittest::Queryable;
    let mut h = abrir();
    h.key_press(Key::T);
    h.run_steps(4);
    let clip = h.state().motion.as_ref().unwrap().clip;
    h.state_mut().fechar_motion();
    h.state_mut().selecionar(clip);
    h.run_steps(3);
    assert!(h.state().motion.is_none());
    let arq = h.state().clipe(clip).unwrap().arquivo_motion.clone().unwrap();
    let escala_no_comeco = || {
        let (p, comp) = oz_ponte::ler_arquivo(&std::fs::read(&arq).unwrap()).unwrap();
        let l = &p.comp(comp).unwrap().layers[0];
        l.props.prop("transform/scale").unwrap().value_at(l.layer_time(l.in_point))
    };
    let antes = escala_no_comeco();
    h.get_all_by_role_and_label(egui::accesskit::Role::Button, "Escala").next().expect("entrada no nível rápido").scroll_to_me();
    h.run_steps(3);
    h.get_all_by_role_and_label(egui::accesskit::Role::Button, "Escala").next().unwrap().click();
    h.run_steps(3);
    assert_eq!(escala_no_comeco(), effectcraft_keyframe::Value::Vec3([0.0, 0.0, 100.0]), "gravou no arquivo sem abrir o motion");
    assert!(h.state().motion.is_none());
    h.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    h.run_steps(3);
    assert_eq!(escala_no_comeco(), antes, "Ctrl+Z volta o arquivo");
}

#[test]
fn nivel_rapido_mostra_os_keyframes_e_leva_o_cursor_ate_eles() {
    use egui_kittest::kittest::Queryable;
    let mut h = abrir();
    h.key_press(Key::T);
    h.run_steps(4);
    let clip = h.state().motion.as_ref().unwrap().clip;
    h.state_mut().fechar_motion();
    h.state_mut().selecionar(clip);
    h.run_steps(3);
    let _ = h.get_by_label("ANIMAÇÃO");
    h.get_all_by_role_and_label(egui::accesskit::Role::Button, "Escala").next().expect("entrada no nível rápido").scroll_to_me();
    h.run_steps(3);
    h.get_all_by_role_and_label(egui::accesskit::Role::Button, "Escala").next().unwrap().click();
    h.run_steps(3);
    let c = h.state().clipe(clip).unwrap().clone();
    let m = h.state().motion_rapido.as_ref().expect("nível rápido leu o motion");
    let mapa = oz_ponte::timeline_motion::MapaTempo { inicio_clipe: c.inicio, corte_inicio: c.corte_inicio, duracao: Tick(c.fim.0 - c.inicio.0) };
    let ks = oz_ponte::propriedades::keys(&m.projeto, m.comp, m.texto.unwrap(), oz_ponte::propriedades::Prop::Escala, &mapa);
    assert!(ks.len() >= 2, "a entrada anima a escala: {ks:?}");
    h.get_by_label(&format!("Keyframe Escala {}", ks.len())).click();
    h.run_steps(2);
    assert_eq!(h.state().cursor, *ks.last().unwrap(), "o clique leva o cursor ao keyframe");
    assert!(h.state().motion.is_none(), "sem abrir o motion");
}

#[test]
fn estilo_so_de_uma_palavra_pelo_painel() {
    use egui_kittest::kittest::Queryable;
    let mut h = abrir();
    h.key_press(Key::T);
    h.run_steps(4);
    h.state_mut().focar_texto = false;
    let i = h.state().camada_sel.unwrap();
    h.state_mut().editar_motion(true, move |p, c, _| {
        let mut t = oz_ponte::criar::ler_texto(p, c, i).unwrap();
        t.texto = "ESSA FOI JOGADA".into();
        oz_ponte::criar::escrever_texto(p, c, i, &t)
    });
    h.run_steps(3);
    h.get_by_label("JOGADA").click();
    h.run_steps(2);
    assert_eq!(h.state().palavra_sel, Some(2));
    let estilo = |h: &Harness<'_, OzVideo>, k: usize| {
        let m = h.state().motion.as_ref().unwrap();
        let pal = oz_ponte::criar::palavras("ESSA FOI JOGADA");
        oz_ponte::criar::ler_estilo_trecho(m.fonte.projeto(), m.fonte.comp(), i, pal[k].0, pal[k].1).unwrap()
    };
    let antes = estilo(&h, 2).tamanho;
    // muda o tamanho só da palavra pelo motor do painel
    let mut e = estilo(&h, 2);
    e.tamanho = antes * 2.0;
    let pal = oz_ponte::criar::palavras("ESSA FOI JOGADA");
    let (a, b) = pal[2];
    h.state_mut().editar_motion(true, move |p, c, _| oz_ponte::criar::escrever_estilo_trecho(p, c, i, a, b, &e));
    h.run_steps(2);
    assert_eq!(estilo(&h, 2).tamanho, antes * 2.0);
    assert_eq!(estilo(&h, 0).tamanho, antes, "as outras palavras não mudam");
    let _ = h.get_by_label("Voltar ao estilo do texto inteiro");
    h.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    h.run_steps(2);
    assert_eq!(estilo(&h, 2).tamanho, antes, "Ctrl+Z volta");
}

#[test]
fn ferramenta_forma_cria_retangulo_e_o_painel_muda() {
    use egui_kittest::kittest::Queryable;
    let mut h = abrir();
    let motions = |h: &Harness<'_, OzVideo>| h.state().trilhas.iter().flat_map(|t| &t.clipes).filter(|c| c.tipo == Tipo::Motion).count();
    let antes = motions(&h);
    h.get_by_label("Forma: retângulo no cursor (botão direito: elipse)").click();
    h.run_steps(4);
    assert_eq!(motions(&h), antes + 1, "a forma entrou na timeline");
    assert!(h.state().motion.is_some(), "abre o motion da forma");
    let forma = |h: &Harness<'_, OzVideo>| {
        let m = h.state().motion.as_ref().unwrap();
        oz_ponte::formas::ler_forma(m.fonte.projeto(), m.fonte.comp(), 0).unwrap()
    };
    let f = forma(&h);
    assert_eq!(f.tipo, oz_ponte::formas::TipoForma::Retangulo);
    let _ = h.get_by_label_contains("FORMA ·");
    let nova = oz_ponte::formas::Forma { largura: f.largura + 100.0, ..f.clone() };
    h.state_mut().editar_motion(true, move |p, c, _| oz_ponte::formas::escrever_forma(p, c, 0, &nova));
    h.run_steps(2);
    assert_eq!(forma(&h).largura, f.largura + 100.0);
    h.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    h.run_steps(2);
    assert_eq!(forma(&h).largura, f.largura);
}

#[test]
fn montar_tarja_forma_mais_texto_no_mesmo_motion() {
    let mut h = abrir();
    h.state_mut().criar_forma(oz_ponte::formas::TipoForma::Retangulo);
    h.run_steps(4);
    let n = |h: &Harness<'_, OzVideo>| h.state().motion.as_ref().unwrap().faixas.len();
    assert_eq!(n(&h), 1);
    h.state_mut().focar_texto = false;
    h.key_press(Key::T);
    h.run_steps(3);
    h.state_mut().focar_texto = false;
    soltar_foco(&h.ctx);
    h.run_steps(2);
    assert_eq!(n(&h), 2, "T dentro do motion põe o texto nele");
    let m = |h: &Harness<'_, OzVideo>| {
        let m = h.state().motion.as_ref().unwrap();
        (oz_ponte::criar::ler_texto(m.fonte.projeto(), m.fonte.comp(), 0).is_some(), oz_ponte::formas::ler_forma(m.fonte.projeto(), m.fonte.comp(), 1).is_some())
    };
    assert_eq!(m(&h), (true, true), "texto em cima, forma embaixo");
    h.state_mut().camada_sel = Some(0);
    h.key_press_modifiers(Modifiers::COMMAND, Key::OpenBracket);
    h.run_steps(2);
    assert_eq!(h.state().camada_sel, Some(1), "Ctrl+[ manda o texto para trás");
    h.key_press(Key::Delete);
    h.run_steps(2);
    assert_eq!(n(&h), 1, "Delete apaga o elemento escolhido");
    h.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    h.run_steps(2);
    assert_eq!(n(&h), 2, "Ctrl+Z volta");
}

#[test]
fn aba_midia_cria_pasta_com_nome() {
    use egui_kittest::kittest::Queryable;
    let mut h = abrir();
    h.state_mut().mostrar_aba(AbaEsquerda::Midia);
    h.run_steps(2);
    let antes = midia::pastas(&h.state().sessao).len();
    h.get_by_label("+ Pasta").click();
    h.run_steps(3);
    assert_eq!(midia::pastas(&h.state().sessao).len(), antes + 1);
    assert!(h.state().renomear_pasta.is_some(), "já abre o nome para editar");
    h.key_press_modifiers(Modifiers::COMMAND, Key::A);
    h.event(egui::Event::Text("Gameplay".into()));
    h.run_steps(1);
    h.key_press(Key::Enter);
    h.run_steps(3);
    assert!(midia::pastas(&h.state().sessao).iter().any(|(_, n, _)| n == "Gameplay"), "{:?}", midia::pastas(&h.state().sessao));
}

#[test]
fn shift_clique_e_ctrl_g_agrupam_e_o_grupo_e_escolhido_junto() {
    let mut h = abrir();
    let centro = |h: &Harness<'_, OzVideo>, sigla: &str, k: usize| {
        let app = h.state();
        let (_, linha) = app.linhas_tela.iter().find(|(s, _)| s == sigla).unwrap();
        let c = app.trilhas.iter().find(|t| t.sigla == sigla).unwrap().clipes[k].clone();
        (c.id, Pos2::new(app.regua.x(Tick((c.inicio.0 + c.fim.0) / 2)), linha.center().y))
    };
    let (a, pa) = centro(&h, "V1", 0);
    let (b, pb) = centro(&h, "V1", 3);
    clicar(&mut h, pa);
    // Shift + clique no segundo
    h.event(egui::Event::ModifiersChanged(Modifiers::SHIFT));
    clicar(&mut h, pb);
    h.event(egui::Event::ModifiersChanged(Modifiers::NONE));
    assert!(h.state().esta_selecionado(a) && h.state().esta_selecionado(b), "Shift soma à seleção");
    h.key_press_modifiers(Modifiers::COMMAND, Key::G);
    h.run_steps(3);
    let membros = edicao::membros_do_grupo(&h.state().sessao, a);
    assert!(membros.contains(&b), "agrupou: {membros:?}");
    // clicar fora e depois só no primeiro: o grupo vem junto
    let (_, pfora) = centro(&h, "V2", 0);
    clicar(&mut h, pfora);
    clicar(&mut h, pa);
    assert!(h.state().esta_selecionado(b), "o grupo é escolhido junto");
}

#[test]
fn ferramenta_recorte_arrasta_a_borda_esquerda() {
    let mut h = abrir();
    let (id, cantos, _) = pip_no_visor(&mut h);
    h.state_mut().selecionar(id);
    h.state_mut().ferramenta = Ferramenta::Recorte;
    h.run_steps(3);
    let bx = Rect::from_points(&cantos);
    let borda = bx.left_center();
    arrastar(&mut h, borda, borda + egui::vec2(bx.width() * 0.25, 0.0));
    let r = propriedades_clipe::ler_recorte(&h.state().sessao, id).expect("recorte aplicado");
    assert!((r[0] - 25.0).abs() < 3.0, "esquerda ~25%: {r:?}");
    assert_eq!((r[1], r[2], r[3]), (0.0, 0.0, 0.0));
    h.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    h.run_steps(2);
    let depois = propriedades_clipe::ler_recorte(&h.state().sessao, id).unwrap_or([0.0; 4]);
    assert!(depois[0] < 1.0, "Ctrl+Z volta o arraste inteiro: {depois:?}");
}

#[test]
fn selecao_direta_abre_o_motion_no_elemento_clicado() {
    let mut h = abrir();
    let tarja = h.state().trilhas.iter().flat_map(|t| &t.clipes).find(|c| c.tipo == Tipo::Motion).unwrap().clone();
    h.state_mut().cursor = Tick((tarja.inicio.0 + tarja.fim.0) / 2);
    h.state_mut().ferramenta = Ferramenta::SelecaoDireta;
    h.run_steps(3);
    esperar_visor(&mut h);
    // onde está a camada 1 (a barra) na tela: comp do motion → sequência → visor
    let app = h.state();
    let (proj, comp) = oz_ponte::ler_arquivo(&std::fs::read(tarja.arquivo_motion.as_ref().unwrap()).unwrap()).unwrap();
    let t = effectcraft_time::Tick(app.cursor.0 - tarja.inicio.0 + tarja.corte_inicio.0);
    let (alvo, cantos) = oz_ponte::timeline_motion::caixas_camadas(&proj, comp, t).into_iter().last().expect("camadas visíveis");
    // perto do canto da barra (o texto, por cima, fica no meio dela)
    let centro = cantos.iter().fold([0.0, 0.0], |a, k| [a[0] + k[0] / 4.0, a[1] + k[1] / 4.0]);
    let c = [cantos[0][0] + (centro[0] - cantos[0][0]) * 0.12, cantos[0][1] + (centro[1] - cantos[0][1]) * 0.5];
    let (mat, _) = alcas::matriz_do_clipe(&app.sessao, tarja.id, app.cursor).unwrap();
    let v = mat.apply(filmcraft_geom::Vec2::new(c[0], c[1]));
    let r = app.visor_tela.unwrap();
    let seq = app.sessao.active_sequence().unwrap();
    let pt = Pos2::new(r.left() + (v.x / f64::from(seq.settings.width)) as f32 * r.width(), r.top() + (v.y / f64::from(seq.settings.height)) as f32 * r.height());
    clicar(&mut h, pt);
    let app = h.state();
    assert!(app.motion.is_some(), "abriu o motion");
    assert_eq!(app.camada_sel, Some(alvo), "com o elemento clicado escolhido");
}

#[test]
fn caneta_desenha_triangulo_no_motion() {
    let mut h = abrir();
    abrir_motion(&mut h);
    h.state_mut().vista = Vista::SoMotion;
    h.run_steps(2);
    esperar_visor(&mut h);
    let n0 = h.state().motion.as_ref().unwrap().faixas.len();
    h.key_press(Key::P);
    h.run_steps(1);
    assert_eq!(h.state().ferramenta, Ferramenta::Caneta);
    let r = h.state().visor_tela.unwrap();
    let pts = [r.center() + egui::vec2(-80.0, 60.0), r.center() + egui::vec2(0.0, -70.0), r.center() + egui::vec2(80.0, 60.0)];
    for p in pts {
        clicar(&mut h, p);
    }
    assert_eq!(h.state().caneta.len(), 3);
    clicar(&mut h, pts[0]);
    let app = h.state();
    let m = app.motion.as_ref().unwrap();
    assert_eq!(m.faixas.len(), n0 + 1, "o desenho virou camada");
    let f = oz_ponte::formas::ler_forma(m.fonte.projeto(), m.fonte.comp(), 0).unwrap();
    assert_eq!(f.tipo, oz_ponte::formas::TipoForma::Desenho);
    assert!(app.caneta.is_empty());
    assert!(app.motion.is_some(), "continua no motion");
}

#[test]
fn arrastar_video_leva_o_audio_ligado_junto_na_previa() {
    let h = abrir();
    let app = h.state();
    let v = app.trilhas.iter().find(|t| t.sigla == "V1").unwrap().clipes[1].clone();
    let junto = app.companheiros(v.id);
    let a = app.trilhas.iter().find(|t| t.sigla == "A1").unwrap().clipes.iter().find(|c| c.inicio == v.inicio).expect("áudio ligado").id;
    assert!(junto.contains(&a), "{junto:?}");
    let musica = app.trilhas.iter().find(|t| t.sigla == "A2").unwrap().clipes[0].id;
    assert!(!junto.contains(&musica), "a música não está ligada ao vídeo");
}

#[test]
fn m_poe_marcador_no_cursor_e_shift_m_vai_ao_proximo() {
    let mut h = abrir();
    h.state_mut().cursor = regua::tick(1.0);
    let antes = edicao::marcadores(&h.state().sessao).len();
    h.key_press(Key::M);
    h.run_steps(2);
    assert_eq!(edicao::marcadores(&h.state().sessao).len(), antes + 1);
    // o M abre a caixinha de nota; fechando, Shift+M volta a navegar
    h.state_mut().marcador_nota = None;
    h.run_steps(1);
    let proximo = edicao::marcadores(&h.state().sessao).into_iter().map(|(t, _)| t).find(|t| *t > h.state().cursor).unwrap();
    h.key_press_modifiers(Modifiers::SHIFT, Key::M);
    h.run_steps(2);
    assert_eq!(h.state().cursor, proximo);
    h.key_press_modifiers(Modifiers::ALT, Key::M);
    h.run_steps(2);
    assert!(h.state().cursor < proximo, "Alt+M volta");
    h.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    h.run_steps(2);
    assert_eq!(edicao::marcadores(&h.state().sessao).len(), antes, "Ctrl+Z tira o marcador");
}

#[test]
fn ia_pelo_site_cola_a_resposta_e_monta_na_timeline() {
    use egui_kittest::kittest::Queryable;
    let mut h = abrir();
    let antes = h.state().trilhas.iter().map(|t| t.clipes.len()).sum::<usize>();
    h.get_by_label("IA").click();
    h.run_steps(3);
    let j = h.state_mut().ia.as_mut().expect("janela da IA aberta");
    j.modo = ModoIa::Site;
    j.roteiro = "Abertura e depois o pôr do sol".into();
    // a resposta do Claude, com texto em volta, como vem do site
    j.resposta = "Aqui está o script:\n```json\n{\"cenas\":[{\"texto\":\"Bem-vindos\",\"midia\":null,\"segundos\":2,\"na_tela\":\"OI\",\"tarja\":null,\"transicao\":null},{\"texto\":\"Olha esse pôr do sol\",\"midia\":\"Ocean_Sunset.mp4\",\"segundos\":3,\"na_tela\":null,\"tarja\":null,\"transicao\":null}],\"legendas\":\"Pop\",\"musica\":null,\"melhorar_voz\":false,\"visual\":null}\n```".into();
    h.run_steps(2);
    h.get_by_label("Montar").click();
    h.run_steps(3);
    let Some(EstadoIa::Feito(r)) = h.state().ia.as_ref().map(|j| &j.estado) else { panic!("não montou") };
    assert_eq!((r.cenas, r.legendas), (2, true));
    let depois = h.state().trilhas.iter().map(|t| t.clipes.len()).sum::<usize>();
    assert!(depois >= antes + 4, "cartão, vídeo + áudio, legenda: {antes} -> {depois}");
    let _ = h.get_by_label("Copiar pedido");
}

#[test]
fn projeto_novo_personalizado_com_tamanho_livre() {
    use egui_kittest::kittest::Queryable;
    let mut h = abrir();
    h.state_mut().tela = Tela::Entrada;
    h.run_steps(2);
    h.get_by_label("Personalizado").click();
    h.run_steps(2);
    h.get_by_label("21:9 · 2560×1080").click();
    h.run_steps(2);
    h.get_by_label("Criar projeto").click();
    h.run_steps(3);
    let q = h.state().sessao.active_sequence().expect("projeto criado");
    assert_eq!((q.settings.width, q.settings.height), (2560, 1080));
}

// ---------------------------------------------------------------------------------------------
// Ajustes do teste do dono (0.1.6): importar só para a Mídia, caixa de seleção, arrastar da
// Mídia para a timeline e configurações do projeto
// ---------------------------------------------------------------------------------------------

/// Um .wav curto (1 s de silêncio) numa pasta temporária só deste teste.
fn wav_de_teste(nome: &str) -> String {
    let pasta = std::env::temp_dir().join(format!("oz-video-teste-{}-{nome}", std::process::id()));
    std::fs::create_dir_all(&pasta).unwrap();
    let arq = pasta.join(format!("{nome}.wav"));
    let (taxa, n) = (48_000u32, 48_000u32);
    let mut b: Vec<u8> = Vec::new();
    b.extend(b"RIFF");
    b.extend((36 + n * 2).to_le_bytes());
    b.extend(b"WAVEfmt ");
    b.extend(16u32.to_le_bytes());
    b.extend(1u16.to_le_bytes());
    b.extend(1u16.to_le_bytes());
    b.extend(taxa.to_le_bytes());
    b.extend((taxa * 2).to_le_bytes());
    b.extend(2u16.to_le_bytes());
    b.extend(16u16.to_le_bytes());
    b.extend(b"data");
    b.extend((n * 2).to_le_bytes());
    b.extend(std::iter::repeat_n(0u8, (n * 2) as usize));
    std::fs::write(&arq, b).unwrap();
    arq.to_string_lossy().to_string()
}

fn n_clipes(h: &Harness<'_, OzVideo>) -> usize {
    h.state().trilhas.iter().map(|t| t.clipes.len()).sum()
}

fn n_midias(h: &Harness<'_, OzVideo>) -> usize {
    h.state().sessao.project.items.values().filter(|i| matches!(i.kind, filmcraft_project::ItemKind::Media(_))).count()
}

/// BUG-0006: importar jogava tudo na timeline.
#[test]
fn importar_so_poe_no_painel_midia() {
    let mut h = abrir();
    let (clipes, midias) = (n_clipes(&h), n_midias(&h));
    let wav = wav_de_teste("importar");
    h.state_mut().importar_arquivos(vec![wav]);
    h.run_steps(2);
    assert_eq!(n_clipes(&h), clipes, "importar não põe nada na timeline");
    assert_eq!(n_midias(&h), midias + 1, "o arquivo entra no painel Mídia");
    assert!(h.state().aba_esquerda == AbaEsquerda::Midia, "o painel Mídia aparece");
}

/// Um ponto vazio (sem clipe) na linha da trilha `sigla`.
fn vazio_na_trilha(h: &Harness<'_, OzVideo>, sigla: &str) -> Option<Pos2> {
    let app = h.state();
    let (_, linha) = app.linhas_tela.iter().find(|(s, _)| s == sigla)?;
    let mut x = linha.left() + 4.0;
    while x < linha.right() - 4.0 {
        let pt = Pos2::new(x, linha.center().y);
        if app.clipe_em(pt, &app.linhas_tela).is_none() {
            return Some(pt);
        }
        x += 6.0;
    }
    None
}

/// Caixa da V3 (num vazio) até o meio do clipe da V2, descendo até a V1.
fn caixa_v3_ate_v1(h: &mut Harness<'_, OzVideo>) {
    let (_, r) = clipe_v2(h);
    let de = vazio_na_trilha(h, "V3").expect("um vazio na V3");
    let v1 = h.state().linhas_tela.iter().find(|(s, _)| s == "V1").unwrap().1;
    arrastar(h, de, Pos2::new(r.center().x, v1.center().y));
}

/// BUG-0007: arrastar no vazio das trilhas não fazia caixa de seleção (movia o cursor).
#[test]
fn caixa_de_selecao_escolhe_varios_e_delete_apaga_todos() {
    let mut h = abrir();
    let (c, _) = clipe_v2(&h);
    let cursor = h.state().cursor;
    caixa_v3_ate_v1(&mut h);
    assert_eq!(h.state().cursor, cursor, "a caixa não arrasta o cursor");
    let esc = h.state().escolhidos();
    assert!(esc.contains(&c.id), "o clipe da V2 que a caixa encostou fica escolhido: {esc:?}");
    assert!(esc.len() >= 2, "a caixa pega vários clipes: {esc:?}");
    h.key_press(Key::Delete);
    h.run_steps(2);
    for id in esc {
        assert!(achar(&h, id).is_none(), "Delete apaga todos os escolhidos");
    }
}

#[test]
fn clicar_no_vazio_limpa_e_ctrl_clique_soma() {
    let mut h = abrir();
    let (c, r) = clipe_v2(&h);
    clicar(&mut h, r.center());
    assert_eq!(h.state().escolhidos(), vec![c.id]);
    let outro = h.state().trilhas.iter().find(|t| t.sigla == "V1").unwrap().clipes[0].clone();
    let v1 = h.state().linhas_tela.iter().find(|(s, _)| s == "V1").unwrap().1;
    let (xi, xf) = (h.state().regua.x(outro.inicio), h.state().regua.x(outro.fim));
    let pt = Pos2::new((xi + xf) / 2.0, v1.center().y);
    h.event(egui::Event::ModifiersChanged(Modifiers::COMMAND));
    clicar(&mut h, pt);
    h.event(egui::Event::ModifiersChanged(Modifiers::NONE));
    let esc = h.state().escolhidos();
    assert!(esc.contains(&c.id) && esc.contains(&outro.id), "Ctrl + clique soma: {esc:?}");
    let vazio = vazio_na_trilha(&h, "V3").unwrap();
    clicar(&mut h, vazio);
    assert!(h.state().escolhidos().is_empty(), "clicar no vazio limpa a seleção");
}

#[test]
fn arrastar_um_da_selecao_move_todos() {
    let mut h = abrir();
    let (c, r) = clipe_v2(&h);
    caixa_v3_ate_v1(&mut h);
    let esc = h.state().escolhidos();
    assert!(esc.len() >= 2);
    let antes: Vec<(ClipId, Tick)> = esc.iter().filter_map(|id| achar(&h, *id).map(|x| (*id, x.inicio))).collect();
    let dx = 1.3 * h.state().regua.px_por_seg;
    arrastar(&mut h, r.center(), r.center() + egui::vec2(dx, 0.0));
    let andou_c = achar(&h, c.id).unwrap().inicio.0 - c.inicio.0;
    assert!(andou_c > 0, "o clipe pego anda");
    for (id, t0) in antes {
        assert_eq!(achar(&h, id).unwrap().inicio.0 - t0.0, andou_c, "todos andam o mesmo tanto");
    }
}

#[test]
fn arrastar_cartao_da_midia_para_a_timeline() {
    let mut h = abrir_alto();
    let wav = wav_de_teste("arrastar");
    h.state_mut().importar_arquivos(vec![wav]);
    h.run_steps(3);
    let antes = n_clipes(&h);
    let alvo = h.state().linhas_tela.iter().find(|(s, _)| s.starts_with('A')).unwrap().1;
    let de = h.get_by_label("arrastar.wav").rect().center();
    let para = alvo.center();
    h.hover_at(de);
    h.run_steps(1);
    h.drag_at(de);
    h.run_steps(1);
    for i in 1..=8 {
        h.hover_at(de + (para - de) * (i as f32 / 8.0));
        h.run_steps(1);
    }
    let fantasma = h.state().soltar.fantasma.clone();
    assert!(fantasma.as_ref().is_some_and(|f| f.2.starts_with('A')), "o fantasma aparece numa trilha de áudio: {fantasma:?}");
    h.drop_at(para);
    h.run_steps(2);
    assert_eq!(n_clipes(&h), antes + 1, "soltar põe o clipe na timeline");
    let novo = h.state().selecionado.and_then(|id| achar(&h, id)).expect("o clipe novo fica escolhido");
    assert_eq!(novo.inicio, fantasma.unwrap().0, "entra no tempo do fantasma");
}

#[test]
fn pilula_abre_configuracoes_e_aplicar_muda_o_quadro() {
    let mut h = abrir();
    let q = h.state().sessao.active_sequence().unwrap().settings.clone();
    let pilula = h.get_by_label_contains("FPS").rect().center();
    clicar(&mut h, pilula);
    assert!(h.state().config_proj.is_some(), "clicar na pílula abre as configurações");
    h.get_by_label("9:16").click();
    h.run_steps(2);
    h.get_by_label("30").click();
    h.run_steps(2);
    assert_eq!(h.state().config_proj.as_ref().map(|r| r.fps), Some(30.0), "o 30 fica escolhido");
    h.get_by_label("Aplicar").click();
    h.run_steps(3);
    let n = h.state().sessao.active_sequence().unwrap().settings.clone();
    let base = q.width.min(q.height);
    assert_eq!((n.width, n.height), config_projeto::tamanho((9, 16), base));
    assert!((h.state().fps - 30.0).abs() < 0.01, "o FPS muda: {}", h.state().fps);
    h.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    h.run_steps(2);
    let d = h.state().sessao.active_sequence().unwrap().settings.clone();
    assert_eq!((d.width, d.height), (q.width, q.height), "Ctrl+Z volta");
}

#[test]
fn barra_horizontal_rola_o_tempo_com_zoom() {
    let mut h = abrir();
    // zoom de perto: o vídeo não cabe mais
    h.state_mut().regua.px_por_seg *= 6.0;
    h.state_mut().regua.inicio_seg = 0.0;
    h.run_steps(2);
    let barra = h.state().tela_rolagem[0];
    assert!(barra.width() > 50.0);
    let de = Pos2::new(barra.left() + 8.0, barra.center().y);
    arrastar(&mut h, de, de + egui::vec2(120.0, 0.0));
    assert!(h.state().regua.inicio_seg > 0.5, "arrastar a barra anda no tempo: {}", h.state().regua.inicio_seg);
}

#[test]
fn barra_vertical_rola_as_trilhas_quando_nao_cabem() {
    let mut h = abrir();
    h.state_mut().altura_trilha = 110.0;
    h.run_steps(2);
    let (total, visivel) = h.state().trilhas_altura;
    assert!(total > visivel, "com trilhas altas não cabe tudo");
    let barra = h.state().tela_rolagem[1];
    let de = Pos2::new(barra.center().x, barra.top() + 6.0);
    arrastar(&mut h, de, de + egui::vec2(0.0, 60.0));
    assert!(h.state().rolagem_trilhas > 10.0, "arrastar a barra rola as trilhas: {}", h.state().rolagem_trilhas);
}

#[test]
fn divisoria_dos_nomes_muda_a_largura_com_limites() {
    let mut h = abrir();
    let x = h.state().tela_rolagem[2].left();
    let y = h.state().tela_rolagem[2].center().y;
    let antes = h.state().largura_cabeca;
    arrastar(&mut h, Pos2::new(x, y), Pos2::new(x + 80.0, y));
    let depois = h.state().largura_cabeca;
    assert!((depois - antes - 80.0).abs() < 4.0, "a coluna cresce o que o mouse andou: {antes} -> {depois}");
    let x = h.state().tela_rolagem[2].left();
    arrastar(&mut h, Pos2::new(x, y), Pos2::new(x - 400.0, y));
    assert_eq!(h.state().largura_cabeca, rolagem_timeline::CABECA_MIN, "não passa do mínimo");
}

/// BUG-0008: o gesto de um mouse de verdade (um evento por quadro, passos pequenos, saindo da
/// aba Mídia até a aba da Timeline).
#[test]
fn arrastar_cartao_com_gesto_de_mouse_real() {
    use egui::{Event, PointerButton};
    let mut h = abrir_alto();
    // muitos arquivos: a grade passa da altura e o painel passa a rolar (como no projeto do dono)
    let mut arquivos = vec![wav_de_teste("gesto")];
    for i in 0..30 {
        arquivos.push(wav_de_teste(&format!("enche{i}")));
    }
    h.state_mut().importar_arquivos(arquivos);
    h.run_steps(3);
    let antes = n_clipes(&h);
    let alvo = h.state().linhas_tela.iter().find(|(s, _)| s.starts_with('A')).unwrap().1;
    let de = h.get_by_label("gesto.wav").rect().center();
    let para = alvo.center();
    // o relógio anda como numa tela de verdade (60 quadros por segundo): o kittest deixa o tempo
    // parado, e aí a dica (tooltip) do cartão nunca aparece
    let mut t = 10.0_f64;
    let mut quadro = |h: &mut Harness<'_, OzVideo>, e: Option<Event>| {
        t += 1.0 / 60.0;
        h.input_mut().time = Some(t);
        if let Some(e) = e {
            h.event(e);
        }
        h.run_steps(1);
    };
    quadro(&mut h, Some(Event::PointerMoved(de)));
    // parado em cima do cartão um instante (a dica aparece), como a pessoa faz antes de pegar
    for _ in 0..60 {
        quadro(&mut h, None);
    }
    quadro(&mut h, Some(Event::PointerButton { pos: de, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE }));
    let passos = ((para - de).length() / 4.0).ceil() as usize;
    let mut viu_fantasma = false;
    for i in 1..=passos {
        quadro(&mut h, Some(Event::PointerMoved(de + (para - de) * (i as f32 / passos as f32))));
        viu_fantasma |= h.state().soltar.fantasma.is_some();
    }
    assert!(viu_fantasma, "o fantasma aparece na timeline durante o arraste");
    h.event(Event::PointerButton { pos: para, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE });
    h.run_steps(2);
    assert_eq!(n_clipes(&h), antes + 1, "soltar põe o clipe na timeline");
}

/// BUG-0008: mouse de verdade chega em lotes: o aperto e os primeiros movimentos no mesmo quadro.
#[test]
fn arrastar_cartao_com_aperto_e_movimento_no_mesmo_quadro() {
    use egui::{Event, PointerButton};
    let mut h = abrir_alto();
    h.state_mut().importar_arquivos(vec![wav_de_teste("lote")]);
    h.run_steps(3);
    let antes = n_clipes(&h);
    let para = h.state().linhas_tela.iter().find(|(s, _)| s.starts_with('A')).unwrap().1.center();
    let de = h.get_by_label("lote.wav").rect().center();
    h.event(Event::PointerMoved(de));
    h.run_steps(1);
    h.event(Event::PointerButton { pos: de, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE });
    for i in 1..=3 {
        h.event(Event::PointerMoved(de + egui::vec2(12.0 * i as f32, 8.0 * i as f32)));
    }
    h.run_steps(1);
    let passos = 40;
    let ini = de + egui::vec2(36.0, 24.0);
    for i in 1..=passos {
        h.event(Event::PointerMoved(ini + (para - ini) * (i as f32 / passos as f32)));
        h.run_steps(1);
    }
    h.event(Event::PointerButton { pos: para, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE });
    h.run_steps(2);
    assert_eq!(n_clipes(&h), antes + 1, "soltar põe o clipe na timeline");
}

/// BUG-0009: zoom para perto e para longe várias vezes (Ctrl + roda no meio da timeline) fazia o
/// 00:00 andar para o meio da tela.
#[test]
fn zoom_vai_e_volta_e_o_comeco_fica_na_esquerda() {
    let mut h = abrir();
    let (_, r) = clipe_v2(&h);
    let x0 = h.state().regua.x0;
    let meio = Pos2::new(x0 + 600.0, r.center().y);
    h.hover_at(meio);
    h.run_steps(1);
    for _ in 0..6 {
        h.event(egui::Event::Zoom(1.5));
        h.run_steps(1);
        assert!(h.state().regua.inicio_seg >= 0.0);
        h.event(egui::Event::Zoom(1.0 / 1.5));
        h.event(egui::Event::Zoom(1.0 / 1.5));
        h.run_steps(2);
        assert!(h.state().regua.inicio_seg >= 0.0, "nunca antes do 00:00: {}", h.state().regua.inicio_seg);
    }
    // afastar até caber o vídeo inteiro: o 00:00 encosta na esquerda da área dos clipes
    for _ in 0..10 {
        h.event(egui::Event::Zoom(0.6));
        h.run_steps(1);
    }
    let app = h.state();
    assert!((app.regua.x(Tick::ZERO) - app.regua.x0).abs() < 0.5, "00:00 em {} e a área começa em {}", app.regua.x(Tick::ZERO), app.regua.x0);
}

#[test]
fn midia_icones_lista_grade_e_zoom_dos_cartoes() {
    let mut h = abrir();
    h.state_mut().importar_arquivos(vec![wav_de_teste("zoom1"), wav_de_teste("zoom2"), wav_de_teste("zoom3")]);
    h.run_steps(3);
    h.get_by_label("Lista").click();
    h.run_steps(2);
    assert!(h.state().midia_ui.em_lista, "o ícone de lista troca para lista");
    h.get_by_label("Grade").click();
    h.run_steps(2);
    assert!(!h.state().midia_ui.em_lista);
    let a = h.get_by_label("zoom1.wav").rect();
    // Ctrl + roda sobre a grade: cartões grandes, um por linha
    h.hover_at(a.center());
    h.run_steps(1);
    for _ in 0..8 {
        h.event(egui::Event::Zoom(1.5));
        h.run_steps(1);
    }
    let a = h.get_by_label("zoom1.wav").rect();
    let b = h.get_by_label("zoom2.wav").rect();
    assert!(b.top() > a.bottom() - 1.0, "zoom de perto: uma coluna");
    h.hover_at(a.center());
    for _ in 0..12 {
        h.event(egui::Event::Zoom(0.6));
        h.run_steps(1);
    }
    let tops: Vec<f32> = ["zoom1.wav", "zoom2.wav", "zoom3.wav"].iter().map(|n| h.get_by_label(n).rect().top()).collect();
    assert!((tops[0] - tops[1]).abs() < 1.0 || (tops[1] - tops[2]).abs() < 1.0, "zoom de longe: vários por linha {tops:?}");
}

/// BUG-0011: no Windows o Ctrl+C / Ctrl+V chegam como `Event::Copy` e `Event::Paste` (não como
/// teclas); a timeline só olhava as teclas.
#[test]
fn copiar_e_colar_na_timeline_com_os_eventos_do_windows() {
    let mut h = abrir();
    let (c, r) = clipe_v2(&h);
    clicar(&mut h, r.center());
    let antes = n_clipes(&h);
    h.event(egui::Event::Copy);
    h.run_steps(2);
    let fim = h.state().duracao;
    h.state_mut().cursor = fim;
    h.event(egui::Event::Paste("qualquer texto".into()));
    h.run_steps(2);
    assert!(n_clipes(&h) > antes, "colou um clipe novo");
    let novo = h.state().selecionado.and_then(|id| achar(&h, id)).expect("o colado fica escolhido");
    assert_ne!(novo.id, c.id);
    assert_eq!(novo.inicio, fim, "cola no cursor");
}

#[test]
fn copiar_e_colar_camadas_no_motion() {
    let mut h = abrir();
    let motion = h.state().trilhas.iter().flat_map(|t| &t.clipes).find(|c| c.tipo == Tipo::Motion).unwrap().clone();
    h.state_mut().cursor = Tick((motion.inicio.0 + motion.fim.0) / 2);
    h.state_mut().abrir_motion(motion.id);
    h.run_steps(3);
    let n = h.state().motion.as_ref().unwrap().faixas.len();
    h.state_mut().selecionar_camada(0, selecao_motion::ModoSel::Unico);
    h.event(egui::Event::Copy);
    h.run_steps(2);
    h.event(egui::Event::Paste("x".into()));
    h.run_steps(3);
    assert_eq!(h.state().motion.as_ref().unwrap().faixas.len(), n + 1, "colou a camada no motion");
    assert_eq!(h.state().selecao(), vec![0], "a colada fica escolhida (no topo)");
    h.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    h.run_steps(3);
    assert_eq!(h.state().motion.as_ref().unwrap().faixas.len(), n, "Ctrl+Z tira");
    // recortar
    h.state_mut().selecionar_camada(0, selecao_motion::ModoSel::Unico);
    h.event(egui::Event::Cut);
    h.run_steps(3);
    assert_eq!(h.state().motion.as_ref().unwrap().faixas.len(), n - 1, "recortar tira");
    h.event(egui::Event::Paste("x".into()));
    h.run_steps(3);
    assert_eq!(h.state().motion.as_ref().unwrap().faixas.len(), n, "e colar põe de volta");
}

/// Nível rápido de um preset com dois textos e formas (Fita): mostra os outros textos e as cores.
#[test]
fn nivel_rapido_mostra_outros_textos_e_cores_das_formas() {
    let mut h = abrir();
    let bytes = crate::presets_motion::presets().into_iter().find(|(n, _)| *n == "Fita").unwrap().1;
    let pasta = std::env::temp_dir().join(format!("oz-video-teste-{}-fita", std::process::id()));
    std::fs::create_dir_all(&pasta).unwrap();
    let arq = pasta.join("Fita.ozmotion");
    std::fs::write(&arq, bytes).unwrap();
    let fim = h.state().duracao;
    let r = h.state_mut().sessao.execute("graphics.newFromFile", json!({"path": arq.to_string_lossy(), "time": fim.0})).unwrap();
    let id = ClipId(r["clip"].as_u64().unwrap());
    h.state_mut().recarregar();
    h.state_mut().cursor = Tick(fim.0 + regua::tick(1.0).0);
    h.state_mut().selecionar(id);
    h.run_steps(4);
    let _ = h.get_by_label("OUTROS TEXTOS");
    let _ = h.get_by_label("CORES DAS FORMAS");
}

/// Seletor de cor: abrir a cor do texto, digitar um HEXA e Enter muda a cor; Ctrl+Z volta.
#[test]
fn hex_no_seletor_da_cor_do_texto_muda_e_ctrl_z_volta() {
    use egui_kittest::kittest::Queryable;
    let mut h = Harness::builder().with_size(egui::vec2(1440.0, 1600.0)).build_eframe(|cc| OzVideo::new(cc));
    h.run_steps(4);
    esperar_visor(&mut h);
    h.key_press(Key::T);
    h.run_steps(4);
    h.state_mut().focar_texto = false;
    h.run_steps(1);
    let antes = texto_aberto(&h).0.cor;
    // o chip "Texto" do inspetor (o último com esse nome: o primeiro é a ferramenta do trilho)
    let chip = h.get_all_by_label("Texto").last().expect("chip Texto").rect().center();
    clicar(&mut h, chip);
    h.run_steps(2);
    h.get_by_label("Hex").click();
    h.run_steps(2);
    h.event(egui::Event::Text("#FF8800".into()));
    h.run_steps(1);
    h.key_press(Key::Enter);
    h.run_steps(3);
    let depois = texto_aberto(&h).0.cor;
    assert_eq!(seletor_cor::escrever_hex(depois, false), "#FF8800", "a cor do texto virou a do HEXA");
    assert_ne!(depois, antes);
    h.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    h.run_steps(3);
    assert_eq!(texto_aberto(&h).0.cor, antes, "um Ctrl+Z volta a cor de antes");
}

#[test]
fn botao_direito_no_clipe_abre_menu_e_duplica_e_cola_a_cor() {
    use egui::{Event, Modifiers, PointerButton};
    let mut h = abrir();
    let c = h.state().trilhas.iter().flat_map(|t| &t.clipes).find(|c| c.tipo == Tipo::Video).unwrap().clone();
    let linha = h.state().linhas_tela.iter().find(|(s, _)| *s == h.state().trilhas.iter().find(|t| t.clipes.iter().any(|x| x.id == c.id)).unwrap().sigla).unwrap().1;
    let x = (h.state().regua.x(c.inicio) + h.state().regua.x(c.fim)) / 2.0;
    let pos = egui::pos2(x, linha.center().y);
    let antes = n_clipes(&h);
    h.hover_at(pos);
    h.run_steps(1);
    h.event(Event::PointerButton { pos, button: PointerButton::Secondary, pressed: true, modifiers: Modifiers::NONE });
    h.event(Event::PointerButton { pos, button: PointerButton::Secondary, pressed: false, modifiers: Modifiers::NONE });
    h.run_steps(2);
    h.get_by_label("Duplicar").click();
    h.run_steps(3);
    assert_eq!(n_clipes(&h), antes + 1, "o menu duplica o clipe");
    // copiar a cor de um clipe e colar no outro
    let videos: Vec<ClipId> = h.state().trilhas.iter().flat_map(|t| &t.clipes).filter(|c| c.tipo == Tipo::Video).map(|c| c.id).collect();
    let mut g = crate::cor::ler(&h.state().sessao, videos[0]);
    g.basico[0] = 1.5;
    crate::cor::escrever(&mut h.state_mut().sessao, videos[0], &g, true).unwrap();
    h.state_mut().copiar_cor(videos[0]);
    h.state_mut().colar_cor(&[videos[1]]);
    assert_eq!(crate::cor::ler(&h.state().sessao, videos[1]).basico[0], 1.5);
    h.state_mut().cor_em_todos(videos[0]);
    for v in &videos {
        assert_eq!(crate::cor::ler(&h.state().sessao, *v).basico[0], 1.5, "a cor vai para todos os vídeos");
    }
}

#[test]
fn copiar_e_colar_efeitos_leva_cor_e_opacidade() {
    let mut h = abrir();
    let videos: Vec<ClipId> = h.state().trilhas.iter().flat_map(|t| &t.clipes).filter(|c| c.tipo == Tipo::Video).map(|c| c.id).collect();
    let (a, b) = (videos[0], videos[1]);
    let mut g = crate::cor::ler(&h.state().sessao, a);
    g.basico[1] = 33.0;
    crate::cor::escrever(&mut h.state_mut().sessao, a, &g, true).unwrap();
    let t = h.state().clipe(a).unwrap().inicio;
    crate::propriedades_clipe::escrever(&mut h.state_mut().sessao, a, oz_ponte::propriedades::Prop::Opacidade, t, oz_ponte::propriedades::Valor::Um(40.0), true).unwrap();
    crate::edicao::copiar(&mut h.state_mut().sessao, &[a]).unwrap();
    crate::edicao::colar_efeitos(&mut h.state_mut().sessao, &[b]).unwrap();
    assert_eq!(crate::cor::ler(&h.state().sessao, b).basico[1], 33.0, "a cor vai junto");
    let tb = h.state().clipe(b).unwrap().inicio;
    let op = crate::propriedades_clipe::ler(&h.state().sessao, b, oz_ponte::propriedades::Prop::Opacidade, tb);
    assert!(format!("{op:?}").contains("40"), "a opacidade vai junto: {op:?}");
}

#[test]
fn botoes_da_trilha_silenciam_ocultam_e_travam() {
    let mut h = abrir();
    h.get_by_label("Silenciar a trilha A1").click();
    h.run_steps(2);
    assert!(h.state().sessao.active_sequence().unwrap().audio_tracks[0].muted);
    h.get_by_label("Ocultar a trilha V1").click();
    h.run_steps(2);
    assert!(!h.state().sessao.active_sequence().unwrap().video_tracks[0].enabled);
    h.get_by_label("Travar a trilha (nada nela se mexe) V1").click();
    h.run_steps(2);
    assert!(h.state().sessao.active_sequence().unwrap().video_tracks[0].locked);
    h.state_mut().desfazer();
    h.run_steps(2);
    assert!(!h.state().sessao.active_sequence().unwrap().video_tracks[0].locked, "Ctrl+Z destrava");
}

#[test]
fn dentro_do_motion_puxar_o_fim_aumenta_a_duracao() {
    let mut h = abrir();
    let m = h.state().trilhas.iter().flat_map(|t| &t.clipes).find(|c| c.tipo == Tipo::Motion).unwrap().clone();
    h.state_mut().abrir_motion(m.id);
    h.run_steps(3);
    let r = h.get_by_label("Fim do motion").rect();
    let dx = h.state().regua.px_por_seg * 1.0;
    arrastar(&mut h, r.center(), r.center() + egui::vec2(dx, 0.0));
    h.run_steps(3);
    let depois = achar(&h, m.id).unwrap();
    let antes = m.fim.0 - m.inicio.0;
    assert!(depois.fim.0 - depois.inicio.0 > antes + regua::tick(0.5).0, "o motion ficou mais longo");
    assert!(h.state().motion.is_some(), "continua dentro do motion");
}

#[test]
fn encoder_pela_tela_inicial_converte_imagem() {
    let Some(ff) = crate::encoder::achar_ffmpeg() else { return };
    let dir = std::env::temp_dir().join(format!("oz-enc-tela-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let png = dir.join("quadrado.png");
    assert!(std::process::Command::new(&ff).args(["-hide_banner", "-loglevel", "error", "-y", "-f", "lavfi", "-i", "color=c=blue:s=32x32:d=1", "-frames:v", "1"]).arg(&png).status().unwrap().success());
    let mut h = Harness::builder().with_size(egui::vec2(1440.0, 900.0)).build_eframe(|cc| OzVideo::new(cc));
    h.run_steps(2);
    h.state_mut().tela = Tela::Entrada;
    h.run_steps(2);
    h.get_by_label("Converter mídia").click();
    h.run_steps(2);
    assert!(h.state().tela == Tela::Encoder);
    h.state_mut().encoder_adicionar_teste(vec![png.clone()]);
    h.run_steps(2);
    h.get_all_by_label("WEBP").next().unwrap().click();
    h.run_steps(1);
    h.get_by_label("Converter 1 arquivo").click();
    for _ in 0..100 {
        h.run_steps(1);
        std::thread::sleep(std::time::Duration::from_millis(30));
        if !h.state().encoder.fila.ocupada() && h.state().encoder.fila.copia().iter().all(|t| matches!(t.estado, crate::encoder::Estado::Pronto(_))) {
            break;
        }
    }
    assert!(dir.join("quadrado.webp").is_file(), "{:?}", h.state().encoder.fila.copia());
}

#[test]
fn midia_importada_vai_para_a_pasta_do_projeto() {
    let mut h = abrir();
    let dir = std::env::temp_dir().join(format!("oz-proj-midia-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let proj = dir.join("Projeto.ozvideo");
    assert!(h.state_mut().salvar_em_teste(&proj));
    let wav = wav_de_teste("vai_para_pasta");
    h.state_mut().importar_arquivos(vec![wav.clone()]);
    for _ in 0..60 {
        h.run_steps(1);
        std::thread::sleep(std::time::Duration::from_millis(20));
        if h.state().organizador.faltam == 0 {
            break;
        }
    }
    h.run_steps(2);
    let pasta = dir.join("Projeto").join("Mídia").join("Áudios");
    let caminhos: Vec<String> = h.state().sessao.project.items.values().filter_map(|i| match &i.kind {
        filmcraft_project::ItemKind::Media(m) => match &m.media {
            filmcraft_project::MediaRef::File { path } => Some(path.clone()),
            _ => None,
        },
        _ => None,
    }).collect();
    let nome = std::path::Path::new(&wav).file_name().unwrap().to_string_lossy().to_string();
    assert!(pasta.join(&nome).is_file(), "copiado para a pasta do projeto");
    assert!(caminhos.iter().any(|p| std::path::Path::new(p) == pasta.join(&nome)), "a timeline usa a cópia: {caminhos:?}");
}

#[test]
fn janela_script_executa_o_colado() {
    let mut h = abrir();
    let antes = h.state().sessao.active_sequence().unwrap().markers.len();
    h.state_mut().abrir_script();
    h.state_mut().script.colado = "```json\n{\"resumo\":\"Marcar\",\"passos\":[{\"cmd\":\"markers.add\",\"params\":{\"target\":\"program\",\"time\":0},\"nota\":\"Marcador no começo\"}]}\n```".into();
    h.run_steps(2);
    h.get_by_label("Executar 1 passo").click();
    h.run_steps(2);
    assert_eq!(h.state().sessao.active_sequence().unwrap().markers.len(), antes + 1);
}

#[test]
fn f9_suaviza_e_u_abre_as_animadas_no_motion() {
    let mut h = abrir();
    let m = h.state().trilhas.iter().flat_map(|t| &t.clipes).find(|c| c.tipo == Tipo::Motion).unwrap().clone();
    h.state_mut().abrir_motion(m.id);
    h.run_steps(3);
    h.key_press(egui::Key::U);
    h.run_steps(2);
    let abertas: Vec<usize> = h.ctx.data(|d| d.get_temp::<Vec<usize>>(egui::Id::new("camadas-abertas-timeline"))).unwrap_or_default();
    assert!(!abertas.is_empty(), "U abre as camadas com animação");
    h.key_press(egui::Key::U);
    h.run_steps(2);
    let abertas: Vec<usize> = h.ctx.data(|d| d.get_temp::<Vec<usize>>(egui::Id::new("camadas-abertas-timeline"))).unwrap_or_default();
    assert!(abertas.is_empty(), "U de novo fecha");
    // F9 num keyframe escolhido vira um passo do desfazer
    let (i, k) = {
        let mm = h.state().motion.as_ref().unwrap();
        let i = mm.faixas.iter().position(|f| !f.keyframes.is_empty()).unwrap();
        (i, mm.faixas[i].keyframes[0])
    };
    h.state_mut().keys_sel = vec![(i, k)];
    let antes = h.state().desfazer_motion.len();
    h.key_press(egui::Key::F9);
    h.run_steps(2);
    assert!(h.state().desfazer_motion.len() > antes, "F9 suavizou");
}
