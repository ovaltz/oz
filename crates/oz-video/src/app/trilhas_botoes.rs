//! Botões na cabeça de cada trilha (como no CapCut): ocultar (vídeo) ou silenciar (áudio) e
//! travar. Cada clique é um passo do Ctrl+Z.

use super::*;

#[derive(Clone, Copy)]
pub(super) enum AcaoTrilha {
    Ver(bool),
    Som(bool),
    Travar(bool),
}

#[derive(Clone, Copy, Default)]
pub(super) struct EstadoTrilha {
    pub visivel: bool,
    pub mudo: bool,
    pub travada: bool,
}

fn icone(p: &egui::Painter, c: Pos2, qual: u8, desligado: bool, cor: Color32) {
    let s = Stroke::new(1.3, cor);
    match qual {
        // olho
        0 => {
            let pts: Vec<Pos2> = (0..=16).map(|k| {
                let a = std::f32::consts::PI * k as f32 / 16.0;
                c + vec2(-6.5 * a.cos(), -3.8 * a.sin())
            }).chain((0..=16).map(|k| {
                let a = std::f32::consts::PI * k as f32 / 16.0;
                c + vec2(6.5 * a.cos(), 3.8 * a.sin())
            })).collect();
            p.add(egui::Shape::closed_line(pts, s));
            p.circle_filled(c, 1.8, cor);
        }
        // alto-falante
        1 => {
            p.add(egui::Shape::closed_line(vec![c + vec2(-6.0, -2.0), c + vec2(-3.0, -2.0), c + vec2(1.0, -5.5), c + vec2(1.0, 5.5), c + vec2(-3.0, 2.0), c + vec2(-6.0, 2.0)], s));
            if !desligado {
                p.line_segment([c + vec2(3.5, -2.5), c + vec2(3.5, 2.5)], s);
                p.line_segment([c + vec2(5.8, -4.5), c + vec2(5.8, 4.5)], s);
            }
        }
        // cadeado
        _ => {
            p.rect_stroke(Rect::from_center_size(c + vec2(0.0, 1.8), vec2(9.0, 7.0)), 1.5, s, StrokeKind::Middle);
            let alca = if desligado { vec2(2.5, 0.0) } else { vec2(0.0, 0.0) };
            p.add(egui::Shape::line(vec![c + vec2(-2.8, -1.7) + alca, c + vec2(-2.8, -4.0) + alca, c + vec2(2.8, -4.0) + alca, c + vec2(2.8, -1.7) + alca], s));
        }
    }
    // ocultar e silenciar: um risco por cima quando desligados
    if desligado && qual < 2 {
        p.line_segment([c + vec2(-6.5, 5.5), c + vec2(6.5, -5.5)], Stroke::new(1.5, cor));
    }
}

impl OzVideo {
    pub(super) fn estado_da_trilha(&self, sigla: &str) -> EstadoTrilha {
        let Some(q) = self.sessao.active_sequence() else { return EstadoTrilha { visivel: true, ..Default::default() } };
        let n: usize = sigla[1..].parse().unwrap_or(1);
        let t = if sigla.starts_with('V') { q.video_tracks.get(n - 1) } else { q.audio_tracks.get(n - 1) };
        t.map_or(EstadoTrilha { visivel: true, ..Default::default() }, |t| EstadoTrilha { visivel: t.enabled, mudo: t.muted, travada: t.locked })
    }

    /// Desenha os botões à direita da cabeça da trilha. Devolve a largura usada.
    pub(super) fn botoes_da_trilha(&self, ui: &mut Ui, cab: Rect, sigla: &str, acoes: &mut Vec<(String, AcaoTrilha)>) -> f32 {
        if cab.width() < 120.0 {
            return 0.0;
        }
        let e = self.estado_da_trilha(sigla);
        let video = sigla.starts_with('V');
        let botoes: [(u8, bool, &str, AcaoTrilha); 2] = [
            if video { (0, !e.visivel, "Ocultar a trilha", AcaoTrilha::Ver(!e.visivel)) } else { (1, e.mudo, "Silenciar a trilha", AcaoTrilha::Som(!e.mudo)) },
            (2, e.travada, "Travar a trilha (nada nela se mexe)", AcaoTrilha::Travar(!e.travada)),
        ];
        let mut x = cab.right() - 10.0;
        for (qual, desligado, dica, acao) in botoes.into_iter().rev() {
            let r = Rect::from_center_size(Pos2::new(x - 11.0, cab.center().y), vec2(22.0, 22.0));
            let resp = ui.interact(r, egui::Id::new(("botao-trilha", sigla, qual)), Sense::click());
            if resp.hovered() {
                ui.painter().rect_filled(r, 5.0, SUPERFICIE_2);
            }
            let ativo = desligado; // marcado = trilha oculta/silenciada/travada
            let cor = if ativo { DESTAQUE } else if resp.hovered() { TEXTO } else { TEXTO_FRACO };
            icone(ui.painter(), r.center(), qual, desligado && qual < 2, cor);
            resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, ativo, format!("{dica} {sigla}")));
            if resp.on_hover_text(dica).clicked() {
                acoes.push((sigla.to_string(), acao));
            }
            x = r.left() - 2.0;
        }
        cab.right() - x
    }

    pub(super) fn aplicar_acoes_trilhas(&mut self, acoes: Vec<(String, AcaoTrilha)>) {
        for (sigla, a) in acoes {
            let v = match a {
                AcaoTrilha::Ver(x) => json!({"track": sigla, "enabled": x}),
                AcaoTrilha::Som(x) => json!({"track": sigla, "muted": x}),
                AcaoTrilha::Travar(x) => json!({"track": sigla, "locked": x}),
            };
            let r = self.sessao.execute("timeline.setTrack", v).map(|_| ()).map_err(|e| e.to_string());
            self.depois_de_editar(r);
        }
    }
}
