//! Dentro do motion: as duas linhas que marcam o começo e o fim do motion viram alças.
//! Arrastar muda a duração (estica o motion, como puxar as pontas do clipe na timeline).

use super::*;

impl OzVideo {
    pub(super) fn alcas_duracao_motion(&mut self, ui: &mut Ui, area: Rect) {
        let Some(m) = &self.motion else { return };
        let (clip, ini, fim) = (m.clip, m.mapa.inicio_clipe, m.mapa.fim_clipe());
        let id_tmp = egui::Id::new("duracao-motion-arraste");
        let mut soltar: Option<(edicao::Borda, Tick)> = None;
        for (borda, t) in [(edicao::Borda::Inicio, ini), (edicao::Borda::Fim, fim)] {
            let x = self.regua.x(t);
            if !area.x_range().contains(x) {
                continue;
            }
            let r = Rect::from_x_y_ranges((x - 5.0)..=(x + 5.0), area.y_range());
            let resp = ui.interact(r, id_tmp.with(borda == edicao::Borda::Inicio), Sense::drag());
            let guardado: Option<Tick> = ui.data(|d| d.get_temp(id_tmp.with(("t", borda == edicao::Borda::Inicio))));
            if resp.hovered() || resp.dragged() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
            }
            if resp.dragged()
                && let Some(p) = ui.ctx().pointer_interact_pos()
            {
                let q = regua::tick(1.0 / self.fps).0.max(1);
                let novo = Tick((self.regua.tempo(p.x).0 / q) * q);
                let novo = match borda {
                    edicao::Borda::Inicio => Tick(novo.0.clamp(0, fim.0 - q)),
                    edicao::Borda::Fim => Tick(novo.0.max(ini.0 + q)),
                };
                ui.data_mut(|d| d.insert_temp(id_tmp.with(("t", borda == edicao::Borda::Inicio)), novo));
            }
            let mostrado = guardado.unwrap_or(t);
            let xm = self.regua.x(mostrado);
            let forte = resp.hovered() || resp.dragged();
            let p = ui.painter();
            p.vline(xm, area.y_range(), Stroke::new(if forte { 2.5 } else { 1.0 }, COR_MOTION));
            // a alça: um puxador no topo
            p.rect_filled(Rect::from_center_size(Pos2::new(xm, area.top() + 8.0), vec2(8.0, 16.0)), 3.0, COR_MOTION);
            if resp.dragged() {
                let dur = if borda == edicao::Borda::Inicio { fim.0 - mostrado.0 } else { mostrado.0 - ini.0 };
                let g = p.layout_no_wrap(format!("{:.2} s", regua::seg(Tick(dur))).replace('.', ","), tema::mono(10.5), TEXTO);
                let pos = Pos2::new(xm + 8.0, area.top() + 2.0);
                p.rect_filled(Rect::from_min_size(pos, g.size() + vec2(8.0, 4.0)), 4.0, Color32::from_black_alpha(200));
                p.galley(pos + vec2(4.0, 2.0), g, TEXTO);
            }
            resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Other, true, if borda == edicao::Borda::Inicio { "Começo do motion" } else { "Fim do motion" }));
            if resp.drag_stopped()
                && let Some(n) = guardado
            {
                ui.data_mut(|d| d.remove::<Tick>(id_tmp.with(("t", borda == edicao::Borda::Inicio))));
                soltar = Some((borda, Tick(n.0 - t.0)));
            }
        }
        if let Some((borda, delta)) = soltar
            && delta.0 != 0
        {
            let r = edicao::aparar(&mut self.sessao, clip, borda, delta);
            self.depois_de_editar(r);
            // relê o motion com a duração nova
            self.abrir_motion(clip);
        }
    }
}
