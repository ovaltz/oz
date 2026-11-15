//! Seletor de cor único do app: o seletor do egui + linha HEXA para digitar + copiar/colar
//! (botões e Ctrl+C / Ctrl+V com o seletor aberto) + conta-gotas que pega a cor de um ponto do
//! visor. Todas as cores aqui são `[f32; 4]` lineares, sem pré-multiplicar (como o
//! `color_edit_button_rgba_unmultiplied` do egui); o HEXA é sRGB, como em qualquer programa.
//!
//! O conta-gotas guarda o pedido na memória do egui (`ContaGotas`): o botão liga, o visor
//! (`OzVideo::conta_gotas_no_visor`) mostra a lupa, e o clique devolve a cor para quem pediu.

use std::sync::Arc;

use egui::ecolor::{gamma_u8_from_linear_f32, linear_f32_from_gamma_u8};
use egui::{Id, Painter, Response};
use filmcraft_ui_egui::frames::Rgba as QuadroRgba;

use super::*;

// ---------------------------------------------------------------------------------------------
// Conta puro: HEXA e posição da tela

/// Lê `#RRGGBB`, `RRGGBB`, `#RGB`, `RGB`, `#RRGGBBAA` e `RRGGBBAA` (maiúsculas ou minúsculas).
pub(super) fn ler_hex(texto: &str) -> Option<[f32; 4]> {
    let s = texto.trim();
    let s = s.strip_prefix('#').unwrap_or(s);
    if !s.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let par = |i: usize| u8::from_str_radix(&s[i..i + 2], 16).ok();
    let um = |i: usize| u8::from_str_radix(&s[i..i + 1], 16).ok().map(|v| v * 17);
    let (r, g, b, a) = match s.len() {
        3 => (um(0)?, um(1)?, um(2)?, 255),
        6 => (par(0)?, par(2)?, par(4)?, 255),
        8 => (par(0)?, par(2)?, par(4)?, par(6)?),
        _ => return None,
    };
    Some([linear_f32_from_gamma_u8(r), linear_f32_from_gamma_u8(g), linear_f32_from_gamma_u8(b), a as f32 / 255.0])
}

/// `#RRGGBB` (ou `#RRGGBBAA` quando `alfa` e a cor tem transparência).
pub(super) fn escrever_hex(cor: [f32; 4], alfa: bool) -> String {
    let [r, g, b] = [cor[0], cor[1], cor[2]].map(gamma_u8_from_linear_f32);
    let a = (cor[3].clamp(0.0, 1.0) * 255.0).round() as u8;
    if alfa && a < 255 { format!("#{r:02X}{g:02X}{b:02X}{a:02X}") } else { format!("#{r:02X}{g:02X}{b:02X}") }
}

/// Cor colada da área de transferência: o texto inteiro, ou o primeiro trecho que for um HEXA
/// (ex.: "cor: #ff8800;"). Sem `#`, só aceita trechos de 6 ou 8 dígitos (evita pegar "abc").
pub(super) fn hex_do_texto(texto: &str) -> Option<[f32; 4]> {
    if let Some(c) = ler_hex(texto) {
        return Some(c);
    }
    texto
        .split(|c: char| !(c.is_ascii_hexdigit() || c == '#'))
        .filter(|t| t.starts_with('#') || t.len() == 6 || t.len() == 8)
        .find_map(ler_hex)
}

/// Pixel do quadro (x, y) sob o ponto `pos` da tela, com a imagem de `w`×`h` desenhada em `r`.
pub(super) fn tela_para_pixel(pos: Pos2, r: Rect, w: usize, h: usize) -> Option<(usize, usize)> {
    if w == 0 || h == 0 || r.width() <= 0.0 || r.height() <= 0.0 || !r.contains(pos) {
        return None;
    }
    let u = (pos.x - r.left()) / r.width();
    let v = (pos.y - r.top()) / r.height();
    Some((((u * w as f32) as usize).min(w - 1), ((v * h as f32) as usize).min(h - 1)))
}

/// Faixa do HSL (índice em `cor::FAIXAS`) mais perto do matiz de uma cor sRGB.
pub(super) fn faixa_mais_perto(srgb: [u8; 3]) -> usize {
    let [r, g, b] = srgb.map(|v| v as f32 / 255.0);
    let (max, min) = (r.max(g).max(b), r.min(g).min(b));
    let d = max - min;
    let h = if d <= 1e-6 {
        0.0
    } else if max == r {
        60.0 * ((g - b) / d).rem_euclid(6.0)
    } else if max == g {
        60.0 * ((b - r) / d + 2.0)
    } else {
        60.0 * ((r - g) / d + 4.0)
    };
    let dist = |a: f32| {
        let x = (a - h).abs() % 360.0;
        x.min(360.0 - x)
    };
    crate::cor::FAIXAS.iter().enumerate().min_by(|a, b| dist(a.1.1).total_cmp(&dist(b.1.1))).map(|(i, _)| i).unwrap_or(0)
}

// ---------------------------------------------------------------------------------------------
// Imagem do visor e estado do conta-gotas (memória do egui)

/// Última imagem do visor montada no processador (para o conta-gotas ler o pixel).
#[derive(Clone)]
pub(super) enum ImagemVisor {
    Quadro(Arc<QuadroRgba>),
    Tela(Arc<egui::ColorImage>),
}

impl ImagemVisor {
    pub(super) fn tamanho(&self) -> (usize, usize) {
        match self {
            ImagemVisor::Quadro(q) => (q.w as usize, q.h as usize),
            ImagemVisor::Tela(c) => (c.size[0], c.size[1]),
        }
    }

    /// Pixel sRGB sem pré-multiplicar.
    pub(super) fn pixel(&self, x: usize, y: usize) -> Option<[u8; 4]> {
        let (w, h) = self.tamanho();
        if x >= w || y >= h {
            return None;
        }
        match self {
            ImagemVisor::Quadro(q) => {
                let i = (y * w + x) * 4;
                q.px.get(i..i + 4).map(|p| [p[0], p[1], p[2], p[3]])
            }
            ImagemVisor::Tela(c) => c.pixels.get(y * w + x).map(|p| p.to_srgba_unmultiplied()),
        }
    }
}

fn id_imagem() -> Id {
    Id::new("oz-seletor-cor-imagem-visor")
}

fn id_conta_gotas() -> Id {
    Id::new("oz-seletor-cor-conta-gotas")
}

fn id_aberto() -> Id {
    Id::new("oz-seletor-cor-aberto")
}

/// A última imagem do visor (para a miniatura do projeto).
pub(super) fn imagem_atual(ctx: &egui::Context) -> Option<ImagemVisor> {
    ctx.data(|d| d.get_temp::<ImagemVisor>(id_imagem()))
}

pub(super) fn guardar_imagem(ctx: &egui::Context, img: ImagemVisor) {
    ctx.data_mut(|d| d.insert_temp(id_imagem(), img));
}

#[derive(Clone, Default)]
struct ContaGotas {
    /// Quem pediu (o seletor que espera a cor).
    alvo: Option<Id>,
    /// Cor pega, para o seletor `Id` aplicar no próximo quadro.
    resultado: Option<(Id, [f32; 4])>,
}

fn estado(ctx: &egui::Context) -> ContaGotas {
    ctx.data(|d| d.get_temp::<ContaGotas>(id_conta_gotas())).unwrap_or_default()
}

fn guardar(ctx: &egui::Context, e: ContaGotas) {
    ctx.data_mut(|d| d.insert_temp(id_conta_gotas(), e));
}

/// Liga o conta-gotas para o seletor `alvo`.
pub(super) fn ligar_conta_gotas(ctx: &egui::Context, alvo: Id) {
    guardar(ctx, ContaGotas { alvo: Some(alvo), resultado: None });
}

pub(super) fn conta_gotas_ativo(ctx: &egui::Context) -> bool {
    estado(ctx).alvo.is_some()
}

fn conta_gotas_de(ctx: &egui::Context, alvo: Id) -> bool {
    estado(ctx).alvo == Some(alvo)
}

/// A cor que o conta-gotas pegou para `alvo` (só uma vez).
pub(super) fn tirar_resultado(ctx: &egui::Context, alvo: Id) -> Option<[f32; 4]> {
    let mut e = estado(ctx);
    match e.resultado {
        Some((id, c)) if id == alvo => {
            e.resultado = None;
            guardar(ctx, e);
            Some(c)
        }
        _ => None,
    }
}

/// Algum seletor de cor aberto agora (o Ctrl+C / Ctrl+V vão para ele, não para a timeline).
pub(super) fn seletor_aberto(ctx: &egui::Context) -> bool {
    let n = ctx.cumulative_pass_nr();
    ctx.data(|d| d.get_temp::<u64>(id_aberto())).is_some_and(|q| q + 1 >= n)
}

// ---------------------------------------------------------------------------------------------
// Ícones e botões pequenos

fn icone_conta_gotas(p: &Painter, r: Rect, c: Color32) {
    let s = Stroke::new(1.5, c);
    let ponta = r.left_bottom() + vec2(4.0, -4.0);
    let meio = r.center() + vec2(1.5, -1.5);
    p.line_segment([ponta, meio], s);
    p.line_segment([meio + vec2(-3.0, -3.0), meio + vec2(3.0, 3.0)], s);
    p.circle_filled(r.right_top() + vec2(-5.5, 5.5), 3.2, c);
    p.line_segment([meio + vec2(1.0, -1.0), r.right_top() + vec2(-5.5, 5.5)], Stroke::new(2.6, c));
}

fn icone_copiar(p: &Painter, r: Rect, c: Color32) {
    let s = Stroke::new(1.3, c);
    let a = Rect::from_min_size(r.min + vec2(4.0, 3.0), vec2(8.0, 10.0));
    let b = Rect::from_min_size(r.min + vec2(7.5, 6.5), vec2(8.0, 10.0));
    p.rect_stroke(a, 1.5, s, StrokeKind::Middle);
    p.rect_filled(b, 1.5, SUPERFICIE_2);
    p.rect_stroke(b, 1.5, s, StrokeKind::Middle);
}

fn icone_colar(p: &Painter, r: Rect, c: Color32) {
    let s = Stroke::new(1.3, c);
    let prancheta = Rect::from_min_size(r.min + vec2(4.5, 4.5), vec2(11.0, 12.5));
    p.rect_stroke(prancheta, 1.5, s, StrokeKind::Middle);
    let presilha = Rect::from_center_size(Pos2::new(prancheta.center().x, prancheta.top()), vec2(5.5, 3.0));
    p.rect_filled(presilha, 1.0, c);
    for k in 0..2 {
        let y = prancheta.top() + 5.5 + k as f32 * 3.0;
        p.line_segment([Pos2::new(prancheta.left() + 2.5, y), Pos2::new(prancheta.right() - 2.5, y)], Stroke::new(1.0, c));
    }
}

fn botao_icone(ui: &mut Ui, desenho: fn(&Painter, Rect, Color32), dica: &str, ligado: bool) -> Response {
    let (r, resp) = ui.allocate_exact_size(vec2(22.0, 22.0), Sense::click());
    let fundo = if ligado { SELECIONADO } else if resp.hovered() { SUPERFICIE_2 } else { Color32::TRANSPARENT };
    ui.painter().rect_filled(r, 5.0, fundo);
    desenho(ui.painter(), r.shrink(1.0), if ligado || resp.hovered() { TEXTO } else { TEXTO_2 });
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, dica));
    resp.on_hover_text(dica)
}

/// Botão do conta-gotas (também usado no HSL do painel de cor).
pub(super) fn botao_conta_gotas(ui: &mut Ui, alvo: Id) {
    let ativo = conta_gotas_de(ui.ctx(), alvo);
    if botao_icone(ui, icone_conta_gotas, "Conta-gotas: clique no visor para pegar a cor (Esc cancela)", ativo).clicked() {
        if ativo {
            guardar(ui.ctx(), ContaGotas::default());
        } else {
            ligar_conta_gotas(ui.ctx(), alvo);
        }
    }
}

// ---------------------------------------------------------------------------------------------
// O seletor

/// Conteúdo do seletor aberto: roda/quadrado do egui, linha HEXA, copiar, colar e conta-gotas.
/// Devolve (mudou, fim do gesto). Digitar o HEXA e Enter, colar e o conta-gotas são um passo.
pub(super) fn conteudo_seletor(ui: &mut Ui, id: Id, cor: &mut [f32; 4], alfa: bool) -> (bool, bool) {
    let ctx = ui.ctx().clone();
    let passo = ctx.cumulative_pass_nr();
    ctx.data_mut(|d| d.insert_temp(id_aberto(), passo));
    let mut mudou = false;
    let mut fim = false;
    let mut hsva = egui::ecolor::Hsva::from_rgba_unmultiplied(cor[0], cor[1], cor[2], cor[3]);
    let modo = if alfa { egui::widgets::color_picker::Alpha::OnlyBlend } else { egui::widgets::color_picker::Alpha::Opaque };
    if egui::widgets::color_picker::color_picker_hsva_2d(ui, &mut hsva, modo) {
        *cor = hsva.to_rgba_unmultiplied();
        if !alfa {
            cor[3] = cor[3].max(0.0);
        }
        mudou = true;
    }
    if ui.input(|i| i.pointer.any_released()) {
        fim = true;
    }
    ui.add_space(4.0);
    let id_texto = id.with("hex-texto");
    let mut texto = ctx.data(|d| d.get_temp::<String>(id_texto)).unwrap_or_default();
    let mut campo_focado = false;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        let rot = ui.label(egui::RichText::new("Hex").size(11.5).color(TEXTO_FRACO));
        let foco = ctx.memory(|m| m.has_focus(id_texto));
        if !foco {
            texto = escrever_hex(*cor, alfa);
        }
        let saida = egui::TextEdit::singleline(&mut texto).id(id_texto).desired_width(86.0).font(tema::mono(11.5)).char_limit(9).show(ui);
        let resp = (*saida.response).clone().labelled_by(rot.id);
        campo_focado = resp.has_focus();
        if resp.gained_focus() {
            // seleciona tudo: digitar substitui
            let mut st = saida.state;
            let n = texto.chars().count();
            st.cursor.set_char_range(Some(egui::text::CCursorRange::two(egui::text::CCursor::new(0), egui::text::CCursor::new(n))));
            st.store(ui.ctx(), id_texto);
        }
        if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            if let Some(c) = ler_hex(&texto) {
                *cor = if alfa { c } else { [c[0], c[1], c[2], cor[3]] };
                mudou = true;
                fim = true;
            }
            texto = escrever_hex(*cor, alfa);
        }
        if botao_icone(ui, icone_copiar, "Copiar cor (Ctrl+C)", false).clicked() {
            ctx.copy_text(escrever_hex(*cor, alfa));
        }
        if botao_icone(ui, icone_colar, "Colar cor (Ctrl+V)", false).clicked() {
            // o texto chega como Event::Paste no próximo quadro
            ctx.send_viewport_cmd(egui::ViewportCommand::RequestPaste);
        }
        botao_conta_gotas(ui, id);
    });
    ctx.data_mut(|d| d.insert_temp(id_texto, texto));
    // Ctrl+C / Ctrl+V com o seletor aberto (no campo de texto, quem cuida é o próprio campo)
    if !campo_focado {
        let (copiar, colado) = ctx.input(|i| {
            let mut r = (false, None);
            for e in &i.events {
                match e {
                    egui::Event::Copy => r.0 = true,
                    egui::Event::Key { key: egui::Key::C, pressed: true, modifiers, .. } if modifiers.command => r.0 = true,
                    egui::Event::Paste(t) => r.1 = Some(t.clone()),
                    _ => {}
                }
            }
            r
        });
        if copiar {
            ctx.copy_text(escrever_hex(*cor, alfa));
        }
        if let Some(c) = colado.as_deref().and_then(hex_do_texto) {
            *cor = if alfa { c } else { [c[0], c[1], c[2], cor[3]] };
            mudou = true;
            fim = true;
        }
    }
    (mudou, fim)
}

/// Aplica a cor que o conta-gotas pegou para `id` (fora do popup: ele fecha no clique no visor).
fn aplicar_conta_gotas(ctx: &egui::Context, id: Id, cor: &mut [f32; 4], alfa: bool) -> bool {
    match tirar_resultado(ctx, id) {
        Some(c) => {
            *cor = if alfa { c } else { [c[0], c[1], c[2], cor[3]] };
            true
        }
        None => false,
    }
}

/// Botão de cor do protótipo: amostra + nome; o clique abre o seletor. Devolve se mudou e se
/// terminou (soltou o arraste, Enter no HEXA, colou ou pegou com o conta-gotas).
pub(super) fn chip_cor(ui: &mut Ui, nome: &str, cor: &mut [f32; 4], ligado: Option<&mut bool>, largura: f32) -> (bool, bool) {
    let (r, resp) = ui.allocate_exact_size(vec2(largura, 28.0), Sense::click());
    let mut ligado = ligado;
    if aplicar_conta_gotas(ui.ctx(), resp.id, cor, false) {
        if let Some(l) = ligado.as_deref_mut() {
            *l = true;
        }
        return (true, true);
    }
    let ativo = ligado.as_ref().is_none_or(|l| **l);
    ui.painter().rect(r, 6.0, if resp.hovered() { SELECIONADO } else { SUPERFICIE_2 }, Stroke::new(1.0, DIVISOR), StrokeKind::Inside);
    let amostra = Rect::from_center_size(r.left_center() + vec2(15.0, 0.0), vec2(14.0, 14.0));
    let c32: Color32 = egui::Rgba::from_rgba_unmultiplied(cor[0], cor[1], cor[2], cor[3]).into();
    if ativo {
        ui.painter().rect_filled(amostra, 5.0, c32);
    }
    ui.painter().rect_stroke(amostra, 5.0, Stroke::new(1.0, BORDA_FORTE), StrokeKind::Inside);
    if !ativo {
        ui.painter().line_segment([amostra.left_bottom(), amostra.right_top()], Stroke::new(1.2, ROTULO));
    }
    ui.painter().text(r.left_center() + vec2(29.0, 0.0), Align2::LEFT_CENTER, nome, egui::FontId::proportional(11.5), if ativo { TEXTO_2 } else { ROTULO });
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, nome));
    let mut mudou = false;
    let mut fim = false;
    if resp.clicked()
        && let Some(l) = ligado.as_deref_mut()
        && !*l
    {
        // desligado: o clique só liga (o seletor abre no próximo clique)
        *l = true;
        return (true, true);
    }
    let id = resp.id;
    egui::Popup::from_toggle_button_response(&resp).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
        if let Some(l) = ligado.as_deref_mut()
            && ui.checkbox(l, "Ligado").changed()
        {
            mudou = true;
            fim = true;
        }
        let (m, f) = conteudo_seletor(ui, id, cor, false);
        if m {
            mudou = true;
            if let Some(l) = ligado.as_mut() {
                **l = true;
            }
        }
        fim |= f;
    });
    (mudou, fim)
}

/// Troca direta do `color_edit_button_rgba_unmultiplied`: quadradinho com a cor; o clique abre o
/// seletor completo. A resposta vem marcada como `changed` quando a cor mudou.
pub(super) fn botao_cor(ui: &mut Ui, cor: &mut [f32; 4], alfa: bool) -> Response {
    let tamanho = ui.spacing().interact_size;
    let (r, mut resp) = ui.allocate_exact_size(vec2(tamanho.y * 2.0, tamanho.y), Sense::click());
    let id = resp.id;
    let mut mudou = aplicar_conta_gotas(ui.ctx(), id, cor, alfa);
    let c32: Color32 = egui::Rgba::from_rgba_unmultiplied(cor[0], cor[1], cor[2], cor[3]).into();
    if ui.is_rect_visible(r) {
        egui::widgets::color_picker::show_color_at(ui.painter(), c32, r);
        ui.painter().rect_stroke(r, 3.0, Stroke::new(1.0, if resp.hovered() { BORDA_FORTE } else { DIVISOR }), StrokeKind::Inside);
    }
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    egui::Popup::from_toggle_button_response(&resp).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
        let (m, _) = conteudo_seletor(ui, id, cor, alfa);
        mudou |= m;
    });
    if mudou {
        resp.mark_changed();
    }
    resp
}

// ---------------------------------------------------------------------------------------------
// O conta-gotas no visor

impl OzVideo {
    /// A imagem mostrada no visor, em memória. Com a prévia de GPU, pede o mesmo quadro montado
    /// no processador (só enquanto o conta-gotas está ligado).
    fn imagem_do_conta_gotas(&self, ctx: &egui::Context) -> Option<ImagemVisor> {
        let so_motion = self.motion.is_some() && self.vista == Vista::SoMotion;
        if self.visor_gpu.is_some()
            && !so_motion
            && let Some(seq) = self.sessao.state.active_sequence
        {
            let escala = self.config.qualidade.escala(false);
            if let Some((_, img)) = self.quadros.imagem(&self.sessao, seq, self.cursor, escala, self.revisao_da_previa(), false) {
                return Some(ImagemVisor::Quadro(img));
            }
            ctx.request_repaint_after(std::time::Duration::from_millis(16));
            return None;
        }
        ctx.data(|d| d.get_temp::<ImagemVisor>(id_imagem()))
    }

    /// Conta-gotas ligado: cursor em cruz, lupa com a cor sob o cursor, o clique pega a cor e Esc
    /// cancela. `r` é onde a imagem do visor está desenhada.
    pub(super) fn conta_gotas_no_visor(&mut self, ui: &mut Ui, r: Rect) {
        let ctx = ui.ctx().clone();
        let mut e = estado(&ctx);
        let Some(alvo) = e.alvo else { return };
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            guardar(&ctx, ContaGotas::default());
            return;
        }
        let resp = ui.interact(r, ui.id().with("visor-conta-gotas"), Sense::click());
        let Some(pos) = resp.hover_pos().or(resp.interact_pointer_pos()) else { return };
        ctx.set_cursor_icon(egui::CursorIcon::Crosshair);
        let img = self.imagem_do_conta_gotas(&ctx);
        let amostra = img.as_ref().and_then(|img| {
            let (w, h) = img.tamanho();
            let (x, y) = tela_para_pixel(pos, r, w, h)?;
            Some((x, y, img.pixel(x, y)?))
        });
        // lupa: 9×9 pixels ampliados + a cor e o HEXA
        let p = ctx.layer_painter(egui::LayerId::new(egui::Order::Tooltip, Id::new("lupa-conta-gotas")));
        let caixa = Rect::from_min_size(pos + vec2(18.0, -92.0), vec2(74.0, 88.0));
        p.rect_filled(caixa, 8.0, SUPERFICIE_2);
        p.rect_stroke(caixa, 8.0, Stroke::new(1.0, BORDA_FORTE), StrokeKind::Inside);
        if let (Some(img), Some((x, y, px))) = (&img, amostra) {
            let grade = Rect::from_min_size(caixa.min + vec2(5.0, 5.0), vec2(64.0, 64.0));
            let lado = grade.width() / 9.0;
            for dy in 0..9i64 {
                for dx in 0..9i64 {
                    let (xx, yy) = (x as i64 + dx - 4, y as i64 + dy - 4);
                    let c = if xx >= 0 && yy >= 0 { img.pixel(xx as usize, yy as usize) } else { None };
                    let c = c.map(|c| Color32::from_rgb(c[0], c[1], c[2])).unwrap_or(Color32::BLACK);
                    p.rect_filled(Rect::from_min_size(grade.min + vec2(dx as f32 * lado, dy as f32 * lado), vec2(lado, lado)), 0.0, c);
                }
            }
            let centro = Rect::from_min_size(grade.min + vec2(4.0 * lado, 4.0 * lado), vec2(lado, lado));
            p.rect_stroke(centro, 0.0, Stroke::new(1.0, Color32::WHITE), StrokeKind::Outside);
            let cor = [linear_f32_from_gamma_u8(px[0]), linear_f32_from_gamma_u8(px[1]), linear_f32_from_gamma_u8(px[2]), 1.0];
            p.text(Pos2::new(caixa.center().x, caixa.bottom() - 9.0), Align2::CENTER_CENTER, escrever_hex(cor, false), tema::mono(10.0), TEXTO);
            if resp.clicked() {
                e.alvo = None;
                e.resultado = Some((alvo, cor));
                guardar(&ctx, e);
            }
        } else {
            p.text(caixa.center(), Align2::CENTER_CENTER, "…", tema::mono(12.0), TEXTO_FRACO);
        }
        ctx.request_repaint();
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn u8s(c: [f32; 4]) -> [u8; 4] {
        [gamma_u8_from_linear_f32(c[0]), gamma_u8_from_linear_f32(c[1]), gamma_u8_from_linear_f32(c[2]), (c[3] * 255.0).round() as u8]
    }

    #[test]
    fn le_hex_nos_formatos_aceitos() {
        assert_eq!(ler_hex("#FF8800").map(u8s), Some([255, 136, 0, 255]));
        assert_eq!(ler_hex("ff8800").map(u8s), Some([255, 136, 0, 255]));
        assert_eq!(ler_hex("  #f80 ").map(u8s), Some([255, 136, 0, 255]));
        assert_eq!(ler_hex("#FF880080").map(u8s), Some([255, 136, 0, 128]));
        assert_eq!(ler_hex("00000000").map(u8s), Some([0, 0, 0, 0]));
    }

    #[test]
    fn recusa_hex_invalido() {
        for t in ["", "#", "#12", "#12345", "#1234567", "#GG0000", "red", "#FF 000", "#+12345", "123456789"] {
            assert_eq!(ler_hex(t), None, "{t:?}");
        }
    }

    #[test]
    fn escreve_hex_e_volta_igual() {
        for hex in ["#000000", "#FFFFFF", "#12AB9F", "#F6A623"] {
            assert_eq!(escrever_hex(ler_hex(hex).unwrap(), false), hex);
        }
        let c = ler_hex("#11223380").unwrap();
        assert_eq!(escrever_hex(c, true), "#11223380");
        assert_eq!(escrever_hex(c, false), "#112233", "sem alfa, a transparência fica de fora");
        assert_eq!(escrever_hex(ler_hex("#112233").unwrap(), true), "#112233", "opaca: 6 dígitos");
    }

    #[test]
    fn colar_acha_o_hex_no_texto() {
        assert_eq!(hex_do_texto("#ff0000").map(u8s), Some([255, 0, 0, 255]));
        assert_eq!(hex_do_texto("  00FF00\n").map(u8s), Some([0, 255, 0, 255]));
        assert_eq!(hex_do_texto("color: #0000ff;").map(u8s), Some([0, 0, 255, 255]));
        assert_eq!(hex_do_texto("a cor é 336699, viu").map(u8s), Some([0x33, 0x66, 0x99, 255]));
        assert_eq!(hex_do_texto("#abc").map(u8s), Some([0xAA, 0xBB, 0xCC, 255]));
        assert_eq!(hex_do_texto("abc de texto"), None, "palavra solta não vira cor");
        assert_eq!(hex_do_texto("nada aqui"), None);
    }

    #[test]
    fn posicao_da_tela_vira_pixel_do_quadro() {
        let r = Rect::from_min_size(Pos2::new(100.0, 50.0), vec2(400.0, 225.0));
        assert_eq!(tela_para_pixel(Pos2::new(100.0, 50.0), r, 1920, 1080), Some((0, 0)));
        assert_eq!(tela_para_pixel(r.center(), r, 1920, 1080), Some((960, 540)));
        assert_eq!(tela_para_pixel(r.max, r, 1920, 1080), Some((1919, 1079)), "a borda fica no último pixel");
        // prévia em meia qualidade: mesma posição, metade dos pixels
        assert_eq!(tela_para_pixel(r.center(), r, 960, 540), Some((480, 270)));
        assert_eq!(tela_para_pixel(Pos2::new(99.0, 60.0), r, 1920, 1080), None, "fora da imagem");
        assert_eq!(tela_para_pixel(r.center(), r, 0, 0), None);
    }

    #[test]
    fn le_o_pixel_da_imagem_guardada() {
        let mut c = egui::ColorImage::filled([4, 2], Color32::BLACK);
        c.pixels[1 * 4 + 3] = Color32::from_rgb(10, 20, 30);
        let img = ImagemVisor::Tela(Arc::new(c));
        let r = Rect::from_min_size(Pos2::ZERO, vec2(40.0, 20.0));
        let (x, y) = tela_para_pixel(Pos2::new(39.0, 19.0), r, 4, 2).unwrap();
        assert_eq!(img.pixel(x, y), Some([10, 20, 30, 255]));
    }

    #[test]
    fn faixa_do_hsl_pelo_matiz() {
        let nome = |c| crate::cor::FAIXAS[faixa_mais_perto(c)].0;
        assert_eq!(nome([250, 10, 10]), "Vermelho");
        assert_eq!(nome([20, 200, 30]), "Verde");
        assert_eq!(nome([30, 60, 240]), "Azul");
        assert_eq!(nome([240, 230, 20]), "Amarelo");
        assert_eq!(nome([250, 20, 200]), "Magenta");
    }
}
