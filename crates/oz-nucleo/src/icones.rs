//! Ícones do Studio (os desenhos SVG do protótipo, `docs/prototipo/html/Main.dc.html`), feitos com
//! linhas e polígonos do egui: nada de fonte de ícones nem arquivo externo.
//!
//! Cada ícone é desenhado na grade do SVG original (16×16 nas ferramentas) e escalado para o
//! retângulo pedido. Vieram do OZ Vídeo (`crates/oz-video/src/icones.rs`), que passa a usar estes.

use egui::{Color32, Painter, Pos2, Rect, Shape, Stroke, pos2};

/// Ferramentas das faixas de ferramentas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ferramenta {
    Selecao,
    SelecaoDireta,
    Texto,
    Forma,
    Retangulo,
    Elipse,
    Estrela,
    Linha,
    Caneta,
    Prancheta,
    ContaGotas,
    Pincel,
    Lapis,
    Borracha,
    Girar,
    Escala,
    Gradiente,
    Construtor,
    Largura,
    Mistura,
    Navalha,
    Recorte,
    Mao,
}

/// Converte um ponto da grade do SVG (`lado`×`lado`) para a tela.
fn em(r: Rect, lado: f32) -> impl Fn(f32, f32) -> Pos2 {
    let s = r.width().min(r.height()) / lado;
    let o = r.center() - egui::vec2(lado * s / 2.0, lado * s / 2.0);
    move |x, y| pos2(o.x + x * s, o.y + y * s)
}

/// Arco de `de` a `ate` com raio `raio` (o `a1 1 0 01…` do SVG), em pontos.
fn arco(de: Pos2, ate: Pos2, raio: f32, horario: bool, n: usize) -> Vec<Pos2> {
    let meio = de + (ate - de) / 2.0;
    let corda = ate - de;
    let metade = corda.length() / 2.0;
    let h = (raio * raio - metade * metade).max(0.0).sqrt();
    let normal = egui::vec2(-corda.y, corda.x).normalized() * if horario { 1.0 } else { -1.0 };
    let centro = meio + normal * h;
    let a0 = (de - centro).angle();
    let mut a1 = (ate - centro).angle();
    if horario && a1 < a0 {
        a1 += std::f32::consts::TAU;
    }
    if !horario && a1 > a0 {
        a1 -= std::f32::consts::TAU;
    }
    (0..=n).map(|k| centro + egui::Vec2::angled(a0 + (a1 - a0) * k as f32 / n as f32) * raio).collect()
}

pub fn ferramenta(p: &Painter, r: Rect, f: Ferramenta, cor: Color32) {
    let q = em(r, 16.0);
    let escala = r.width().min(r.height()) / 16.0;
    let traco = |w: f32| Stroke::new(w * escala, cor);
    match f {
        // <path d="M3 2l9 5-4 1-2 4z" fill>
        Ferramenta::Selecao => {
            let pts = vec![q(3.0, 2.0), q(12.0, 7.0), q(8.0, 8.0), q(6.0, 12.0)];
            p.add(Shape::convex_polygon(pts, cor, Stroke::NONE));
        }
        // o mesmo, só contorno
        Ferramenta::SelecaoDireta => {
            p.add(Shape::closed_line(vec![q(3.0, 2.0), q(12.0, 7.0), q(8.0, 8.0), q(6.0, 12.0)], traco(1.3)));
        }
        // M3 3.5h10 M8 3.5V13
        Ferramenta::Texto => {
            p.line_segment([q(3.0, 3.5), q(13.0, 3.5)], traco(1.4));
            p.line_segment([q(8.0, 3.5), q(8.0, 13.0)], traco(1.4));
        }
        // <rect x=2.5 y=2.5 width=11 height=11 rx=2.5>
        Ferramenta::Forma => {
            p.rect_stroke(Rect::from_min_max(q(2.5, 2.5), q(13.5, 13.5)), 2.5 * escala, traco(1.3), egui::StrokeKind::Middle);
        }
        Ferramenta::Retangulo => {
            p.rect_stroke(Rect::from_min_max(q(2.5, 3.5), q(13.5, 12.5)), 0.0, traco(1.3), egui::StrokeKind::Middle);
        }
        Ferramenta::Elipse => {
            p.add(egui::epaint::EllipseShape::stroke(q(8.0, 8.0), egui::vec2(5.5, 4.5) * escala, traco(1.3)));
        }
        Ferramenta::Estrela => {
            let pts = (0..10)
                .map(|k| {
                    let raio = if k % 2 == 0 { 6.0 } else { 2.6 };
                    let a = -std::f32::consts::FRAC_PI_2 + k as f32 * std::f32::consts::PI / 5.0;
                    q(8.0 + raio * a.cos(), 8.6 + raio * a.sin())
                })
                .collect();
            p.add(Shape::closed_line(pts, traco(1.2)));
        }
        // quadro com as pontas das bordas passando (marcas de corte)
        Ferramenta::Prancheta => {
            p.rect_stroke(Rect::from_min_max(q(4.0, 4.0), q(12.0, 12.0)), 0.0, traco(1.2), egui::StrokeKind::Middle);
            for (a, b) in [((4.0, 1.5), (4.0, 4.0)), ((1.5, 4.0), (4.0, 4.0)), ((12.0, 12.0), (12.0, 14.5)), ((12.0, 12.0), (14.5, 12.0))] {
                p.line_segment([q(a.0, a.1), q(b.0, b.1)], traco(1.2));
            }
        }
        // pipeta: bulbo em cima, tubo na diagonal até a ponta
        Ferramenta::ContaGotas => {
            p.circle_stroke(q(11.5, 4.5), 2.0 * escala, traco(1.2));
            p.add(Shape::closed_line(vec![q(9.0, 5.5), q(10.5, 7.0), q(4.5, 13.0), q(3.0, 13.0), q(3.0, 11.5)], traco(1.2)));
        }
        // cabo na diagonal e a ponta do pincel embaixo à esquerda
        Ferramenta::Pincel => {
            p.line_segment([q(13.5, 2.5), q(7.5, 8.5)], traco(1.3));
            p.add(Shape::closed_line(vec![q(7.5, 8.5), q(5.0, 9.0), q(2.5, 13.5), q(7.0, 11.0)], traco(1.2)));
        }
        Ferramenta::Lapis => {
            p.add(Shape::closed_line(vec![q(11.0, 2.5), q(13.5, 5.0), q(5.0, 13.5), q(2.5, 13.5), q(2.5, 11.0)], traco(1.2)));
            p.line_segment([q(9.5, 4.0), q(12.0, 6.5)], traco(1.2));
        }
        Ferramenta::Borracha => {
            p.add(Shape::closed_line(vec![q(9.0, 2.5), q(13.5, 7.0), q(7.5, 13.0), q(3.0, 8.5)], traco(1.2)));
            p.line_segment([q(6.0, 5.5), q(10.5, 10.0)], traco(1.2));
            p.line_segment([q(7.5, 13.0), q(13.5, 13.0)], traco(1.2));
        }
        // seta em arco
        Ferramenta::Girar => {
            p.add(Shape::line(arco(q(3.0, 9.0), q(12.0, 5.0), 5.0 * escala, true, 14), traco(1.3)));
            p.add(Shape::convex_polygon(vec![q(13.5, 3.0), q(13.0, 7.5), q(9.5, 5.5)], cor, Stroke::NONE));
        }
        // quadrado pequeno dentro do grande, seta na diagonal
        Ferramenta::Escala => {
            p.rect_stroke(Rect::from_min_max(q(2.5, 6.5), q(9.5, 13.5)), 0.0, traco(1.2), egui::StrokeKind::Middle);
            p.line_segment([q(7.0, 9.0), q(13.0, 3.0)], traco(1.2));
            p.add(Shape::line(vec![q(9.5, 3.0), q(13.0, 3.0), q(13.0, 6.5)], traco(1.2)));
        }
        Ferramenta::Gradiente => {
            p.rect_stroke(Rect::from_min_max(q(2.5, 2.5), q(13.5, 13.5)), 1.5 * escala, traco(1.2), egui::StrokeKind::Middle);
            for (k, x) in [5.0f32, 7.5, 10.0].iter().enumerate() {
                p.line_segment([q(*x, 3.0), q(*x, 13.0)], Stroke::new((1.6 - k as f32 * 0.5) * escala, cor));
            }
        }
        // dois círculos que se cruzam e um sinal de mais
        Ferramenta::Construtor => {
            p.circle_stroke(q(6.0, 9.0), 3.8 * escala, traco(1.2));
            p.circle_stroke(q(10.0, 9.0), 3.8 * escala, traco(1.2));
            p.line_segment([q(12.0, 1.5), q(12.0, 5.0)], traco(1.2));
            p.line_segment([q(10.25, 3.25), q(13.75, 3.25)], traco(1.2));
        }
        // traço que engrossa no meio
        Ferramenta::Largura => {
            p.add(Shape::closed_line(vec![q(2.0, 8.0), q(8.0, 4.5), q(14.0, 8.0), q(8.0, 11.5)], traco(1.2)));
            p.line_segment([q(8.0, 4.5), q(8.0, 11.5)], traco(1.0));
        }
        // dois quadrados ligados por passos
        Ferramenta::Mistura => {
            p.rect_stroke(Rect::from_min_max(q(2.0, 2.0), q(6.5, 6.5)), 0.0, traco(1.2), egui::StrokeKind::Middle);
            p.rect_stroke(Rect::from_min_max(q(9.5, 9.5), q(14.0, 14.0)), 0.0, traco(1.2), egui::StrokeKind::Middle);
            p.circle_filled(q(8.0, 8.0), 0.9 * escala, cor);
        }
        // M3 13L13 3
        Ferramenta::Linha => {
            p.line_segment([q(3.0, 13.0), q(13.0, 3.0)], traco(1.4));
        }
        // M8 2l4 7-4 5-4-5z + círculo (8,8) r1
        Ferramenta::Caneta => {
            p.add(Shape::closed_line(vec![q(8.0, 2.0), q(12.0, 9.0), q(8.0, 14.0), q(4.0, 9.0)], traco(1.3)));
            p.circle_stroke(q(8.0, 8.0), 1.0 * escala, traco(1.3));
        }
        // círculos (4.5,11.5) e (11.5,11.5) r2; M5.8 10L12 2.5 M10.2 10L4 2.5
        Ferramenta::Navalha => {
            p.circle_stroke(q(4.5, 11.5), 2.0 * escala, traco(1.3));
            p.circle_stroke(q(11.5, 11.5), 2.0 * escala, traco(1.3));
            p.line_segment([q(5.8, 10.0), q(12.0, 2.5)], traco(1.3));
            p.line_segment([q(10.2, 10.0), q(4.0, 2.5)], traco(1.3));
        }
        // M4 1.5V12h10.5 M1.5 4H12v10.5
        Ferramenta::Recorte => {
            p.add(Shape::line(vec![q(4.0, 1.5), q(4.0, 12.0), q(14.5, 12.0)], traco(1.3)));
            p.add(Shape::line(vec![q(1.5, 4.0), q(12.0, 4.0), q(12.0, 14.5)], traco(1.3)));
        }
        // M5 8V3.5a1 1 0 012 0V7 m0-4.5a1 1 0 012 0V7 m0-3.5a1 1 0 012 0V9
        // c0 3-1.5 5-4.5 5 S3 12 2.5 10 L2 8.5 a1 1 0 011.8-.8 L5 9.5
        Ferramenta::Mao => {
            let t = traco(1.3);
            let dedo = |x: f32, topo: f32, base: f32| {
                let mut v = vec![q(x, base), q(x, topo)];
                v.extend(arco(q(x, topo), q(x + 2.0, topo), escala, true, 8));
                v.push(q(x + 2.0, base.min(7.0).max(topo)));
                p.add(Shape::line(v, t));
            };
            dedo(5.0, 3.5, 8.0);
            dedo(7.0, 2.5, 7.0);
            dedo(9.0, 3.5, 7.0);
            // palma: de (11,9) curva até (6.5,14), segue até (2.5,10), polegar e volta a (5,9.5)
            let mut palma = vec![q(11.0, 3.5), q(11.0, 9.0)];
            let c = |a: Pos2, b: Pos2, c2: Pos2, d: Pos2, n: usize| -> Vec<Pos2> {
                (1..=n)
                    .map(|k| {
                        let t = k as f32 / n as f32;
                        let u = 1.0 - t;
                        let f = |a: f32, b: f32, c: f32, d: f32| u * u * u * a + 3.0 * u * u * t * b + 3.0 * u * t * t * c + t * t * t * d;
                        pos2(f(a.x, b.x, c2.x, d.x), f(a.y, b.y, c2.y, d.y))
                    })
                    .collect()
            };
            palma.extend(c(q(11.0, 9.0), q(11.0, 12.0), q(9.5, 14.0), q(6.5, 14.0), 10));
            palma.extend(c(q(6.5, 14.0), q(3.5, 14.0), q(3.0, 12.0), q(2.5, 10.0), 10));
            palma.push(q(2.0, 8.5));
            palma.extend(arco(q(2.0, 8.5), q(3.8, 7.7), escala, true, 8));
            palma.push(q(5.0, 9.5));
            p.add(Shape::line(palma, t));
        }
    }
}


/// Olho da camada (14×14); riscado = escondida.
pub fn olho(p: &Painter, r: Rect, cor: Color32, riscado: bool) {
    let q = em(r, 14.0);
    let e = r.width().min(r.height()) / 14.0;
    let s = Stroke::new(1.2 * e, cor);
    let mut pts = Vec::new();
    for k in 0..=24 {
        let t = k as f32 / 24.0 * std::f32::consts::TAU;
        // amêndoa: pontas em (1,5;7) e (12,5;7), altura 4
        let x = 7.0 + 5.5 * t.cos();
        let y = 7.0 + 4.0 * t.sin() * (1.0 - 0.35 * t.cos().abs());
        pts.push(q(x, y));
    }
    p.add(Shape::closed_line(pts, s));
    p.circle_stroke(q(7.0, 7.0), 1.6 * e, s);
    if riscado {
        p.line_segment([q(2.0, 12.0), q(12.0, 2.0)], s);
    }
}
