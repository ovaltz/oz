//! Marcadores com nota ("pin") da timeline principal: alfinete colorido na régua, nota ao passar
//! o mouse, dois cliques editam a nota, arrastar move, botão direito troca a cor ou apaga, e a
//! lista (aberta pela barra da timeline) navega entre eles. Ficam na sequência do FilmCraft
//! (nome/comentário/cor do marcador), então vão junto no projeto e entram no Ctrl+Z.

use super::*;
use edicao::{CorMarcador, Marcador};

/// A caixinha de nota aberta para um marcador.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct NotaAberta {
    pub id: u64,
    pub texto: String,
    /// Primeiro quadro: o campo pede o foco do teclado.
    pub focar: bool,
}

pub(super) fn cor(c: CorMarcador) -> Color32 {
    let [r, g, b] = c.rgb();
    Color32::from_rgb(r, g, b)
}

/// Alfinete: haste fina com a cabeça redonda; com nota, a cabeça ganha um ponto escuro.
fn alfinete(p: &egui::Painter, x: f32, base: f32, c: Color32, com_nota: bool, forte: bool) {
    let topo = base - 13.0;
    p.vline(x, topo..=base, Stroke::new(if forte { 2.0 } else { 1.5 }, c));
    p.circle_filled(Pos2::new(x, topo), if forte { 5.0 } else { 4.5 }, c);
    if com_nota {
        p.circle_filled(Pos2::new(x, topo), 1.6, Color32::from_black_alpha(170));
    }
}

/// Bolinha de cor para os menus e a lista.
fn bolinha(ui: &mut Ui, c: Color32) {
    let (r, _) = ui.allocate_exact_size(vec2(10.0, 10.0), Sense::hover());
    ui.painter().circle_filled(r.center(), 4.5, c);
}

impl OzVideo {
    /// O marcador no quadro do cursor (até meio quadro de distância), se houver.
    fn marcador_no_quadro(&self, t: Tick) -> Option<Marcador> {
        let meio = regua::tick(0.5 / self.fps.max(1.0)).0;
        edicao::marcadores_com_nota(&self.sessao).into_iter().find(|m| (m.t.0 - t.0).abs() <= meio)
    }

    /// Botão do marcador / tecla M: põe um marcador no cursor e abre a nota (ou abre a nota do
    /// que já está ali).
    pub(super) fn marcador_no_cursor(&mut self) {
        if let Some(m) = self.marcador_no_quadro(self.cursor) {
            self.marcador_nota = Some(NotaAberta { id: m.id, texto: m.nota, focar: true });
            return;
        }
        match edicao::adicionar_marcador(&mut self.sessao, self.cursor, self.cor_marcador, "") {
            Ok(id) => {
                self.depois_de_editar(Ok(()));
                self.marcador_nota = Some(NotaAberta { id, texto: String::new(), focar: true });
            }
            Err(e) => self.depois_de_editar(Err(e)),
        }
    }

    pub(super) fn desenhar_marcadores(&self, p: &egui::Painter, r: Rect) {
        let aberto = self.marcador_nota.as_ref().map(|n| n.id);
        for m in edicao::marcadores_com_nota(&self.sessao) {
            let t = match self.marcador_arraste {
                Some((id, t)) if id == m.id => t,
                _ => m.t,
            };
            let x = self.regua.x(t);
            if r.x_range().contains(x) {
                alfinete(p, x, r.bottom() - 1.0, cor(m.cor), !m.nota.trim().is_empty(), aberto == Some(m.id) || self.marcador_arraste.is_some_and(|(id, _)| id == m.id));
            }
        }
    }

    /// Mouse nos alfinetes da régua e a caixinha de nota. Chamado depois da área de clipes, para
    /// os alfinetes ganharem o mouse.
    pub(super) fn marcadores_na_regua(&mut self, ui: &Ui, regua_r: Rect) {
        let marcas = edicao::marcadores_com_nota(&self.sessao);
        let mut acao: Option<Box<dyn FnOnce(&mut OzVideo)>> = None;
        for m in &marcas {
            let x = self.regua.x(self.marcador_arraste.filter(|(id, _)| *id == m.id).map_or(m.t, |(_, t)| t));
            if !regua_r.x_range().contains(x) {
                continue;
            }
            let alvo = Rect::from_x_y_ranges((x - 6.0)..=(x + 6.0), (regua_r.bottom() - 19.0)..=regua_r.bottom());
            let resp = ui.interact(alvo, ui.id().with(("marcador", m.id)), Sense::click_and_drag());
            if resp.hovered() || resp.dragged() {
                ui.ctx().set_cursor_icon(if resp.dragged() { egui::CursorIcon::Grabbing } else { egui::CursorIcon::Grab });
            }
            if resp.dragged()
                && let Some(pt) = resp.interact_pointer_pos()
            {
                let t = Tick(self.regua.tempo(pt.x).0.clamp(0, self.duracao.0.max(0)));
                self.marcador_arraste = Some((m.id, t));
            }
            if resp.drag_stopped()
                && let Some((id, t)) = self.marcador_arraste.take()
            {
                acao = Some(Box::new(move |s: &mut OzVideo| {
                    let r = edicao::mover_marcador(&mut s.sessao, id, t);
                    s.depois_de_editar(r);
                }));
            }
            if resp.double_clicked() {
                self.marcador_nota = Some(NotaAberta { id: m.id, texto: m.nota.clone(), focar: true });
            } else if resp.clicked() {
                self.cursor = m.t;
            }
            let quando = regua::timecode(m.t, self.fps);
            let nota = m.nota.clone();
            let resp = resp.on_hover_ui(|ui| {
                ui.horizontal(|ui| {
                    bolinha(ui, cor(m.cor));
                    ui.label(egui::RichText::new(&quando).font(tema::mono(10.5)).color(ROTULO));
                });
                if nota.trim().is_empty() {
                    ui.label(egui::RichText::new("Sem nota · dois cliques para escrever").color(TEXTO_FRACO));
                } else {
                    ui.label(egui::RichText::new(&nota).color(TEXTO));
                }
            });
            let (id, nota_m) = (m.id, m.nota.clone());
            resp.context_menu(|ui| {
                ui.label(egui::RichText::new("Cor do marcador").size(11.0).color(ROTULO));
                ui.horizontal(|ui| {
                    for c in CorMarcador::TODAS {
                        let (r, b) = ui.allocate_exact_size(vec2(20.0, 20.0), Sense::click());
                        ui.painter().circle_filled(r.center(), if b.hovered() || c == m.cor { 7.5 } else { 6.5 }, cor(c));
                        if c == m.cor {
                            ui.painter().circle_stroke(r.center(), 9.0, Stroke::new(1.0, TEXTO));
                        }
                        b.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, c.nome()));
                        if b.on_hover_text(c.nome()).clicked() {
                            acao = Some(Box::new(move |s: &mut OzVideo| {
                                s.cor_marcador = c;
                                let r = edicao::editar_marcador(&mut s.sessao, id, None, Some(c));
                                s.depois_de_editar(r);
                            }));
                            ui.close();
                        }
                    }
                });
                ui.separator();
                if ui.button("Editar nota").clicked() {
                    let nota_m = nota_m.clone();
                    acao = Some(Box::new(move |s: &mut OzVideo| s.marcador_nota = Some(NotaAberta { id, texto: nota_m, focar: true })));
                    ui.close();
                }
                if ui.button("Apagar marcador").clicked() {
                    acao = Some(Box::new(move |s: &mut OzVideo| {
                        let r = edicao::apagar_marcador(&mut s.sessao, id);
                        s.depois_de_editar(r);
                    }));
                    ui.close();
                }
            });
        }
        if let Some(a) = acao {
            a(self);
        }
        self.caixa_de_nota(ui.ctx(), regua_r);
    }

    /// A caixinha de nota, logo abaixo do alfinete. Enter guarda, Esc fecha sem mudar.
    fn caixa_de_nota(&mut self, ctx: &egui::Context, regua_r: Rect) {
        let Some(mut aberta) = self.marcador_nota.take() else { return };
        let Some(m) = edicao::marcadores_com_nota(&self.sessao).into_iter().find(|m| m.id == aberta.id) else { return };
        let x = self.regua.x(m.t).clamp(regua_r.left(), (regua_r.right() - 260.0).max(regua_r.left()));
        let mut guardar = false;
        let mut fechar = false;
        let mut nova_cor = None;
        egui::Area::new(egui::Id::new(("nota_marcador", aberta.id))).order(egui::Order::Foreground).fixed_pos(Pos2::new(x - 10.0, regua_r.bottom() + 6.0)).show(ctx, |ui| {
            egui::Frame::new().fill(SUPERFICIE).stroke(Stroke::new(1.0, BORDA_FORTE)).corner_radius(f32::from(RAIO) + 2.0).inner_margin(10.0).show(ui, |ui| {
                ui.set_width(250.0);
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("Nota do marcador").size(12.0).strong().color(TEXTO));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(egui::RichText::new(regua::timecode(m.t, self.fps)).font(tema::mono(10.0)).color(ROTULO));
                    });
                });
                ui.add_space(6.0);
                let campo = ui.add(egui::TextEdit::singleline(&mut aberta.texto).hint_text("Escreva uma nota (opcional)").desired_width(f32::INFINITY));
                if aberta.focar {
                    campo.request_focus();
                    aberta.focar = false;
                }
                if campo.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    guardar = true;
                }
                if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                    fechar = true;
                }
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    for c in CorMarcador::TODAS {
                        let (r, b) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::click());
                        ui.painter().circle_filled(r.center(), 6.0, cor(c));
                        if c == m.cor {
                            ui.painter().circle_stroke(r.center(), 8.5, Stroke::new(1.0, TEXTO));
                        }
                        b.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, c.nome()));
                        if b.on_hover_text(c.nome()).clicked() {
                            nova_cor = Some(c);
                        }
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add(egui::Button::new(egui::RichText::new("Guardar").color(FUNDO)).fill(DESTAQUE).corner_radius(RAIO)).clicked() {
                            guardar = true;
                        }
                        if ui.button("Fechar").clicked() {
                            fechar = true;
                        }
                    });
                });
            });
        });
        if let Some(c) = nova_cor {
            self.cor_marcador = c;
            let r = edicao::editar_marcador(&mut self.sessao, aberta.id, None, Some(c));
            self.depois_de_editar(r);
        }
        if guardar {
            if aberta.texto != m.nota {
                let r = edicao::editar_marcador(&mut self.sessao, aberta.id, Some(aberta.texto.trim()), None);
                self.depois_de_editar(r);
            }
        } else if !fechar {
            self.marcador_nota = Some(aberta);
        }
    }

    /// Lista dos marcadores (aberta pelo botão ao lado do marcador na barra da timeline).
    pub(super) fn lista_de_marcadores(&mut self, ctx: &egui::Context, acabou_de_abrir: bool) {
        let Some(pos) = self.lista_marcadores else { return };
        let marcas = edicao::marcadores_com_nota(&self.sessao);
        let mut ir = None;
        let mut apagar = None;
        let area = egui::Area::new(egui::Id::new("lista_marcadores")).order(egui::Order::Foreground).fixed_pos(pos).show(ctx, |ui| {
            egui::Frame::new().fill(SUPERFICIE).stroke(Stroke::new(1.0, BORDA_FORTE)).corner_radius(f32::from(RAIO) + 2.0).inner_margin(10.0).show(ui, |ui| {
                ui.set_width(300.0);
                ui.label(egui::RichText::new("Marcadores").size(12.5).strong().color(TEXTO));
                ui.label(egui::RichText::new(format!("{} na timeline · M põe um no cursor", marcas.len())).size(11.0).color(ROTULO));
                ui.add_space(6.0);
                if marcas.is_empty() {
                    ui.label(egui::RichText::new("Nenhum marcador ainda.").color(TEXTO_FRACO));
                    return;
                }
                egui::ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
                    for m in &marcas {
                        let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 28.0), Sense::click());
                        let p = ui.painter();
                        if resp.hovered() {
                            p.rect_filled(r, f32::from(RAIO), SELECIONADO);
                        }
                        p.circle_filled(Pos2::new(r.left() + 10.0, r.center().y), 4.5, cor(m.cor));
                        p.text(Pos2::new(r.left() + 22.0, r.center().y), Align2::LEFT_CENTER, regua::timecode(m.t, self.fps), tema::mono(10.5), ROTULO);
                        let nota = if m.nota.trim().is_empty() { "Sem nota".to_string() } else { m.nota.clone() };
                        let nota = rolagem_timeline::caber(p, &nota, egui::FontId::proportional(12.0), r.width() - 140.0);
                        p.text(Pos2::new(r.left() + 108.0, r.center().y), Align2::LEFT_CENTER, nota, egui::FontId::proportional(12.0), if m.nota.trim().is_empty() { TEXTO_FRACO } else { TEXTO_2 });
                        let x = Rect::from_center_size(Pos2::new(r.right() - 12.0, r.center().y), vec2(18.0, 18.0));
                        let bx = ui.interact(x, ui.id().with(("apagar_marcador", m.id)), Sense::click());
                        if resp.hovered() || bx.hovered() {
                            let s = Stroke::new(1.2, if bx.hovered() { TEXTO } else { TEXTO_FRACO });
                            ui.painter().line_segment([x.center() + vec2(-4.0, -4.0), x.center() + vec2(4.0, 4.0)], s);
                            ui.painter().line_segment([x.center() + vec2(4.0, -4.0), x.center() + vec2(-4.0, 4.0)], s);
                        }
                        bx.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, "Apagar marcador"));
                        resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, format!("Ir ao marcador {}", m.nota)));
                        if bx.on_hover_text("Apagar marcador").clicked() {
                            apagar = Some(m.id);
                        } else if resp.clicked() {
                            ir = Some(m.t);
                        }
                    }
                });
            });
        });
        if let Some(t) = ir {
            self.cursor = t;
        }
        if let Some(id) = apagar {
            let r = edicao::apagar_marcador(&mut self.sessao, id);
            self.depois_de_editar(r);
        }
        // clicar fora (ou Esc) fecha
        let fora = ctx.input(|i| i.pointer.any_click() && i.pointer.interact_pos().is_some_and(|p| !area.response.rect.contains(p)));
        if !acabou_de_abrir && (fora || ctx.input(|i| i.key_pressed(egui::Key::Escape))) {
            self.lista_marcadores = None;
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable;

    #[test]
    fn botao_poe_marcador_com_nota_e_a_lista_apaga() {
        let mut h = Harness::builder().with_size(egui::vec2(1440.0, 900.0)).build_eframe(|cc| OzVideo::new(cc));
        h.run_steps(4);
        let antes = edicao::marcadores_com_nota(&h.state().sessao).len();
        h.state_mut().cursor = regua::tick(1.0);
        h.get_by_label("Marcador com nota no cursor (M)").click();
        h.run_steps(3);
        assert_eq!(edicao::marcadores_com_nota(&h.state().sessao).len(), antes + 1, "o botão põe um marcador");
        assert!(h.state().marcador_nota.is_some(), "e abre a caixinha de nota");
        h.state_mut().marcador_nota.as_mut().unwrap().texto = "entra a música".into();
        h.get_by_label("Vermelho").click();
        h.run_steps(2);
        h.get_by_label("Guardar").click();
        h.run_steps(2);
        assert!(h.state().marcador_nota.is_none(), "guardar fecha");
        let m = edicao::marcadores_com_nota(&h.state().sessao).into_iter().find(|m| m.nota == "entra a música").expect("a nota fica no marcador");
        assert_eq!(m.cor, CorMarcador::Vermelho);
        h.get_by_label("Lista de marcadores").click();
        h.run_steps(2);
        assert!(h.state().lista_marcadores.is_some(), "a lista abre");
        let _ = h.get_by_label("Ir ao marcador entra a música");
        let n = edicao::marcadores_com_nota(&h.state().sessao).len();
        h.get_all_by_label("Apagar marcador").next().expect("botão de apagar na lista").click();
        h.run_steps(2);
        assert_eq!(edicao::marcadores_com_nota(&h.state().sessao).len(), n - 1, "apagar pela lista");
    }

    #[test]
    fn cores_dos_marcadores_sao_distintas() {
        let v: Vec<Color32> = CorMarcador::TODAS.iter().map(|c| cor(*c)).collect();
        for (i, a) in v.iter().enumerate() {
            assert!(v[i + 1..].iter().all(|b| b != a));
        }
    }
}
