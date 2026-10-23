//! Identidade visual do OZ Studio: monocromática (preto, cinzas, branco como destaque).
//! Cor só no conteúdo (clipes, a arte do usuário) e em status. Valores do protótipo aprovado
//! (`docs/prototipo/`), os mesmos do OZ Vídeo.

use egui::{Color32, FontData, FontDefinitions, FontFamily, FontId, TextStyle};

pub const FUNDO: Color32 = Color32::from_rgb(0x0A, 0x0A, 0x0A);
pub const FUNDO_VISOR: Color32 = Color32::from_rgb(0x07, 0x07, 0x07);
pub const SUPERFICIE: Color32 = Color32::from_rgb(0x14, 0x14, 0x14);
pub const SUPERFICIE_2: Color32 = Color32::from_rgb(0x12, 0x12, 0x12);
pub const SELECIONADO: Color32 = Color32::from_rgb(0x1E, 0x1E, 0x1E);
pub const DIVISOR: Color32 = Color32::from_rgb(0x1C, 0x1C, 0x1C);
pub const DIVISOR_FRACO: Color32 = Color32::from_rgb(0x16, 0x16, 0x16);
pub const BORDA: Color32 = Color32::from_rgb(0x26, 0x26, 0x26);
pub const BORDA_FORTE: Color32 = Color32::from_rgb(0x3A, 0x3A, 0x3A);
pub const TEXTO: Color32 = Color32::from_rgb(0xED, 0xED, 0xED);
pub const TEXTO_2: Color32 = Color32::from_rgb(0xD4, 0xD4, 0xD4);
pub const TEXTO_FRACO: Color32 = Color32::from_rgb(0xA3, 0xA3, 0xA3);
pub const ROTULO: Color32 = Color32::from_rgb(0x8C, 0x8C, 0x8C);
pub const DESTAQUE: Color32 = Color32::from_rgb(0xF2, 0xF2, 0xF2);
/// Guias do ímã e alinhamento (cor de status, não de enfeite).
pub const GUIA: Color32 = Color32::from_rgb(0xF5, 0xD9, 0x0A);
/// Erro (status).
pub const ERRO: Color32 = Color32::from_rgb(0xE5, 0x48, 0x4D);

/// Família da fonte monoespaçada dos rótulos pequenos em maiúsculas.
pub fn mono(tamanho: f32) -> FontId {
    FontId::new(tamanho, FontFamily::Monospace)
}

/// Fonte da marca ("oz design"): After, a fonte do OZ.
pub fn marca(tamanho: f32) -> FontId {
    FontId::new(tamanho, FontFamily::Name("marca".into()))
}

pub fn forte(tamanho: f32) -> FontId {
    FontId::new(tamanho, FontFamily::Name("forte".into()))
}

/// Rótulo pequeno em maiúsculas espaçadas ("PROPRIEDADES", "CAMADAS · 6").
pub fn rotulo(ui: &mut egui::Ui, texto: &str) {
    let espacado: String = texto.to_uppercase().chars().flat_map(|c| [c, '\u{2009}']).collect();
    ui.label(egui::RichText::new(espacado.trim_end()).font(mono(10.5)).color(ROTULO));
}

/// Começo de uma seção de painel: espaço, uma linha fina e o rótulo.
pub fn secao(ui: &mut egui::Ui, texto: &str) {
    divisoria(ui);
    rotulo(ui, texto);
    ui.add_space(2.0);
}

/// Espaço e uma linha fina entre duas seções de painel.
pub fn divisoria(ui: &mut egui::Ui) {
    ui.add_space(12.0);
    let largura = ui.available_width();
    let (r, _) = ui.allocate_exact_size(egui::vec2(largura, 1.0), egui::Sense::hover());
    ui.painter().hline(r.x_range(), r.center().y, egui::Stroke::new(1.0, DIVISOR));
    ui.add_space(10.0);
}

pub fn aplicar(ctx: &egui::Context) {
    // Ctrl + = / Ctrl + − são do zoom do documento, não da escala da interface
    ctx.options_mut(|o| o.zoom_with_keyboard = false);
    let mut fontes = FontDefinitions::default();
    let mut add = |nome: &str, bytes: &'static [u8]| {
        fontes.font_data.insert(nome.into(), FontData::from_static(bytes).into());
    };
    add("inter", include_bytes!("../../../assets/fonts/Inter-Regular.ttf"));
    add("inter-semibold", include_bytes!("../../../assets/fonts/Inter-SemiBold.ttf"));
    add("inter-bold", include_bytes!("../../../assets/fonts/Inter-Bold.ttf"));
    add("jetbrains", include_bytes!("../../../assets/fonts/JetBrainsMono-Regular.ttf"));
    // After: a fonte da marca do OZ (assets da suíte)
    add("after", include_bytes!("../../../assets/fonts/After-Regular.ttf"));
    fontes.families.entry(FontFamily::Proportional).or_default().insert(0, "inter".into());
    fontes.families.entry(FontFamily::Monospace).or_default().insert(0, "jetbrains".into());
    fontes.families.insert(FontFamily::Name("forte".into()), vec!["inter-semibold".into(), "inter".into()]);
    fontes.families.insert(FontFamily::Name("marca".into()), vec!["after".into(), "inter-bold".into(), "inter".into()]);
    ctx.set_fonts(fontes);

    let mut estilo = (*ctx.global_style()).clone();
    estilo.text_styles = [
        (TextStyle::Small, FontId::proportional(10.5)),
        (TextStyle::Body, FontId::proportional(12.5)),
        (TextStyle::Button, FontId::proportional(12.0)),
        (TextStyle::Heading, FontId::new(14.5, FontFamily::Name("forte".into()))),
        (TextStyle::Monospace, mono(10.5)),
    ]
    .into();
    let v = &mut estilo.visuals;
    v.dark_mode = true;
    v.panel_fill = FUNDO;
    v.window_fill = SUPERFICIE;
    v.extreme_bg_color = SUPERFICIE_2;
    v.faint_bg_color = SUPERFICIE;
    v.override_text_color = Some(TEXTO);
    v.selection.bg_fill = SELECIONADO;
    v.selection.stroke = egui::Stroke::new(1.0, DESTAQUE);
    for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.noninteractive] {
        w.corner_radius = egui::CornerRadius::same(255);
    }
    v.widgets.inactive.bg_fill = SUPERFICIE;
    v.widgets.inactive.weak_bg_fill = SUPERFICIE;
    v.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, BORDA);
    v.widgets.hovered.weak_bg_fill = SELECIONADO;
    v.widgets.hovered.bg_fill = SELECIONADO;
    v.widgets.hovered.bg_stroke = egui::Stroke::new(1.0, BORDA_FORTE);
    v.widgets.active.weak_bg_fill = DESTAQUE;
    v.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0, DIVISOR);
    // respiro: itens e botões um pouco mais afastados e mais altos que o padrão do egui
    estilo.spacing.item_spacing = egui::vec2(8.0, 7.0);
    estilo.spacing.button_padding = egui::vec2(10.0, 5.0);
    estilo.spacing.interact_size = egui::vec2(36.0, 24.0);
    estilo.spacing.icon_width = 12.0;
    estilo.spacing.icon_width_inner = 6.0;
    estilo.spacing.slider_rail_height = 4.0;
    ctx.set_global_style(estilo);
}
