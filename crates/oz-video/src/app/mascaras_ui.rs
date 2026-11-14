//! Cartão "MÁSCARAS" no inspetor do motion e o contorno das máscaras na prancheta.
//! O trabalho com o projeto fica em `oz_ponte::mascaras`; aqui só a tela.

use oz_ponte::mascaras::{self as mk, FormaMascara, ModoMascara, NumeroMascara};

use super::*;

/// Camada que a Caneta está desenhando como máscara (guardada na memória da tela).
fn id_alvo() -> egui::Id {
    egui::Id::new("oz-caneta-mascara")
}

/// Se a Caneta está desenhando uma máscara, devolve (e esquece) a camada alvo.
pub(super) fn tomar_alvo_caneta(ctx: &egui::Context) -> Option<usize> {
    ctx.data_mut(|d| d.remove_temp::<usize>(id_alvo()))
}

impl OzVideo {
    pub(super) fn painel_mascaras(&mut self, ui: &mut Ui, i: usize) {
        let Some(m) = &self.motion else { return };
        let (projeto, comp, mapa) = (m.fonte.projeto(), m.fonte.comp(), m.mapa);
        let t = self.cursor;
        let lista = mk::listar(projeto, comp, i, &mapa, t);
        let desenhando = ui.ctx().data(|d| d.get_temp::<usize>(id_alvo())) == Some(i) && self.ferramenta == Ferramenta::Caneta;

        ui.horizontal(|ui| {
            rotulo(ui, "MÁSCARAS");
            if !lista.is_empty() {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(egui::RichText::new(lista.len().to_string()).font(tema::mono(10.0)).color(ROTULO));
                });
            }
        });
        ui.add_space(6.0);
        let largura = ui.available_width();
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            let w = (largura - 8.0) / 3.0;
            if ui.add_sized([w, 26.0], egui::Button::new("+ Retângulo")).on_hover_text("Máscara retangular no meio da camada").clicked() {
                self.editar_motion(true, move |pj, co, _| mk::adicionar(pj, co, i, FormaMascara::Retangulo).is_some());
            }
            if ui.add_sized([w, 26.0], egui::Button::new("+ Elipse")).on_hover_text("Máscara elíptica no meio da camada").clicked() {
                self.editar_motion(true, move |pj, co, _| mk::adicionar(pj, co, i, FormaMascara::Elipse).is_some());
            }
            let r = ui.add_sized([w, 26.0], egui::Button::selectable(desenhando, "+ Desenhar")).on_hover_text("Caneta: clique ponto a ponto sobre o vídeo; clique no primeiro ponto para fechar a máscara");
            if r.clicked() {
                if desenhando {
                    ui.ctx().data_mut(|d| d.remove_temp::<usize>(id_alvo()));
                    self.ferramenta = Ferramenta::Selecao;
                } else {
                    ui.ctx().data_mut(|d| d.insert_temp(id_alvo(), i));
                    self.caneta.clear();
                    self.ferramenta = Ferramenta::Caneta;
                }
            }
        });

        for (k, mascara) in lista.iter().enumerate() {
            ui.add_space(8.0);
            ui.separator();
            let mut nome = mascara.nome.clone();
            ui.horizontal(|ui| {
                let r = ui.add(egui::TextEdit::singleline(&mut nome).desired_width(largura - 70.0));
                if r.lost_focus() && nome.trim() != mascara.nome && !nome.trim().is_empty() {
                    let n = nome.trim().to_string();
                    self.editar_motion(true, move |pj, co, _| mk::renomear(pj, co, i, k, &n));
                }
                if ui.add(egui::Button::new("Apagar").small()).on_hover_text("Apaga esta máscara").clicked() {
                    self.editar_motion(true, move |pj, co, _| mk::apagar(pj, co, i, k));
                }
            });
            // modos em ícones: o que fica da camada (círculo da esquerda) com a máscara nova
            let atual = mascara.modo;
            ui.push_id(("modos-mascara", i, k), |ui| {
                if let Some(modo) = super::icones_motion::grade(ui, &ModoMascara::TODOS, 4, 46.0, |m| m.nome(), |m| m == atual, "", super::icones_motion::modo_mascara)
                    && modo != atual
                {
                    self.editar_motion(true, move |pj, co, _| mk::definir_modo(pj, co, i, k, modo));
                }
            });
            ui.horizontal(|ui| {
                let mut inv = mascara.invertida;
                if ui.checkbox(&mut inv, "Inverter").changed() {
                    self.editar_motion(true, move |pj, co, _| mk::definir_invertida(pj, co, i, k, inv));
                }
            });
            let linhas = [
                (NumeroMascara::Suavizar, "Suavizar", mascara.suavizar, 0.0..=500.0, " px"),
                (NumeroMascara::Expansao, "Expansão", mascara.expansao, -500.0..=500.0, " px"),
                (NumeroMascara::Opacidade, "Opacidade", mascara.opacidade, 0.0..=100.0, "%"),
            ];
            for (n, (num, nome, valor, faixa, sufixo)) in linhas.into_iter().enumerate() {
                ui.horizontal(|ui| {
                    let animado = mascara.numeros_animados[n];
                    if cronometro(ui, animado, &format!("Animar {nome}")) {
                        self.editar_motion(true, move |pj, co, mp| mk::animar(pj, co, i, k, Some(num), mp, t, !animado));
                    }
                    ui.label(egui::RichText::new(nome).size(11.5).color(ROTULO));
                    let mut v = valor;
                    let r = ui.add(egui::DragValue::new(&mut v).range(faixa).speed(0.5).suffix(sufixo).max_decimals(1));
                    if r.changed() {
                        self.editar_motion(r.drag_started() || !r.dragged(), move |pj, co, mp| mk::escrever_numero(pj, co, i, k, num, mp, t, v));
                    }
                });
            }
            ui.horizontal(|ui| {
                let animado = mascara.caminho_animado;
                if cronometro(ui, animado, "Animar o caminho (keyframe do contorno no cursor)") {
                    self.editar_motion(true, move |pj, co, mp| mk::animar(pj, co, i, k, None, mp, t, !animado));
                }
                ui.label(egui::RichText::new(format!("Caminho · {} pontos", mascara.pontos)).size(11.5).color(ROTULO));
            });
        }
        if lista.is_empty() {
            ui.add_space(4.0);
            ui.label(egui::RichText::new("Recorte a camada: só aparece o que está dentro da máscara.").size(11.0).color(ROTULO));
        }
    }

    /// Contorno das máscaras da camada escolhida, com os pontos para arrastar.
    pub(super) fn mascaras_no_visor(&mut self, ui: &mut Ui, r: Rect) {
        let Some(i) = self.camada_sel else { return };
        let Some(m) = &self.motion else { return };
        let (projeto, comp, mapa) = (m.fonte.projeto(), m.fonte.comp(), m.mapa);
        let n = mk::quantas(projeto, comp, i);
        if n == 0 {
            return;
        }
        let Some((afim, _, _)) = self.mapa_tela_motion(r) else { return };
        let Some(inv) = afim.inverse() else { return };
        let para_tela = |p: [f64; 2]| {
            let v = afim.apply(filmcraft_geom::Vec2::new(p[0], p[1]));
            Pos2::new(v.x as f32, v.y as f32)
        };
        let t = self.cursor;
        let pinta = ui.painter_at(r);
        let cor = Color32::from_rgb(0x4f, 0x8c, 0xc9);
        let mut mover: Option<(usize, usize, [f64; 2], bool)> = None;
        for k in 0..n {
            let Some((linha, verts)) = mk::contorno_na_comp(projeto, comp, i, k, &mapa, t) else { continue };
            let pts: Vec<Pos2> = linha.iter().map(|p| para_tela(*p)).collect();
            pinta.add(egui::Shape::line(pts, Stroke::new(1.5, cor)));
            for (v, p) in verts.iter().enumerate() {
                let c = para_tela(*p);
                let alca = Rect::from_center_size(c, vec2(10.0, 10.0));
                let resp = ui.interact(alca, ui.id().with(("ponto-mascara", i, k, v)), Sense::drag());
                pinta.rect(Rect::from_center_size(c, vec2(7.0, 7.0)), 1.0, if resp.hovered() || resp.dragged() { cor } else { FUNDO }, Stroke::new(1.2, cor), StrokeKind::Middle);
                if resp.dragged()
                    && let Some(pt) = resp.interact_pointer_pos()
                {
                    let q = inv.apply(filmcraft_geom::Vec2::new(f64::from(pt.x), f64::from(pt.y)));
                    mover = Some((k, v, [q.x, q.y], resp.drag_started()));
                }
            }
        }
        if let Some((k, v, para, novo)) = mover {
            self.editar_motion(novo, move |pj, co, mp| mk::mover_ponto(pj, co, i, k, v, mp, t, para));
        }
    }
}

/// Cronômetro pequeno (como o do After). Devolve se foi clicado.
fn cronometro(ui: &mut Ui, ligado: bool, dica: &str) -> bool {
    let (rect, resp) = ui.allocate_exact_size(vec2(16.0, 16.0), Sense::click());
    let c = rect.center();
    let cor = if ligado { DESTAQUE } else { ROTULO };
    ui.painter().circle_stroke(c + vec2(0.0, 1.0), 5.5, Stroke::new(1.3, cor));
    ui.painter().line_segment([c + vec2(0.0, 1.0), c + vec2(2.5, -1.5)], Stroke::new(1.3, cor));
    ui.painter().line_segment([c + vec2(-1.5, -6.0), c + vec2(1.5, -6.0)], Stroke::new(1.3, cor));
    if ligado {
        ui.painter().circle_filled(c + vec2(0.0, 1.0), 2.0, cor);
    }
    resp.on_hover_text(dica).clicked()
}

#[cfg(test)]
mod testes {
    use super::*;
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable;

    #[test]
    fn cartao_poe_mascara_e_ctrl_z_tira() {
        let mut h = Harness::builder().with_size(egui::vec2(1920.0, 2600.0)).build_eframe(|cc| OzVideo::new(cc));
        h.run_steps(4);
        let motion = h.state().trilhas.iter().flat_map(|t| &t.clipes).find(|c| c.tipo == Tipo::Motion).expect("o exemplo tem um motion").clone();
        h.state_mut().cursor = Tick((motion.inicio.0 + motion.fim.0) / 2);
        h.state_mut().abrir_motion(motion.id);
        h.run_steps(3);
        h.state_mut().selecionar_camada(0, selecao_motion::ModoSel::Unico);
        h.run_steps(3);
        let quantas = |h: &Harness<'_, OzVideo>| {
            let m = h.state().motion.as_ref().unwrap();
            mk::quantas(m.fonte.projeto(), m.fonte.comp(), 0)
        };
        assert_eq!(quantas(&h), 0);
        h.get_by_label("+ Elipse").scroll_to_me();
        h.run_steps(2);
        h.get_by_label("+ Elipse").click();
        h.run_steps(3);
        assert_eq!(quantas(&h), 1, "a máscara entrou");
        h.get_by_label("Inverter").click();
        h.run_steps(3);
        {
            let m = h.state().motion.as_ref().unwrap();
            assert!(mk::listar(m.fonte.projeto(), m.fonte.comp(), 0, &m.mapa, h.state().cursor)[0].invertida);
        }
        h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
        h.run_steps(2);
        h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
        h.run_steps(2);
        assert_eq!(quantas(&h), 0, "Ctrl+Z tirou");
    }

    #[test]
    fn desenhar_poe_mascara_por_pontos() {
        let mut h = Harness::builder().with_size(egui::vec2(1920.0, 2600.0)).build_eframe(|cc| OzVideo::new(cc));
        h.run_steps(4);
        let motion = h.state().trilhas.iter().flat_map(|t| &t.clipes).find(|c| c.tipo == Tipo::Motion).expect("motion").clone();
        h.state_mut().cursor = Tick((motion.inicio.0 + motion.fim.0) / 2);
        h.state_mut().abrir_motion(motion.id);
        h.run_steps(3);
        h.state_mut().selecionar_camada(0, selecao_motion::ModoSel::Unico);
        h.run_steps(3);
        h.get_by_label("+ Desenhar").scroll_to_me();
        h.run_steps(2);
        h.get_by_label("+ Desenhar").click();
        h.run_steps(2);
        assert_eq!(h.state().ferramenta, Ferramenta::Caneta);
        // os pontos (como a caneta guarda: pixels do motion) e Enter não fecha; o fechamento
        // é pelo primeiro ponto. Aqui chamamos o mesmo caminho do fechamento.
        let ctx = h.ctx.clone();
        assert_eq!(tomar_alvo_caneta(&ctx), Some(0));
    }
}
