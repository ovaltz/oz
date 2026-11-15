//! Som direto no clipe da timeline (como no CapCut): a linha branca é o volume (arrasta para cima
//! e para baixo) e as bolinhas nos cantos de cima puxam o fade de entrada e de saída.

use super::*;

/// Faixa do volume na linha: −40 dB embaixo, +12 dB em cima.
const DB_MIN: f64 = -40.0;
const DB_MAX: f64 = 12.0;

fn y_do_db(r: Rect, db: f64) -> f32 {
    let t = ((db - DB_MIN) / (DB_MAX - DB_MIN)).clamp(0.0, 1.0) as f32;
    r.bottom() - 3.0 - t * (r.height() - 6.0)
}

fn db_do_y(r: Rect, y: f32) -> f64 {
    let t = ((r.bottom() - 3.0 - y) / (r.height() - 6.0)).clamp(0.0, 1.0) as f64;
    // passos de 0,5 dB
    ((DB_MIN + t * (DB_MAX - DB_MIN)) * 2.0).round() / 2.0
}

#[derive(Clone, Copy)]
enum Alca {
    Volume(f64),
    Fade { entrada: bool, seg: f64 },
}

impl OzVideo {
    /// Desenha e trata a linha de volume e as alças de fade dos clipes de áudio.
    pub(super) fn alcas_de_audio(&mut self, ui: &mut Ui, p: &egui::Painter, linhas: &[(String, Rect)]) {
        // arrastando outra coisa (mídia do painel, clipe): as alças não podem roubar o mouse
        let outro_arraste = egui::DragAndDrop::has_any_payload(ui.ctx()) || self.soltar.fantasma.is_some() || ui.ctx().dragged_id().is_some_and(|d| !self.trilhas.iter().flat_map(|t| &t.clipes).any(|c| ["fi", "fo", "vol"].iter().any(|k| egui::Id::new(("audio-alca", c.id.0)).with(*k) == d)));
        if self.arraste.is_some() || self.ferramenta == Ferramenta::Navalha || outro_arraste {
            return;
        }
        let mut aplicar: Option<(ClipId, Alca)> = None;
        let clipes: Vec<(Clipe, Rect)> = self
            .trilhas
            .iter()
            .zip(linhas)
            .flat_map(|(tr, (_, l))| tr.clipes.iter().filter(|c| c.tipo == Tipo::Audio).map(move |c| (c.clone(), *l)))
            .collect();
        for (c, linha) in clipes {
            let r = Rect::from_x_y_ranges(self.regua.x(c.inicio)..=self.regua.x(c.fim), (linha.top() + 6.0)..=(linha.bottom() - 6.0));
            if r.width() < 24.0 || !p.clip_rect().intersects(r) {
                continue;
            }
            let id_tmp = egui::Id::new(("audio-alca", c.id.0));
            let tmp: Option<Alca> = ui.data(|d| d.get_temp(id_tmp));
            let db = match tmp {
                Some(Alca::Volume(v)) => v,
                _ => edicao::volume_do_clipe(&self.sessao, c.id),
            };
            let fade = |entrada: bool| match tmp {
                Some(Alca::Fade { entrada: e, seg }) if e == entrada => seg,
                _ => edicao::fade_do_clipe(&self.sessao, c.id, entrada).unwrap_or(0.0),
            };
            let (fi, fo) = (fade(true), fade(false));
            let px_por_seg = (self.regua.x(Tick(c.inicio.0 + filmcraft_time::TICKS_PER_SECOND as i64)) - self.regua.x(c.inicio)).max(0.001);
            let y = y_do_db(r, db);
            let xi = (r.left() + fi as f32 * px_por_seg).min(r.center().x);
            let xo = (r.right() - fo as f32 * px_por_seg).max(r.center().x);
            let perto = ui.ctx().pointer_hover_pos().is_some_and(|h| r.expand(4.0).contains(h)) || self.selecionado == Some(c.id) || tmp.is_some();
            let cor = if perto { Color32::from_white_alpha(220) } else { Color32::from_white_alpha(70) };

            // a linha: sobe do canto no fade de entrada, reta no volume, desce no fade de saída
            p.add(egui::Shape::line(vec![Pos2::new(r.left(), r.bottom() - 2.0), Pos2::new(xi, y), Pos2::new(xo, y), Pos2::new(r.right(), r.bottom() - 2.0)], Stroke::new(1.2, cor)));

            // alças (as de fade nos cantos de cima, a do volume é a própria linha)
            let ai = Pos2::new(xi.max(r.left() + 5.0), r.top() + 5.0);
            let ao = Pos2::new(xo.min(r.right() - 5.0), r.top() + 5.0);
            let resp_i = ui.interact(Rect::from_center_size(ai, vec2(12.0, 12.0)), id_tmp.with("fi"), Sense::drag());
            let resp_o = ui.interact(Rect::from_center_size(ao, vec2(12.0, 12.0)), id_tmp.with("fo"), Sense::drag());
            let faixa = Rect::from_x_y_ranges((xi + 6.0)..=(xo - 6.0).max(xi + 7.0), (y - 4.0)..=(y + 4.0));
            let resp_v = ui.interact(faixa, id_tmp.with("vol"), Sense::drag());

            for (resp, pos) in [(&resp_i, ai), (&resp_o, ao)] {
                if !perto {
                    continue;
                }
                let forte = resp.hovered() || resp.dragged();
                p.circle(pos, if forte { 4.5 } else { 3.5 }, if forte { TEXTO } else { Color32::from_gray(0xCC) }, Stroke::new(1.0, Color32::from_black_alpha(160)));
            }
            if resp_v.hovered() || resp_v.dragged() {
                p.line_segment([Pos2::new(xi, y), Pos2::new(xo, y)], Stroke::new(2.4, TEXTO));
                let txt = if db >= 0.0 { format!("+{db:.1} dB") } else { format!("{db:.1} dB") };
                let pos = Pos2::new(ui.ctx().pointer_hover_pos().map_or(r.center().x, |h| h.x), y - 10.0);
                let g = p.layout_no_wrap(txt.replace('.', ","), tema::mono(10.5), TEXTO);
                p.rect_filled(Rect::from_center_size(pos, g.size() + vec2(8.0, 4.0)), 4.0, Color32::from_black_alpha(200));
                p.galley(pos - g.size() / 2.0, g, TEXTO);
                ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical);
            }
            for (resp, entrada, seg) in [(&resp_i, true, fi), (&resp_o, false, fo)] {
                if resp.hovered() || resp.dragged() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
                    let g = p.layout_no_wrap(format!("Fade {} {:.1} s", if entrada { "entrada" } else { "saída" }, seg).replace('.', ","), tema::mono(10.5), TEXTO);
                    let pos = Pos2::new(if entrada { xi } else { xo }, r.top() - 10.0);
                    p.rect_filled(Rect::from_center_size(pos, g.size() + vec2(8.0, 4.0)), 4.0, Color32::from_black_alpha(200));
                    p.galley(pos - g.size() / 2.0, g, TEXTO);
                }
            }

            // arrastes: a prévia fica guardada até soltar (um passo só no Ctrl+Z)
            let max_seg = regua::seg(Tick(c.fim.0 - c.inicio.0)) / 2.0;
            if let Some(h) = ui.ctx().pointer_interact_pos() {
                if resp_v.dragged() {
                    ui.data_mut(|d| d.insert_temp(id_tmp, Alca::Volume(db_do_y(r, h.y))));
                }
                for (resp, entrada) in [(&resp_i, true), (&resp_o, false)] {
                    if resp.dragged() {
                        let dx = if entrada { h.x - r.left() } else { r.right() - h.x };
                        let seg = ((dx / px_por_seg) as f64).clamp(0.0, max_seg);
                        let seg = (seg * 10.0).round() / 10.0;
                        ui.data_mut(|d| d.insert_temp(id_tmp, Alca::Fade { entrada, seg }));
                    }
                }
            }
            if resp_v.double_clicked() {
                aplicar = Some((c.id, Alca::Volume(0.0)));
            }
            if (resp_v.drag_stopped() || resp_i.drag_stopped() || resp_o.drag_stopped())
                && let Some(a) = tmp
            {
                aplicar = Some((c.id, a));
                ui.data_mut(|d| d.remove::<Alca>(id_tmp));
            }
            if resp_v.drag_started() || resp_i.drag_started() || resp_o.drag_started() {
                self.selecionado = Some(c.id);
            }
        }
        match aplicar {
            Some((id, Alca::Volume(db))) => {
                let r = edicao::volume(&mut self.sessao, id, db);
                self.depois_de_editar(r);
            }
            Some((id, Alca::Fade { entrada, seg })) => {
                let r = edicao::fade_audio(&mut self.sessao, id, entrada, (seg >= 0.05).then_some(seg));
                self.depois_de_editar(r);
            }
            None => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn volume_ida_e_volta_pela_altura() {
        let r = Rect::from_min_size(Pos2::ZERO, vec2(200.0, 40.0));
        for db in [-40.0, -12.0, 0.0, 6.5, 12.0] {
            assert!((db_do_y(r, y_do_db(r, db)) - db).abs() < 0.51, "{db}");
        }
        assert!(y_do_db(r, 12.0) < y_do_db(r, 0.0), "mais volume fica mais alto");
    }
}
