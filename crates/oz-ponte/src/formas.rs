//! Formas (ferramenta Forma): retângulo ou elipse numa camada de forma do EffectCraft, com
//! preenchimento e contorno opcional. Base de tarjas, fundos de texto e faixas.

use effectcraft_keyframe::Value;
use effectcraft_project::{Comp, ItemId as EcItemId, ItemKind, Layer, LayerSource, Project as EcProject, PropGroup, build, build::Ids};
use effectcraft_time::{FrameRate, TICKS_PER_SECOND, Tick};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TipoForma {
    Retangulo,
    Elipse,
    /// Desenhado com a Caneta (caminho livre).
    Desenho,
}

impl TipoForma {
    pub fn nome(self) -> &'static str {
        match self {
            TipoForma::Retangulo => "Retângulo",
            TipoForma::Elipse => "Elipse",
            TipoForma::Desenho => "Desenho",
        }
    }
    fn id(self) -> &'static str {
        match self {
            TipoForma::Retangulo => "rect",
            TipoForma::Elipse => "ellipse",
            TipoForma::Desenho => "path",
        }
    }
}

/// O que o painel mostra de uma forma.
#[derive(Clone, Debug, PartialEq)]
pub struct Forma {
    pub tipo: TipoForma,
    pub largura: f64,
    pub altura: f64,
    /// Cantos arredondados (só no retângulo), em px.
    pub arredondamento: f64,
    /// RGBA de 0 a 1.
    pub cor: [f32; 4],
    /// Largura do contorno (0 = sem).
    pub contorno: f64,
    pub cor_contorno: [f32; 4],
}

fn seg(s: f64) -> Tick {
    Tick((s * TICKS_PER_SECOND as f64) as i64)
}

fn cor_ec(c: [f32; 4]) -> [f64; 4] {
    [c[0] as f64, c[1] as f64, c[2] as f64, c[3] as f64]
}

fn cor_oz(v: &Value) -> Option<[f32; 4]> {
    match v {
        Value::Color(c) => Some([c[0] as f32, c[1] as f32, c[2] as f32, c[3] as f32]),
        _ => None,
    }
}

/// Motion novo com uma forma no meio (`largura`×`altura` do vídeo), que aparece e some.
pub fn motion_forma(largura: u32, altura: u32, fps: (i64, i64), duracao: f64, tipo: TipoForma) -> (EcProject, EcItemId) {
    let mut p = EcProject::default();
    let dur = seg(duracao.max(0.5));
    let taxa = FrameRate { num: fps.0, den: fps.1 };
    let mut comp = Comp::new(largura, altura, taxa, dur);
    let l = camada_forma(&mut p, &comp, tipo);
    comp.layers.push(l);
    let id = p.add_item(tipo.nome(), effectcraft_color::Label::Red, None, ItemKind::Comp(comp.into()));
    (p, id)
}

/// Põe um desenho da Caneta por cima das camadas: `pontos` no espaço do motion (pixels da
/// composição). Fechado ganha preenchimento; aberto, só contorno. Devolve o índice (0).
pub fn adicionar_desenho(p: &mut EcProject, comp: EcItemId, pontos: &[[f64; 2]], fechado: bool) -> Option<usize> {
    if pontos.len() < 2 {
        return None;
    }
    let c = p.comp(comp)?.clone();
    let mut l = build::layer(p, &c, TipoForma::Desenho.nome(), LayerSource::Shape, (c.width, c.height), None);
    let mut next = p.next_id;
    {
        let mut ids = Ids(&mut next);
        let n = pontos.len();
        let sp = effectcraft_keyframe::ShapePath { vertices: pontos.to_vec(), in_tangents: vec![[0.0, 0.0]; n], out_tangents: vec![[0.0, 0.0]; n], closed: fechado, ..Default::default() };
        let caminho = build::shape_path(&mut ids, sp);
        let pintura = if fechado { build::shape_fill(&mut ids, [0.96, 0.96, 0.96, 1.0]) } else { build::shape_stroke(&mut ids, [0.96, 0.96, 0.96, 1.0], 8.0) };
        let g = build::shape_group(&mut ids, TipoForma::Desenho.nome(), vec![caminho, pintura]);
        if let Some(cont) = l.props.sub_mut("contents") {
            cont.children.push(g.into());
        }
    }
    p.next_id = p.next_id.max(next);
    // os pontos já estão no espaço da composição: âncora e posição na origem
    definir(&mut l, "transform/anchor", Value::Vec3([0.0, 0.0, 0.0]));
    definir(&mut l, "transform/position", Value::Vec3([0.0, 0.0, 0.0]));
    p.comp_mut(comp)?.layers.insert(0, l);
    Some(0)
}

/// Põe uma forma nova por cima das camadas do motion. Devolve o índice (0 = a de cima).
pub fn adicionar_forma(p: &mut EcProject, comp: EcItemId, tipo: TipoForma) -> Option<usize> {
    let c = p.comp(comp)?.clone();
    let l = camada_forma(p, &c, tipo);
    p.comp_mut(comp)?.layers.insert(0, l);
    Some(0)
}

fn camada_forma(p: &mut EcProject, comp: &Comp, tipo: TipoForma) -> Layer {
    let (largura, altura) = (comp.width, comp.height);
    let dur = comp.duration;
    let taxa = comp.frame_rate;
    let mut l = build::layer(p, comp, tipo.nome(), LayerSource::Shape, (largura, altura), None);
    let lado = largura.min(altura) as f64;
    let (w, h) = match tipo {
        TipoForma::Retangulo => (lado * 0.62, lado * 0.16),
        TipoForma::Elipse | TipoForma::Desenho => (lado * 0.3, lado * 0.3),
    };
    let mut next = p.next_id;
    {
        let mut ids = Ids(&mut next);
        let caminho = match tipo {
            TipoForma::Retangulo => build::shape_rect(&mut ids, [w, h], [0.0, 0.0], (h * 0.18).round()),
            TipoForma::Elipse | TipoForma::Desenho => build::shape_ellipse(&mut ids, [w, h], [0.0, 0.0]),
        };
        let fill = build::shape_fill(&mut ids, [0.96, 0.96, 0.96, 1.0]);
        let g = build::shape_group(&mut ids, tipo.nome(), vec![caminho, fill]);
        if let Some(c) = l.props.sub_mut("contents") {
            c.children.push(g.into());
        }
    }
    p.next_id = p.next_id.max(next);
    // a forma fica na origem da camada: âncora em 0 e posição no meio do vídeo
    definir(&mut l, "transform/anchor", Value::Vec3([0.0, 0.0, 0.0]));
    definir(&mut l, "transform/position", Value::Vec3([largura as f64 / 2.0, altura as f64 / 2.0, 0.0]));
    // aparece e some (como o texto), no quadro
    let q = taxa.num as f64 / taxa.den.max(1) as f64;
    let no_quadro = |s: f64| seg((s * q).round() / q);
    let (entra, sai) = (no_quadro(0.3), Tick(dur.0 - no_quadro(0.3).0));
    crate::criar::animar(&mut l, "transform/opacity", vec![(Tick(0), Value::Scalar(0.0)), (entra, Value::Scalar(100.0)), (sai, Value::Scalar(100.0)), (dur, Value::Scalar(0.0))]);
    l
}

fn definir(l: &mut Layer, caminho: &str, v: Value) {
    if let Some(pr) = l.props.prop_mut(caminho) {
        pr.value = v;
    }
}

/// O conteúdo do primeiro grupo da camada de forma.
fn conteudo(l: &Layer) -> Option<&PropGroup> {
    l.props.sub("contents")?.groups().next()?.sub("contents")
}

fn conteudo_mut(l: &mut Layer) -> Option<&mut PropGroup> {
    let g = l.props.sub_mut("contents")?.children.iter_mut().find_map(|c| c.as_group_mut())?;
    g.sub_mut("contents")
}

/// A forma da camada `i`, se ela for um retângulo ou elipse feito aqui (ou parecido).
pub fn ler_forma(p: &EcProject, comp: EcItemId, i: usize) -> Option<Forma> {
    let l = p.comp(comp)?.layers.get(i)?;
    if !matches!(l.source, LayerSource::Shape) {
        return None;
    }
    let c = conteudo(l)?;
    let (tipo, caminho) = c.groups().find_map(|g| match g.match_id.as_str() {
        "rect" => Some((TipoForma::Retangulo, g)),
        "ellipse" => Some((TipoForma::Elipse, g)),
        "path" => Some((TipoForma::Desenho, g)),
        _ => None,
    })?;
    let [largura, altura] = match caminho.get("size").map(|p| &p.value) {
        Some(Value::Vec2(v)) => *v,
        _ => match caminho.get("path").map(|p| &p.value) {
            // desenho: o tamanho é o da caixa dos pontos
            Some(Value::Path(sp)) if !sp.vertices.is_empty() => {
                let (mut a, mut b) = ([f64::MAX; 2], [f64::MIN; 2]);
                for v in &sp.vertices {
                    a = [a[0].min(v[0]), a[1].min(v[1])];
                    b = [b[0].max(v[0]), b[1].max(v[1])];
                }
                [b[0] - a[0], b[1] - a[1]]
            }
            _ => [0.0, 0.0],
        },
    };
    let arredondamento = match caminho.get("roundness").map(|p| &p.value) {
        Some(Value::Scalar(v)) => *v,
        _ => 0.0,
    };
    let cor = c.groups().find(|g| g.match_id == "fill").and_then(|g| g.get("color")).and_then(|p| cor_oz(&p.value)).unwrap_or([1.0, 1.0, 1.0, 1.0]);
    let traco = c.groups().find(|g| g.match_id == "stroke");
    let contorno = traco.and_then(|g| g.get("width")).and_then(|p| if let Value::Scalar(v) = p.value { Some(v) } else { None }).unwrap_or(0.0);
    let cor_contorno = traco.and_then(|g| g.get("color")).and_then(|p| cor_oz(&p.value)).unwrap_or([0.0, 0.0, 0.0, 1.0]);
    Some(Forma { tipo, largura, altura, arredondamento, cor, contorno, cor_contorno })
}

/// Muda tamanho, arredondamento, cor e contorno (põe ou tira o contorno).
pub fn escrever_forma(p: &mut EcProject, comp: EcItemId, i: usize, f: &Forma) -> bool {
    let mut next = p.next_id;
    let Some(l) = p.comp_mut(comp).and_then(|c| c.layers.get_mut(i)) else { return false };
    let Some(c) = conteudo_mut(l) else { return false };
    let id = f.tipo.id();
    let Some(caminho) = c.children.iter_mut().filter_map(|n| n.as_group_mut()).find(|g| g.match_id == id) else { return false };
    if let Some(pr) = caminho.get_mut("size") {
        pr.value = Value::Vec2([f.largura.max(1.0), f.altura.max(1.0)]);
        pr.keys.clear();
    }
    if let Some(pr) = caminho.get_mut("roundness") {
        pr.value = Value::Scalar(f.arredondamento.max(0.0));
    }
    if let Some(pr) = c.children.iter_mut().filter_map(|n| n.as_group_mut()).find(|g| g.match_id == "fill").and_then(|g| g.get_mut("color")) {
        pr.value = Value::Color(cor_ec(f.cor));
    }
    let k = c.children.iter().position(|n| n.as_group().is_some_and(|g| g.match_id == "stroke"));
    match (k, f.contorno > 0.0) {
        (Some(k), false) => {
            c.children.remove(k);
        }
        (None, true) => {
            // o contorno vai antes do preenchimento na lista (desenha por cima, como no After)
            let traco = build::shape_stroke(&mut Ids(&mut next), cor_ec(f.cor_contorno), f.contorno);
            let pos = c.children.iter().position(|n| n.as_group().is_some_and(|g| g.match_id == "fill")).unwrap_or(c.children.len());
            c.children.insert(pos, traco.into());
        }
        (Some(k), true) => {
            if let Some(g) = c.children[k].as_group_mut() {
                if let Some(pr) = g.get_mut("width") {
                    pr.value = Value::Scalar(f.contorno);
                }
                if let Some(pr) = g.get_mut("color") {
                    pr.value = Value::Color(cor_ec(f.cor_contorno));
                }
            }
        }
        (None, false) => {}
    }
    p.next_id = p.next_id.max(next);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pixel_do_meio(p: &EcProject, comp: EcItemId) -> [f32; 4] {
        let arq = crate::escrever_arquivo(p, comp);
        let f = crate::FonteMotion::from_bytes("forma", arq.as_bytes()).unwrap();
        let q = f.quadro(filmcraft_time::Tick(seg(1.0).0), 0.25);
        let filmcraft_frame::PixelData::RgbaF32(px) = &q.data else { panic!() };
        let (w, h) = (q.width as usize, q.height as usize);
        let i = ((h / 2) * w + w / 2) * 4;
        [px[i], px[i + 1], px[i + 2], px[i + 3]]
    }

    #[test]
    fn retangulo_aparece_no_meio_e_muda_de_cor_e_tamanho() {
        let (mut p, comp) = motion_forma(1920, 1080, (30, 1), 3.0, TipoForma::Retangulo);
        let f = ler_forma(&p, comp, 0).expect("forma");
        assert_eq!(f.tipo, TipoForma::Retangulo);
        assert!(f.largura > f.altura);
        let meio = pixel_do_meio(&p, comp);
        assert!(meio[3] > 0.95 && meio[0] > 0.8, "branco opaco no meio: {meio:?}");

        let novo = Forma { cor: [1.0, 0.0, 0.0, 1.0], largura: 300.0, altura: 120.0, contorno: 6.0, ..f };
        assert!(escrever_forma(&mut p, comp, 0, &novo));
        assert_eq!(ler_forma(&p, comp, 0).unwrap(), novo);
        let meio = pixel_do_meio(&p, comp);
        assert!(meio[0] > 0.8 && meio[1] < 0.1, "vermelho: {meio:?}");
        // tirar o contorno
        assert!(escrever_forma(&mut p, comp, 0, &Forma { contorno: 0.0, ..novo.clone() }));
        assert_eq!(ler_forma(&p, comp, 0).unwrap().contorno, 0.0);
    }

    #[test]
    fn elipse_e_texto_nao_e_forma() {
        let (p, comp) = motion_forma(1080, 1920, (30, 1), 2.0, TipoForma::Elipse);
        assert_eq!(ler_forma(&p, comp, 0).unwrap().tipo, TipoForma::Elipse);
        let (t, c) = crate::criar::motion_texto(1920, 1080, (30, 1), 2.0, "Oi");
        assert!(ler_forma(&t, c, 0).is_none());
    }

    #[test]
    fn caneta_desenha_triangulo_preenchido() {
        let (mut p, comp) = motion_forma(640, 360, (30, 1), 2.0, TipoForma::Elipse);
        let tri = [[220.0, 260.0], [320.0, 100.0], [420.0, 260.0]];
        assert_eq!(adicionar_desenho(&mut p, comp, &tri, true), Some(0));
        let f = ler_forma(&p, comp, 0).expect("desenho é forma");
        assert_eq!(f.tipo, TipoForma::Desenho);
        assert_eq!((f.largura, f.altura), (200.0, 160.0));
        // mudar a cor do desenho
        assert!(escrever_forma(&mut p, comp, 0, &Forma { cor: [1.0, 0.0, 0.0, 1.0], ..f }));
        let arq = crate::escrever_arquivo(&p, comp);
        let fonte = crate::FonteMotion::from_bytes("c", arq.as_bytes()).unwrap();
        let q = fonte.quadro(filmcraft_time::Tick(seg(1.0).0), 1.0);
        let filmcraft_frame::PixelData::RgbaF32(px) = &q.data else { panic!() };
        let i = (210 * q.width as usize + 320) * 4;
        assert!(px[i + 3] > 0.9 && px[i] > 0.8 && px[i + 1] < 0.1, "dentro do triângulo, vermelho: {:?}", &px[i..i + 4]);
        assert!(adicionar_desenho(&mut p, comp, &[[1.0, 1.0]], false).is_none(), "um ponto só não desenha");
    }
}
