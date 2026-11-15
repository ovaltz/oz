//! Lado esquerdo do modo normal no estilo CapCut (protótipo v3): categorias com ícone em cima,
//! o que entra no projeto. Como editar fica à direita.

use super::*;

const CATS: [(AbaEsquerda, &str, &str); 7] = [
    (AbaEsquerda::Midia, "Mídia", "Vídeos, imagens e sons do projeto"),
    (AbaEsquerda::Camadas, "Camadas", "Tudo o que está na timeline"),
    (AbaEsquerda::Texto, "Texto", "Textos animados prontos (OZ Textos)"),
    (AbaEsquerda::Presets, "Presets", "Títulos, tarjas, vinhetas e motions prontos"),
    (AbaEsquerda::Looks, "Looks", "Looks de cor e pós-produção (OZ Looks)"),
    (AbaEsquerda::Transicoes, "Transições", "Arraste para o corte entre dois clipes"),
    (AbaEsquerda::Legendas, "Legendas", "Estilos de legenda automática"),
];

/// Qual pack aparece em cada categoria.
pub(super) fn pack_na_aba(nome: &str, aba: AbaEsquerda) -> bool {
    let textos = nome == crate::presets_texto::NOME_PACK;
    let looks = nome == crate::presets_motion::NOME_PACK_LOOKS;
    match aba {
        AbaEsquerda::Texto => textos,
        AbaEsquerda::Looks => looks,
        _ => !textos && !looks,
    }
}

fn icone(p: &egui::Painter, c: Pos2, a: AbaEsquerda, cor: Color32) {
    let s = Stroke::new(1.4, cor);
    match a {
        AbaEsquerda::Midia => {
            p.rect_stroke(Rect::from_center_size(c, vec2(16.0, 12.0)), 2.0, s, StrokeKind::Middle);
            p.add(egui::Shape::convex_polygon(vec![c + vec2(-2.0, -3.0), c + vec2(3.5, 0.0), c + vec2(-2.0, 3.0)], cor, Stroke::NONE));
        }
        AbaEsquerda::Camadas => {
            for k in 0..3 {
                let y = -4.5 + 4.5 * k as f32;
                p.add(egui::Shape::closed_line(vec![c + vec2(-7.0, y), c + vec2(0.0, y - 2.5), c + vec2(7.0, y), c + vec2(0.0, y + 2.5)], s));
            }
        }
        AbaEsquerda::Texto => {
            p.line_segment([c + vec2(-6.0, -6.0), c + vec2(6.0, -6.0)], s);
            p.line_segment([c + vec2(0.0, -6.0), c + vec2(0.0, 7.0)], s);
        }
        AbaEsquerda::Presets => {
            for (dx, dy) in [(-4.0, -4.0), (4.0, -4.0), (-4.0, 4.0), (4.0, 4.0)] {
                p.rect_stroke(Rect::from_center_size(c + vec2(dx, dy), vec2(6.0, 6.0)), 1.5, s, StrokeKind::Middle);
            }
        }
        AbaEsquerda::Looks => {
            p.circle_stroke(c + vec2(-3.0, -1.5), 5.0, s);
            p.circle_stroke(c + vec2(3.0, -1.5), 5.0, s);
            p.circle_stroke(c + vec2(0.0, 3.5), 5.0, s);
        }
        AbaEsquerda::Transicoes => {
            p.rect_stroke(Rect::from_center_size(c + vec2(-3.5, 0.0), vec2(8.0, 12.0)), 1.5, s, StrokeKind::Middle);
            p.rect_stroke(Rect::from_center_size(c + vec2(3.5, 0.0), vec2(8.0, 12.0)), 1.5, s, StrokeKind::Middle);
        }
        AbaEsquerda::Legendas => {
            p.rect_stroke(Rect::from_center_size(c, vec2(16.0, 12.0)), 2.0, s, StrokeKind::Middle);
            p.line_segment([c + vec2(-5.0, 1.0), c + vec2(1.0, 1.0)], s);
            p.line_segment([c + vec2(-5.0, 3.5), c + vec2(5.0, 3.5)], s);
        }
    }
}

/// A barra de categorias. Devolve a categoria escolhida.
pub(super) fn barra(ui: &mut Ui, atual: AbaEsquerda) -> AbaEsquerda {
    let mut nova = atual;
    let w = ui.available_width();
    let (r, _) = ui.allocate_exact_size(vec2(w, 40.0), Sense::hover());
    let cada = w / CATS.len() as f32;
    for (k, (a, nome, dica)) in CATS.iter().enumerate() {
        let br = Rect::from_min_size(Pos2::new(r.left() + cada * k as f32, r.top()), vec2(cada, r.height())).shrink(1.0);
        let resp = ui.interact(br, ui.id().with(("cat-esq", *nome)), Sense::click());
        let ativa = *a == atual;
        if ativa {
            ui.painter().rect_filled(br, f32::from(RAIO), SELECIONADO);
        } else if resp.hovered() {
            ui.painter().rect_filled(br, f32::from(RAIO), SUPERFICIE_2);
        }
        let cor = if ativa || resp.hovered() { TEXTO } else { TEXTO_FRACO };
        // coluna estreita: só o ícone (o nome fica na dica), nada de letra minúscula encavalada
        let so_icone = cada < 54.0;
        icone(ui.painter(), Pos2::new(br.center().x, if so_icone { br.center().y } else { br.top() + 13.0 }), *a, cor);
        // o nome encolhe até caber na coluna (painel estreito)
        let mut tam = 10.5;
        while tam > 8.0 && ui.painter().layout_no_wrap(nome.to_string(), egui::FontId::proportional(tam), cor).size().x > br.width() - 6.0 {
            tam -= 0.5;
        }
        let fonte = egui::FontId::proportional(tam);
        if !so_icone {
            ui.painter().text(Pos2::new(br.center().x, br.bottom() - 7.0), Align2::CENTER_CENTER, *nome, fonte, cor);
        }
        if resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, ativa, *nome));
        if resp.on_hover_text(*dica).clicked() {
            nova = *a;
        }
    }
    ui.painter().hline(r.x_range(), r.bottom() + 4.0, Stroke::new(1.0, DIVISOR));
    ui.add_space(2.0);
    nova
}
