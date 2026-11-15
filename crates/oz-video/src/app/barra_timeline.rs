//! Barra de ferramentas da timeline (protótipo v2): dois grupos de botões com ícone, à esquerda
//! do Ímã e do Zoom. Seleção, Navalha, Apagar e Duplicar; Marcador e Keyframe no cursor.

use super::*;

#[derive(Clone, Copy)]
enum Botao {
    Selecao,
    Navalha,
    Apagar,
    Duplicar,
    Marcador,
    Lista,
    Keyframe,
}

fn desenhar(p: &egui::Painter, c: Pos2, b: Botao, cor: Color32) {
    let s = Stroke::new(1.3, cor);
    match b {
        Botao::Selecao => icones::ferramenta(p, Rect::from_center_size(c, vec2(13.0, 13.0)), icones::Ferramenta::Selecao, cor),
        Botao::Navalha => icones::ferramenta(p, Rect::from_center_size(c, vec2(13.0, 13.0)), icones::Ferramenta::Navalha, cor),
        Botao::Apagar => {
            p.line_segment([c + vec2(-6.0, -4.0), c + vec2(6.0, -4.0)], s);
            p.add(egui::Shape::line(vec![c + vec2(-4.5, -4.0), c + vec2(-3.5, 6.0), c + vec2(3.5, 6.0), c + vec2(4.5, -4.0)], s));
            p.add(egui::Shape::line(vec![c + vec2(-2.0, -4.0), c + vec2(-2.0, -6.5), c + vec2(2.0, -6.5), c + vec2(2.0, -4.0)], s));
        }
        Botao::Duplicar => {
            p.rect_stroke(Rect::from_min_size(c + vec2(-2.5, -2.5), vec2(8.5, 8.5)), 1.5, s, StrokeKind::Middle);
            p.add(egui::Shape::line(vec![c + vec2(3.0, -4.5), c + vec2(3.0, -6.0), c + vec2(-6.0, -6.0), c + vec2(-6.0, 3.0), c + vec2(-4.5, 3.0)], s));
        }
        Botao::Marcador => {
            p.add(egui::Shape::closed_line(vec![c + vec2(-4.5, -6.0), c + vec2(4.5, -6.0), c + vec2(4.5, 6.0), c + vec2(0.0, 2.5), c + vec2(-4.5, 6.0)], s));
        }
        Botao::Lista => {
            for k in 0..3 {
                let y = -4.5 + 4.5 * k as f32;
                p.circle_filled(c + vec2(-5.0, y), 1.2, cor);
                p.line_segment([c + vec2(-2.0, y), c + vec2(6.0, y)], s);
            }
        }
        Botao::Keyframe => {
            p.add(egui::Shape::closed_line(vec![c + vec2(0.0, -6.0), c + vec2(6.0, 0.0), c + vec2(0.0, 6.0), c + vec2(-6.0, 0.0)], s));
        }
    }
}

/// Um grupo de botões numa caixa (fundo do campo, borda fina). Devolve qual foi clicado.
fn grupo(ui: &mut Ui, botoes: &[(Botao, &str, bool, bool)]) -> (Option<usize>, Rect) {
    let w = botoes.len() as f32 * 30.0 + 6.0;
    let (r, _) = ui.allocate_exact_size(vec2(w, 30.0), Sense::hover());
    ui.painter().rect(r, f32::from(RAIO) + 1.0, SUPERFICIE_2, Stroke::new(1.0, DIVISOR), StrokeKind::Inside);
    let mut clicado = None;
    for (k, (b, dica, ativo, habilitado)) in botoes.iter().enumerate() {
        let br = Rect::from_min_size(r.min + vec2(3.0 + 30.0 * k as f32, 3.0), vec2(30.0, 24.0));
        let resp = ui.interact(br, ui.id().with(("barra-tl", *dica)), if *habilitado { Sense::click() } else { Sense::hover() });
        let p = ui.painter();
        if *ativo {
            p.rect_filled(br.shrink(1.0), f32::from(RAIO), SELECIONADO);
        } else if resp.hovered() && *habilitado {
            p.rect_filled(br.shrink(1.0), f32::from(RAIO), SUPERFICIE);
        }
        let cor = if !*habilitado {
            Color32::from_gray(0x44)
        } else if *ativo || resp.hovered() {
            TEXTO
        } else {
            TEXTO_FRACO
        };
        desenhar(p, br.center(), *b, cor);
        if resp.hovered() && *habilitado {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, *habilitado, *dica));
        if resp.on_hover_text(*dica).clicked() {
            clicado = Some(k);
        }
    }
    (clicado, r)
}

impl OzVideo {
    pub(super) fn barra_de_ferramentas_timeline(&mut self, ui: &mut Ui) {
        let no_motion = self.motion.is_some();
        let tem_sel = if no_motion { !self.selecao().is_empty() || !self.keys_sel.is_empty() } else { self.selecionado.is_some() };
        ui.spacing_mut().item_spacing.x = 8.0;
        let (um, _) = grupo(
            ui,
            &[
                (Botao::Selecao, "Seleção (V)", self.ferramenta == Ferramenta::Selecao, true),
                (Botao::Navalha, "Navalha (C) · Ctrl+B divide o escolhido no cursor", self.ferramenta == Ferramenta::Navalha, !no_motion),
                (Botao::Apagar, "Apagar o escolhido (Delete)", false, tem_sel),
                (Botao::Duplicar, "Duplicar (Ctrl+D)", false, tem_sel && (no_motion || self.selecionado.is_some())),
            ],
        );
        let lista_aberta = self.lista_marcadores.is_some();
        let (dois, caixa) = grupo(ui, &[(Botao::Marcador, "Marcador com nota no cursor (M)", false, !no_motion), (Botao::Lista, "Lista de marcadores", lista_aberta, !no_motion), (Botao::Keyframe, "Keyframe no cursor em todas as propriedades animadas do escolhido", false, no_motion && self.camada_sel.is_some())]);
        match um {
            Some(0) => self.ferramenta = Ferramenta::Selecao,
            Some(1) => self.ferramenta = Ferramenta::Navalha,
            Some(2) if no_motion => {
                if self.keys_sel.is_empty() {
                    self.apagar_selecao();
                } else {
                    let g = std::mem::take(&mut self.keys_sel);
                    self.editar_motion(true, move |pj, c, mapa| g.iter().map(|(k, t)| oz_ponte::timeline_motion::apagar_keyframes(pj, c, *k, mapa, *t)).sum::<usize>() > 0);
                }
            }
            Some(2) => {
                let todos = self.escolhidos();
                self.selecao.clear();
                let r = edicao::apagar(&mut self.sessao, &todos, false);
                self.depois_de_editar(r);
            }
            Some(3) if no_motion => self.duplicar_selecao(),
            Some(3) => {
                let todos = self.escolhidos();
                let r = edicao::duplicar(&mut self.sessao, &todos);
                self.depois_de_colar(r);
            }
            _ => {}
        }
        match dois {
            Some(0) => self.marcador_no_cursor(),
            Some(1) => self.lista_marcadores = if lista_aberta { None } else { Some(caixa.left_bottom() + vec2(0.0, 6.0)) },
            Some(2) => {
                if let Some(i) = self.camada_sel {
                    let t = self.cursor;
                    self.editar_motion(true, move |pj, c, mp| {
                        let mut ok = false;
                        for prop in Prop::TODAS {
                            if propriedades::ler(pj, c, i, prop, mp, t).is_some_and(|e| e.animada && !e.key_no_cursor) {
                                ok |= propriedades::alternar_key(pj, c, i, prop, mp, t);
                            }
                        }
                        ok
                    });
                }
            }
            _ => {}
        }
        if !no_motion {
            self.lista_de_marcadores(ui.ctx(), dois == Some(1));
        } else {
            self.lista_marcadores = None;
        }
    }
}
