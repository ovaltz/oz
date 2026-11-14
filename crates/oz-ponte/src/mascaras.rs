//! Máscaras desenhadas numa camada do motion (como as do After): retângulo, elipse ou pontos da
//! caneta; modo (Somar, Subtrair, Intersecção, Nenhum), inverter, suavizar borda (feather),
//! expansão e opacidade. O caminho e os números podem ser animados (keyframe no cursor).
//!
//! Os pontos ficam no espaço da camada (como no After). Para o desenho na prancheta, use
//! [`contorno_na_comp`], que devolve o contorno já no espaço da composição.

use effectcraft_keyframe::{ShapePath, Value};
use effectcraft_project::{GroupKind, ItemId as EcItemId, Layer, MaskMode, Node, Project as EcProject, PropGroup, build, build::Ids};
use filmcraft_time::Tick;

use crate::timeline_motion::MapaTempo;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModoMascara {
    Somar,
    Subtrair,
    Interseccao,
    Nenhum,
}

impl ModoMascara {
    pub const TODOS: [ModoMascara; 4] = [ModoMascara::Somar, ModoMascara::Subtrair, ModoMascara::Interseccao, ModoMascara::Nenhum];
    pub fn nome(self) -> &'static str {
        match self {
            ModoMascara::Somar => "Somar",
            ModoMascara::Subtrair => "Subtrair",
            ModoMascara::Interseccao => "Intersecção",
            ModoMascara::Nenhum => "Nenhum",
        }
    }
    fn ec(self) -> MaskMode {
        match self {
            ModoMascara::Somar => MaskMode::Add,
            ModoMascara::Subtrair => MaskMode::Subtract,
            ModoMascara::Interseccao => MaskMode::Intersect,
            ModoMascara::Nenhum => MaskMode::None,
        }
    }
    fn de_ec(m: MaskMode) -> Self {
        match m {
            MaskMode::Subtract => ModoMascara::Subtrair,
            MaskMode::Intersect => ModoMascara::Interseccao,
            MaskMode::None => ModoMascara::Nenhum,
            _ => ModoMascara::Somar,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FormaMascara {
    Retangulo,
    Elipse,
}

/// Números que o painel mostra e anima.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NumeroMascara {
    Suavizar,
    Expansao,
    Opacidade,
}

impl NumeroMascara {
    fn id(self) -> &'static str {
        match self {
            NumeroMascara::Suavizar => "feather",
            NumeroMascara::Expansao => "expansion",
            NumeroMascara::Opacidade => "opacity",
        }
    }
}

/// O que o painel mostra de uma máscara (valores no cursor).
#[derive(Clone, Debug, PartialEq)]
pub struct Mascara {
    pub nome: String,
    pub modo: ModoMascara,
    pub invertida: bool,
    pub suavizar: f64,
    pub expansao: f64,
    pub opacidade: f64,
    pub caminho_animado: bool,
    pub numeros_animados: [bool; 3],
    pub pontos: usize,
}

const TOLERANCIA: i64 = effectcraft_time::TICKS_PER_SECOND / 120;

fn camada_mut(p: &mut EcProject, comp: EcItemId, i: usize) -> Option<&mut Layer> {
    p.comp_mut(comp)?.layers.get_mut(i)
}

fn tempo(l: &Layer, mapa: &MapaTempo, t: Tick) -> effectcraft_time::Tick {
    l.layer_time(effectcraft_time::Tick(mapa.video_para_motion(t).0))
}

fn grupos(l: &Layer) -> Vec<&PropGroup> {
    l.masks()
        .map(|g| g.children.iter().filter_map(|n| if let Node::Group(g) = n { if matches!(g.kind, GroupKind::Mask { .. }) { Some(g) } else { None } } else { None }).collect())
        .unwrap_or_default()
}

fn grupo_mut(l: &mut Layer, m: usize) -> Option<&mut PropGroup> {
    l.props
        .sub_mut("masks")?
        .children
        .iter_mut()
        .filter_map(|n| if let Node::Group(g) = n { if matches!(g.kind, GroupKind::Mask { .. }) { Some(g) } else { None } } else { None })
        .nth(m)
}

fn prop_de<'a>(g: &'a PropGroup, id: &str) -> Option<&'a effectcraft_project::Property> {
    g.children.iter().find_map(|n| if let Node::Prop(p) = n { (p.match_id == id).then_some(p) } else { None })
}

fn prop_de_mut<'a>(g: &'a mut PropGroup, id: &str) -> Option<&'a mut effectcraft_project::Property> {
    g.children.iter_mut().find_map(|n| if let Node::Prop(p) = n { (p.match_id == id).then_some(p) } else { None })
}

/// Centro e tamanho padrão de uma máscara nova, no espaço da camada: no ponto de âncora, com
/// metade do lado menor da composição.
fn padrao(p: &EcProject, comp: EcItemId, l: &Layer) -> ([f64; 2], f64) {
    let c = p.comp(comp);
    let lado = c.map(|c| c.width.min(c.height) as f64).unwrap_or(1080.0);
    let a = l.props.prop("transform/anchor").map(|a| a.value_at(effectcraft_time::Tick(0)).as_vec2()).unwrap_or([0.0, 0.0]);
    (a, lado * 0.5)
}

fn inserir(p: &mut EcProject, comp: EcItemId, i: usize, caminho: ShapePath, nome_base: &str) -> Option<usize> {
    let n = p.comp(comp)?.layers.get(i).map(|l| grupos(l).len())?;
    let mut next = p.next_id;
    let g = build::mask(&mut Ids(&mut next), &format!("{nome_base} {}", n + 1), caminho, MaskMode::Add, build::MASK_COLORS[n % build::MASK_COLORS.len()]);
    p.next_id = p.next_id.max(next);
    let l = camada_mut(p, comp, i)?;
    if l.props.sub("masks").is_none() {
        let mut next = 0u64;
        let vazio = build::masks(&mut Ids(&mut next));
        l.props.children.push(vazio.into());
    }
    l.props.sub_mut("masks")?.children.push(g.into());
    Some(n)
}

/// Máscara retangular ou elíptica no meio da camada. Devolve o índice da máscara.
pub fn adicionar(p: &mut EcProject, comp: EcItemId, i: usize, forma: FormaMascara) -> Option<usize> {
    let l = p.comp(comp)?.layers.get(i)?;
    let (c, lado) = padrao(p, comp, l);
    adicionar_em(p, comp, i, forma, c, [lado, lado])
}

/// Retângulo/elipse com centro e tamanho dados (espaço da camada).
pub fn adicionar_em(p: &mut EcProject, comp: EcItemId, i: usize, forma: FormaMascara, centro: [f64; 2], tamanho: [f64; 2]) -> Option<usize> {
    let (caminho, nome) = match forma {
        FormaMascara::Retangulo => (ShapePath::rect(centro, tamanho[0], tamanho[1]), "Retângulo"),
        FormaMascara::Elipse => (ShapePath::ellipse(centro, tamanho[0], tamanho[1]), "Elipse"),
    };
    inserir(p, comp, i, caminho, nome)
}

/// Retângulo/elipse com centro e tamanho em pixels da composição (converte para a camada).
pub fn adicionar_na_comp(p: &mut EcProject, comp: EcItemId, i: usize, forma: FormaMascara, centro: [f64; 2], tamanho: [f64; 2]) -> Option<usize> {
    let l = p.comp(comp)?.layers.get(i)?;
    let (pos, anc, esc, rot) = transformacao(l, effectcraft_time::Tick(0));
    let c = comp_para_camada(centro, pos, anc, esc, rot);
    let t = [tamanho[0] / esc[0].abs().max(1e-6), tamanho[1] / esc[1].abs().max(1e-6)];
    adicionar_em(p, comp, i, forma, c, t)
}

/// Máscara por pontos (caneta), em pixels da composição: converte para o espaço da camada.
pub fn adicionar_pontos(p: &mut EcProject, comp: EcItemId, i: usize, pontos_comp: &[[f64; 2]]) -> Option<usize> {
    if pontos_comp.len() < 3 {
        return None;
    }
    let l = p.comp(comp)?.layers.get(i)?;
    let tc = l.comp_time(effectcraft_time::Tick(0));
    adicionar_pontos_em(p, comp, i, pontos_comp, tc)
}

/// Máscara por pontos desenhada no visor no instante `t` (tempo do vídeo): os pontos são
/// convertidos com a transformação da camada **naquele instante**, com pai e tudo (BUG-0015: a
/// conversão usava o começo da camada, quando o texto ainda está no meio da entrada, e ignorava o
/// pai; a máscara caía fora do lugar desenhado e a camada sumia).
pub fn adicionar_pontos_no_tempo(p: &mut EcProject, comp: EcItemId, i: usize, pontos_comp: &[[f64; 2]], mapa: &MapaTempo, t: Tick) -> Option<usize> {
    let tc = effectcraft_time::Tick(mapa.video_para_motion(t).0);
    adicionar_pontos_em(p, comp, i, pontos_comp, tc)
}

fn adicionar_pontos_em(p: &mut EcProject, comp: EcItemId, i: usize, pontos_comp: &[[f64; 2]], tc: effectcraft_time::Tick) -> Option<usize> {
    if pontos_comp.len() < 3 {
        return None;
    }
    let inv = matriz(p, comp, i, tc)?.inverse()?;
    let pts: Vec<[f64; 2]> = pontos_comp.iter().map(|q| aplicar(&inv, *q)).collect();
    inserir(p, comp, i, ShapePath::polygon(&pts, true), "Desenho")
}

/// Camada → composição no instante `tc` (tempo do motion), com âncora, escala, rotação e pai.
fn matriz(p: &EcProject, comp: EcItemId, i: usize, tc: effectcraft_time::Tick) -> Option<effectcraft_geom::Mat3> {
    let c = p.comp(comp)?;
    let l = c.layers.get(i)?;
    let ctx = effectcraft_render::EvalCtx::new(p, comp, c, tc);
    Some(ctx.layer_to_comp(l).0)
}

fn aplicar(m: &effectcraft_geom::Mat3, q: [f64; 2]) -> [f64; 2] {
    let v = m.apply(effectcraft_geom::vec2(q[0], q[1]));
    [v.x, v.y]
}

fn transformacao(l: &Layer, t: effectcraft_time::Tick) -> ([f64; 2], [f64; 2], [f64; 2], f64) {
    let v2 = |c: &str, d: [f64; 2]| l.props.prop(c).map(|p| p.value_at(t).as_vec2()).unwrap_or(d);
    let pos = v2("transform/position", [0.0, 0.0]);
    let anc = v2("transform/anchor", [0.0, 0.0]);
    let esc = v2("transform/scale", [100.0, 100.0]);
    let rot = l.props.prop("transform/rotation").map(|p| p.value_at(t).as_f64()).unwrap_or(0.0);
    (pos, anc, [esc[0] / 100.0, esc[1] / 100.0], rot.to_radians())
}

fn comp_para_camada(q: [f64; 2], pos: [f64; 2], anc: [f64; 2], esc: [f64; 2], rot: f64) -> [f64; 2] {
    let (x, y) = (q[0] - pos[0], q[1] - pos[1]);
    let (s, c) = (-rot).sin_cos();
    let (x, y) = (x * c - y * s, x * s + y * c);
    [x / esc[0].max(1e-6) + anc[0], y / esc[1].max(1e-6) + anc[1]]
}

pub fn quantas(p: &EcProject, comp: EcItemId, i: usize) -> usize {
    p.comp(comp).and_then(|c| c.layers.get(i)).map(|l| grupos(l).len()).unwrap_or(0)
}

/// Lista as máscaras da camada com os valores no cursor.
pub fn listar(p: &EcProject, comp: EcItemId, i: usize, mapa: &MapaTempo, t: Tick) -> Vec<Mascara> {
    let Some(l) = p.comp(comp).and_then(|c| c.layers.get(i)) else { return Vec::new() };
    let lt = tempo(l, mapa, t);
    grupos(l)
        .into_iter()
        .map(|g| {
            let (modo, invertida) = match g.kind {
                GroupKind::Mask { mode, inverted, .. } => (ModoMascara::de_ec(mode), inverted),
                _ => (ModoMascara::Somar, false),
            };
            let num = |id: &str| prop_de(g, id).map(|p| p.value_at(lt).components().first().copied().unwrap_or(0.0)).unwrap_or(0.0);
            let anim = |id: &str| prop_de(g, id).is_some_and(|p| p.is_animated());
            Mascara {
                nome: g.name.clone(),
                modo,
                invertida,
                suavizar: num("feather"),
                expansao: num("expansion"),
                opacidade: num("opacity"),
                caminho_animado: anim("path"),
                numeros_animados: [anim("feather"), anim("expansion"), anim("opacity")],
                pontos: prop_de(g, "path").and_then(|p| p.value_at(lt).as_path().map(|c| c.len())).unwrap_or(0),
            }
        })
        .collect()
}

pub fn definir_modo(p: &mut EcProject, comp: EcItemId, i: usize, m: usize, modo: ModoMascara) -> bool {
    let Some(g) = camada_mut(p, comp, i).and_then(|l| grupo_mut(l, m)) else { return false };
    if let GroupKind::Mask { mode, .. } = &mut g.kind {
        *mode = modo.ec();
    }
    true
}

pub fn definir_invertida(p: &mut EcProject, comp: EcItemId, i: usize, m: usize, inv: bool) -> bool {
    let Some(g) = camada_mut(p, comp, i).and_then(|l| grupo_mut(l, m)) else { return false };
    if let GroupKind::Mask { inverted, .. } = &mut g.kind {
        *inverted = inv;
    }
    true
}

pub fn renomear(p: &mut EcProject, comp: EcItemId, i: usize, m: usize, nome: &str) -> bool {
    let Some(g) = camada_mut(p, comp, i).and_then(|l| grupo_mut(l, m)) else { return false };
    g.name = nome.to_string();
    true
}

pub fn apagar(p: &mut EcProject, comp: EcItemId, i: usize, m: usize) -> bool {
    let Some(l) = camada_mut(p, comp, i) else { return false };
    let Some(g) = l.props.sub_mut("masks") else { return false };
    let mut k = 0;
    let pos = g.children.iter().position(|n| {
        if let Node::Group(g) = n {
            if matches!(g.kind, GroupKind::Mask { .. }) {
                if k == m {
                    return true;
                }
                k += 1;
            }
        }
        false
    });
    match pos {
        Some(x) => {
            g.children.remove(x);
            true
        }
        None => false,
    }
}

/// Muda um número no cursor (keyframe se animado; valor fixo se não). Suavizar é o mesmo nos dois eixos.
pub fn escrever_numero(p: &mut EcProject, comp: EcItemId, i: usize, m: usize, n: NumeroMascara, mapa: &MapaTempo, t: Tick, v: f64) -> bool {
    let Some(l) = camada_mut(p, comp, i) else { return false };
    let lt = tempo(l, mapa, t);
    let Some(pr) = grupo_mut(l, m).and_then(|g| prop_de_mut(g, n.id())) else { return false };
    let v = match n {
        NumeroMascara::Suavizar => Value::Vec2([v.max(0.0), v.max(0.0)]),
        NumeroMascara::Opacidade => Value::Scalar(v.clamp(0.0, 100.0)),
        NumeroMascara::Expansao => Value::Scalar(v),
    };
    let lt = pr.keys.iter().find(|k| (k.time.0 - lt.0).abs() <= TOLERANCIA).map_or(lt, |k| k.time);
    pr.set_value_at(lt, v);
    true
}

/// Liga/desliga o cronômetro do caminho (`numero = None`) ou de um número.
pub fn animar(p: &mut EcProject, comp: EcItemId, i: usize, m: usize, numero: Option<NumeroMascara>, mapa: &MapaTempo, t: Tick, ligar: bool) -> bool {
    let Some(l) = camada_mut(p, comp, i) else { return false };
    let lt = tempo(l, mapa, t);
    let id = numero.map_or("path", |n| n.id());
    let Some(pr) = grupo_mut(l, m).and_then(|g| prop_de_mut(g, id)) else { return false };
    pr.set_animated(ligar, lt);
    true
}

/// Caminho no cursor, no espaço da camada.
pub fn caminho(p: &EcProject, comp: EcItemId, i: usize, m: usize, mapa: &MapaTempo, t: Tick) -> Option<ShapePath> {
    let l = p.comp(comp)?.layers.get(i)?;
    let lt = tempo(l, mapa, t);
    let g = *grupos(l).get(m)?;
    prop_de(g, "path")?.value_at(lt).as_path().cloned()
}

/// Troca o caminho no cursor (keyframe do caminho se o cronômetro estiver ligado).
pub fn escrever_caminho(p: &mut EcProject, comp: EcItemId, i: usize, m: usize, mapa: &MapaTempo, t: Tick, c: ShapePath) -> bool {
    let Some(l) = camada_mut(p, comp, i) else { return false };
    let lt = tempo(l, mapa, t);
    let Some(pr) = grupo_mut(l, m).and_then(|g| prop_de_mut(g, "path")) else { return false };
    let lt = pr.keys.iter().find(|k| (k.time.0 - lt.0).abs() <= TOLERANCIA).map_or(lt, |k| k.time);
    pr.set_value_at(lt, Value::Path(c));
    true
}

/// Move um ponto do caminho para `para` (pixels da composição). As tangentes vão junto.
pub fn mover_ponto(p: &mut EcProject, comp: EcItemId, i: usize, m: usize, ponto: usize, mapa: &MapaTempo, t: Tick, para: [f64; 2]) -> bool {
    let Some(mut c) = caminho(p, comp, i, m, mapa, t) else { return false };
    let tc = effectcraft_time::Tick(mapa.video_para_motion(t).0);
    let Some(inv) = matriz(p, comp, i, tc).and_then(|m| m.inverse()) else { return false };
    let Some(v) = c.vertices.get_mut(ponto) else { return false };
    *v = aplicar(&inv, para);
    escrever_caminho(p, comp, i, m, mapa, t, c)
}

/// Contorno da máscara no espaço da composição (amostrado nas curvas), para desenhar na prancheta,
/// e os vértices (para pegar e arrastar).
pub fn contorno_na_comp(p: &EcProject, comp: EcItemId, i: usize, m: usize, mapa: &MapaTempo, t: Tick) -> Option<(Vec<[f64; 2]>, Vec<[f64; 2]>)> {
    let c = caminho(p, comp, i, m, mapa, t)?;
    let m = matriz(p, comp, i, effectcraft_time::Tick(mapa.video_para_motion(t).0))?;
    let n = c.vertices.len();
    let mut linha = Vec::new();
    let segs = if c.closed { n } else { n.saturating_sub(1) };
    for s in 0..segs {
        let a = c.vertices[s];
        let b = c.vertices[(s + 1) % n];
        let ao = c.out_tangents.get(s).copied().unwrap_or([0.0; 2]);
        let bi = c.in_tangents.get((s + 1) % n).copied().unwrap_or([0.0; 2]);
        let (p1, p2) = ([a[0] + ao[0], a[1] + ao[1]], [b[0] + bi[0], b[1] + bi[1]]);
        for k in 0..12 {
            let u = k as f64 / 12.0;
            let w = [(1.0 - u).powi(3), 3.0 * (1.0 - u).powi(2) * u, 3.0 * (1.0 - u) * u * u, u.powi(3)];
            let q = [w[0] * a[0] + w[1] * p1[0] + w[2] * p2[0] + w[3] * b[0], w[0] * a[1] + w[1] * p1[1] + w[2] * p2[1] + w[3] * b[1]];
            linha.push(aplicar(&m, q));
        }
    }
    if let Some(&f) = linha.first() {
        linha.push(f);
    }
    let verts = c.vertices.iter().map(|v| aplicar(&m, *v)).collect();
    Some((linha, verts))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::formas::{TipoForma, motion_forma};

    fn mapa(p: &EcProject, comp: EcItemId) -> MapaTempo {
        let _ = (p, comp);
        MapaTempo { inicio_clipe: Tick(0), corte_inicio: Tick(0), duracao: Tick(10 * effectcraft_time::TICKS_PER_SECOND) }
    }

    fn alfa(p: &EcProject, comp: EcItemId, seg: f64, x: f64, y: f64) -> f32 {
        let arq = crate::escrever_arquivo(p, comp);
        let f = crate::FonteMotion::from_bytes("m", arq.as_bytes()).unwrap();
        let q = f.quadro(Tick((seg * effectcraft_time::TICKS_PER_SECOND as f64) as i64), 0.25);
        let filmcraft_frame::PixelData::RgbaF32(px) = &q.data else { panic!() };
        let (w, h) = (q.width as usize, q.height as usize);
        let (cx, cy) = (((x * w as f64) as usize).min(w - 1), ((y * h as f64) as usize).min(h - 1));
        px[(cy * w + cx) * 4 + 3]
    }

    /// Sólido cobrindo a tela toda numa composição 640×360.
    fn base() -> (EcProject, EcItemId) {
        let (mut p, comp) = motion_forma(640, 360, (30, 1), 3.0, TipoForma::Retangulo);
        crate::camadas::adicionar_solido(&mut p, comp, "Fundo", [1.0, 1.0, 1.0]).unwrap();
        // tira a forma original para sobrar só o sólido
        p.comp_mut(comp).unwrap().layers.truncate(1);
        (p, comp)
    }

    #[test]
    fn retangulo_recorta_e_inverter_inverte() {
        let (mut p, comp) = base();
        assert!(alfa(&p, comp, 1.0, 0.05, 0.05) > 0.9, "sem máscara tudo aparece");
        let m = adicionar(&mut p, comp, 0, FormaMascara::Retangulo).unwrap();
        assert_eq!(m, 0);
        assert!(alfa(&p, comp, 1.0, 0.5, 0.5) > 0.9);
        assert!(alfa(&p, comp, 1.0, 0.05, 0.05) < 0.05, "fora da máscara some");
        assert!(definir_invertida(&mut p, comp, 0, 0, true));
        assert!(alfa(&p, comp, 1.0, 0.5, 0.5) < 0.05);
        assert!(alfa(&p, comp, 1.0, 0.05, 0.05) > 0.9);
        assert!(listar(&p, comp, 0, &mapa(&p, comp), Tick(0))[0].invertida);
    }

    #[test]
    fn modos_opacidade_feather_e_apagar() {
        let (mut p, comp) = base();
        let mp = mapa(&p, comp);
        adicionar(&mut p, comp, 0, FormaMascara::Elipse).unwrap();
        // borda dura: perto da borda da elipse (raio 90 px, centro 320,180) o alfa é 0 ou 1
        let borda = (320.0 + 75.0) / 640.0;
        let dura = alfa(&p, comp, 1.0, borda, 0.5);
        assert!(escrever_numero(&mut p, comp, 0, 0, NumeroMascara::Suavizar, &mp, Tick(0), 60.0));
        let suave = alfa(&p, comp, 1.0, borda, 0.5);
        assert!(suave < dura - 0.15 && suave > 0.05, "feather suaviza: {dura} -> {suave}");
        assert!(escrever_numero(&mut p, comp, 0, 0, NumeroMascara::Opacidade, &mp, Tick(0), 50.0));
        let meio = alfa(&p, comp, 1.0, 0.5, 0.5);
        assert!((meio - 0.5).abs() < 0.1, "opacidade 50%: {meio}");
        assert!(definir_modo(&mut p, comp, 0, 0, ModoMascara::Nenhum));
        assert!(alfa(&p, comp, 1.0, 0.02, 0.02) > 0.9, "modo Nenhum não recorta");
        assert!(renomear(&mut p, comp, 0, 0, "Janela"));
        assert_eq!(listar(&p, comp, 0, &mp, Tick(0))[0].nome, "Janela");
        assert!(apagar(&mut p, comp, 0, 0));
        assert_eq!(quantas(&p, comp, 0), 0);
    }

    #[test]
    fn subtrair_abre_buraco_e_caneta_desenha() {
        let (mut p, comp) = base();
        adicionar(&mut p, comp, 0, FormaMascara::Retangulo).unwrap();
        definir_modo(&mut p, comp, 0, 0, ModoMascara::Subtrair);
        assert!(alfa(&p, comp, 1.0, 0.5, 0.5) < 0.05);
        assert!(alfa(&p, comp, 1.0, 0.05, 0.05) > 0.9);
        apagar(&mut p, comp, 0, 0);
        let tri = [[20.0, 340.0], [320.0, 20.0], [620.0, 340.0]];
        assert_eq!(adicionar_pontos(&mut p, comp, 0, &tri), Some(0));
        assert!(alfa(&p, comp, 1.0, 0.5, 0.6) > 0.9);
        assert!(alfa(&p, comp, 1.0, 0.03, 0.1) < 0.05);
        let (linha, verts) = contorno_na_comp(&p, comp, 0, 0, &mapa(&p, comp), Tick(0)).unwrap();
        assert_eq!(verts.len(), 3);
        assert!((verts[1][0] - 320.0).abs() < 0.5 && (verts[1][1] - 20.0).abs() < 0.5);
        assert!(linha.len() > 30);
    }

    #[test]
    fn caminho_animado_anda_e_ponto_se_move() {
        let (mut p, comp) = base();
        let mp = mapa(&p, comp);
        adicionar_em(&mut p, comp, 0, FormaMascara::Retangulo, [100.0, 180.0], [120.0, 120.0]).unwrap();
        // o sólido tem âncora no centro e posição no centro: espaço da camada = espaço da comp
        assert!(animar(&mut p, comp, 0, 0, None, &mp, Tick(0), true));
        let fim = Tick(2 * effectcraft_time::TICKS_PER_SECOND);
        assert!(escrever_caminho(&mut p, comp, 0, 0, &mp, fim, ShapePath::rect([540.0, 180.0], 120.0, 120.0)));
        assert!(listar(&p, comp, 0, &mp, Tick(0))[0].caminho_animado);
        assert!(alfa(&p, comp, 0.0, 100.0 / 640.0, 0.5) > 0.9);
        assert!(alfa(&p, comp, 0.0, 540.0 / 640.0, 0.5) < 0.05);
        assert!(alfa(&p, comp, 2.0, 540.0 / 640.0, 0.5) > 0.9);
        assert!(alfa(&p, comp, 2.0, 100.0 / 640.0, 0.5) < 0.05);
        assert!(mover_ponto(&mut p, comp, 0, 0, 0, &mp, fim, [10.0, 10.0]));
        let (_, v) = contorno_na_comp(&p, comp, 0, 0, &mp, fim).unwrap();
        assert!((v[0][0] - 10.0).abs() < 0.5);
    }

    /// BUG-0015: "+ Desenhar" num texto com entrada animada (o caso real): a máscara desenhada em
    /// volta do texto no meio do motion deixa o texto aparecer, e o contorno fica onde foi desenhado.
    #[test]
    fn desenhar_no_texto_animado_fica_onde_foi_desenhado() {
        let (mut p, comp) = crate::criar::motion_texto(640, 360, (30, 1), 3.0, "OOOO");
        let mp = mapa(&p, comp);
        let t = Tick(effectcraft_time::TICKS_PER_SECOND * 3 / 2);
        let antes = alfa_max(&p, comp, 1.5);
        assert!(antes > 0.9, "o texto aparece no meio");
        // quadrado grande em volta do centro da tela (onde o texto está no meio do motion)
        let pts = [[170.0, 100.0], [470.0, 100.0], [470.0, 260.0], [170.0, 260.0]];
        assert_eq!(adicionar_pontos_no_tempo(&mut p, comp, 0, &pts, &mp, t), Some(0));
        assert!(alfa_max(&p, comp, 1.5) > 0.9, "o texto continua aparecendo dentro da máscara");
        let (_, verts) = contorno_na_comp(&p, comp, 0, 0, &mp, t).unwrap();
        for (a, b) in verts.iter().zip(pts.iter()) {
            assert!((a[0] - b[0]).abs() < 0.5 && (a[1] - b[1]).abs() < 0.5, "contorno onde foi desenhado: {verts:?}");
        }
        // e um quadrado longe do texto esconde o texto
        let (mut q, c2) = crate::criar::motion_texto(640, 360, (30, 1), 3.0, "OOOO");
        adicionar_pontos_no_tempo(&mut q, c2, 0, &[[0.0, 0.0], [60.0, 0.0], [60.0, 60.0]], &mp, t);
        assert!(alfa_max(&q, c2, 1.5) < 0.05);
    }

    /// Maior alfa do quadro (o texto aparece em algum lugar?).
    fn alfa_max(p: &EcProject, comp: EcItemId, seg: f64) -> f32 {
        let arq = crate::escrever_arquivo(p, comp);
        let f = crate::FonteMotion::from_bytes("m", arq.as_bytes()).unwrap();
        let q = f.quadro_com(Tick((seg * effectcraft_time::TICKS_PER_SECOND as f64) as i64), 0.5, false);
        let filmcraft_frame::PixelData::RgbaF32(px) = &q.data else { panic!() };
        px.chunks(4).map(|c| c[3]).fold(0.0, f32::max)
    }
}
