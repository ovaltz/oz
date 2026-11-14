//! Barras de rolagem da timeline (horizontal: a janela de tempo; vertical: as trilhas quando não
//! cabem) e a divisória arrastável entre a coluna dos nomes das trilhas e a área dos clipes.
//! A largura da coluna fica guardada em `%APPDATA%/oz-video/timeline.json`, junto do layout.

use super::*;

/// Espessura das barras de rolagem.
pub(super) const BARRA: f32 = 10.0;
pub(super) const CABECA_MIN: f32 = 90.0;

fn arquivo() -> Option<std::path::PathBuf> {
    if cfg!(test) {
        return None;
    }
    std::env::var("APPDATA").ok().map(|a| std::path::PathBuf::from(a).join("oz-video").join("timeline.json"))
}

/// Largura salva da coluna dos nomes (ou a padrão).
pub(super) fn carregar_largura_cabeca() -> f32 {
    arquivo()
        .and_then(|a| std::fs::read_to_string(a).ok())
        .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
        .and_then(|v| v["largura_cabeca"].as_f64())
        .map(|v| (v as f32).max(CABECA_MIN))
        .unwrap_or(LARGURA_CABECA)
}

fn salvar_largura_cabeca(l: f32) {
    let Some(a) = arquivo() else { return };
    if let Some(p) = a.parent() {
        let _ = std::fs::create_dir_all(p);
    }
    let _ = std::fs::write(a, json!({ "largura_cabeca": l }).to_string());
}

/// A coluna dos nomes vai de 90 px até 40% da timeline.
pub(super) fn limitar_cabeca(l: f32, largura_timeline: f32) -> f32 {
    l.clamp(CABECA_MIN, (largura_timeline * 0.4).max(CABECA_MIN))
}

/// Corta o texto com "…" só quando não cabe em `largura`.
pub(super) fn caber(p: &egui::Painter, texto: &str, fonte: egui::FontId, largura: f32) -> String {
    let cabe = |t: &str| p.layout_no_wrap(t.to_string(), fonte.clone(), Color32::WHITE).size().x <= largura;
    if cabe(texto) {
        return texto.to_string();
    }
    let chars: Vec<char> = texto.chars().collect();
    let mut n = chars.len();
    while n > 0 {
        n -= 1;
        let t: String = chars[..n].iter().collect::<String>() + "…";
        if cabe(&t) {
            return t;
        }
    }
    "…".into()
}

/// Barra de rolagem fina: `inicio` e `tamanho` em fração (0..1) do conteúdo. Devolve quanto o
/// polegar andou (em fração) quando arrastado.
pub(super) fn barra_rolagem(ui: &Ui, id: egui::Id, r: Rect, horizontal: bool, inicio: f32, tamanho: f32) -> Option<f32> {
    let tamanho = tamanho.clamp(0.0, 1.0);
    if tamanho >= 0.999 {
        return None;
    }
    let comprimento = if horizontal { r.width() } else { r.height() };
    let min_polegar = 24.0_f32.min(comprimento);
    let (a, b) = {
        let t = (tamanho * comprimento).max(min_polegar);
        let livre = (comprimento - t).max(0.0);
        let i = inicio.clamp(0.0, 1.0 - tamanho) / (1.0 - tamanho).max(1e-6) * livre;
        (i, i + t)
    };
    let polegar = if horizontal { Rect::from_x_y_ranges((r.left() + a)..=(r.left() + b), r.y_range()) } else { Rect::from_x_y_ranges(r.x_range(), (r.top() + a)..=(r.top() + b)) };
    let resp = ui.interact(r, id, Sense::click_and_drag());
    let forte = resp.hovered() || resp.dragged();
    let p = ui.painter();
    if forte {
        p.rect_filled(r, 3.0, Color32::from_white_alpha(8));
    }
    p.rect_filled(polegar.shrink(2.0), 3.0, if resp.dragged() { TEXTO_FRACO } else if forte { BORDA_FORTE } else { BORDA });
    // o polegar anda o mesmo que o mouse; clicar fora dele pula para lá
    let livre = (comprimento - (b - a)).max(1.0);
    let escala = (1.0 - tamanho) / livre;
    if resp.dragged() {
        let d = if horizontal { resp.drag_delta().x } else { resp.drag_delta().y };
        if d != 0.0 {
            return Some(d * escala);
        }
    } else if resp.clicked()
        && let Some(pt) = resp.interact_pointer_pos()
    {
        let pos = if horizontal { pt.x - r.left() } else { pt.y - r.top() };
        let centro = (a + b) / 2.0;
        return Some((pos - centro) * escala);
    }
    None
}

impl OzVideo {
    /// Divisória entre os nomes das trilhas e os clipes: arrastar muda a largura da coluna.
    pub(super) fn divisoria_cabeca(&mut self, ui: &Ui, corpo: Rect, x: f32) {
        let r = Rect::from_x_y_ranges((x - 3.0)..=(x + 3.0), corpo.y_range());
        let resp = ui.interact(r, ui.id().with("divisoria_cabeca"), Sense::drag());
        if resp.hovered() || resp.dragged() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
            ui.painter().vline(x, corpo.y_range(), Stroke::new(if resp.dragged() { 2.0 } else { 1.0 }, if resp.dragged() { DESTAQUE } else { BORDA_FORTE }));
        } else {
            ui.painter().vline(x, corpo.y_range(), Stroke::new(1.0, DIVISOR_FRACO));
        }
        if resp.dragged() {
            self.largura_cabeca = limitar_cabeca(self.largura_cabeca + resp.drag_delta().x, corpo.width());
        }
        if resp.drag_stopped() {
            salvar_largura_cabeca(self.largura_cabeca);
        }
    }

    /// Barra horizontal: a janela de tempo dentro do vídeo inteiro (junto com o zoom).
    pub(super) fn barra_tempo(&mut self, ui: &Ui, r: Rect, largura_pista: f32) {
        let visivel = f64::from(largura_pista / self.regua.px_por_seg.max(0.001));
        let total = (regua::seg(self.duracao) + visivel * 0.25).max(visivel).max(self.regua.inicio_seg + visivel);
        let inicio = (self.regua.inicio_seg.max(0.0) / total) as f32;
        if let Some(d) = barra_rolagem(ui, ui.id().with("rolagem_tempo"), r, true, inicio, (visivel / total) as f32) {
            self.regua.inicio_seg = (self.regua.inicio_seg + f64::from(d) * total).clamp(0.0, (total - visivel).max(0.0));
        }
    }

    /// Roda do mouse sobre a coluna dos nomes (trilhas ou camadas do motion): rola na vertical.
    pub(super) fn roda_nas_cabecas(&mut self, ui: &Ui, cabecas: Rect) {
        if !ui.rect_contains_pointer(cabecas) {
            return;
        }
        let (rolagem, zoom) = ui.input(|i| (i.smooth_scroll_delta, i.zoom_delta()));
        let roda = if rolagem.y.abs() >= rolagem.x.abs() { rolagem.y } else { rolagem.x };
        if zoom == 1.0 && roda != 0.0 {
            let (total, visivel) = self.trilhas_altura;
            self.rolagem_trilhas = rolar_vertical(self.rolagem_trilhas, roda, total, visivel);
        }
    }

    /// Barra vertical das trilhas (só quando não cabem na altura).
    pub(super) fn barra_trilhas(&mut self, ui: &Ui, r: Rect, total: f32, visivel: f32) {
        if total <= visivel + 0.5 {
            return;
        }
        if let Some(d) = barra_rolagem(ui, ui.id().with("rolagem_trilhas"), r, false, self.rolagem_trilhas / total, visivel / total) {
            self.rolagem_trilhas = (self.rolagem_trilhas + d * total).clamp(0.0, total - visivel);
        }
    }
}

/// Nova rolagem vertical depois de girar a roda (`roda` > 0 sobe), presa entre o topo e o fim.
pub(super) fn rolar_vertical(atual: f32, roda: f32, total: f32, visivel: f32) -> f32 {
    (atual - roda).clamp(0.0, (total - visivel).max(0.0))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn roda_nas_cabecas_rola_e_para_nas_pontas() {
        assert_eq!(rolar_vertical(0.0, -40.0, 300.0, 200.0), 40.0);
        assert_eq!(rolar_vertical(90.0, -40.0, 300.0, 200.0), 100.0, "não passa do fim");
        assert_eq!(rolar_vertical(10.0, 40.0, 300.0, 200.0), 0.0, "não passa do topo");
        assert_eq!(rolar_vertical(0.0, -40.0, 150.0, 200.0), 0.0, "cabendo tudo, não rola");
    }

    #[test]
    fn limites_da_coluna_dos_nomes() {
        assert_eq!(limitar_cabeca(40.0, 1000.0), CABECA_MIN);
        assert_eq!(limitar_cabeca(600.0, 1000.0), 400.0);
        assert_eq!(limitar_cabeca(200.0, 1000.0), 200.0);
    }
}
