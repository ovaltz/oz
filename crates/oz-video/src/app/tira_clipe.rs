//! Miniaturas dentro dos clipes de vídeo na timeline (tira de quadros, como no CapCut): o
//! conteúdo aparece mesmo quando o nome do arquivo não diz o que é.

use super::*;

/// Uma fatia da tira: onde desenhar, a textura e o recorte dela.
pub(super) type Fatia = (Rect, egui::TextureId, Rect);

impl OzVideo {
    /// As fatias da tira do clipe `c` desenhado em `r` (a tela começa em `ini`, a mídia em
    /// `fonte_ini` segundos). Pede as que faltam ao servidor de quadros.
    pub(super) fn tira_do_clipe(&self, ctx: &egui::Context, c: &Clipe, r: Rect, fonte_ini: f64) -> Vec<Fatia> {
        if c.tipo != Tipo::Video || r.width() < 24.0 || r.height() < 14.0 {
            return Vec::new();
        }
        let visivel = r.intersect(ctx.content_rect());
        if visivel.width() <= 0.0 {
            return Vec::new();
        }
        let larg = (r.height() * 16.0 / 9.0).max(16.0);
        let px_seg = self.regua.px_por_seg.max(0.001);
        // passo da tira em segundos de mídia, arredondado para reaproveitar quadros no zoom
        let passo_seg = (larg / px_seg) as f64 * c.velocidade.abs().max(0.01);
        let passo_q = [0.5, 1.0, 2.0, 5.0, 10.0, 30.0, 60.0, 120.0, 300.0].into_iter().find(|p| *p >= passo_seg).unwrap_or(600.0);
        let mut v = Vec::new();
        let mut x = r.left();
        let mut pedidos = 0;
        while x < r.right() {
            let fim = (x + larg).min(r.right());
            if fim >= visivel.left() && x <= visivel.right() {
                let seg = fonte_ini + ((x - r.left()) / px_seg) as f64 * c.velocidade;
                let seg_q = (seg / passo_q).floor() * passo_q;
                let chave = egui::Id::new(("tira", c.item.0, (seg_q * 1000.0) as i64));
                let tex = ctx.data(|d| d.get_temp::<egui::TextureHandle>(chave));
                let tex = match tex {
                    Some(t) => Some(t),
                    None if pedidos < 6 => {
                        pedidos += 1;
                        self.quadros.miniatura_item(&self.sessao, c.item, crate::regua::tick(seg_q.max(0.0)), 120.0).map(|img| {
                            let t = ctx.load_texture(format!("tira{}-{}", c.item.0, (seg_q * 1000.0) as i64), quadros::para_tela(&img), TextureOptions::LINEAR);
                            ctx.data_mut(|d| d.insert_temp(chave, t.clone()));
                            t
                        })
                    }
                    None => None,
                };
                match tex {
                    Some(t) => {
                        let fatia = Rect::from_min_max(Pos2::new(x, r.top()), Pos2::new(fim, r.bottom()));
                        // a imagem cobre a fatia mantendo a proporção; a última corta à direita
                        let [w, h] = t.size();
                        let ia = w as f32 / h.max(1) as f32;
                        let ra = larg / r.height();
                        let (u0, u1, v0, v1) = if ia > ra { let f = ra / ia; (0.5 - f / 2.0, 0.5 + f / 2.0, 0.0, 1.0) } else { let f = ia / ra; (0.0, 1.0, 0.5 - f / 2.0, 0.5 + f / 2.0) };
                        let corte = (fim - x) / larg;
                        v.push((fatia, t.id(), Rect::from_min_max(Pos2::new(u0, v0), Pos2::new(u0 + (u1 - u0) * corte, v1))));
                    }
                    None => ctx.request_repaint_after(std::time::Duration::from_millis(120)),
                }
            }
            x = fim;
        }
        v
    }
}

/// Desenha a tira escurecida (o nome continua legível por cima).
pub(super) fn desenhar_tira(p: &egui::Painter, fatias: &[Fatia]) {
    for (r, id, uv) in fatias {
        p.image(*id, *r, *uv, Color32::from_gray(150));
        p.vline(r.right(), r.y_range(), Stroke::new(1.0, Color32::from_black_alpha(90)));
    }
}
