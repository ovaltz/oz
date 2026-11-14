//! Galeria de transições (como no CapCut): cartões com prévia animada A→B ao passar o mouse,
//! arrastar e soltar no corte entre dois clipes, dois cliques aplicam no corte mais perto do
//! cursor. Na timeline, a transição é um bloquinho sobre o corte: clicar escolhe (o inspetor
//! mostra tipo e duração) e Delete tira.
//!
//! As prévias são feitas pelo próprio motor de transições do FilmCraft, numa thread à parte, com
//! dois quadros de exemplo desenhados aqui; ficam guardadas como texturas.

use super::*;
use filmcraft_project::TransitionId;

/// Tamanho e número de quadros de cada prévia.
const PREVIA: (usize, usize) = (128, 72);
const QUADROS: usize = 18;

#[derive(Default)]
pub(super) struct EstadoTransicoes {
    previas: Option<Vec<Vec<TextureHandle>>>,
    gerando: Option<std::sync::mpsc::Receiver<Vec<Vec<egui::ColorImage>>>>,
    /// Transição sendo arrastada da galeria (id do FilmCraft).
    pub(super) arrastando: Option<&'static str>,
    /// Transição escolhida na timeline.
    pub(super) selecionada: Option<TransitionId>,
    /// Bloquinhos na tela (para o clique).
    blocos: Vec<(TransitionId, Rect)>,
}

/// Quadro de exemplo A (tons quentes, um círculo) ou B (tons frios, faixas), 0–1 RGBA.
fn exemplo(b: bool, w: usize, h: usize) -> filmcraft_engine::render::Image {
    let mut img = filmcraft_engine::render::Image::new(w, h);
    for y in 0..h {
        for x in 0..w {
            let (u, v) = (x as f32 / w as f32, y as f32 / h as f32);
            let c = if !b {
                let d = ((u - 0.38) * (u - 0.38) * 3.2 + (v - 0.5) * (v - 0.5)).sqrt();
                let base = 0.18 + 0.25 * (1.0 - v);
                if d < 0.22 { [0.86, 0.72, 0.55] } else { [base + 0.12, base + 0.05, base - 0.02] }
            } else {
                let faixa = ((u * 2.0 + v) * 4.0).floor() as i32 % 2 == 0;
                let base = 0.2 + 0.3 * u;
                if faixa { [base - 0.04, base + 0.04, base + 0.16] } else { [0.62, 0.7, 0.8] }
            };
            let i = (y * w + x) * 4;
            img.px[i..i + 4].copy_from_slice(&[c[0], c[1], c[2], 1.0]);
        }
    }
    img
}

/// Os quadros das prévias de todas as transições de [`edicao::TRANSICOES`].
pub(super) fn gerar_previas(w: usize, h: usize, quadros: usize) -> Vec<Vec<egui::ColorImage>> {
    let (a, b) = (exemplo(false, w, h), exemplo(true, w, h));
    edicao::TRANSICOES
        .iter()
        .map(|(id, _)| {
            let Some(def) = filmcraft_project::vtransition::find_transition(id, filmcraft_project::EffectKind::VideoTransition) else { return Vec::new() };
            let e = def.instance();
            (0..quadros)
                .map(|k| {
                    let p = k as f32 / (quadros - 1) as f32;
                    let img = filmcraft_engine::render::transitions::apply(&e, &a, &b, p);
                    let px: Vec<u8> = img.px.chunks(4).flat_map(|c| [c[0], c[1], c[2]].map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8).into_iter().chain([255u8])).collect();
                    egui::ColorImage::from_rgba_unmultiplied([img.w, img.h], &px)
                })
                .collect()
        })
        .collect()
}

/// Ícone de transição (dois quadros se cruzando) para o trilho e a galeria.
pub(super) fn icone_transicao(p: &egui::Painter, c: Pos2, cor: Color32) {
    let traco = Stroke::new(1.3, cor);
    p.rect_stroke(Rect::from_center_size(c + vec2(-3.0, -2.0), vec2(10.0, 8.0)), 2.0, traco, StrokeKind::Middle);
    p.rect_stroke(Rect::from_center_size(c + vec2(3.0, 2.0), vec2(10.0, 8.0)), 2.0, traco, StrokeKind::Middle);
    p.line_segment([c + vec2(-2.0, 2.0), c + vec2(2.0, -2.0)], traco);
}

impl OzVideo {
    /// Aba "Transições" do painel da esquerda.
    pub(super) fn painel_transicoes(&mut self, ui: &mut Ui) {
        // prévias: geradas uma vez, fora da tela
        if self.tr_ui.previas.is_none() && self.tr_ui.gerando.is_none() {
            let (tx, rx) = std::sync::mpsc::channel();
            let ctx = ui.ctx().clone();
            std::thread::spawn(move || {
                let _ = tx.send(gerar_previas(PREVIA.0, PREVIA.1, QUADROS));
                ctx.request_repaint();
            });
            self.tr_ui.gerando = Some(rx);
        }
        if let Some(rx) = &self.tr_ui.gerando
            && let Ok(v) = rx.try_recv()
        {
            let ctx = ui.ctx().clone();
            self.tr_ui.previas = Some(v.into_iter().enumerate().map(|(i, q)| q.into_iter().enumerate().map(|(k, img)| ctx.load_texture(format!("previa-transicao-{i}-{k}"), img, TextureOptions::LINEAR)).collect()).collect());
            self.tr_ui.gerando = None;
        }
        if self.tr_ui.arrastando.is_some() && self.motion.is_some() && ui.input(|i| i.pointer.any_released()) {
            self.tr_ui.arrastando = None;
        }

        ui.label(egui::RichText::new("Arraste para o corte entre dois clipes. Dois cliques: no corte mais perto do cursor.").size(11.5).color(TEXTO_FRACO));
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Duração").size(12.0).color(TEXTO_FRACO));
            ui.add(egui::DragValue::new(&mut self.quadros_transicao).range(2..=240).suffix(" quadros"));
            let seg = self.quadros_transicao as f64 / self.fps.max(1.0);
            ui.label(egui::RichText::new(format!("{seg:.2} s")).font(tema::mono(10.5)).color(ROTULO));
        });
        ui.add_space(10.0);
        let colunas = 2usize;
        let espaco = 8.0;
        let largura = ((ui.available_width() - espaco * (colunas as f32 - 1.0)) / colunas as f32).floor();
        let altura_img = largura * 9.0 / 16.0;
        let agora = ui.input(|i| i.time);
        let mut aplicar_perto: Option<&'static str> = None;
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            for linha in edicao::TRANSICOES.chunks(colunas).enumerate() {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = espaco;
                    for (j, (id, nome)) in linha.1.iter().enumerate() {
                        let i = linha.0 * colunas + j;
                        let (r, resp) = ui.allocate_exact_size(vec2(largura, altura_img + 24.0), Sense::click_and_drag());
                        let p = ui.painter_at(r);
                        let img_r = Rect::from_min_size(r.min, vec2(largura, altura_img));
                        let quente = resp.hovered() || self.tr_ui.arrastando == Some(id);
                        p.rect_filled(img_r, 6.0, SUPERFICIE_2);
                        match self.tr_ui.previas.as_ref().and_then(|v| v.get(i)).filter(|q| !q.is_empty()) {
                            Some(q) => {
                                // parado: o meio da transição; com o mouse em cima, A→B em loop
                                let k = if quente {
                                    let ciclo = (agora % 1.8) / 1.4;
                                    ((ciclo.min(1.0) * (q.len() - 1) as f64).round() as usize).min(q.len() - 1)
                                } else {
                                    q.len() / 2
                                };
                                egui::Image::new((q[k].id(), img_r.size())).corner_radius(6.0).paint_at(ui, img_r);
                                if quente {
                                    ui.ctx().request_repaint();
                                }
                            }
                            None => icone_transicao(&p, img_r.center(), ROTULO),
                        }
                        p.rect_stroke(img_r, 6.0, Stroke::new(1.0, if quente { BORDA_FORTE } else { BORDA }), StrokeKind::Inside);
                        p.text(Pos2::new(r.left() + 2.0, img_r.bottom() + 12.0), Align2::LEFT_CENTER, *nome, egui::FontId::proportional(11.5), if quente { TEXTO } else { TEXTO_FRACO });
                        if resp.hovered() {
                            ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
                        }
                        if resp.drag_started() {
                            self.tr_ui.arrastando = Some(id);
                        }
                        if resp.double_clicked() {
                            aplicar_perto = Some(id);
                        }
                        resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, *nome));
                    }
                });
                ui.add_space(espaco);
            }
        });
        // fantasma do arraste junto do ponteiro
        if let (Some(id), Some(pt)) = (self.tr_ui.arrastando, ui.ctx().pointer_hover_pos()) {
            let camada = ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Tooltip, egui::Id::new("fantasma-transicao")));
            let r = Rect::from_min_size(pt + vec2(12.0, 10.0), vec2(118.0, 26.0));
            camada.rect(r, 6.0, SELECIONADO, Stroke::new(1.0, BORDA_FORTE), StrokeKind::Inside);
            icone_transicao(&camada, Pos2::new(r.left() + 14.0, r.center().y), TEXTO);
            camada.text(Pos2::new(r.left() + 28.0, r.center().y), Align2::LEFT_CENTER, edicao::nome_transicao(id), egui::FontId::proportional(11.5), TEXTO);
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
        }
        if let Some(id) = aplicar_perto {
            let raio = Tick(regua::tick(3600.0).0);
            match edicao::corte_perto(&self.sessao, None, self.cursor, raio) {
                Some(corte) => {
                    let r = edicao::aplicar_no_corte(&mut self.sessao, &corte, id, self.quadros_transicao);
                    self.depois_de_editar(r);
                    self.tr_ui.selecionada = edicao::transicao_do_clipe(&self.sessao, corte.depois, true).map(|t| t.0);
                }
                None => self.aviso = Some("Não há corte entre dois clipes encostados na timeline.".into()),
            }
        }
    }

    /// Na timeline (depois de desenhar os clipes): bloquinhos escolhidos, destaque do corte
    /// durante o arraste da galeria, soltar e clique.
    pub(super) fn transicoes_na_timeline(&mut self, ui: &Ui, p: &egui::Painter) {
        let linha_de = |linhas: &[(String, Rect)], i: usize| linhas.iter().find(|(s, _)| *s == format!("V{}", i + 1)).map(|(_, r)| *r);
        self.tr_ui.blocos = edicao::transicoes_video(&self.sessao)
            .into_iter()
            .filter_map(|(id, a, b, i)| {
                let l = linha_de(&self.linhas_tela, i)?;
                Some((id, Rect::from_x_y_ranges(self.regua.x(a)..=self.regua.x(b).max(self.regua.x(a) + 6.0), (l.top() + 6.0)..=(l.bottom() - 6.0))))
            })
            .collect();
        if let Some(sel) = self.tr_ui.selecionada {
            match self.tr_ui.blocos.iter().find(|(id, _)| *id == sel) {
                Some((_, r)) => {
                    p.rect_stroke(r.expand(1.5), 5.0, Stroke::new(2.0, DESTAQUE), StrokeKind::Outside);
                }
                None => self.tr_ui.selecionada = None,
            }
        }
        let (pt, soltou, clicou) = ui.input(|i| (i.pointer.hover_pos().or(i.pointer.interact_pos()), i.pointer.any_released(), i.pointer.primary_clicked()));
        let area = self.linhas_tela.iter().map(|(_, r)| *r).reduce(|a, b| a.union(b));
        if let Some(efeito) = self.tr_ui.arrastando {
            // o corte sob o ponteiro (até 28 px), na trilha onde ele está
            let alvo = pt.zip(area).filter(|(pt, a)| a.contains(*pt)).and_then(|(pt, _)| {
                edicao::cortes(&self.sessao)
                    .into_iter()
                    .filter(|c| linha_de(&self.linhas_tela, c.trilha).is_some_and(|l| l.y_range().contains(pt.y)))
                    .map(|c| ((self.regua.x(c.tempo) - pt.x).abs(), c))
                    .filter(|(d, _)| *d <= 28.0)
                    .min_by(|a, b| a.0.total_cmp(&b.0))
                    .map(|(_, c)| c)
            });
            if let Some(c) = alvo
                && let Some(l) = linha_de(&self.linhas_tela, c.trilha)
            {
                let x = self.regua.x(c.tempo);
                let meio = regua::tick(self.quadros_transicao as f64 / self.fps.max(1.0) / 2.0);
                let r = Rect::from_x_y_ranges(self.regua.x(Tick(c.tempo.0 - meio.0))..=self.regua.x(Tick(c.tempo.0 + meio.0)), (l.top() + 4.0)..=(l.bottom() - 4.0));
                p.rect_filled(r, 5.0, Color32::from_white_alpha(40));
                p.rect_stroke(r, 5.0, Stroke::new(1.5, DESTAQUE), StrokeKind::Inside);
                p.vline(x, l.y_range(), Stroke::new(2.0, DESTAQUE));
            }
            if soltou {
                self.tr_ui.arrastando = None;
                if let Some(c) = alvo {
                    let r = edicao::aplicar_no_corte(&mut self.sessao, &c, efeito, self.quadros_transicao);
                    self.depois_de_editar(r);
                    self.tr_ui.selecionada = edicao::transicao_do_clipe(&self.sessao, c.depois, true).map(|t| t.0);
                    self.selecionado = None;
                }
            }
            return;
        }
        if clicou && let Some(pt) = pt.filter(|pt| area.is_some_and(|a| a.contains(*pt))) {
            match self.tr_ui.blocos.iter().find(|(_, r)| r.expand(2.0).contains(pt)) {
                Some((id, _)) => {
                    self.tr_ui.selecionada = Some(*id);
                    self.selecionado = None;
                    self.selecao.clear();
                }
                None => self.tr_ui.selecionada = None,
            }
        }
    }

    /// Inspetor da transição escolhida na timeline.
    pub(super) fn painel_transicao_escolhida(&mut self, ui: &mut Ui, id: TransitionId) {
        let Some((efeito, quadros, ..)) = edicao::transicao_por_id(&self.sessao, id) else {
            self.tr_ui.selecionada = None;
            return;
        };
        ui.add_space(8.0);
        cartao(ui, |ui| {
            ui.horizontal(|ui| {
                icone_transicao(ui.painter(), ui.cursor().min + vec2(9.0, 8.0), TEXTO);
                ui.add_space(22.0);
                rotulo(ui, "TRANSIÇÃO");
            });
            ui.add_space(8.0);
            let mut novo_efeito = efeito.clone();
            let mut novos_quadros = quadros;
            ui.horizontal(|ui| {
                ui.add_sized(vec2(60.0, 20.0), egui::Label::new(egui::RichText::new("Tipo").size(12.0).color(TEXTO_FRACO)));
                egui::ComboBox::from_id_salt(("tipo-transicao", id.0)).width(ui.available_width() - 4.0).selected_text(edicao::nome_transicao(&efeito)).show_ui(ui, |ui| {
                    for (e, n) in edicao::TRANSICOES {
                        if ui.selectable_label(efeito == e, n).clicked() {
                            novo_efeito = e.to_string();
                        }
                    }
                });
            });
            let mut soltou = false;
            ui.horizontal(|ui| {
                ui.add_sized(vec2(60.0, 20.0), egui::Label::new(egui::RichText::new("Duração").size(12.0).color(TEXTO_FRACO)));
                let r = ui.add(egui::DragValue::new(&mut novos_quadros).range(2..=240).suffix(" quadros"));
                soltou = r.drag_stopped() || r.lost_focus() || (r.changed() && !r.dragged() && !r.has_focus());
                ui.label(egui::RichText::new(format!("{:.2} s", novos_quadros as f64 / self.fps.max(1.0))).font(tema::mono(10.5)).color(ROTULO));
            });
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui.button("Tirar").on_hover_text("Tira a transição (Delete)").clicked() {
                    self.apagar_transicao_escolhida();
                }
            });
            if novo_efeito != efeito || (soltou && novos_quadros != quadros) {
                let r = edicao::mudar_transicao(&mut self.sessao, id, &novo_efeito, novos_quadros);
                self.depois_de_editar(r);
                // o id muda quando a transição é refeita: acha a nova no mesmo lugar
                self.tr_ui.selecionada = edicao::transicoes_video(&self.sessao).into_iter().find(|t| edicao::transicao_por_id(&self.sessao, t.0).is_some_and(|x| x.0 == novo_efeito)).map(|t| t.0).or(Some(id));
            }
        });
    }

    pub(super) fn apagar_transicao_escolhida(&mut self) {
        if let Some(id) = self.tr_ui.selecionada.take() {
            let r = edicao::tirar_transicao_id(&mut self.sessao, id);
            self.depois_de_editar(r);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn previas_saem_de_a_para_b() {
        let v = gerar_previas(32, 18, 5);
        assert_eq!(v.len(), edicao::TRANSICOES.len());
        let a = exemplo(false, 32, 18);
        for (q, (id, _)) in v.iter().zip(edicao::TRANSICOES) {
            assert_eq!(q.len(), 5, "{id}");
            let primeiro = &q[0];
            let px0 = primeiro.pixels[0];
            let esperado = [a.px[0], a.px[1], a.px[2]].map(|v| (v * 255.0).round() as u8);
            assert_eq!([px0.r(), px0.g(), px0.b()], esperado, "{id}: p=0 é o quadro A");
            assert_ne!(q[0].pixels, q[4].pixels, "{id}: o fim é diferente do começo");
        }
    }
}
