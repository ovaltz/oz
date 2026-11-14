//! Identidade visual do OZ Studio: tons de cinza (preto, cinzas, branco como destaque), com cada
//! função num painel próprio, de cantos pouco arredondados e espaço entre eles (protótipo v2,
//! aprovado em 14/11: `docs/prototipo/v2/`). Cor só para status.

use egui::{Color32, FontData, FontDefinitions, FontFamily, FontId, TextStyle};

pub const FUNDO: Color32 = Color32::from_rgb(0x08, 0x08, 0x0A);
/// Fundo de cada painel (o "cartão" sobre o FUNDO).
pub const PAINEL: Color32 = Color32::from_rgb(0x13, 0x13, 0x16);
/// Raio dos painéis e dos controles (pouco arredondado, como no protótipo v2).
pub const RAIO_PAINEL: u8 = 10;
pub const RAIO: u8 = 6;
pub const FUNDO_VISOR: Color32 = Color32::from_rgb(0x0B, 0x0B, 0x0D);
pub const SUPERFICIE: Color32 = Color32::from_rgb(0x1A, 0x1A, 0x1E);
pub const SUPERFICIE_2: Color32 = Color32::from_rgb(0x0E, 0x0E, 0x10);
pub const SELECIONADO: Color32 = Color32::from_rgb(0x24, 0x24, 0x29);
pub const DIVISOR: Color32 = Color32::from_rgb(0x22, 0x22, 0x27);
pub const DIVISOR_FRACO: Color32 = Color32::from_rgb(0x1B, 0x1B, 0x1F);
pub const BORDA: Color32 = Color32::from_rgb(0x2A, 0x2A, 0x30);
pub const BORDA_FORTE: Color32 = Color32::from_rgb(0x3E, 0x3E, 0x45);
pub const TEXTO: Color32 = Color32::from_rgb(0xF2, 0xF2, 0xF3);
pub const TEXTO_2: Color32 = Color32::from_rgb(0xD4, 0xD4, 0xD8);
pub const TEXTO_FRACO: Color32 = Color32::from_rgb(0xA6, 0xA6, 0xAD);
pub const ROTULO: Color32 = Color32::from_rgb(0x86, 0x86, 0x8E);
pub const DESTAQUE: Color32 = Color32::from_rgb(0xEC, 0xEC, 0xEE);
pub const CURSOR: Color32 = Color32::WHITE;
/// Guia do ímã (cor de status, não de enfeite).
pub const GUIA: Color32 = Color32::from_rgb(0xF5, 0xD9, 0x0A);

/// Cor de cada tipo de clipe na timeline (trocável pelo usuário no futuro).
pub const COR_VIDEO: Color32 = Color32::from_rgb(0x6E, 0x6E, 0x78);
pub const COR_AUDIO: Color32 = Color32::from_rgb(0x5E, 0x5E, 0x66);
pub const COR_MOTION: Color32 = Color32::from_rgb(0xC4, 0xC4, 0xCA);
/// Barra de camada dentro da timeline de motion.
pub const MOTION_BARRA: Color32 = Color32::from_rgb(0x24, 0x24, 0x29);
pub const MOTION_BORDA: Color32 = Color32::from_rgb(0x5A, 0x5A, 0x62);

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
    v.panel_fill = PAINEL;
    v.window_fill = PAINEL;
    v.window_corner_radius = egui::CornerRadius::same(RAIO_PAINEL);
    v.window_stroke = egui::Stroke::new(1.0, BORDA);
    v.menu_corner_radius = egui::CornerRadius::same(8);
    v.extreme_bg_color = SUPERFICIE_2;
    v.faint_bg_color = SUPERFICIE;
    v.override_text_color = Some(TEXTO);
    v.selection.bg_fill = SELECIONADO;
    v.selection.stroke = egui::Stroke::new(1.0, DESTAQUE);
    for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.noninteractive] {
        w.corner_radius = egui::CornerRadius::same(RAIO);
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
