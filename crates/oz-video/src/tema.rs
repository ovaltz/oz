//! Identidade visual do OZ Studio: monocromática (preto, cinzas, branco como destaque).
//! Cor só nos clipes da timeline, por tipo, e em status. Valores do protótipo aprovado.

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
pub const CURSOR: Color32 = Color32::WHITE;
/// Guia do ímã (cor de status, não de enfeite).
pub const GUIA: Color32 = Color32::from_rgb(0xF5, 0xD9, 0x0A);

/// Cor de cada tipo de clipe na timeline (trocável pelo usuário no futuro).
pub const COR_VIDEO: Color32 = Color32::from_rgb(0x4E, 0x79, 0xAD);
pub const COR_AUDIO: Color32 = Color32::from_rgb(0x3F, 0x6F, 0x94);
pub const COR_MOTION: Color32 = Color32::from_rgb(0x9A, 0x6C, 0xC4);
/// Barra de camada dentro da timeline de motion.
pub const MOTION_BARRA: Color32 = Color32::from_rgb(0x2A, 0x20, 0x36);
pub const MOTION_BORDA: Color32 = Color32::from_rgb(0x6F, 0x4E, 0x8E);

/// Família da fonte monoespaçada dos rótulos pequenos em maiúsculas.
pub fn mono(tamanho: f32) -> FontId {
    FontId::new(tamanho, FontFamily::Monospace)
}

/// Fonte da marca ("oz vídeo"): After, a fonte do OZ.
pub fn marca(tamanho: f32) -> FontId {
    FontId::new(tamanho, FontFamily::Name("marca".into()))
}

/// Anton (preset de legenda "Impacto").
pub fn anton(tamanho: f32) -> FontId {
    FontId::new(tamanho, FontFamily::Name("anton".into()))
}

pub fn forte(tamanho: f32) -> FontId {
    FontId::new(tamanho, FontFamily::Name("forte".into()))
}

pub fn aplicar(ctx: &egui::Context) {
    // Ctrl + = / Ctrl + − são do zoom da timeline, não da escala da interface
    ctx.options_mut(|o| o.zoom_with_keyboard = false);
    let mut fontes = FontDefinitions::default();
    let mut add = |nome: &str, bytes: &'static [u8]| {
        fontes.font_data.insert(nome.into(), FontData::from_static(bytes).into());
    };
    add("inter", include_bytes!("../../../assets/fonts/Inter-Regular.ttf"));
    add("inter-semibold", include_bytes!("../../../assets/fonts/Inter-SemiBold.ttf"));
    add("jetbrains", include_bytes!("../../../assets/fonts/JetBrainsMono-Regular.ttf"));
    add("inter-bold", include_bytes!("../../../assets/fonts/Inter-Bold.ttf"));
    // After: a fonte da marca do OZ (assets da suíte)
    add("after", include_bytes!("../../../assets/fonts/After-Regular.ttf"));
    // Anton: a fonte dos presets de legenda "Impacto" (OFL)
    add("anton", include_bytes!("../../../assets/fonts/Anton-Regular.ttf"));
    fontes.families.entry(FontFamily::Proportional).or_default().insert(0, "inter".into());
    fontes.families.entry(FontFamily::Monospace).or_default().insert(0, "jetbrains".into());
    fontes.families.insert(FontFamily::Name("forte".into()), vec!["inter-semibold".into(), "inter".into()]);
    fontes.families.insert(FontFamily::Name("marca".into()), vec!["after".into(), "inter-bold".into(), "inter".into()]);
    fontes.families.insert(FontFamily::Name("anton".into()), vec!["anton".into(), "inter".into()]);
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
    // controles mais baixos e leves (botão, caixa de marcar, régua do slider)
    estilo.spacing.button_padding = egui::vec2(10.0, 4.0);
    estilo.spacing.interact_size = egui::vec2(36.0, 20.0);
    estilo.spacing.icon_width = 12.0;
    estilo.spacing.icon_width_inner = 6.0;
    estilo.spacing.slider_rail_height = 4.0;
    ctx.set_global_style(estilo);
}
