//! Criar motions do zero. O primeiro é o de texto: uma camada de texto que entra (aparece e sobe
//! um pouco) e sai (some), já pronta para editar no painel. É a base das legendas e dos presets.

use effectcraft_keyframe::{Justify, Keyframe, TextDoc, Value, easy_ease};
use effectcraft_project::{Comp, ItemId as EcItemId, ItemKind, Layer, LayerSource, Project as EcProject, build};
use effectcraft_time::{FrameRate, TICKS_PER_SECOND, Tick};

const CAMINHO_TEXTO: &str = "text/sourceText";

fn seg(s: f64) -> Tick {
    Tick((s * TICKS_PER_SECOND as f64) as i64)
}

/// Motion novo com um texto centralizado, do tamanho do vídeo (`largura`×`altura`, `fps` como
/// fração), com `duracao` segundos.
pub fn motion_texto(largura: u32, altura: u32, fps: (i64, i64), duracao: f64, texto: &str) -> (EcProject, EcItemId) {
    let mut p = EcProject::default();
    let dur = seg(duracao.max(0.5));
    let comp = Comp::new(largura, altura, FrameRate { num: fps.0, den: fps.1 }, dur);
    let mut l = build::layer(&mut p, &comp, "Texto", LayerSource::Text, (largura, altura), None);
    // tamanho proporcional ao lado menor: fica bom tanto no horizontal quanto no vertical
    let tamanho = (largura.min(altura) as f64 * 0.09).round();
    let doc = TextDoc { text: texto.into(), size: tamanho, style: "Bold".into(), justify: Justify::Center, fill: [1.0, 1.0, 1.0, 1.0], ..Default::default() };
    definir(&mut l, CAMINHO_TEXTO, Value::Text(Box::new(doc)));
    let (cx, cy) = (largura as f64 / 2.0, altura as f64 / 2.0 + tamanho / 3.0);
    // entrada: aparece e sobe; saída: some
    let (entra, sai) = (seg(0.35), Tick(dur.0 - seg(0.3).0));
    animar(&mut l, "transform/position", vec![(Tick(0), Value::Vec3([cx, cy + tamanho * 0.6, 0.0])), (entra, Value::Vec3([cx, cy, 0.0]))]);
    animar(&mut l, "transform/opacity", vec![(Tick(0), Value::Scalar(0.0)), (entra, Value::Scalar(100.0)), (sai, Value::Scalar(100.0)), (dur, Value::Scalar(0.0))]);
    let mut comp = comp;
    comp.layers.push(l);
    let id = p.add_item("Texto", effectcraft_color::Label::Red, None, ItemKind::Comp(comp.into()));
    (p, id)
}

fn definir(l: &mut Layer, caminho: &str, v: Value) {
    if let Some(pr) = l.props.prop_mut(caminho) {
        pr.value = v;
    }
}

/// Keyframes com suavização de saída (o movimento freia ao chegar).
fn animar(l: &mut Layer, caminho: &str, chaves: Vec<(Tick, Value)>) {
    let Some(pr) = l.props.prop_mut(caminho) else { return };
    pr.keys = chaves
        .into_iter()
        .map(|(t, v)| {
            let mut k = Keyframe::new(t, v);
            easy_ease(&mut k, true, true);
            k
        })
        .collect();
}

/// O que o painel mostra de uma camada de texto.
#[derive(Clone, Debug, PartialEq)]
pub struct Texto {
    pub texto: String,
    pub tamanho: f64,
    /// RGBA de 0 a 1.
    pub cor: [f32; 4],
}

fn camada(p: &EcProject, comp: EcItemId, i: usize) -> Option<&Layer> {
    p.comp(comp)?.layers.get(i)
}

/// O texto da camada `i`, se ela for de texto.
pub fn ler_texto(p: &EcProject, comp: EcItemId, i: usize) -> Option<Texto> {
    let l = camada(p, comp, i)?;
    if !matches!(l.source, LayerSource::Text) {
        return None;
    }
    let pr = l.props.prop(CAMINHO_TEXTO)?;
    let v = pr.keys.first().map_or(&pr.value, |k| &k.value);
    let Value::Text(doc) = v else { return None };
    Some(Texto { texto: doc.text.clone(), tamanho: doc.size, cor: doc.fill })
}

/// Muda texto, tamanho e cor. Se o texto tiver keyframes (troca de texto no tempo), muda em todos.
pub fn escrever_texto(p: &mut EcProject, comp: EcItemId, i: usize, novo: &Texto) -> bool {
    let Some(l) = p.comp_mut(comp).and_then(|c| c.layers.get_mut(i)) else { return false };
    let Some(pr) = l.props.prop_mut(CAMINHO_TEXTO) else { return false };
    let aplicar = |v: &mut Value| {
        if let Value::Text(doc) = v {
            doc.text = novo.texto.clone();
            doc.size = novo.tamanho.max(1.0);
            doc.fill = novo.cor;
        }
    };
    aplicar(&mut pr.value);
    for k in &mut pr.keys {
        aplicar(&mut k.value);
    }
    l.name = nome_da_camada(&novo.texto);
    true
}

/// Nome curto da camada a partir do texto (a primeira linha).
fn nome_da_camada(texto: &str) -> String {
    let linha = texto.lines().next().unwrap_or("").trim();
    if linha.is_empty() { "Texto".into() } else { linha.chars().take(28).collect() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn motion_de_texto_aparece_no_meio_e_some_nas_pontas() {
        let (p, comp) = motion_texto(1920, 1080, (30, 1), 3.0, "Olá");
        let c = p.comp(comp).unwrap();
        assert_eq!((c.width, c.height, c.layers.len()), (1920, 1080, 1));
        let alfa = |t: f64| {
            let img = effectcraft_render::render_frame(&p, comp, seg(t), 0.25);
            img.data.iter().map(|px| px[3]).fold(0.0f32, f32::max)
        };
        assert!(alfa(0.0) < 0.05, "começa invisível");
        assert!(alfa(1.5) > 0.95, "no meio está visível: {}", alfa(1.5));
        assert!(alfa(2.999) < 0.2, "termina sumindo");
    }

    #[test]
    fn texto_vertical_cabe_na_largura() {
        let (p, comp) = motion_texto(1080, 1920, (30, 1), 3.0, "Teste");
        let t = ler_texto(&p, comp, 0).unwrap();
        assert!((t.tamanho - 97.0).abs() < 1.0, "tamanho pelo lado menor: {}", t.tamanho);
    }

    #[test]
    fn editar_texto_muda_conteudo_tamanho_cor_e_nome() {
        let (mut p, comp) = motion_texto(1920, 1080, (30, 1), 3.0, "Antes");
        let novo = Texto { texto: "Depois\nsegunda linha".into(), tamanho: 64.0, cor: [1.0, 0.8, 0.0, 1.0] };
        assert!(escrever_texto(&mut p, comp, 0, &novo));
        assert_eq!(ler_texto(&p, comp, 0).unwrap(), novo);
        assert_eq!(p.comp(comp).unwrap().layers[0].name, "Depois");
    }

    #[test]
    fn camada_que_nao_e_texto_nao_tem_texto() {
        let p = effectcraft_engine::demo::demo_project();
        let comp = p.items.values().find(|i| i.name == "Lower Third" && p.comp(i.id).is_some()).unwrap().id;
        let c = p.comp(comp).unwrap();
        let barra = c.layers.iter().position(|l| !matches!(l.source, LayerSource::Text)).unwrap();
        assert!(ler_texto(&p, comp, barra).is_none());
    }
}
