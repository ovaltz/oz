//! Editor de curva no inspetor (Graph Editor simples): o gráfico do trecho entre o keyframe no
//! cursor e o próximo, com as duas alças arrastáveis (influência para os lados, velocidade para
//! cima e para baixo) e os modelos prontos embaixo.

use oz_ponte::curva::{self, Curva};

use super::*;

const ALTURA: f32 = 150.0;
const BORDA_GRAF: f32 = 14.0;

fn desenhar_curva(p: &egui::Painter, area: Rect, c: &Curva, cor: Color32, largura: f32) {
    let pts: Vec<Pos2> = (0..=40)
        .map(|k| {
            let (x, y) = c.ponto(k as f64 / 40.0);
            Pos2::new(area.left() + area.width() * x as f32, area.bottom() - area.height() * y as f32)
        })
        .collect();
    p.add(egui::Shape::line(pts, Stroke::new(largura, cor)));
}

impl OzVideo {
    pub(super) fn editor_de_curva(&mut self, ui: &mut Ui, i: usize) {
        let t = self.cursor;
        let Some(m) = &self.motion else { return };
        let Some(atual) = curva::ler(m.fonte.projeto(), m.fonte.comp(), i, &m.mapa, t) else {
            ui.label(egui::RichText::new("Leve o cursor até um keyframe que tenha outro depois dele para ajustar a curva entre os dois.").size(11.5).color(ROTULO));
            return;
        };
        ui.horizontal(|ui| {
            rotulo(ui, "CURVA DO KEYFRAME");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(egui::RichText::new(format!("saída {:.0}% · entrada {:.0}%", atual.x1 * 100.0, (1.0 - atual.x2) * 100.0)).font(tema::mono(10.0)).color(ROTULO));
            });
        });
        ui.add_space(6.0);
        let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ALTURA), Sense::click_and_drag());
        let p = ui.painter();
        p.rect(r, f32::from(RAIO), SUPERFICIE_2, Stroke::new(1.0, DIVISOR), StrokeKind::Inside);
        let area = r.shrink(BORDA_GRAF);
        for k in 1..4 {
            let f = k as f32 / 4.0;
            p.hline(area.x_range(), area.bottom() - area.height() * f, Stroke::new(1.0, DIVISOR_FRACO));
            p.vline(area.left() + area.width() * f, area.y_range(), Stroke::new(1.0, DIVISOR_FRACO));
        }
        p.line_segment([area.left_bottom(), area.right_top()], Stroke::new(1.0, BORDA));
        let para_tela = |x: f64, y: f64| Pos2::new(area.left() + area.width() * x as f32, area.bottom() - area.height() * y as f32);
        let da_tela = |q: Pos2| (f64::from((q.x - area.left()) / area.width()), f64::from((area.bottom() - q.y) / area.height()));
        let (a1, a2) = (para_tela(atual.x1, atual.y1), para_tela(atual.x2, atual.y2));
        // gesto: qual alça está sendo puxada
        if resp.drag_started()
            && let Some(o) = ui.input(|inp| inp.pointer.press_origin())
        {
            self.curva_alca = Some(if o.distance(a1) <= o.distance(a2) { 1 } else { 2 });
        }
        let mut nova = None;
        let mut passo_novo = false;
        if resp.dragged()
            && let (Some(q), Some(qual)) = (resp.interact_pointer_pos(), self.curva_alca)
        {
            let (x, y) = da_tela(q);
            let c = if qual == 1 { Curva { x1: x, y1: y, ..atual } } else { Curva { x2: x, y2: y, ..atual } };
            passo_novo = resp.drag_started() || self.curva_gesto_novo;
            self.curva_gesto_novo = false;
            nova = Some(c.limitada());
        }
        if resp.drag_stopped() {
            self.curva_alca = None;
            self.curva_gesto_novo = true;
        }
        let mostrar = nova.unwrap_or(atual);
        let (h1, h2) = (para_tela(mostrar.x1, mostrar.y1), para_tela(mostrar.x2, mostrar.y2));
        p.line_segment([area.left_bottom(), h1], Stroke::new(1.0, TEXTO_FRACO));
        p.line_segment([area.right_top(), h2], Stroke::new(1.0, TEXTO_FRACO));
        desenhar_curva(p, area, &mostrar, DESTAQUE, 2.0);
        for (h, k) in [(h1, 1u8), (h2, 2u8)] {
            let quente = self.curva_alca == Some(k) || resp.hover_pos().is_some_and(|q| q.distance(h) < 10.0);
            p.circle(h, if quente { 6.0 } else { 5.0 }, FUNDO, Stroke::new(1.6, DESTAQUE));
        }
        for c in [area.left_bottom(), area.right_top()] {
            p.circle_filled(c, 3.0, TEXTO_FRACO);
        }
        if resp.hovered() {
            ui.ctx().set_cursor_icon(if self.curva_alca.is_some() { egui::CursorIcon::Grabbing } else { egui::CursorIcon::Grab });
        }
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Other, true, "Editor de curva"));
        let resp = resp.on_hover_text("Arraste as alças: para os lados muda a influência, para cima e para baixo a velocidade");
        let _ = resp;
        if let Some(c) = nova {
            self.editar_motion(passo_novo, move |pj, co, mp| curva::escrever(pj, co, i, mp, t, c) > 0);
        }

        ui.add_space(8.0);
        let largura = (ui.available_width() - 2.0 * 6.0) / 3.0;
        let mut escolhida = None;
        for linha in Curva::MODELOS.chunks(3) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                for (nome, c) in linha {
                    let (r, resp) = ui.allocate_exact_size(vec2(largura, 46.0), Sense::click());
                    let igual = (c.x1 - atual.x1).abs() < 0.02 && (c.y1 - atual.y1).abs() < 0.02 && (c.x2 - atual.x2).abs() < 0.02 && (c.y2 - atual.y2).abs() < 0.02;
                    let p = ui.painter();
                    p.rect(r, f32::from(RAIO), if igual { SELECIONADO } else if resp.hovered() { SUPERFICIE } else { SUPERFICIE_2 }, Stroke::new(1.0, if igual { TEXTO_FRACO } else { DIVISOR }), StrokeKind::Inside);
                    let mini = Rect::from_min_size(r.min + vec2(8.0, 7.0), vec2(r.width() - 16.0, 18.0));
                    desenhar_curva(p, mini, c, if igual { TEXTO } else { TEXTO_FRACO }, 1.3);
                    p.text(Pos2::new(r.center().x, r.bottom() - 6.0), Align2::CENTER_BOTTOM, *nome, egui::FontId::proportional(10.5), if igual { TEXTO } else { ROTULO });
                    if resp.hovered() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, format!("Curva {nome}")));
                    if resp.clicked() {
                        escolhida = Some(*c);
                    }
                }
            });
            ui.add_space(6.0);
        }
        if let Some(c) = escolhida {
            self.editar_motion(true, move |pj, co, mp| {
                // tira a mola (se houver) antes de voltar à curva de Bézier
                oz_ponte::mola::remover(pj, co, i, mp, t);
                curva::escrever(pj, co, i, mp, t, c) > 0
            });
        }
        self.linha_de_mola(ui, i);
    }

    /// Modelos de mola: o trecho ganha um keyframe por quadro com o movimento da mola (passa do
    /// destino e assenta); termina exatamente no keyframe seguinte.
    fn linha_de_mola(&mut self, ui: &mut Ui, i: usize) {
        let t = self.cursor;
        let Some(m) = &self.motion else { return };
        let com_mola = oz_ponte::mola::tem_mola(m.fonte.projeto(), m.fonte.comp(), i, &m.mapa, t);
        ui.horizontal(|ui| {
            rotulo(ui, "MOLA");
            if com_mola {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(egui::RichText::new("com mola").font(tema::mono(10.0)).color(ROTULO));
                });
            }
        });
        ui.add_space(4.0);
        let largura = (ui.available_width() - 2.0 * 6.0) / 3.0;
        let mut escolhida = None;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            for (nome, mola) in oz_ponte::mola::Mola::MODELOS {
                let (r, resp) = ui.allocate_exact_size(vec2(largura, 46.0), Sense::click());
                let p = ui.painter();
                p.rect(r, f32::from(RAIO), if resp.hovered() { SUPERFICIE } else { SUPERFICIE_2 }, Stroke::new(1.0, DIVISOR), StrokeKind::Inside);
                let mini = Rect::from_min_size(r.min + vec2(8.0, 9.0), vec2(r.width() - 16.0, 14.0));
                // a forma da mola, com o destino um pouco abaixo do topo (para caber o passe)
                let pts: Vec<Pos2> = (0..=40)
                    .map(|k| {
                        let f = k as f64 / 40.0;
                        let v = mola.progresso(f) as f32 / 1.35;
                        Pos2::new(mini.left() + mini.width() * f as f32, mini.bottom() - mini.height() * v)
                    })
                    .collect();
                p.add(egui::Shape::line(pts, Stroke::new(1.3, TEXTO_FRACO)));
                p.text(Pos2::new(r.center().x, r.bottom() - 6.0), Align2::CENTER_BOTTOM, nome, egui::FontId::proportional(10.5), ROTULO);
                if resp.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, nome));
                let resp = resp.on_hover_text("Passa do destino e volta, como uma mola. Termina exatamente no próximo keyframe.");
                if resp.clicked() {
                    escolhida = Some(mola);
                }
            }
        });
        if let Some(mola) = escolhida {
            self.editar_motion(true, move |pj, co, mp| oz_ponte::mola::aplicar(pj, co, i, mp, t, mola) > 0);
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable;

    #[test]
    fn modelo_forte_grava_a_curva_e_ctrl_z_volta() {
        let mut h = Harness::builder().with_size(egui::vec2(1920.0, 2600.0)).build_eframe(|cc| OzVideo::new(cc));
        h.run_steps(4);
        let motion = h.state().trilhas.iter().flat_map(|t| &t.clipes).find(|c| c.tipo == Tipo::Motion).expect("o exemplo tem um motion").clone();
        h.state_mut().abrir_motion(motion.id);
        h.run_steps(3);
        // o cursor no primeiro keyframe de uma camada que tem pelo menos dois
        let (i, k) = {
            let m = h.state().motion.as_ref().unwrap();
            let (i, f) = m.faixas.iter().enumerate().find(|(_, f)| f.keyframes.len() >= 2).expect("camada animada");
            (i, f.keyframes[0])
        };
        h.state_mut().selecionar_camada(i, selecao_motion::ModoSel::Unico);
        h.state_mut().cursor = k;
        h.run_steps(3);
        let ler = |h: &Harness<'_, OzVideo>| {
            let app = h.state();
            let m = app.motion.as_ref().unwrap();
            curva::ler(m.fonte.projeto(), m.fonte.comp(), i, &m.mapa, app.cursor).unwrap()
        };
        let antes = ler(&h);
        h.get_by_label("Curva Forte").scroll_to_me();
        h.run_steps(2);
        h.get_by_label("Curva Forte").click();
        h.run_steps(3);
        let c = ler(&h);
        assert!((c.x1 - Curva::FORTE.x1).abs() < 1e-3 && (c.y1 - Curva::FORTE.y1).abs() < 1e-3, "{c:?}");
        h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
        h.run_steps(2);
        assert_eq!(ler(&h), antes);
    }

    #[test]
    fn mola_elastica_poe_keyframes_e_ctrl_z_volta() {
        let mut h = Harness::builder().with_size(egui::vec2(1920.0, 2600.0)).build_eframe(|cc| OzVideo::new(cc));
        h.run_steps(4);
        let motion = h.state().trilhas.iter().flat_map(|t| &t.clipes).find(|c| c.tipo == Tipo::Motion).expect("o exemplo tem um motion").clone();
        h.state_mut().abrir_motion(motion.id);
        h.run_steps(3);
        let (i, k) = {
            let m = h.state().motion.as_ref().unwrap();
            let (i, f) = m.faixas.iter().enumerate().find(|(_, f)| f.keyframes.len() >= 2).expect("camada animada");
            (i, f.keyframes[0])
        };
        h.state_mut().selecionar_camada(i, selecao_motion::ModoSel::Unico);
        h.state_mut().cursor = k;
        h.run_steps(3);
        let tem = |h: &Harness<'_, OzVideo>| {
            let app = h.state();
            let m = app.motion.as_ref().unwrap();
            oz_ponte::mola::tem_mola(m.fonte.projeto(), m.fonte.comp(), i, &m.mapa, app.cursor)
        };
        assert!(!tem(&h));
        h.get_by_label("Mola elástica").scroll_to_me();
        h.run_steps(2);
        h.get_by_label("Mola elástica").click();
        h.run_steps(3);
        assert!(tem(&h), "a mola entrou");
        h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
        h.run_steps(2);
        assert!(!tem(&h), "Ctrl+Z tirou a mola");
    }
}
