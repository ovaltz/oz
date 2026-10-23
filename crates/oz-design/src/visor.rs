//! O visor: mostra o documento, recebe o mouse e desenha as guias das ferramentas.
//!
//! O documento é desenhado numa thread própria (`Desenhista`), nunca na thread da tela: a tela
//! mostra o último quadro pronto, encaixado na vista atual (esticado por um instante durante um
//! zoom), e pede um novo quando o documento, a vista ou o tamanho mudam. Pedidos acumulados
//! durante um desenho são descartados: só o mais novo é desenhado.

use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, Sender};

use egui::{Color32, ColorImage, Pos2, Rect, Shape, Stroke, TextureHandle, TextureOptions, pos2, vec2};
use vectorcraft_geom::{Affine, BezPath, PathEl, Point};
use vectorcraft_tools::{Cursor, Overlay};

/// Como o documento aparece na tela.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vista {
    /// Pontos de tela por ponto do documento (1 = 100%).
    pub zoom: f64,
    /// O ponto do documento no centro do visor.
    pub centro: Point,
}

pub const ZOOM_MIN: f64 = 0.02;
pub const ZOOM_MAX: f64 = 64.0;

impl Vista {
    /// Onde o ponto `p` do documento aparece na tela.
    pub fn tela(&self, area: Rect, p: Point) -> Pos2 {
        area.center() + vec2(((p.x - self.centro.x) * self.zoom) as f32, ((p.y - self.centro.y) * self.zoom) as f32)
    }

    /// O ponto do documento sob o ponto `s` da tela.
    pub fn doc(&self, area: Rect, s: Pos2) -> Point {
        let d = s - area.center();
        Point::new(self.centro.x + d.x as f64 / self.zoom, self.centro.y + d.y as f64 / self.zoom)
    }

    /// A prancheta inteira no visor, com folga em volta.
    pub fn ajustar(area: Rect, prancheta: [f64; 4]) -> Vista {
        let [x, y, l, a] = prancheta;
        let zoom = ((area.width() as f64 * 0.86) / l.max(1.0)).min((area.height() as f64 * 0.86) / a.max(1.0));
        Vista { zoom: zoom.clamp(ZOOM_MIN, ZOOM_MAX), centro: Point::new(x + l / 2.0, y + a / 2.0) }
    }

    /// Muda o zoom mantendo parado o ponto do documento que está sob `s`.
    pub fn zoom_em(&mut self, area: Rect, s: Pos2, fator: f64) {
        let fixo = self.doc(area, s);
        self.zoom = (self.zoom * fator).clamp(ZOOM_MIN, ZOOM_MAX);
        let d = s - area.center();
        self.centro = Point::new(fixo.x - d.x as f64 / self.zoom, fixo.y - d.y as f64 / self.zoom);
    }

    /// Arrasta a vista (mão): o documento acompanha o ponteiro.
    pub fn arrastar(&mut self, delta: egui::Vec2) {
        self.centro = Point::new(self.centro.x - delta.x as f64 / self.zoom, self.centro.y - delta.y as f64 / self.zoom);
    }

    /// Do documento para os pixels de uma imagem de `tamanho` pontos com `ppp` pixels por ponto.
    fn afim(&self, tamanho: egui::Vec2, ppp: f32) -> Affine {
        Affine::scale(ppp as f64)
            * Affine::translate((tamanho.x as f64 / 2.0, tamanho.y as f64 / 2.0))
            * Affine::scale(self.zoom)
            * Affine::translate((-self.centro.x, -self.centro.y))
    }
}

/// O que a thread de desenho precisa para um quadro.
struct Pedido {
    doc: Arc<vectorcraft_doc::Document>,
    chave: Chave,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Chave {
    revisao: u64,
    vista: Vista,
    /// Tamanho do visor em pontos de tela.
    tamanho: egui::Vec2,
    ppp: f32,
}

struct Quadro {
    imagem: ColorImage,
    chave: Chave,
}

/// Um quadro do documento na vista da chave.
fn quadro(desenho: &mut vectorcraft_render::Renderer, opcoes: &vectorcraft_render::RenderOptions, doc: &vectorcraft_doc::Document, k: Chave) -> ColorImage {
    let (l, a) = ((k.tamanho.x * k.ppp).round().max(1.0) as u32, (k.tamanho.y * k.ppp).round().max(1.0) as u32);
    let r = desenho.render(doc, l, a, k.vista.afim(k.tamanho, k.ppp), opcoes);
    ColorImage::from_rgba_premultiplied([r.width as usize, r.height as usize], &r.pixels)
}

/// Desenha o documento fora da thread da tela.
pub struct Desenhista {
    pedidos: Sender<Pedido>,
    prontos: Receiver<Quadro>,
    pedido: Option<Chave>,
    textura: Option<(TextureHandle, Chave)>,
}

impl Desenhista {
    pub fn novo(ctx: &egui::Context) -> Self {
        let (pedidos, rx) = mpsc::channel::<Pedido>();
        let (tx, prontos) = mpsc::channel::<Quadro>();
        let ctx = ctx.clone();
        std::thread::Builder::new()
            .name("oz-design-desenho".into())
            .spawn(move || {
                let mut desenho = vectorcraft_render::Renderer::new();
                let opcoes = vectorcraft_render::RenderOptions { artboards: true, ..Default::default() };
                while let Ok(mut p) = rx.recv() {
                    // Só o pedido mais novo importa.
                    while let Ok(mais_novo) = rx.try_recv() {
                        p = mais_novo;
                    }
                    let imagem = quadro(&mut desenho, &opcoes, &p.doc, p.chave);
                    if tx.send(Quadro { imagem, chave: p.chave }).is_err() {
                        break;
                    }
                    ctx.request_repaint();
                }
            })
            .expect("thread de desenho");
        Desenhista { pedidos, prontos, pedido: None, textura: None }
    }

    /// Pede um quadro novo se o documento, a vista ou o tamanho mudaram.
    pub fn pedir(&mut self, doc: Option<Arc<vectorcraft_doc::Document>>, revisao: u64, area: Rect, vista: Vista, ppp: f32) {
        let chave = Chave { revisao, vista, tamanho: area.size(), ppp };
        if self.pedido == Some(chave) || area.width() < 1.0 || area.height() < 1.0 {
            return;
        }
        if let Some(doc) = doc {
            self.pedido = Some(chave);
            let _ = self.pedidos.send(Pedido { doc, chave });
        }
    }

    /// Pega o quadro pronto mais novo.
    pub fn receber(&mut self, ctx: &egui::Context) {
        let mut ultimo = None;
        while let Ok(q) = self.prontos.try_recv() {
            ultimo = Some(q);
        }
        if let Some(q) = ultimo {
            match &mut self.textura {
                Some((t, chave)) => {
                    t.set(q.imagem, TextureOptions::LINEAR);
                    *chave = q.chave;
                }
                None => self.textura = Some((ctx.load_texture("oz-design-documento", q.imagem, TextureOptions::LINEAR), q.chave)),
            }
        }
    }

    /// O último quadro está em dia com o último pedido.
    #[cfg(test)]
    pub fn em_dia(&self) -> bool {
        matches!((&self.textura, self.pedido), (Some((_, a)), Some(b)) if *a == b)
    }

    /// Desenha o último quadro encaixado na vista atual.
    pub fn desenhar(&self, p: &egui::Painter, area: Rect, vista: Vista) {
        let Some((t, k)) = &self.textura else { return };
        // A região do documento que o quadro cobre, levada para a vista de agora.
        let feito = Rect::from_center_size(area.center(), k.tamanho);
        let a = k.vista.doc(feito, feito.min);
        let b = k.vista.doc(feito, feito.max);
        let destino = Rect::from_min_max(vista.tela(area, a), vista.tela(area, b));
        p.image(t.id(), destino, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
    }
}

fn cor([r, g, b]: [u8; 3]) -> Color32 {
    Color32::from_rgb(r, g, b)
}

/// Linhas de um caminho do documento, já na tela (curvas viram segmentos curtos).
fn polilinhas(caminho: &BezPath, vista: Vista, area: Rect) -> Vec<(Vec<Pos2>, bool)> {
    let mut saida: Vec<(Vec<Pos2>, bool)> = vec![];
    let tolerancia = 0.25 / vista.zoom.max(1e-6);
    vectorcraft_geom::kurbo::flatten(caminho.iter(), tolerancia, |el| match el {
        PathEl::MoveTo(p) => saida.push((vec![vista.tela(area, p)], false)),
        PathEl::LineTo(p) => {
            if let Some((v, _)) = saida.last_mut() {
                v.push(vista.tela(area, p));
            }
        }
        PathEl::ClosePath => {
            if let Some((_, fechado)) = saida.last_mut() {
                *fechado = true;
            }
        }
        _ => {}
    });
    saida
}

/// Desenha as guias das ferramentas (caixa de seleção, alças, linha da caneta, guias inteligentes).
pub fn desenhar_guias(p: &egui::Painter, area: Rect, vista: Vista, guias: &[Overlay]) {
    let t = |pt: Point| vista.tela(area, pt);
    for g in guias {
        match g {
            Overlay::Marquee(r) => {
                let r = Rect::from_two_pos(t(Point::new(r.x0, r.y0)), t(Point::new(r.x1, r.y1)));
                p.rect_filled(r, 0.0, Color32::from_white_alpha(10));
                p.add(Shape::dashed_line(&[r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom(), r.left_top()], Stroke::new(1.0, Color32::from_gray(140)), 4.0, 3.0));
            }
            Overlay::Path { path, color, width, dashed } => {
                let traco = Stroke::new(*width, cor(*color));
                for (mut pts, fechado) in polilinhas(path, vista, area) {
                    if fechado && pts.len() > 1 {
                        pts.push(pts[0]);
                    }
                    if *dashed {
                        p.add(Shape::dashed_line(&pts, traco, 4.0, 3.0));
                    } else {
                        p.add(Shape::line(pts, traco));
                    }
                }
            }
            Overlay::Line { a, b, color, dashed } => {
                let traco = Stroke::new(1.0, cor(*color));
                if *dashed {
                    p.add(Shape::dashed_line(&[t(*a), t(*b)], traco, 4.0, 3.0));
                } else {
                    p.line_segment([t(*a), t(*b)], traco);
                }
            }
            Overlay::Anchor { p: pt, color, filled, size } => {
                let r = Rect::from_center_size(t(*pt), vec2(*size, *size));
                if *filled {
                    p.rect_filled(r, 0.0, cor(*color));
                } else {
                    p.rect_filled(r, 0.0, Color32::WHITE);
                    p.rect_stroke(r, 0.0, Stroke::new(1.0, cor(*color)), egui::StrokeKind::Inside);
                }
            }
            Overlay::CurvePoint { p: pt, color, filled, size } => {
                if *filled {
                    p.circle_filled(t(*pt), size / 2.0, cor(*color));
                } else {
                    p.circle(t(*pt), size / 2.0, Color32::WHITE, Stroke::new(1.0, cor(*color)));
                }
            }
            Overlay::Handle { p: pt, color } => {
                p.circle_filled(t(*pt), 2.5, cor(*color));
            }
            Overlay::Label { p: pt, text, color } => {
                p.text(t(*pt) + vec2(4.0, -4.0), egui::Align2::LEFT_BOTTOM, text, oz_nucleo::tema::mono(10.0), cor(*color));
            }
            Overlay::Measure { p: pt, text } => {
                let galeria = p.layout_no_wrap(text.clone(), oz_nucleo::tema::mono(10.0), Color32::WHITE);
                let r = Rect::from_min_size(t(*pt) + vec2(12.0, 12.0), galeria.size() + vec2(10.0, 6.0));
                p.rect_filled(r, 4.0, Color32::from_rgba_unmultiplied(40, 40, 40, 230));
                p.galley(r.min + vec2(5.0, 3.0), galeria, Color32::WHITE);
            }
            Overlay::Highlight { quad, color: [r, g, b, a] } => {
                let pts = quad.iter().map(|q| t(*q)).collect();
                p.add(Shape::convex_polygon(pts, Color32::from_rgba_unmultiplied(*r, *g, *b, *a), Stroke::NONE));
            }
            Overlay::Swatch { p: pt, color: [r, g, b, a], selected } => {
                let r_ = Rect::from_center_size(t(*pt), vec2(9.0, 9.0));
                p.rect_filled(r_, 1.0, Color32::from_rgba_unmultiplied(*r, *g, *b, *a));
                if *selected {
                    p.rect_stroke(r_.expand(2.0), 1.0, Stroke::new(1.0, Color32::WHITE), egui::StrokeKind::Outside);
                }
            }
            Overlay::GridLine { a, b, color: [r, g, bl, al] } => {
                p.line_segment([t(*a), t(*b)], Stroke::new(1.0, Color32::from_rgba_unmultiplied(*r, *g, *bl, *al)));
            }
        }
    }
}

/// Caminhos de um objeto (e dos objetos dentro dele), como o motor os guarda.
fn caminhos<'a>(n: &'a vectorcraft_doc::Node, saida: &mut Vec<(vectorcraft_doc::NodeId, &'a vectorcraft_geom::PathData)>) {
    if let vectorcraft_doc::NodeKind::Path { path, .. } = &n.kind {
        saida.push((n.id, path));
    }
    for f in n.children().into_iter().flatten() {
        caminhos(f, saida);
    }
}

/// Acima disso o contorno de cada ponto pesa mais do que ajuda: só a caixa.
const MAX_PONTOS: usize = 4000;

/// A seleção no visor, como no Illustrator: contorno do objeto na cor da camada, pontos de
/// ancoragem (cheios = escolhidos), alças das curvas com a Seleção direta e a caixa com 8 alças
/// com a Seleção. A caixa some enquanto um arraste move ou muda o tamanho.
pub fn desenhar_selecao(p: &egui::Painter, area: Rect, vista: Vista, sessao: &vectorcraft_engine::Session) {
    let Ok(st) = sessao.doc() else { return };
    let sel = &st.selection;
    if sel.objects.is_empty() {
        return;
    }
    let ferramenta = sessao.tool_id();
    let direta = vectorcraft_tools::catalog::edits_anchors(ferramenta);
    let t = |pt: Point| vista.tela(area, pt);
    let mut todos = vec![];
    for id in &sel.objects {
        if let Some(n) = st.doc.node(*id) {
            caminhos(n, &mut todos);
        }
    }
    let muitos = todos.iter().map(|(_, c)| c.anchors().count()).sum::<usize>() > MAX_PONTOS;
    for id in &sel.objects {
        let Some(n) = st.doc.node(*id) else { continue };
        let cor_ = cor(st.doc.layer_color(*id));
        let parcial = sel.partial(*id);
        let mut dentro = vec![];
        caminhos(n, &mut dentro);
        for (dono, caminho) in dentro {
            for (pts, fechado) in polilinhas(&caminho.to_bezpath(), vista, area) {
                let mut pts = pts;
                if fechado && pts.len() > 1 {
                    pts.push(pts[0]);
                }
                p.add(Shape::line(pts, Stroke::new(1.0, cor_)));
            }
            if muitos {
                continue;
            }
            for (si, ai, a) in caminho.anchors() {
                let (escolhido, com_alcas) = match parcial {
                    Some(set) => {
                        let e = set.contains(&(si, ai));
                        (e, e)
                    }
                    None => (true, direta && dono == *id),
                };
                let centro = t(a.p);
                if com_alcas {
                    for h in [a.h_in, a.h_out].into_iter().filter(|h| h.distance(a.p) > 1e-6) {
                        p.line_segment([centro, t(h)], Stroke::new(1.0, cor_));
                        p.circle_filled(t(h), 2.5, cor_);
                    }
                }
                let lado = if direta || parcial.is_some() { 5.0 } else { 4.0 };
                let r = Rect::from_center_size(centro, vec2(lado, lado));
                if escolhido && (parcial.is_some() || !direta) {
                    p.rect_filled(r, 0.0, cor_);
                } else {
                    p.rect_filled(r, 0.0, Color32::WHITE);
                    p.rect_stroke(r, 0.0, Stroke::new(1.0, cor_), egui::StrokeKind::Inside);
                }
            }
        }
    }
    if ferramenta == "selection"
        && !sessao.tool_transforming()
        && sel.anchors.is_empty()
        && let Some(caixa) = sessao.transform_box(&sel.objects)
    {
        let cor_ = cor(st.doc.layer_color(sel.objects[0]));
        let doc = caixa.to_doc();
        let r = caixa.rect;
        let cantos = [Point::new(r.x0, r.y0), Point::new(r.x1, r.y0), Point::new(r.x1, r.y1), Point::new(r.x0, r.y1)].map(|q| t(doc * q));
        p.add(Shape::closed_line(cantos.to_vec(), Stroke::new(1.0, cor_)));
        for h in vectorcraft_tools::bbox::Handle::ALL {
            let q = Rect::from_center_size(t(doc * h.pos(r)), vec2(7.0, 7.0));
            p.rect_filled(q, 0.0, Color32::WHITE);
            p.rect_stroke(q, 0.0, Stroke::new(1.0, cor_), egui::StrokeKind::Inside);
        }
        // A bolinha do texto ao lado da caixa: vazia = texto de linha, cheia = caixa de texto.
        // Dois cliques nela trocam um pelo outro (o motor faz a troca).
        if let Some(w) = vectorcraft_tools::typewidget::TypeWidget::of(&st.doc, sel, &caixa, vista.zoom) {
            let (c, raio) = (t(w.at), vectorcraft_tools::typewidget::RADIUS_PX);
            p.circle_filled(c, raio, if w.area { cor_ } else { Color32::WHITE });
            p.circle_stroke(c, raio, Stroke::new(1.0, cor_));
        }
    }
    // Cantos dinâmicos: uma bolinha dentro de cada canto; arrastar arredonda (o motor faz).
    if matches!(ferramenta, "selection" | "directSelection")
        && let Some(w) = vectorcraft_tools::corners::CornerWidgets::showing(&st.doc, sel, vista.zoom, ferramenta == "directSelection", true, sessao.prefs.hide_corner_widget_above)
    {
        for (id, q) in w.visible_on() {
            let (c, cor_) = (t(q), cor(st.doc.layer_color(id)));
            p.circle_filled(c, 3.0, Color32::WHITE);
            p.circle_stroke(c, 3.0, Stroke::new(1.0, cor_));
            p.circle_filled(c, 1.0, cor_);
        }
    }
}

/// As guias do documento: as da prancheta só sobre ela, as do desenho de ponta a ponta do visor.
/// Guia escolhida (para mover ou apagar) fica destacada. Em fundo claro as guias são ciano (como no
/// Illustrator); em fundo escuro, o amarelo de guia do Studio.
pub fn desenhar_guias_do_documento(p: &egui::Painter, area: Rect, vista: Vista, sessao: &vectorcraft_engine::Session, fundo_claro: bool) {
    let Ok(st) = sessao.doc() else { return };
    let doc = &st.doc;
    let a = vista.doc(area, area.min);
    let b = vista.doc(area, area.max);
    for (i, g) in doc.guides.iter().enumerate().filter(|(_, g)| doc.guide_shown(g)) {
        let (de, ate) = doc.guide_span(g).unwrap_or(if g.vertical { (a.y, b.y) } else { (a.x, b.x) });
        let ponto = |ao_longo: f64| vista.tela(area, if g.vertical { Point::new(g.pos, ao_longo) } else { Point::new(ao_longo, g.pos) });
        let escolhida = st.selection.guides.contains(&i);
        let cor_ = match (fundo_claro, escolhida) {
            (true, false) => Color32::from_rgb(0x00, 0xB4, 0xE6),
            (true, true) => Color32::from_rgb(0x4F, 0x80, 0xFF),
            (false, false) => oz_nucleo::tema::GUIA,
            (false, true) => Color32::WHITE,
        };
        p.line_segment([ponto(de), ponto(ate)], Stroke::new(1.0, cor_));
    }
}

/// O ponteiro do mouse que a ferramenta pede.
pub fn ponteiro(c: Cursor) -> egui::CursorIcon {
    use egui::CursorIcon as I;
    match c {
        Cursor::Move | Cursor::SelectionCopy => I::Move,
        Cursor::Crosshair => I::Crosshair,
        Cursor::ResizeH => I::ResizeHorizontal,
        Cursor::ResizeV => I::ResizeVertical,
        Cursor::ResizeNwSe => I::ResizeNwSe,
        Cursor::ResizeNeSw => I::ResizeNeSw,
        Cursor::ShearH => I::ResizeColumn,
        Cursor::ShearV => I::ResizeRow,
        Cursor::Rotate | Cursor::RotateToward(_) => I::Alias,
        Cursor::Text => I::Text,
        Cursor::Pen
        | Cursor::PenDrawing
        | Cursor::PenAdd
        | Cursor::PenDelete
        | Cursor::PenClose
        | Cursor::PenContinue
        | Cursor::PenJoin
        | Cursor::PenConvert
        | Cursor::AnchorPoint
        | Cursor::Curvature => I::Crosshair,
        _ => I::Default,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn area() -> Rect {
        Rect::from_min_size(pos2(100.0, 50.0), vec2(800.0, 600.0))
    }

    #[test]
    fn tela_e_doc_sao_inversos() {
        let v = Vista { zoom: 2.5, centro: Point::new(300.0, 200.0) };
        let p = Point::new(123.0, 456.0);
        let volta = v.doc(area(), v.tela(area(), p));
        assert!((volta.x - p.x).abs() < 1e-3 && (volta.y - p.y).abs() < 1e-3);
        assert_eq!(v.tela(area(), v.centro), area().center());
    }

    #[test]
    fn ajustar_mostra_a_prancheta_inteira() {
        let v = Vista::ajustar(area(), [0.0, 0.0, 1080.0, 1920.0]);
        let topo = v.tela(area(), Point::new(0.0, 0.0));
        let base = v.tela(area(), Point::new(1080.0, 1920.0));
        assert!(area().contains(topo) && area().contains(base));
        assert!((base.y - topo.y) > area().height() * 0.8, "ocupa a altura quase toda");
    }

    #[test]
    fn zoom_mantem_o_ponto_sob_o_mouse() {
        let mut v = Vista { zoom: 1.0, centro: Point::new(500.0, 500.0) };
        let mouse = pos2(250.0, 400.0);
        let antes = v.doc(area(), mouse);
        v.zoom_em(area(), mouse, 3.0);
        let depois = v.doc(area(), mouse);
        assert!((antes.x - depois.x).abs() < 1e-6 && (antes.y - depois.y).abs() < 1e-6);
        assert_eq!(v.zoom, 3.0);
        v.zoom_em(area(), mouse, 1e9);
        assert_eq!(v.zoom, ZOOM_MAX, "zoom tem limite");
    }

    #[test]
    fn desenhista_desenha_fora_da_tela_e_acerta_a_cor() {
        let ctx = egui::Context::default();
        let mut d = crate::documento::Documento::novo("t", 200.0, 100.0).unwrap();
        let r = d.executar("shape.rectangle", serde_json::json!({"x": 0, "y": 0, "width": 100, "height": 100})).unwrap()["id"].clone();
        d.executar("paint.setFill", serde_json::json!({"color": "#ff0000", "ids": [r]})).unwrap();
        let mut desenhista = Desenhista::novo(&ctx);
        let area = Rect::from_min_size(Pos2::ZERO, vec2(200.0, 100.0));
        let vista = Vista { zoom: 1.0, centro: Point::new(100.0, 50.0) };
        desenhista.pedir(d.doc(), d.revisao(), area, vista, 1.0);
        let inicio = std::time::Instant::now();
        while !desenhista.em_dia() && inicio.elapsed().as_secs() < 30 {
            std::thread::sleep(std::time::Duration::from_millis(5));
            desenhista.receber(&ctx);
        }
        let (t, _) = desenhista.textura.as_ref().expect("quadro pronto");
        assert_eq!(t.size(), [200, 100]);
        // O quadro em dobro (tela de alta resolução): o quadrado vermelho à esquerda, a prancheta
        // branca à direita.
        let chave = Chave { revisao: 0, vista, tamanho: area.size(), ppp: 2.0 };
        let img = quadro(&mut vectorcraft_render::Renderer::new(), &vectorcraft_render::RenderOptions { artboards: true, ..Default::default() }, &d.doc().unwrap(), chave);
        assert_eq!(img.size, [400, 200]);
        let px = |x: usize, y: usize| img.pixels[y * 400 + x];
        assert_eq!(px(100, 100), Color32::from_rgb(255, 0, 0));
        assert_eq!(px(300, 100), Color32::WHITE);
        // Mesmo pedido de novo não manda nada para a thread.
        let antes = desenhista.pedido;
        desenhista.pedir(d.doc(), d.revisao(), area, vista, 1.0);
        assert_eq!(antes, desenhista.pedido);
    }
}
