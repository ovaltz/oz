//! Opções do motion em ícones desenhados no próprio app (nunca fonte ou ícone externo), em tons
//! de cinza: entradas prontas, efeitos e ordem do "animar por parte", modos de máscara e os
//! estilos de texto (TT, Tt, sublinhado, tachado, itálico, sobrescrito, subscrito).
//!
//! Cada opção é um quadrado com o desenho do movimento e o nome pequeno embaixo; a escolhida fica
//! destacada. O nome vai também como rótulo de acessibilidade (os testes clicam pelo nome).

use egui::{Align2, Color32, FontId, Painter, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use oz_ponte::animador_texto::{Efeito, Ordem};
use oz_ponte::criar::Entrada;
use oz_ponte::mascaras::ModoMascara;

use crate::tema::{DIVISOR, SELECIONADO, SUPERFICIE_2};

const ATIVO: Color32 = Color32::from_rgb(0x2E, 0x2E, 0x34);
const BORDA_ATIVA: Color32 = Color32::from_rgb(0x8A, 0x8A, 0x92);
const TINTA: Color32 = Color32::from_rgb(0xC8, 0xC8, 0xCE);
const TINTA_FRACA: Color32 = Color32::from_rgb(0x6A, 0x6A, 0x72);
const NOME: Color32 = Color32::from_rgb(0x9A, 0x9A, 0xA2);

/// Grade de opções com ícone e nome. `ativo(item)` destaca; devolve o item clicado.
pub(super) fn grade<T: Copy>(ui: &mut Ui, itens: &[T], colunas: usize, altura: f32, nome: impl Fn(T) -> &'static str, ativo: impl Fn(T) -> bool, dica: &str, desenho: impl Fn(&Painter, Rect, T, Color32)) -> Option<T> {
    let colunas = colunas.max(1);
    let esp = 6.0;
    let largura = ((ui.available_width() - esp * (colunas as f32 - 1.0)) / colunas as f32).max(30.0);
    let mut clicado = None;
    for linha in itens.chunks(colunas) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = esp;
            for item in linha {
                let (r, resp) = ui.allocate_exact_size(vec2(largura, altura), Sense::click());
                let ligado = ativo(*item);
                let fundo = if ligado { ATIVO } else if resp.hovered() { SELECIONADO } else { SUPERFICIE_2 };
                ui.painter().rect(r, 7.0, fundo, Stroke::new(1.0, if ligado { BORDA_ATIVA } else { DIVISOR }), StrokeKind::Inside);
                let tinta = if ligado || resp.hovered() { Color32::WHITE } else { TINTA };
                let caixa_icone = Rect::from_center_size(pos2(r.center().x, r.top() + (altura - 14.0) / 2.0 + 1.0), vec2((largura - 12.0).min(34.0), (altura - 22.0).clamp(12.0, 26.0)));
                desenho(ui.painter(), caixa_icone, *item, tinta);
                ui.painter().text(pos2(r.center().x, r.bottom() - 4.0), Align2::CENTER_BOTTOM, nome(*item), FontId::proportional(10.0), if ligado { Color32::WHITE } else { NOME });
                if resp.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                let n = nome(*item);
                resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Button, true, ligado, n));
                let resp = if dica.is_empty() { resp } else { resp.on_hover_text(dica) };
                if resp.clicked() {
                    clicado = Some(*item);
                }
            }
        });
        ui.add_space(esp);
    }
    clicado
}

fn traco(p: &Painter, a: Pos2, b: Pos2, cor: Color32) {
    p.line_segment([a, b], Stroke::new(1.4, cor));
}

fn com_alfa(c: Color32, a: f32) -> Color32 {
    c.gamma_multiply(a.clamp(0.0, 1.0))
}

/// Seta da ponta `b` (cabeça de 3,5 px).
fn seta(p: &Painter, a: Pos2, b: Pos2, cor: Color32) {
    traco(p, a, b, cor);
    let d = (b - a).normalized();
    let n = vec2(-d.y, d.x);
    traco(p, b, b - d * 3.5 + n * 3.0, cor);
    traco(p, b, b - d * 3.5 - n * 3.0, cor);
}

/// Entradas prontas: o desenho do movimento.
pub(super) fn entrada(p: &Painter, r: Rect, e: Entrada, cor: Color32) {
    let c = r.center();
    match e {
        Entrada::Subir => {
            // bloco no alto e o rastro subindo
            p.rect_filled(Rect::from_center_size(c - vec2(0.0, r.height() * 0.28), vec2(r.width() * 0.6, 4.0)), 1.5, cor);
            for (k, a) in [(0.0, 0.55), (1.0, 0.35), (2.0, 0.18)] {
                let y = c.y + 1.0 + k * 3.5;
                traco(p, pos2(c.x - r.width() * 0.22, y), pos2(c.x + r.width() * 0.22, y), com_alfa(cor, a));
            }
            seta(p, pos2(c.x + r.width() * 0.4, r.bottom()), pos2(c.x + r.width() * 0.4, r.top() + 2.0), cor);
        }
        Entrada::Escala => {
            p.rect_stroke(Rect::from_center_size(c, vec2(r.height(), r.height())), 2.0, Stroke::new(1.0, com_alfa(cor, 0.35)), StrokeKind::Middle);
            p.rect_filled(Rect::from_center_size(c, vec2(r.height() * 0.45, r.height() * 0.45)), 1.5, cor);
            let m = r.height() * 0.5;
            for (dx, dy) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                let d = vec2(dx, dy);
                traco(p, c + d * m * 0.55, c + d * m * 0.9, com_alfa(cor, 0.7));
            }
        }
        Entrada::Deslizar => {
            let bloco = Rect::from_min_max(pos2(c.x + 1.0, c.y - 4.0), pos2(r.right(), c.y + 4.0));
            p.rect_filled(bloco, 1.5, cor);
            for (k, a) in [(0.0, 0.6), (1.0, 0.35), (2.0, 0.18)] {
                let y = c.y - 4.0 + k * 4.0;
                traco(p, pos2(r.left() + k * 3.0, y), pos2(c.x - 2.0, y), com_alfa(cor, a));
            }
        }
        Entrada::Aparecer => {
            let w = r.width() / 3.6;
            for (k, a) in [0.2_f32, 0.55, 1.0].into_iter().enumerate() {
                let x = r.left() + w * 0.3 + k as f32 * w * 1.15;
                p.rect_filled(Rect::from_min_size(pos2(x, c.y - w / 2.0), vec2(w, w)), 1.5, com_alfa(cor, a));
            }
        }
        Entrada::Revelar => {
            let caixa = Rect::from_center_size(c, vec2(r.width() * 0.8, r.height() * 0.55));
            p.rect_stroke(caixa, 1.5, Stroke::new(1.0, com_alfa(cor, 0.35)), StrokeKind::Middle);
            let feito = Rect::from_min_max(caixa.min, pos2(caixa.left() + caixa.width() * 0.6, caixa.bottom()));
            p.rect_filled(feito, 1.5, cor);
            traco(p, pos2(feito.right() + 1.5, r.top()), pos2(feito.right() + 1.5, r.bottom()), cor);
        }
        Entrada::Glitch => {
            let w = r.width() * 0.62;
            let h = r.height() * 0.6 / 3.0;
            for (k, dx) in [-3.0_f32, 2.5, -1.0].into_iter().enumerate() {
                let y = c.y - r.height() * 0.3 + k as f32 * (h + 1.0);
                p.rect_filled(Rect::from_min_size(pos2(c.x - w / 2.0 + dx, y), vec2(w, h)), 0.0, if k == 1 { com_alfa(cor, 0.55) } else { cor });
            }
        }
    }
}

/// Três "letras" (barras) na linha de base, para os desenhos do animar por parte.
fn letras(r: Rect) -> [Rect; 3] {
    let w = r.width() / 4.2;
    let h = r.height() * 0.55;
    let base = r.center().y + h / 2.0;
    [0, 1, 2].map(|k| Rect::from_min_size(pos2(r.left() + w * 0.3 + k as f32 * w * 1.3, base - h), vec2(w, h)))
}

/// Efeitos prontos do animar por parte.
pub(super) fn efeito_parte(p: &Painter, r: Rect, e: Efeito, cor: Color32) {
    let l = letras(r);
    match e {
        Efeito::Subir => {
            for (k, b) in l.iter().enumerate() {
                let sobe = (2 - k) as f32 * 3.0;
                p.rect_filled(b.translate(vec2(0.0, sobe)), 1.0, com_alfa(cor, 1.0 - k as f32 * 0.3));
            }
        }
        Efeito::Aparecer => {
            for (k, b) in l.iter().enumerate() {
                p.rect_filled(*b, 1.0, com_alfa(cor, 1.0 - k as f32 * 0.38));
            }
        }
        Efeito::Desfocar => {
            for (k, b) in l.iter().enumerate() {
                if k == 0 {
                    p.rect_filled(*b, 1.0, cor);
                } else {
                    let borra = k as f32 * 1.6;
                    for s in 1..=3 {
                        p.rect_filled(b.expand(borra * s as f32 / 3.0), 2.0, com_alfa(cor, 0.16));
                    }
                }
            }
        }
        Efeito::Escalar => {
            for (k, b) in l.iter().enumerate() {
                let f = 1.0 - k as f32 * 0.3;
                p.rect_filled(Rect::from_center_size(b.center(), b.size() * f), 1.0, cor);
            }
        }
        Efeito::MaquinaDeEscrever => {
            p.rect_filled(l[0], 1.0, cor);
            p.rect_filled(l[1], 1.0, cor);
            let x = l[2].left() + 1.0;
            traco(p, pos2(x, l[2].top() - 1.0), pos2(x, l[2].bottom() + 1.0), cor);
        }
    }
}

/// Ordem do animar por parte: qual parte começa (a mais clara) e para onde anda.
pub(super) fn ordem(p: &Painter, r: Rect, o: Ordem, cor: Color32) {
    let n = 5;
    let passo = r.width() / n as f32;
    let y = r.center().y - 2.0;
    let brilho = |k: usize| -> f32 {
        match o {
            Ordem::Esquerda => 1.0 - k as f32 * 0.2,
            Ordem::Direita => 1.0 - (n - 1 - k) as f32 * 0.2,
            Ordem::Centro => 1.0 - (k as f32 - 2.0).abs() * 0.35,
            Ordem::Aleatoria => [0.5, 1.0, 0.25, 0.8, 0.4][k],
        }
    };
    for k in 0..n {
        let x = r.left() + passo * (k as f32 + 0.5);
        p.circle_filled(pos2(x, y), 2.6, com_alfa(cor, brilho(k)));
    }
    let yb = r.bottom() - 1.0;
    match o {
        Ordem::Esquerda => seta(p, pos2(r.left() + 2.0, yb), pos2(r.right() - 2.0, yb), com_alfa(cor, 0.7)),
        Ordem::Direita => seta(p, pos2(r.right() - 2.0, yb), pos2(r.left() + 2.0, yb), com_alfa(cor, 0.7)),
        Ordem::Centro => {
            seta(p, pos2(r.center().x, yb), pos2(r.left() + 2.0, yb), com_alfa(cor, 0.7));
            seta(p, pos2(r.center().x, yb), pos2(r.right() - 2.0, yb), com_alfa(cor, 0.7));
        }
        Ordem::Aleatoria => {
            // duas setas cruzadas (embaralhar)
            seta(p, pos2(r.left() + 3.0, yb - 4.0), pos2(r.right() - 3.0, yb), com_alfa(cor, 0.7));
            seta(p, pos2(r.left() + 3.0, yb), pos2(r.right() - 3.0, yb - 4.0), com_alfa(cor, 0.7));
        }
    }
}

/// Modos de máscara: dois círculos (a camada e a máscara nova) e a área que fica.
pub(super) fn modo_mascara(p: &Painter, r: Rect, m: ModoMascara, cor: Color32) {
    let raio = r.height() * 0.42;
    let (a, b) = (pos2(r.center().x - raio * 0.55, r.center().y), pos2(r.center().x + raio * 0.55, r.center().y));
    let dentro = |q: Pos2, c: Pos2| q.distance(c) <= raio;
    let fica = |q: Pos2| match m {
        ModoMascara::Somar => dentro(q, a) || dentro(q, b),
        ModoMascara::Subtrair => dentro(q, a) && !dentro(q, b),
        ModoMascara::Interseccao => dentro(q, a) && dentro(q, b),
        ModoMascara::Nenhum => false,
    };
    // preenche ponto a ponto (o desenho é pequeno)
    let passo = 1.0;
    let mut y = r.top();
    while y < r.bottom() {
        let mut x = r.left();
        while x < r.right() {
            let q = pos2(x + 0.5, y + 0.5);
            if fica(q) {
                p.rect_filled(Rect::from_min_size(pos2(x, y), vec2(passo, passo)), 0.0, com_alfa(cor, 0.8));
            }
            x += passo;
        }
        y += passo;
    }
    p.circle_stroke(a, raio, Stroke::new(1.0, cor));
    p.circle_stroke(b, raio, Stroke::new(1.0, if m == ModoMascara::Nenhum { com_alfa(cor, 0.5) } else { cor }));
}

/// Os estilos de texto (botões da linha TT, Tt, T̲, T̶, 𝑇, T¹, T₁).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum EstiloIcone {
    Maiusculas,
    Versalete,
    Sublinhado,
    Tachado,
    Italico,
    Sobrescrito,
    Subscrito,
}

impl EstiloIcone {
    pub const TODOS: [EstiloIcone; 7] = [EstiloIcone::Maiusculas, EstiloIcone::Versalete, EstiloIcone::Sublinhado, EstiloIcone::Tachado, EstiloIcone::Italico, EstiloIcone::Sobrescrito, EstiloIcone::Subscrito];
    pub fn nome(self) -> &'static str {
        match self {
            EstiloIcone::Maiusculas => "Tudo em maiúsculas",
            EstiloIcone::Versalete => "Versalete",
            EstiloIcone::Sublinhado => "Sublinhado",
            EstiloIcone::Tachado => "Tachado",
            EstiloIcone::Italico => "Itálico",
            EstiloIcone::Sobrescrito => "Sobrescrito",
            EstiloIcone::Subscrito => "Subscrito",
        }
    }
}

/// "T" desenhado com traços (largura `w`, altura `h`, inclinação `incl` px no topo).
fn letra_t(p: &Painter, base: Pos2, w: f32, h: f32, incl: f32, cor: Color32) {
    let topo = base.y - h;
    let s = Stroke::new(1.6, cor);
    p.line_segment([pos2(base.x - w / 2.0 + incl, topo), pos2(base.x + w / 2.0 + incl, topo)], s);
    p.line_segment([pos2(base.x + incl, topo), pos2(base.x, base.y)], s);
}

pub(super) fn estilo(p: &Painter, r: Rect, e: EstiloIcone, cor: Color32) {
    let c = r.center();
    let base = pos2(c.x, c.y + 6.0);
    match e {
        EstiloIcone::Maiusculas => {
            letra_t(p, base - vec2(4.5, 0.0), 8.0, 12.0, 0.0, cor);
            letra_t(p, base + vec2(4.5, 0.0), 8.0, 12.0, 0.0, cor);
        }
        EstiloIcone::Versalete => {
            letra_t(p, base - vec2(4.0, 0.0), 8.0, 12.0, 0.0, cor);
            letra_t(p, base + vec2(4.5, 0.0), 6.0, 8.0, 0.0, cor);
        }
        EstiloIcone::Sublinhado => {
            letra_t(p, base - vec2(0.0, 2.0), 9.0, 11.0, 0.0, cor);
            p.line_segment([pos2(c.x - 6.0, base.y + 1.5), pos2(c.x + 6.0, base.y + 1.5)], Stroke::new(1.4, cor));
        }
        EstiloIcone::Tachado => {
            letra_t(p, base, 9.0, 12.0, 0.0, cor);
            p.line_segment([pos2(c.x - 6.5, base.y - 5.5), pos2(c.x + 6.5, base.y - 5.5)], Stroke::new(1.4, cor));
        }
        EstiloIcone::Italico => letra_t(p, base, 9.0, 12.0, 3.0, cor),
        EstiloIcone::Sobrescrito => {
            letra_t(p, base - vec2(2.5, 0.0), 9.0, 12.0, 0.0, cor);
            p.text(pos2(c.x + 5.0, base.y - 12.0), Align2::LEFT_TOP, "1", FontId::proportional(8.0), cor);
        }
        EstiloIcone::Subscrito => {
            letra_t(p, base - vec2(2.5, 2.0), 9.0, 11.0, 0.0, cor);
            p.text(pos2(c.x + 5.0, base.y + 2.0), Align2::LEFT_BOTTOM, "1", FontId::proportional(8.0), cor);
        }
    }
}

/// Linha de botões dos estilos de texto (só o ícone; o nome vai na dica e na acessibilidade).
/// Devolve o estilo clicado.
pub(super) fn linha_estilos(ui: &mut Ui, ativo: impl Fn(EstiloIcone) -> bool) -> Option<EstiloIcone> {
    let mut clicado = None;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 3.0;
        let lado = ((ui.available_width() - 6.0 * 3.0) / 7.0).clamp(22.0, 30.0);
        for e in EstiloIcone::TODOS {
            let (r, resp) = ui.allocate_exact_size(vec2(lado, 26.0), Sense::click());
            let ligado = ativo(e);
            let fundo = if ligado { ATIVO } else if resp.hovered() { SELECIONADO } else { Color32::TRANSPARENT };
            ui.painter().rect(r, 5.0, fundo, Stroke::new(1.0, if ligado { BORDA_ATIVA } else { Color32::TRANSPARENT }), StrokeKind::Inside);
            estilo(ui.painter(), r, e, if ligado { Color32::WHITE } else if resp.hovered() { TINTA } else { TINTA_FRACA });
            if resp.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Button, true, ligado, e.nome()));
            if resp.on_hover_text(e.nome()).clicked() {
                clicado = Some(e);
            }
        }
    });
    clicado
}
