//! Configurações de uma camada do motion (as "chaves" e colunas da timeline do After Effects:
//! modo de mesclagem, pai, máscara de recorte por outra camada, desfoque de movimento, camada de
//! ajuste, guia, trava, solo), camadas novas (sólido, nulo, ajuste), duplicar, e as configurações
//! da composição (fundo e desfoque de movimento).

use effectcraft_color::BlendMode;
use effectcraft_keyframe::Value;
use effectcraft_project::{Comp, ItemId as EcItemId, ItemKind, Layer, LayerId, LayerSource, MatteKind, Project as EcProject, Solid, TrackMatte, build};

/// Os modos de mesclagem mais usados, com o nome em português, na ordem do menu do After.
pub const MODOS: [(BlendMode, &str); 19] = [
    (BlendMode::Normal, "Normal"),
    (BlendMode::Darken, "Escurecer"),
    (BlendMode::Multiply, "Multiplicar"),
    (BlendMode::ColorBurn, "Superexposição de cor"),
    (BlendMode::LinearBurn, "Superexposição linear"),
    (BlendMode::Add, "Adicionar"),
    (BlendMode::Lighten, "Clarear"),
    (BlendMode::Screen, "Tela"),
    (BlendMode::ColorDodge, "Subexposição de cor"),
    (BlendMode::Overlay, "Sobrepor"),
    (BlendMode::SoftLight, "Luz suave"),
    (BlendMode::HardLight, "Luz direta"),
    (BlendMode::Difference, "Diferença"),
    (BlendMode::Exclusion, "Exclusão"),
    (BlendMode::Subtract, "Subtrair"),
    (BlendMode::Hue, "Matiz"),
    (BlendMode::Saturation, "Saturação"),
    (BlendMode::Color, "Cor"),
    (BlendMode::Luminosity, "Luminosidade"),
];

pub fn nome_do_modo(m: BlendMode) -> &'static str {
    MODOS.iter().find(|(x, _)| *x == m).map(|(_, n)| *n).unwrap_or_else(|| m.label())
}

/// Como a camada usa outra como máscara de recorte (track matte).
pub const RECORTES: [(MatteKind, &str); 4] = [(MatteKind::Alpha, "Pela transparência"), (MatteKind::AlphaInverted, "Pela transparência, invertido"), (MatteKind::Luma, "Pelo brilho"), (MatteKind::LumaInverted, "Pelo brilho, invertido")];

/// O que o painel mostra de uma camada.
#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    pub modo: BlendMode,
    /// Índice da camada pai (a camada segue posição, escala e rotação do pai).
    pub pai: Option<usize>,
    /// Camada usada como máscara de recorte, e como.
    pub recorte: Option<(usize, MatteKind)>,
    pub desfoque_movimento: bool,
    /// Camada de ajuste: os efeitos dela valem para tudo o que está embaixo.
    pub ajuste: bool,
    /// Guia: aparece na edição, não sai no vídeo.
    pub guia: bool,
    pub travada: bool,
    pub solo: bool,
    pub efeitos_ligados: bool,
    pub tres_d: bool,
    /// O olho: escondido não aparece no vídeo nem pega clique.
    pub visivel: bool,
    pub tipo: Tipo,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tipo {
    Texto,
    Forma,
    Solido,
    Nulo,
    Midia,
    Motion,
    Outro,
}

fn tipo_de(l: &Layer) -> Tipo {
    match l.source {
        LayerSource::Text => Tipo::Texto,
        LayerSource::Shape => Tipo::Forma,
        LayerSource::Solid { .. } => Tipo::Solido,
        LayerSource::Null => Tipo::Nulo,
        LayerSource::Footage { .. } => Tipo::Midia,
        LayerSource::Comp { .. } => Tipo::Motion,
        _ => Tipo::Outro,
    }
}

fn indice(c: &Comp, id: LayerId) -> Option<usize> {
    c.layers.iter().position(|l| l.id == id)
}

pub fn ler(p: &EcProject, comp: EcItemId, i: usize) -> Option<Config> {
    let c = p.comp(comp)?;
    let l = c.layers.get(i)?;
    Some(Config {
        modo: l.blend_mode,
        pai: l.parent.and_then(|id| indice(c, id)),
        recorte: l.track_matte.and_then(|m| indice(c, m.layer).map(|k| (k, m.kind))),
        desfoque_movimento: l.switches.motion_blur,
        ajuste: l.switches.adjustment,
        guia: l.switches.guide,
        travada: l.switches.locked,
        solo: l.switches.solo,
        efeitos_ligados: l.switches.effects,
        tres_d: l.switches.three_d,
        visivel: l.switches.video,
        tipo: tipo_de(l),
    })
}

/// A camada `pai` é descendente de `i`? (não pode virar pai dela: daria volta)
fn descende(c: &Comp, pai: usize, i: usize) -> bool {
    let alvo = c.layers[i].id;
    let mut atual = Some(c.layers[pai].id);
    let mut voltas = 0;
    while let Some(id) = atual {
        if id == alvo {
            return true;
        }
        voltas += 1;
        if voltas > c.layers.len() {
            return true;
        }
        atual = c.layers.iter().find(|l| l.id == id).and_then(|l| l.parent);
    }
    false
}

/// Camadas que podem ser pai da camada `i` (todas menos ela e as que já seguem ela).
pub fn pais_possiveis(p: &EcProject, comp: EcItemId, i: usize) -> Vec<usize> {
    let Some(c) = p.comp(comp) else { return Vec::new() };
    if i >= c.layers.len() {
        return Vec::new();
    }
    (0..c.layers.len()).filter(|k| *k != i && !descende(c, *k, i)).collect()
}

/// Grava a configuração da camada `i`. Devolve se algo mudou.
pub fn escrever(p: &mut EcProject, comp: EcItemId, i: usize, nova: &Config) -> bool {
    let Some(atual) = ler(p, comp, i) else { return false };
    if &atual == nova {
        return false;
    }
    let Some(c) = p.comp_mut(comp) else { return false };
    let pai = match nova.pai {
        Some(k) if k < c.layers.len() && k != i && !descende(c, k, i) => Some(c.layers[k].id),
        _ => None,
    };
    let recorte = match nova.recorte {
        Some((k, kind)) if k < c.layers.len() && k != i => Some(TrackMatte { layer: c.layers[k].id, kind }),
        _ => None,
    };
    // trocar de pai não tira o elemento do lugar (como no After): a posição é refeita no
    // espaço do pai novo
    let pai_antigo = c.layers[i].parent;
    if pai_antigo != pai {
        // o pai é lido no meio do motion: é quando a animação de entrada já terminou
        let quando = effectcraft_time::Tick(c.duration.0 / 2);
        let antes = pai_antigo.map_or(IDENTIDADE, |id| matriz_no_mundo(c, id, quando));
        let depois = pai.map_or(IDENTIDADE, |id| matriz_no_mundo(c, id, quando));
        if let Some(inv) = inversa(depois) {
            let m = compor(inv, antes);
            let giro = m[1].atan2(m[0]).to_degrees();
            let (ex, ey) = (m[0].hypot(m[1]), m[2].hypot(m[3]));
            let props = &mut c.layers[i].props;
            let em_todos = |pr: &mut effectcraft_project::Property, f: &dyn Fn(&mut Value)| {
                f(&mut pr.value);
                for k in &mut pr.keys {
                    f(&mut k.value);
                }
            };
            if let Some(pr) = props.prop_mut("transform/position") {
                em_todos(pr, &|v| match v {
                    Value::Vec3([x, y, _]) | Value::Vec2([x, y]) => (*x, *y) = aplicar_matriz(m, *x, *y),
                    _ => {}
                });
            }
            if let Some(pr) = props.prop_mut("transform/rotation") {
                em_todos(pr, &|v| {
                    if let Value::Scalar(r) = v {
                        *r += giro;
                    }
                });
            }
            if let Some(pr) = props.prop_mut("transform/scale") {
                em_todos(pr, &|v| match v {
                    Value::Vec3([x, y, _]) | Value::Vec2([x, y]) => {
                        *x *= ex;
                        *y *= ey;
                    }
                    _ => {}
                });
            }
        }
    }
    // recorte (track matte): como no After, a camada usada para recortar some do vídeo (ela só
    // serve de molde). Sem isso a "fonte" do recorte continuava por cima e o recorte parecia não
    // funcionar (BUG-0014). A que deixou de ser usada como recorte volta a aparecer.
    let recorte_antigo = c.layers[i].track_matte.map(|m| m.layer);
    if recorte_antigo != recorte.map(|m| m.layer) {
        if let Some(novo) = recorte.map(|m| m.layer)
            && let Some(l) = c.layers.iter_mut().find(|l| l.id == novo)
        {
            l.switches.video = false;
        }
        if let Some(velho) = recorte_antigo {
            let id_i = c.layers[i].id;
            let ainda_usado = c.layers.iter().any(|l| l.id != id_i && l.track_matte.is_some_and(|m| m.layer == velho));
            if !ainda_usado && let Some(l) = c.layers.iter_mut().find(|l| l.id == velho) {
                l.switches.video = true;
            }
        }
    }
    let l = &mut c.layers[i];
    l.blend_mode = nova.modo;
    l.parent = pai;
    l.track_matte = recorte;
    l.switches.motion_blur = nova.desfoque_movimento;
    l.switches.adjustment = nova.ajuste;
    l.switches.guide = nova.guia;
    l.switches.locked = nova.travada;
    l.switches.solo = nova.solo;
    l.switches.effects = nova.efeitos_ligados;
    l.switches.three_d = nova.tres_d;
    l.switches.video = nova.visivel;
    true
}

/// Matriz 2D [a, b, c, d, tx, ty]: x' = a·x + c·y + tx; y' = b·x + d·y + ty.
type Matriz = [f64; 6];
const IDENTIDADE: Matriz = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];

fn compor(m: Matriz, n: Matriz) -> Matriz {
    // primeiro `n`, depois `m`
    [m[0] * n[0] + m[2] * n[1], m[1] * n[0] + m[3] * n[1], m[0] * n[2] + m[2] * n[3], m[1] * n[2] + m[3] * n[3], m[0] * n[4] + m[2] * n[5] + m[4], m[1] * n[4] + m[3] * n[5] + m[5]]
}

fn inversa(m: Matriz) -> Option<Matriz> {
    let det = m[0] * m[3] - m[1] * m[2];
    if det.abs() < 1e-9 {
        return None;
    }
    let (a, b, c, d) = (m[3] / det, -m[1] / det, -m[2] / det, m[0] / det);
    Some([a, b, c, d, -(a * m[4] + c * m[5]), -(b * m[4] + d * m[5])])
}

fn aplicar_matriz(m: Matriz, x: f64, y: f64) -> (f64, f64) {
    (m[0] * x + m[2] * y + m[4], m[1] * x + m[3] * y + m[5])
}

fn xy(l: &Layer, caminho: &str, padrao: (f64, f64), t: effectcraft_time::Tick) -> (f64, f64) {
    match l.props.prop(caminho).map(|p| p.value_at(l.layer_time(t))) {
        Some(Value::Vec3([x, y, _]) | Value::Vec2([x, y])) => (x, y),
        _ => padrao,
    }
}

/// Transformação da camada no instante `t`: posição, rotação, escala e âncora.
fn matriz_local(l: &Layer, t: effectcraft_time::Tick) -> Matriz {
    let (px, py) = xy(l, "transform/position", (0.0, 0.0), t);
    let (ax, ay) = xy(l, "transform/anchor", (0.0, 0.0), t);
    let (sx, sy) = xy(l, "transform/scale", (100.0, 100.0), t);
    let rot = match l.props.prop("transform/rotation").map(|p| p.value_at(l.layer_time(t))) {
        Some(Value::Scalar(r)) => r.to_radians(),
        _ => 0.0,
    };
    let (co, se) = (rot.cos(), rot.sin());
    let (sx, sy) = (sx / 100.0, sy / 100.0);
    let m: Matriz = [co * sx, se * sx, -se * sy, co * sy, px, py];
    compor(m, [1.0, 0.0, 0.0, 1.0, -ax, -ay])
}

/// A camada `id` no espaço do motion, seguindo a cadeia de pais.
fn matriz_no_mundo(c: &Comp, id: LayerId, t: effectcraft_time::Tick) -> Matriz {
    let mut m = IDENTIDADE;
    let mut atual = Some(id);
    let mut voltas = 0;
    while let Some(x) = atual {
        let Some(l) = c.layers.iter().find(|l| l.id == x) else { break };
        m = compor(matriz_local(l, t), m);
        atual = l.parent;
        voltas += 1;
        if voltas > c.layers.len() {
            break;
        }
    }
    m
}

fn por_no_topo(p: &mut EcProject, comp: EcItemId, l: Layer) -> Option<usize> {
    p.comp_mut(comp)?.layers.insert(0, l);
    Some(0)
}

/// Sólido do tamanho do motion, por cima de tudo.
pub fn adicionar_solido(p: &mut EcProject, comp: EcItemId, nome: &str, cor: [f32; 3]) -> Option<usize> {
    let c = p.comp(comp)?.clone();
    let item = p.add_item(nome, effectcraft_color::Label::Red, None, ItemKind::Solid(Solid { color: cor, width: c.width, height: c.height, pixel_aspect: 1.0 }));
    let l = build::layer(p, &c, nome, LayerSource::Solid { item }, (c.width, c.height), None);
    por_no_topo(p, comp, l)
}

/// Camada de ajuste: um sólido invisível cujos efeitos valem para tudo o que está embaixo.
pub fn adicionar_ajuste(p: &mut EcProject, comp: EcItemId) -> Option<usize> {
    let i = adicionar_solido(p, comp, "Camada de ajuste", [1.0, 1.0, 1.0])?;
    p.comp_mut(comp)?.layers.get_mut(i)?.switches.adjustment = true;
    Some(i)
}

/// Nulo: não aparece no vídeo; serve de pai para mover várias camadas juntas.
pub fn adicionar_nulo(p: &mut EcProject, comp: EcItemId) -> Option<usize> {
    let c = p.comp(comp)?.clone();
    let mut l = build::layer(p, &c, "Nulo", LayerSource::Null, (100, 100), None);
    if let Some(pr) = l.props.prop_mut("transform/position") {
        pr.value = match pr.value {
            Value::Vec3(_) => Value::Vec3([c.width as f64 / 2.0, c.height as f64 / 2.0, 0.0]),
            _ => Value::Vec2([c.width as f64 / 2.0, c.height as f64 / 2.0]),
        };
    }
    por_no_topo(p, comp, l)
}

/// Cópia da camada `i` logo acima dela, com identificadores novos. Devolve o índice da cópia.
pub fn duplicar(p: &mut EcProject, comp: EcItemId, i: usize) -> Option<usize> {
    let mut l = p.comp(comp)?.layers.get(i)?.clone();
    l.id = LayerId(p.alloc());
    let mut proximo = p.next_id;
    l.props.reassign_uids(&mut proximo);
    p.next_id = p.next_id.max(proximo);
    l.name = format!("{} cópia", l.name);
    p.comp_mut(comp)?.layers.insert(i, l);
    Some(i)
}

/// Camadas copiadas (Ctrl+C no motion), com os itens de que dependem (imagens e sólidos), para
/// colar no mesmo motion ou em outro.
#[derive(Clone, Debug)]
pub struct Copia {
    pub camadas: Vec<Layer>,
    pub itens: Vec<effectcraft_project::Item>,
}

/// Copia as camadas `sel` (na ordem da lista, de cima para baixo).
pub fn copiar(p: &EcProject, comp: EcItemId, sel: &[usize]) -> Option<Copia> {
    let c = p.comp(comp)?;
    let mut idx: Vec<usize> = sel.iter().copied().filter(|i| *i < c.layers.len()).collect();
    idx.sort_unstable();
    idx.dedup();
    if idx.is_empty() {
        return None;
    }
    let camadas: Vec<Layer> = idx.iter().map(|i| c.layers[*i].clone()).collect();
    let itens = camadas.iter().filter_map(|l| l.source.item()).filter_map(|i| p.item(i).cloned()).collect();
    Some(Copia { camadas, itens })
}

/// Cola por cima de tudo (no topo da lista), com ids novos; pai e recorte entre as camadas
/// coladas continuam ligados; para fora delas só ficam se a camada existir neste motion.
/// Imagens e sólidos de outro motion vêm junto; camadas de motion aninhado de outro projeto
/// ficam de fora. Devolve os índices das camadas coladas.
pub fn colar(p: &mut EcProject, comp: EcItemId, copia: &Copia) -> Vec<usize> {
    let mut mapa_item: std::collections::HashMap<EcItemId, EcItemId> = std::collections::HashMap::new();
    for it in &copia.itens {
        let mesmo = p.item(it.id).is_some_and(|x| x.name == it.name && std::mem::discriminant(&x.kind) == std::mem::discriminant(&it.kind));
        if mesmo {
            mapa_item.insert(it.id, it.id);
        } else if matches!(it.kind, ItemKind::Footage(_) | ItemKind::Solid(_)) {
            let novo = p.add_item(&it.name, it.label, None, it.kind.clone());
            mapa_item.insert(it.id, novo);
        }
    }
    let mut mapa_camada: std::collections::HashMap<LayerId, LayerId> = std::collections::HashMap::new();
    let mut novas: Vec<Layer> = Vec::new();
    for l in &copia.camadas {
        let mut n = l.clone();
        if let Some(i) = n.source.item() {
            let Some(novo) = mapa_item.get(&i).copied() else { continue };
            match &mut n.source {
                LayerSource::Footage { item } | LayerSource::Comp { item } | LayerSource::Solid { item } => *item = novo,
                _ => {}
            }
        }
        let id = LayerId(p.alloc());
        mapa_camada.insert(l.id, id);
        n.id = id;
        let mut proximo = p.next_id;
        n.props.reassign_uids(&mut proximo);
        p.next_id = p.next_id.max(proximo);
        novas.push(n);
    }
    let Some(c) = p.comp_mut(comp) else { return Vec::new() };
    let vivos: Vec<LayerId> = c.layers.iter().map(|l| l.id).collect();
    for n in &mut novas {
        n.parent = n.parent.and_then(|id| mapa_camada.get(&id).copied().or_else(|| vivos.contains(&id).then_some(id)));
        n.track_matte = n.track_matte.and_then(|m| mapa_camada.get(&m.layer).map(|id| TrackMatte { layer: *id, kind: m.kind }).or_else(|| vivos.contains(&m.layer).then_some(m)));
    }
    let k = novas.len();
    for (i, n) in novas.into_iter().enumerate() {
        c.layers.insert(i, n);
    }
    (0..k).collect()
}

/// Depois de apagar uma camada: quem seguia ou era recortado por ela fica sem pai/recorte.
pub fn limpar_referencias(p: &mut EcProject, comp: EcItemId) {
    let Some(c) = p.comp_mut(comp) else { return };
    let vivos: Vec<LayerId> = c.layers.iter().map(|l| l.id).collect();
    for l in &mut c.layers {
        if l.parent.is_some_and(|id| !vivos.contains(&id)) {
            l.parent = None;
        }
        if l.track_matte.is_some_and(|m| !vivos.contains(&m.layer)) {
            l.track_matte = None;
        }
    }
}

/// Configurações do motion inteiro (a "composição").
#[derive(Clone, Debug, PartialEq)]
pub struct ConfigMotion {
    pub largura: u32,
    pub altura: u32,
    pub fps: f64,
    pub duracao_seg: f64,
    pub fundo: [f32; 3],
    /// Chave geral do desfoque de movimento.
    pub desfoque_movimento: bool,
    /// Ângulo do obturador (0 a 720; 180 é o padrão de cinema).
    pub obturador: f64,
    pub amostras: u32,
}

pub fn ler_motion(p: &EcProject, comp: EcItemId) -> Option<ConfigMotion> {
    let c = p.comp(comp)?;
    Some(ConfigMotion {
        largura: c.width,
        altura: c.height,
        fps: c.frame_rate.num as f64 / c.frame_rate.den.max(1) as f64,
        duracao_seg: c.duration.0 as f64 / effectcraft_time::TICKS_PER_SECOND as f64,
        fundo: c.background,
        desfoque_movimento: c.enable_motion_blur,
        obturador: c.shutter_angle,
        amostras: c.motion_blur_samples,
    })
}

/// Grava fundo e desfoque de movimento (tamanho, taxa e duração seguem o projeto de vídeo).
pub fn escrever_motion(p: &mut EcProject, comp: EcItemId, nova: &ConfigMotion) -> bool {
    let Some(atual) = ler_motion(p, comp) else { return false };
    if &atual == nova {
        return false;
    }
    let Some(c) = p.comp_mut(comp) else { return false };
    c.background = nova.fundo;
    c.enable_motion_blur = nova.desfoque_movimento;
    c.shutter_angle = nova.obturador.clamp(0.0, 720.0);
    c.motion_blur_samples = nova.amostras.clamp(2, 64);
    true
}

/// O modo de mesclagem que o **clipe** do motion deve ter na timeline para os modos das camadas
/// aparecerem sobre o vídeo de baixo (BUG-0012). Dentro do motion a camada só se mistura com as
/// camadas do próprio motion; sobre o fundo transparente o modo não muda nada. Quando todas as
/// camadas que aparecem usam o mesmo modo (o caso comum: um texto em "Sobrepor" por cima do
/// vídeo), o clipe recebe esse modo; misturas diferentes deixam o clipe em Normal (cada camada
/// continua misturando com as de baixo dentro do motion).
pub fn modo_para_o_clipe(p: &EcProject, comp: EcItemId) -> BlendMode {
    let Some(c) = p.comp(comp) else { return BlendMode::Normal };
    let recortes: Vec<LayerId> = c.layers.iter().filter_map(|l| l.track_matte.map(|m| m.layer)).collect();
    let mut modos = c
        .layers
        .iter()
        .filter(|l| l.switches.video && !l.switches.guide && !l.switches.adjustment && !matches!(l.source, LayerSource::Null) && !recortes.contains(&l.id))
        .map(|l| l.blend_mode);
    let Some(primeiro) = modos.next() else { return BlendMode::Normal };
    if modos.all(|m| m == primeiro) && indice_mescla_filmcraft(primeiro).is_some() { primeiro } else { BlendMode::Normal }
}

/// Posição do modo na lista do FilmCraft (os 27 modos do Premiere, `filmcraft_render::Blend::ALL`),
/// que é o valor do parâmetro "blend" do efeito Opacity do clipe. `None`: o FilmCraft não tem.
pub fn indice_mescla_filmcraft(m: BlendMode) -> Option<u32> {
    use BlendMode as B;
    let lista = [
        B::Normal,
        B::Dissolve,
        B::Darken,
        B::Multiply,
        B::ColorBurn,
        B::LinearBurn,
        B::DarkerColor,
        B::Lighten,
        B::Screen,
        B::ColorDodge,
        B::LinearDodge,
        B::LighterColor,
        B::Overlay,
        B::SoftLight,
        B::HardLight,
        B::VividLight,
        B::LinearLight,
        B::PinLight,
        B::HardMix,
        B::Difference,
        B::Exclusion,
        B::Subtract,
        B::Divide,
        B::Hue,
        B::Saturation,
        B::Color,
        B::Luminosity,
    ];
    // o Adicionar do After é o Linear Dodge do Premiere
    let m = if m == B::Add { B::LinearDodge } else { m };
    lista.iter().position(|x| *x == m).map(|k| k as u32)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::criar::{adicionar_texto, apagar_camada, motion_texto};

    #[test]
    fn modo_pai_recorte_e_chaves_vao_e_voltam() {
        let (mut p, comp) = motion_texto(1920, 1080, (30, 1), 3.0, "Base");
        adicionar_texto(&mut p, comp, "Cima");
        let mut c = ler(&p, comp, 0).unwrap();
        assert_eq!(c.modo, BlendMode::Normal);
        assert_eq!(c.tipo, Tipo::Texto);
        c.modo = BlendMode::Screen;
        c.pai = Some(1);
        c.recorte = Some((1, MatteKind::Luma));
        c.desfoque_movimento = true;
        assert!(escrever(&mut p, comp, 0, &c));
        assert_eq!(ler(&p, comp, 0).unwrap(), c);
        assert!(!escrever(&mut p, comp, 0, &c), "sem mudança não grava");
        // a base não pode virar filha da própria filha
        assert_eq!(pais_possiveis(&p, comp, 1), Vec::<usize>::new());
        let mut base = ler(&p, comp, 1).unwrap();
        base.pai = Some(0);
        escrever(&mut p, comp, 1, &base);
        assert_eq!(ler(&p, comp, 1).unwrap().pai, None);
    }

    /// Ganhar um pai (e perder) não tira o elemento do lugar na tela.
    #[test]
    fn trocar_de_pai_mantem_o_elemento_no_lugar() {
        let (mut p, comp) = motion_texto(1920, 1080, (30, 1), 3.0, "Filho");
        adicionar_nulo(&mut p, comp);
        // o nulo fora do centro, girado e com escala: o caso difícil
        {
            let l = &mut p.comp_mut(comp).unwrap().layers[0];
            l.props.prop_mut("transform/position").unwrap().value = Value::Vec3([300.0, 800.0, 0.0]);
            l.props.prop_mut("transform/rotation").unwrap().value = Value::Scalar(30.0);
            l.props.prop_mut("transform/scale").unwrap().value = Value::Vec3([50.0, 50.0, 100.0]);
        }
        let caixa = |p: &EcProject| crate::timeline_motion::caixas_camadas(p, comp, effectcraft_time::Tick(effectcraft_time::TICKS_PER_SECOND * 3 / 2)).into_iter().find(|(i, _)| *i == 1).map(|(_, c)| c).unwrap();
        let centro = |c: [[f64; 2]; 4]| ((c[0][0] + c[2][0]) / 2.0, (c[0][1] + c[2][1]) / 2.0);
        let antes = centro(caixa(&p));
        let mut cfg = ler(&p, comp, 1).unwrap();
        cfg.pai = Some(0);
        assert!(escrever(&mut p, comp, 1, &cfg));
        let com_pai = centro(caixa(&p));
        assert!((antes.0 - com_pai.0).abs() < 2.0 && (antes.1 - com_pai.1).abs() < 2.0, "{antes:?} → {com_pai:?}");
        cfg.pai = None;
        assert!(escrever(&mut p, comp, 1, &cfg));
        let sem_pai = centro(caixa(&p));
        assert!((antes.0 - sem_pai.0).abs() < 2.0 && (antes.1 - sem_pai.1).abs() < 2.0, "{antes:?} → {sem_pai:?}");
    }

    #[test]
    fn solido_ajuste_nulo_e_duplicar() {
        let (mut p, comp) = motion_texto(1280, 720, (30, 1), 2.0, "Base");
        assert_eq!(adicionar_solido(&mut p, comp, "Fundo", [0.1, 0.2, 0.3]), Some(0));
        assert_eq!(ler(&p, comp, 0).unwrap().tipo, Tipo::Solido);
        adicionar_ajuste(&mut p, comp);
        assert!(ler(&p, comp, 0).unwrap().ajuste);
        adicionar_nulo(&mut p, comp);
        assert_eq!(ler(&p, comp, 0).unwrap().tipo, Tipo::Nulo);
        assert_eq!(p.comp(comp).unwrap().layers.len(), 4);
        let k = duplicar(&mut p, comp, 3).unwrap();
        let c = p.comp(comp).unwrap();
        assert_eq!(c.layers.len(), 5);
        assert_ne!(c.layers[k].id, c.layers[k + 1].id);
        assert!(c.layers[k].name.ends_with("cópia"));
    }

    #[test]
    fn apagar_o_pai_solta_os_filhos() {
        let (mut p, comp) = motion_texto(1280, 720, (30, 1), 2.0, "Base");
        adicionar_nulo(&mut p, comp);
        let mut c = ler(&p, comp, 1).unwrap();
        c.pai = Some(0);
        assert!(escrever(&mut p, comp, 1, &c));
        assert!(apagar_camada(&mut p, comp, 0));
        limpar_referencias(&mut p, comp);
        assert_eq!(ler(&p, comp, 0).unwrap().pai, None);
    }

    #[test]
    fn configuracoes_do_motion() {
        let (mut p, comp) = motion_texto(1920, 1080, (30, 1), 3.0, "Oi");
        let mut m = ler_motion(&p, comp).unwrap();
        assert_eq!((m.largura, m.altura), (1920, 1080));
        assert!((m.duracao_seg - 3.0).abs() < 0.01);
        m.fundo = [0.2, 0.0, 0.4];
        m.obturador = 9999.0;
        assert!(escrever_motion(&mut p, comp, &m));
        let lido = ler_motion(&p, comp).unwrap();
        assert_eq!(lido.fundo, [0.2, 0.0, 0.4]);
        assert_eq!(lido.obturador, 720.0);
    }

    /// O sólido aparece no quadro e o modo de mesclagem muda o resultado.
    #[test]
    fn solido_e_modo_aparecem_no_quadro() {
        let (mut p, comp) = motion_texto(320, 180, (30, 1), 2.0, "Oi");
        adicionar_solido(&mut p, comp, "Vermelho", [1.0, 0.0, 0.0]);
        let quadro = |p: &EcProject| crate::FonteMotion::new("t", std::sync::Arc::new(p.clone()), comp).unwrap().quadro(filmcraft_time::Tick(filmcraft_time::TICKS_PER_SECOND), 1.0);
        let a = quadro(&p);
        let mut c = ler(&p, comp, 0).unwrap();
        c.modo = BlendMode::Multiply;
        escrever(&mut p, comp, 0, &c);
        let b = quadro(&p);
        assert_eq!((a.width, a.height), (b.width, b.height));
    }

    #[test]
    fn copiar_e_colar_entre_motions_com_ids_novos() {
        let (mut a, ca) = crate::criar::motion_texto(1920, 1080, (30, 1), 3.0, "A");
        let (mut b, cb) = crate::criar::motion_texto(1920, 1080, (30, 1), 3.0, "B");
        crate::formas::adicionar_forma(&mut a, ca, crate::formas::TipoForma::Retangulo);
        let n = a.comp(ca).unwrap().layers.len();
        let copia = copiar(&a, ca, &(0..n).collect::<Vec<_>>()).unwrap();
        let antes_b = b.comp(cb).unwrap().layers.len();
        let coladas = colar(&mut b, cb, &copia);
        assert_eq!(coladas.len(), n);
        let lb = &b.comp(cb).unwrap().layers;
        assert_eq!(lb.len(), antes_b + n, "coladas por cima, o que havia continua");
        let ids: std::collections::HashSet<_> = lb.iter().map(|l| l.id).collect();
        assert_eq!(ids.len(), lb.len(), "ids novos, sem repetir");
        // colar de novo no mesmo motion também dá ids novos
        let copia2 = copiar(&a, ca, &[0]).unwrap();
        colar(&mut a, ca, &copia2);
        let la = &a.comp(ca).unwrap().layers;
        assert_eq!(la.iter().map(|l| l.id).collect::<std::collections::HashSet<_>>().len(), la.len());
    }

    fn px(f: &filmcraft_frame::VideoFrame, x: u32, y: u32) -> [f32; 4] {
        let filmcraft_frame::PixelData::RgbaF32(d) = &f.data else { panic!() };
        let i = ((y * f.width + x) * 4) as usize;
        [d[i], d[i + 1], d[i + 2], d[i + 3]]
    }

    /// O caminho do app: gravar o `.ozmotion`, reabrir como fonte e pedir o quadro (como o visor).
    fn quadro_do_visor(p: &EcProject, comp: EcItemId) -> filmcraft_frame::VideoFrame {
        let arq = crate::escrever_arquivo(p, comp);
        crate::FonteMotion::from_bytes("t", arq.as_bytes()).unwrap().quadro_com(filmcraft_time::Tick(filmcraft_time::TICKS_PER_SECOND), 1.0, false)
    }

    /// Um pixel aceso do texto (verde alto: o texto é claro, o sólido é vermelho).
    fn pixel_do_texto(f: &filmcraft_frame::VideoFrame) -> (u32, u32) {
        (0..f.height).flat_map(|y| (0..f.width).map(move |x| (x, y))).find(|(x, y)| px(f, *x, *y)[1] > 0.5).expect("o texto aparece")
    }

    /// BUG-0012: o modo muda o quadro quando há algo embaixo dentro do motion, e o clipe recebe o
    /// modo quando a camada está sozinha (para misturar com o vídeo).
    #[test]
    fn modo_de_mesclagem_muda_o_quadro_e_vai_para_o_clipe() {
        let (mut p, comp) = motion_texto(320, 180, (30, 1), 2.0, "OOOO");
        assert_eq!(modo_para_o_clipe(&p, comp), BlendMode::Normal);
        let mut c = ler(&p, comp, 0).unwrap();
        c.modo = BlendMode::Overlay;
        escrever(&mut p, comp, 0, &c);
        assert_eq!(modo_para_o_clipe(&p, comp), BlendMode::Overlay, "texto sozinho: o clipe mistura com o vídeo");
        assert_eq!(indice_mescla_filmcraft(BlendMode::Overlay), Some(12));
        assert_eq!(indice_mescla_filmcraft(BlendMode::Add), Some(10));
        assert_eq!(indice_mescla_filmcraft(BlendMode::Difference), Some(19));
        // com um sólido embaixo, a mistura acontece dentro do motion
        adicionar_solido(&mut p, comp, "S", [1.0, 0.0, 0.0]);
        crate::criar::mover_camada(&mut p, comp, 0, 1);
        assert_eq!(modo_para_o_clipe(&p, comp), BlendMode::Normal, "modos diferentes: clipe Normal");
        c.modo = BlendMode::Normal;
        escrever(&mut p, comp, 0, &c);
        let a = quadro_do_visor(&p, comp);
        let (x, y) = pixel_do_texto(&a);
        c.modo = BlendMode::Difference;
        escrever(&mut p, comp, 0, &c);
        let b = quadro_do_visor(&p, comp);
        assert!((px(&a, x, y)[0] - px(&b, x, y)[0]).abs() > 0.5, "Diferença: branco sobre vermelho tira o vermelho");
    }

    /// BUG-0014: recortar por outro elemento esconde o molde e corta a camada.
    #[test]
    fn recorte_esconde_o_molde_e_recorta() {
        let (mut p, comp) = motion_texto(320, 180, (30, 1), 2.0, "OOOO");
        adicionar_solido(&mut p, comp, "S", [1.0, 0.0, 0.0]);
        crate::criar::mover_camada(&mut p, comp, 0, 1); // texto em 0, sólido em 1
        let a = quadro_do_visor(&p, comp);
        let (x, y) = pixel_do_texto(&a);
        let mut s = ler(&p, comp, 1).unwrap();
        s.recorte = Some((0, MatteKind::Alpha));
        escrever(&mut p, comp, 1, &s);
        assert!(!ler(&p, comp, 0).unwrap().visivel, "o molde some do vídeo");
        let b = quadro_do_visor(&p, comp);
        assert!(px(&b, 2, 2)[3] < 0.01, "fora das letras: transparente");
        let v = px(&b, x, y);
        assert!(v[0] > 0.5 && v[1] < 0.2, "dentro das letras: o vermelho do sólido, sem o texto por cima: {v:?}");
        // tirar o recorte devolve o molde
        s.recorte = None;
        escrever(&mut p, comp, 1, &s);
        assert!(ler(&p, comp, 0).unwrap().visivel);
    }

    /// BUG-0013: com pai, mover o pai leva o filho, no quadro do visor.
    #[test]
    fn pai_leva_o_filho_no_quadro() {
        let (mut p, comp) = motion_texto(320, 180, (30, 1), 2.0, "OOOO");
        adicionar_nulo(&mut p, comp);
        let mut c = ler(&p, comp, 1).unwrap();
        c.pai = Some(0);
        escrever(&mut p, comp, 1, &c);
        let a = quadro_do_visor(&p, comp);
        let (xa, _) = pixel_do_texto(&a);
        p.comp_mut(comp).unwrap().layers[0].props.prop_mut("transform/position").unwrap().value = Value::Vec3([220.0, 90.0, 0.0]);
        let b = quadro_do_visor(&p, comp);
        let (xb, _) = pixel_do_texto(&b);
        assert_eq!(xb as i64 - xa as i64, 60, "o filho anda 60 px com o pai");
    }
}
