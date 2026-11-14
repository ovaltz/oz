//! Legendas palavra por palavra, como motion.
//!
//! As palavras (com o tempo de cada uma, vindas da transcrição) são divididas em blocos curtos.
//! Cada bloco vira uma camada de texto que aparece no começo da primeira palavra e some no fim da
//! última. Dentro do bloco, a palavra que está sendo falada ganha a cor de destaque: o texto troca
//! de estilo (keyframes "hold") no início de cada palavra. Tudo continua editável no motion.

use effectcraft_keyframe::{Interp, Justify, Keyframe, StyleRun, TextDoc, Value, easy_ease};
use effectcraft_project::{Comp, ItemId as EcItemId, ItemKind, LayerSource, Project as EcProject, build};
use effectcraft_time::{FrameRate, TICKS_PER_SECOND, Tick as EcTick};
use filmcraft_time::Tick;

/// Uma palavra falada, no tempo do vídeo.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Palavra {
    pub texto: String,
    pub inicio: Tick,
    pub fim: Tick,
}

/// O "nível rápido" do preset: só o que importa mudar.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Estilo {
    /// Fração do lado menor do vídeo.
    pub tamanho: f64,
    pub cor: [f32; 4],
    pub cor_destaque: [f32; 4],
    pub contorno: bool,
    pub maiusculas: bool,
    /// Palavras por bloco (no máximo).
    pub palavras_por_bloco: usize,
    /// Altura do texto: 0 = topo, 1 = base do vídeo.
    pub altura: f64,
    /// Tamanho da palavra falada em relação às outras (1 = igual; 1,2 = 20% maior: "pop").
    pub escala_destaque: f64,
    /// Como cada bloco chega na tela.
    pub entrada: EntradaLegenda,
    /// Como a palavra falada se destaca.
    pub destaque: Destaque,
    /// Cor da caixa (destaque "Caixa").
    pub cor_caixa: [f32; 4],
}

/// Como a palavra falada se destaca dentro do bloco.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Destaque {
    /// Troca de cor (e de tamanho, com `escala_destaque`).
    #[default]
    Cor,
    /// Cor de destaque + pulo de escala 100->112->108 da palavra, 1 quadro antes da fala
    /// (animador de texto por palavra; as outras palavras não se mexem).
    Pulso,
    /// Caixa arredondada atrás da palavra, que desliza de uma palavra à próxima em 3 quadros.
    Caixa,
}

/// Entrada de cada bloco da legenda.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum EntradaLegenda {
    /// Aparece de uma vez.
    #[default]
    Nenhuma,
    /// Cresce com um pulinho (passa um pouco do tamanho e volta).
    Salto,
    /// Sobe um pouco enquanto aparece.
    Subir,
    /// Aparece suave.
    Aparecer,
    /// Pop: 80% -> 105% -> 100% (3 + 2 quadros).
    Pop,
}

impl EntradaLegenda {
    pub const TODAS: [EntradaLegenda; 5] = [EntradaLegenda::Nenhuma, EntradaLegenda::Salto, EntradaLegenda::Pop, EntradaLegenda::Subir, EntradaLegenda::Aparecer];
    pub fn nome(self) -> &'static str {
        match self {
            EntradaLegenda::Nenhuma => "Sem entrada",
            EntradaLegenda::Salto => "Salto",
            EntradaLegenda::Subir => "Subir",
            EntradaLegenda::Aparecer => "Aparecer",
            EntradaLegenda::Pop => "Pop",
        }
    }
}

impl Default for Estilo {
    fn default() -> Self {
        Estilo {
            tamanho: 0.075,
            cor: [1.0, 1.0, 1.0, 1.0],
            cor_destaque: [0.96, 0.85, 0.04, 1.0],
            contorno: true,
            maiusculas: true,
            palavras_por_bloco: 3,
            altura: 0.72,
            escala_destaque: 1.0,
            entrada: EntradaLegenda::Nenhuma,
            destaque: Destaque::Cor,
            cor_caixa: [0.96, 0.65, 0.14, 1.0],
        }
    }
}

/// Um bloco de palavras que aparece junto.
#[derive(Clone, Debug, PartialEq)]
pub struct Bloco {
    pub palavras: Vec<Palavra>,
}

impl Bloco {
    pub fn inicio(&self) -> Tick {
        self.palavras.first().map_or(Tick::ZERO, |p| p.inicio)
    }
    pub fn fim(&self) -> Tick {
        self.palavras.last().map_or(Tick::ZERO, |p| p.fim)
    }
}

/// Pausa que sempre quebra o bloco (a pessoa parou de falar).
const PAUSA: f64 = 0.45;

/// Divide as palavras em blocos de até `max` palavras, quebrando também em pausas e depois de
/// pontuação de fim de frase.
pub fn blocos(palavras: &[Palavra], max: usize) -> Vec<Bloco> {
    let max = max.max(1);
    let pausa = (PAUSA * TICKS_PER_SECOND as f64) as i64;
    let mut out: Vec<Bloco> = Vec::new();
    let mut atual: Vec<Palavra> = Vec::new();
    for p in palavras.iter().filter(|p| !p.texto.trim().is_empty()) {
        let quebra = match atual.last() {
            None => false,
            Some(ant) => atual.len() >= max || p.inicio.0 - ant.fim.0 > pausa || ant.texto.trim_end().ends_with(['.', '!', '?']),
        };
        if quebra {
            out.push(Bloco { palavras: std::mem::take(&mut atual) });
        }
        atual.push(p.clone());
    }
    if !atual.is_empty() {
        out.push(Bloco { palavras: atual });
    }
    out
}

/// Motion de legendas do tamanho do vídeo. Devolve o projeto, a composição e o instante do vídeo
/// em que o motion deve começar (o início da primeira palavra).
pub fn motion_legendas(largura: u32, altura: u32, fps: (i64, i64), palavras: &[Palavra], estilo: &Estilo) -> Option<(EcProject, EcItemId, Tick)> {
    let blocos = blocos(palavras, estilo.palavras_por_bloco);
    let comeco = blocos.first()?.inicio();
    let fim = blocos.last()?.fim();
    let rel = |t: Tick| EcTick(t.0 - comeco.0);
    let mut p = EcProject::default();
    let mut comp = Comp::new(largura, altura, FrameRate { num: fps.0, den: fps.1 }, EcTick((fim.0 - comeco.0).max(TICKS_PER_SECOND / 10)));
    let tamanho = (largura.min(altura) as f64 * estilo.tamanho).round();
    let posicao = [largura as f64 / 2.0, altura as f64 * estilo.altura];

    let fps_f = (fps.0 as f64 / fps.1.max(1) as f64).max(1.0);
    // camadas de cima para baixo na ordem da fala: a mais recente fica por cima
    for b in blocos.iter().rev() {
        let mut l = build::layer(&mut p, &comp, &nome_bloco(b), LayerSource::Text, (largura, altura), None);
        l.in_point = rel(b.inicio());
        l.out_point = rel(b.fim());
        if let Some(pr) = l.props.prop_mut("transform/position") {
            pr.value = Value::Vec3([posicao[0], posicao[1], 0.0]);
        }
        if let Some(pr) = l.props.prop_mut("text/sourceText") {
            let docs: Vec<(EcTick, TextDoc)> = (0..b.palavras.len()).map(|ativa| (rel(b.palavras[ativa].inicio), doc_do_bloco(b, ativa, tamanho, estilo))).collect();
            pr.value = Value::Text(Box::new(docs[0].1.clone()));
            pr.keys = docs.into_iter().map(|(t, d)| Keyframe::new(t, Value::Text(Box::new(d))).hold()).collect();
        }
        entrada_do_bloco(&mut l, estilo.entrada, posicao, tamanho, fps_f);
        if estilo.destaque == Destaque::Pulso {
            pulso_por_palavra(&mut p, &mut l, b, &rel, estilo, fps_f);
        }
        comp.layers.push(l);
        if estilo.destaque == Destaque::Caixa
            && let Some(c) = caixa_que_segue(&mut p, &comp, comp.layers.len() - 1, b, &rel, estilo, fps_f)
        {
            comp.layers.push(c);
        }
    }
    let id = p.add_item("Legendas", effectcraft_color::Label::Yellow, None, ItemKind::Comp(comp.into()));
    Some((p, id, comeco))
}

/// Põe a entrada no começo do bloco (curta: a fala não espera).
fn entrada_do_bloco(l: &mut effectcraft_project::Layer, entrada: EntradaLegenda, posicao: [f64; 2], tamanho: f64, fps: f64) {
    let t0 = l.in_point;
    let em = |quadros: f64| EcTick(t0.0 + (quadros / fps * TICKS_PER_SECOND as f64) as i64);
    let duracao = (l.out_point.0 - l.in_point.0) as f64 / TICKS_PER_SECOND as f64 * fps;
    // bloco curtíssimo: a entrada caberia inteira só nele, melhor aparecer direto
    let q = (fps * 0.16).min(duracao * 0.5).max(1.0);
    match entrada {
        EntradaLegenda::Nenhuma => {}
        EntradaLegenda::Salto => {
            let e = |v: f64| Value::Vec3([v, v, 100.0]);
            crate::criar::animar(l, "transform/scale", vec![(t0, e(70.0)), (em(q * 0.65), e(108.0)), (em(q), e(100.0))]);
        }
        EntradaLegenda::Subir => {
            let y = |d: f64| Value::Vec3([posicao[0], posicao[1] + d, 0.0]);
            crate::criar::animar(l, "transform/position", vec![(t0, y(tamanho * 0.4)), (em(q), y(0.0))]);
            crate::criar::animar(l, "transform/opacity", vec![(t0, Value::Scalar(0.0)), (em(q), Value::Scalar(100.0))]);
        }
        EntradaLegenda::Aparecer => {
            crate::criar::animar(l, "transform/opacity", vec![(t0, Value::Scalar(0.0)), (em(q), Value::Scalar(100.0))]);
        }
        EntradaLegenda::Pop => {
            // 80 -> 105 em 3 q (chega rápido), 105 -> 100 em 2 q; em bloco curto, encolhe junto
            let k = (duracao * 0.5 / 5.0).min(1.0);
            let e = |v: f64| Value::Vec3([v, v, 100.0]);
            crate::criar::animar(l, "transform/scale", vec![(t0, e(80.0)), (em(3.0 * k), e(105.0)), (em(5.0 * k), e(100.0))]);
        }
    }
}

/// Quadros -> tick do motion, a partir de um tick.
fn mais_quadros(t: EcTick, q: f64, fps: f64) -> EcTick {
    EcTick(t.0 + (q / fps * TICKS_PER_SECOND as f64).round() as i64)
}

/// Pulso: um animador de texto por palavra (seletor em índice que pula para a palavra falada,
/// 1 quadro antes dela) com a cor de destaque e a escala 100 -> 112 -> 108.
fn pulso_por_palavra(p: &mut EcProject, l: &mut effectcraft_project::Layer, b: &Bloco, rel: &dyn Fn(Tick) -> EcTick, estilo: &Estilo, fps: f64) {
    use effectcraft_project::build::Ids;
    // a escala de cada palavra gira em volta do meio dela (e não de cada letra)
    if let Some(pr) = l.props.prop_mut("text/moreOptions/anchorGrouping") {
        pr.value = Value::Enum(1);
    }
    if let Some(pr) = l.props.prop_mut("text/moreOptions/groupingAlignment") {
        pr.value = Value::Vec2([0.0, -35.0]);
    }
    let mut proximo = p.next_id;
    let mut ids = Ids(&mut proximo);
    let mut props = build::text_anim_props(&mut ids, "fillColor", false);
    if let Some(pr) = props.first_mut() {
        pr.value = Value::Color(estilo.cor_destaque.map(f64::from));
    }
    let mut esc = build::text_anim_props(&mut ids, "scale", false);
    let entrada = l.in_point;
    let mut chaves_esc: Vec<Keyframe> = Vec::new();
    let mut chaves_ini: Vec<Keyframe> = Vec::new();
    let mut chaves_fim: Vec<Keyframe> = Vec::new();
    let mut ultimo = i64::MIN;
    let n = b.palavras.len();
    for (k, w) in b.palavras.iter().enumerate() {
        // 1 quadro antes da fala (nunca antes do bloco aparecer)
        let t0 = if k == 0 { entrada } else { EcTick(mais_quadros(rel(w.inicio), -1.0, fps).0.max(entrada.0)) };
        let fim = if k + 1 < n { EcTick(mais_quadros(rel(b.palavras[k + 1].inicio), -1.0, fps).0.max(t0.0)) } else { l.out_point };
        chaves_ini.push(Keyframe::new(t0, Value::Scalar(k as f64)).hold());
        chaves_fim.push(Keyframe::new(t0, Value::Scalar(k as f64 + 1.0)).hold());
        let e = |v: f64| Value::Vec3([v, v, 100.0]);
        for (q, v) in [(0.0, 100.0), (2.0, 112.0), (4.0, 108.0)] {
            let t = mais_quadros(t0, q, fps);
            if t.0 <= ultimo || (q > 0.0 && t.0 >= fim.0) {
                continue;
            }
            let mut kf = Keyframe::new(t, e(v));
            easy_ease(&mut kf, true, true);
            chaves_esc.push(kf);
            ultimo = t.0;
        }
        // segura o 108 até a próxima palavra (sem encolher no meio da fala)
        if let Some(kf) = chaves_esc.last_mut() {
            kf.out_interp = Interp::Hold;
        }
    }
    if let Some(pr) = esc.first_mut() {
        if chaves_esc.len() >= 2 {
            pr.keys = chaves_esc;
        } else {
            pr.value = Value::Vec3([108.0, 108.0, 100.0]);
        }
    }
    props.extend(esc);
    let mut anim = build::text_animator(&mut ids, "Palavra falada", props);
    let sel = anim.sub_mut("selectors").and_then(|s| {
        s.children.iter_mut().find_map(|c| match c {
            effectcraft_project::Node::Group(g) => Some(g),
            _ => None,
        })
    });
    if let Some(sel) = sel {
        if let Some(adv) = sel.sub_mut("advanced") {
            if let Some(pr) = adv.get_mut("units") {
                pr.value = Value::Enum(1);
            }
            if let Some(pr) = adv.get_mut("basedOn") {
                pr.value = Value::Enum(2);
            }
        }
        if let Some(pr) = sel.get_mut("start") {
            pr.value = Value::Scalar(0.0);
            pr.keys = chaves_ini;
        }
        if let Some(pr) = sel.get_mut("end") {
            pr.value = Value::Scalar(1.0);
            pr.keys = chaves_fim;
        }
    }
    p.next_id = proximo;
    if let Some(a) = l.props.group_mut("text/animators") {
        a.children.push(anim.into());
    }
}

/// A caixa de cada palavra da camada `i`, no espaço do motion: [centro x, centro y, largura, altura].
fn caixas_das_palavras(p: &EcProject, comp: &Comp, i: usize) -> Vec<[f64; 4]> {
    let Some(l) = comp.layers.get(i) else { return Vec::new() };
    let ctx = effectcraft_render::EvalCtx::new(p, EcItemId(0), comp, l.in_point);
    let Some(geom) = effectcraft_render::text::text_geom(&ctx, l) else { return Vec::new() };
    // palavra de cada caractere
    let mut palavra_de = Vec::new();
    let mut w = 0usize;
    let mut no_espaco = true;
    for c in geom.doc.text.chars() {
        if c.is_whitespace() {
            if !no_espaco {
                w += 1;
            }
            no_espaco = true;
            palavra_de.push(usize::MAX);
        } else {
            no_espaco = false;
            palavra_de.push(w);
        }
    }
    let n = if no_espaco { w } else { w + 1 };
    let mut caixas: Vec<Option<[f64; 4]>> = vec![None; n];
    for g in &geom.glyphs {
        let Some(&k) = palavra_de.get(g.char_index) else { continue };
        if k == usize::MAX {
            continue;
        }
        let Some(r) = effectcraft_path::bounds(&[g.path()]) else { continue };
        let c = caixas[k].get_or_insert([r.x0, r.y0, r.x1, r.y1]);
        *c = [c[0].min(r.x0), c[1].min(r.y0), c[2].max(r.x1), c[3].max(r.y1)];
    }
    let xy = |cam: &str| match l.props.prop(cam).map(|pr| pr.value_at(l.in_point)) {
        Some(Value::Vec3([x, y, _])) | Some(Value::Vec2([x, y])) => (x, y),
        _ => (0.0, 0.0),
    };
    let ((px, py), (ax, ay)) = (xy("transform/position"), xy("transform/anchor"));
    caixas.into_iter().flatten().map(|[x0, y0, x1, y1]| [(x0 + x1) / 2.0 - ax + px, (y0 + y1) / 2.0 - ay + py, x1 - x0, y1 - y0]).collect()
}

/// Caixa: retângulo arredondado atrás do bloco que desliza até a palavra falada em 3 quadros
/// (curva Chegada), 1 quadro antes da fala. Fica logo abaixo da camada do bloco.
fn caixa_que_segue(p: &mut EcProject, comp: &Comp, i: usize, b: &Bloco, rel: &dyn Fn(Tick) -> EcTick, estilo: &Estilo, fps: f64) -> Option<effectcraft_project::Layer> {
    use effectcraft_project::build::Ids;
    let caixas = caixas_das_palavras(p, comp, i);
    if caixas.len() != b.palavras.len() || caixas.is_empty() {
        return None;
    }
    let l_texto = comp.layers.get(i)?;
    let tamanho = match l_texto.props.prop("text/sourceText").map(|pr| pr.value.clone()) {
        Some(Value::Text(d)) => d.size,
        _ => 60.0,
    };
    let folga = (tamanho * 0.18).round();
    // base: a caixa da primeira palavra; as outras são escala dessa base
    let (bw, bh) = (caixas[0][2] + 2.0 * folga, caixas[0][3] + 2.0 * folga);
    let mut l = build::layer(p, comp, "Caixa", LayerSource::Shape, (comp.width, comp.height), None);
    l.in_point = l_texto.in_point;
    l.out_point = l_texto.out_point;
    let mut proximo = p.next_id;
    {
        let mut ids = Ids(&mut proximo);
        let ret = build::shape_rect(&mut ids, [bw, bh], [0.0, 0.0], (bh * 0.28).round());
        let c = estilo.cor_caixa;
        let fill = build::shape_fill(&mut ids, [c[0] as f64, c[1] as f64, c[2] as f64, c[3] as f64]);
        let g = build::shape_group(&mut ids, "Caixa", vec![ret, fill]);
        if let Some(c) = l.props.sub_mut("contents") {
            c.children.push(g.into());
        }
    }
    p.next_id = p.next_id.max(proximo);
    let alvo = |k: usize| {
        let c = caixas[k];
        (Value::Vec3([c[0], c[1], 0.0]), Value::Vec3([(c[2] + 2.0 * folga) / bw * 100.0, (c[3] + 2.0 * folga) / bh * 100.0, 100.0]))
    };
    let (mut kp, mut ks): (Vec<Keyframe>, Vec<Keyframe>) = (Vec::new(), Vec::new());
    let mut ultimo = i64::MIN;
    for k in 0..b.palavras.len() {
        let (pos, esc) = alvo(k);
        if k == 0 {
            let mut a = Keyframe::new(l.in_point, pos);
            a.spatial_auto = false;
            kp.push(a);
            ks.push(Keyframe::new(l.in_point, esc));
            ultimo = l.in_point.0;
            continue;
        }
        let t0 = mais_quadros(rel(b.palavras[k].inicio), -1.0, fps).0.max(ultimo + 1);
        let t1 = mais_quadros(EcTick(t0), 3.0, fps);
        let (pa, ea) = alvo(k - 1);
        for (lista, v0, v1) in [(&mut kp, pa, pos), (&mut ks, ea, esc)] {
            // parado até começar a deslizar; chega suave (Chegada)
            let mut a = Keyframe::new(EcTick(t0), v0);
            let mut z = Keyframe::new(t1, v1);
            easy_ease(&mut a, true, true);
            easy_ease(&mut z, true, true);
            for e in a.out_ease.iter_mut() {
                e.influence = 0.1;
            }
            for e in z.in_ease.iter_mut() {
                e.influence = 0.9;
            }
            a.spatial_auto = false;
            z.spatial_auto = false;
            lista.push(a);
            lista.push(z);
        }
        ultimo = t1.0;
    }
    let por = |l: &mut effectcraft_project::Layer, cam: &str, mut ks: Vec<Keyframe>| {
        if let Some(pr) = l.props.prop_mut(cam) {
            ks.dedup_by_key(|k| k.time);
            pr.value = ks[0].value.clone();
            pr.keys = if ks.len() >= 2 { ks } else { Vec::new() };
        }
    };
    por(&mut l, "transform/position", kp);
    por(&mut l, "transform/scale", ks);
    if let Some(pr) = l.props.prop_mut("transform/anchor") {
        pr.value = pr.value.with_components(&[0.0, 0.0, 0.0][..pr.value.dims()]);
    }
    // entra junto com o bloco
    if let Some(pr) = l.props.prop_mut("transform/opacity") {
        pr.keys = l_texto.props.prop("transform/opacity").map(|o| o.keys.clone()).unwrap_or_default();
    }
    Some(l)
}

fn texto_da_palavra(p: &Palavra, estilo: &Estilo) -> String {
    let t = p.texto.trim();
    if estilo.maiusculas { t.to_uppercase() } else { t.to_string() }
}

fn nome_bloco(b: &Bloco) -> String {
    b.palavras.iter().map(|p| p.texto.trim()).collect::<Vec<_>>().join(" ").chars().take(28).collect()
}

/// O texto do bloco com a palavra `ativa` na cor de destaque.
fn doc_do_bloco(b: &Bloco, ativa: usize, tamanho: f64, estilo: &Estilo) -> TextDoc {
    let palavras: Vec<String> = b.palavras.iter().map(|p| texto_da_palavra(p, estilo)).collect();
    let texto = palavras.join(" ");
    let mut doc = TextDoc {
        text: texto,
        size: tamanho,
        style: "Bold".into(),
        justify: Justify::Center,
        fill: estilo.cor,
        stroke: [0.0, 0.0, 0.0, 1.0],
        stroke_width: if estilo.contorno { (tamanho * 0.12).max(2.0) } else { 0.0 },
        apply_stroke: estilo.contorno,
        stroke_over_fill: false,
        ..Default::default()
    };
    let base = doc.base_style();
    let mut destaque = base.clone();
    // no Pulso a cor vem do animador (junto com o pulo): o texto fica todo na cor base
    destaque.fill = if estilo.destaque == Destaque::Pulso { estilo.cor } else { estilo.cor_destaque };
    destaque.size = tamanho * estilo.escala_destaque.clamp(0.5, 3.0);
    let mut runs = Vec::new();
    for (i, w) in palavras.iter().enumerate() {
        let n = w.chars().count() + usize::from(i + 1 < palavras.len());
        runs.push(StyleRun { len: n, style: if i == ativa { destaque.clone() } else { base.clone() } });
    }
    doc.runs = runs;
    doc
}

/// Um preset de legenda: nome e estilo. Os de fábrica são grátis; packs trazem outros.
#[derive(Clone, Debug, PartialEq)]
pub struct Preset {
    pub id: &'static str,
    pub nome: &'static str,
    pub estilo: Estilo,
}

fn rgb(hex: u32) -> [f32; 4] {
    [((hex >> 16) & 0xff) as f32 / 255.0, ((hex >> 8) & 0xff) as f32 / 255.0, (hex & 0xff) as f32 / 255.0, 1.0]
}

/// Presets de fábrica (pack "Essenciais", grátis no lançamento).
pub fn presets() -> Vec<Preset> {
    let base = Estilo::default();
    vec![
        Preset { id: "classico", nome: "Clássico", estilo: base.clone() },
        Preset { id: "pop", nome: "Pop", estilo: Estilo { cor_destaque: rgb(0x3EE07A), escala_destaque: 1.2, palavras_por_bloco: 3, ..base.clone() } },
        Preset { id: "neon", nome: "Neon", estilo: Estilo { cor_destaque: rgb(0x34E5FF), palavras_por_bloco: 2, tamanho: 0.085, ..base.clone() } },
        Preset { id: "uma-palavra", nome: "Uma palavra", estilo: Estilo { palavras_por_bloco: 1, tamanho: 0.11, altura: 0.55, cor_destaque: rgb(0xFFFFFF), ..base.clone() } },
        Preset {
            id: "karaoke",
            nome: "Karaokê",
            estilo: Estilo { cor: [1.0, 1.0, 1.0, 0.45], cor_destaque: rgb(0xFFFFFF), palavras_por_bloco: 4, contorno: false, ..base.clone() },
        },
        Preset {
            id: "minimalista",
            nome: "Minimalista",
            estilo: Estilo { maiusculas: false, contorno: false, cor: rgb(0xB8B8B8), cor_destaque: rgb(0xFFFFFF), tamanho: 0.06, altura: 0.84, palavras_por_bloco: 5, ..base.clone() },
        },
        Preset { id: "salto", nome: "Salto", estilo: Estilo { entrada: EntradaLegenda::Salto, palavras_por_bloco: 2, escala_destaque: 1.12, tamanho: 0.09, ..base.clone() } },
        Preset {
            id: "pulso",
            nome: "Pulso",
            estilo: Estilo { entrada: EntradaLegenda::Pop, destaque: Destaque::Pulso, cor_destaque: rgb(0xF6A623), palavras_por_bloco: 3, tamanho: 0.085, ..base.clone() },
        },
        Preset {
            id: "caixa",
            nome: "Caixa",
            estilo: Estilo { destaque: Destaque::Caixa, cor_destaque: rgb(0x111111), cor_caixa: rgb(0xF6A623), contorno: false, palavras_por_bloco: 3, tamanho: 0.08, ..base.clone() },
        },
        Preset {
            id: "sobe",
            nome: "Sobe suave",
            estilo: Estilo { entrada: EntradaLegenda::Subir, maiusculas: false, contorno: false, cor: rgb(0xE6E6E6), cor_destaque: rgb(0xFF8A3D), palavras_por_bloco: 4, ..base },
        },
    ]
}

/// O que um motion de legendas guarda além do projeto, para poder refazer com outro estilo.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct DadosLegendas {
    pub palavras: Vec<Palavra>,
    pub estilo: Estilo,
}

/// Chave dos dados de legenda dentro do `.ozmotion`.
pub const CHAVE_EXTRA: &str = "legendas";

#[cfg(test)]
mod tests {
    use super::*;

    fn s(seg: f64) -> Tick {
        Tick((seg * TICKS_PER_SECOND as f64) as i64)
    }

    fn falas(lista: &[(&str, f64, f64)]) -> Vec<Palavra> {
        lista.iter().map(|(t, a, b)| Palavra { texto: (*t).into(), inicio: s(*a), fim: s(*b) }).collect()
    }

    #[test]
    fn blocos_respeitam_tamanho_pausas_e_pontuacao() {
        let p = falas(&[("Olá", 1.0, 1.3), ("pessoal,", 1.35, 1.7), ("tudo", 1.75, 2.0), ("bem?", 2.05, 2.4), ("Hoje", 2.45, 2.7), ("vamos", 3.6, 3.9)]);
        let b = blocos(&p, 3);
        let textos: Vec<Vec<&str>> = b.iter().map(|b| b.palavras.iter().map(|p| p.texto.as_str()).collect()).collect();
        // "Olá pessoal, tudo" (3 no máximo), "bem?" (fim de frase), "Hoje" (pausa longa depois), "vamos"
        assert_eq!(textos, vec![vec!["Olá", "pessoal,", "tudo"], vec!["bem?"], vec!["Hoje"], vec!["vamos"]]);
    }

    #[test]
    fn motion_comeca_na_primeira_palavra_e_cada_bloco_e_uma_camada() {
        let p = falas(&[("um", 2.0, 2.3), ("dois", 2.35, 2.7), ("três", 2.75, 3.1), ("quatro", 3.15, 3.5)]);
        let (proj, comp, comeco) = motion_legendas(1080, 1920, (30, 1), &p, &Estilo::default()).unwrap();
        assert_eq!(comeco, s(2.0));
        let c = proj.comp(comp).unwrap();
        assert_eq!(c.layers.len(), 2, "2 blocos (3 + 1)");
        // a camada do último bloco fica por cima
        assert_eq!(c.layers[0].name, "quatro");
        assert_eq!(c.layers[1].in_point.0, 0);
    }

    #[test]
    fn palavra_falada_fica_na_cor_de_destaque() {
        let p = falas(&[("um", 0.0, 0.5), ("dois", 0.5, 1.0), ("três", 1.0, 1.5)]);
        let estilo = Estilo::default();
        let (proj, comp, _) = motion_legendas(1080, 1080, (30, 1), &p, &estilo).unwrap();
        let l = &proj.comp(comp).unwrap().layers[0];
        let src = l.props.prop("text/sourceText").unwrap();
        let cor_em = |t: f64, palavra: usize| {
            let Value::Text(d) = src.value_at(EcTick((t * TICKS_PER_SECOND as f64) as i64)) else { panic!() };
            d.runs[palavra].style.fill
        };
        assert_eq!(cor_em(0.2, 0), estilo.cor_destaque, "falando 'um'");
        assert_eq!(cor_em(0.2, 1), estilo.cor);
        assert_eq!(cor_em(0.7, 1), estilo.cor_destaque, "falando 'dois'");
        assert_eq!(cor_em(0.7, 0), estilo.cor);
        assert_eq!(cor_em(1.2, 2), estilo.cor_destaque, "falando 'três'");
    }

    #[test]
    fn trechos_de_estilo_cobrem_o_texto_inteiro() {
        let b = Bloco { palavras: falas(&[("é", 0.0, 0.2), ("ação", 0.2, 0.5)]) };
        let d = doc_do_bloco(&b, 1, 50.0, &Estilo::default());
        assert_eq!(d.text, "É AÇÃO");
        assert_eq!(d.runs.iter().map(|r| r.len).sum::<usize>(), d.text.chars().count());
    }

    #[test]
    fn legenda_aparece_no_quadro() {
        let p = falas(&[("teste", 0.0, 1.0)]);
        let (proj, comp, _) = motion_legendas(640, 360, (30, 1), &p, &Estilo::default()).unwrap();
        let img = effectcraft_render::render_frame(&proj, comp, EcTick(TICKS_PER_SECOND / 2), 0.5);
        let opacos = img.data.iter().filter(|px| px[3] > 0.9).count();
        assert!(opacos > 50, "o texto foi desenhado ({opacos} pixels)");
    }

    #[test]
    fn pop_deixa_a_palavra_falada_maior() {
        let pop = presets().into_iter().find(|p| p.id == "pop").unwrap().estilo;
        let b = Bloco { palavras: falas(&[("um", 0.0, 0.5), ("dois", 0.5, 1.0)]) };
        let d = doc_do_bloco(&b, 1, 100.0, &pop);
        assert!((d.runs[1].style.size - 120.0).abs() < 0.01);
        assert!((d.runs[0].style.size - 100.0).abs() < 0.01);
    }

    #[test]
    fn presets_tem_nomes_e_ids_unicos() {
        let p = presets();
        assert!(p.len() >= 5);
        let mut ids: Vec<&str> = p.iter().map(|p| p.id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), p.len());
    }

    #[test]
    fn dados_de_legenda_vao_e_voltam_em_json() {
        let d = DadosLegendas { palavras: falas(&[("oi", 1.0, 1.2)]), estilo: presets()[1].estilo.clone() };
        let v = serde_json::to_value(&d).unwrap();
        assert_eq!(serde_json::from_value::<DadosLegendas>(v).unwrap(), d);
    }

    #[test]
    fn sem_palavras_nao_cria_nada() {
        assert!(motion_legendas(640, 360, (30, 1), &[], &Estilo::default()).is_none());
    }

    #[test]
    fn entrada_salto_anima_a_escala_de_cada_bloco_e_o_padrao_nao_anima() {
        let p = falas(&[("um", 0.0, 0.5), ("dois", 0.5, 1.0), ("três", 1.2, 1.8)]);
        let salto = Estilo { entrada: EntradaLegenda::Salto, palavras_por_bloco: 2, ..Estilo::default() };
        let (proj, comp, _) = motion_legendas(1080, 1920, (30, 1), &p, &salto).unwrap();
        for l in &proj.comp(comp).unwrap().layers {
            let e = l.props.prop("transform/scale").unwrap();
            assert_eq!(e.keys.len(), 3, "{}", l.name);
            assert_eq!(e.keys[0].time, l.in_point, "começa com o bloco");
            assert!(matches!(e.keys[0].value, Value::Vec3([v, _, _]) if (v - 70.0).abs() < 1e-9));
        }
        let (proj, comp, _) = motion_legendas(1080, 1920, (30, 1), &p, &Estilo::default()).unwrap();
        assert!(proj.comp(comp).unwrap().layers.iter().all(|l| l.props.prop("transform/scale").unwrap().keys.is_empty()));
        // estilo salvo antes da entrada existir continua lendo (sem entrada)
        let antigo: Estilo = serde_json::from_str(r#"{"tamanho":0.075,"palavras_por_bloco":3}"#).unwrap();
        assert_eq!(antigo.entrada, EntradaLegenda::Nenhuma);
    }

    #[test]
    fn entrada_subir_comeca_abaixo_e_transparente() {
        let p = falas(&[("um", 0.0, 0.6)]);
        let e = Estilo { entrada: EntradaLegenda::Subir, ..Estilo::default() };
        let (proj, comp, _) = motion_legendas(1080, 1920, (30, 1), &p, &e).unwrap();
        let l = &proj.comp(comp).unwrap().layers[0];
        let op = l.props.prop("transform/opacity").unwrap();
        assert!(matches!(op.keys[0].value, Value::Scalar(v) if v == 0.0));
        let pos = l.props.prop("transform/position").unwrap();
        let (Value::Vec3([_, y0, _]), Value::Vec3([_, y1, _])) = (&pos.keys[0].value, &pos.keys[1].value) else { panic!() };
        assert!(y0 > y1, "sobe: {y0} -> {y1}");
    }

    /// Centro (x) e soma dos pixels de uma cor (perto de `c`) num quadro.
    fn pixels_da_cor(proj: &EcProject, comp: EcItemId, seg: f64, c: [f32; 3]) -> (f64, usize) {
        let img = effectcraft_render::render_frame(proj, comp, EcTick((seg * TICKS_PER_SECOND as f64) as i64), 1.0);
        let (mut sx, mut n) = (0.0, 0usize);
        for (k, px) in img.data.iter().enumerate() {
            if px[3] > 0.9 && (px[0] - c[0]).abs() < 0.12 && (px[1] - c[1]).abs() < 0.12 && (px[2] - c[2]).abs() < 0.12 {
                sx += (k % img.width as usize) as f64;
                n += 1;
            }
        }
        (if n > 0 { sx / n as f64 } else { -1.0 }, n)
    }

    #[test]
    fn pulso_destaca_a_palavra_falada_com_cor_e_pulo() {
        let pulso = presets().into_iter().find(|p| p.id == "pulso").unwrap().estilo;
        let p = falas(&[("um", 0.0, 0.5), ("dois", 0.5, 1.0), ("tres", 1.0, 1.5)]);
        let (proj, comp, _) = motion_legendas(1280, 720, (30, 1), &p, &pulso).unwrap();
        let l = &proj.comp(comp).unwrap().layers[0];
        let anim = l.props.group("text/animators").unwrap().groups().next().expect("animador por palavra");
        let esc = anim.sub("properties").unwrap().get("scale").unwrap();
        let x = |s: f64| esc.value_at(EcTick((s * TICKS_PER_SECOND as f64) as i64)).components()[0];
        assert!((x(0.5 - 1.0 / 30.0) - 100.0).abs() < 1e-6, "1 q antes da fala começa em 100");
        assert!(x(0.5 + 1.0 / 30.0) > 112.0 - 0.5 || (x(0.5 + 1.0 / 30.0) - 112.0).abs() < 1e-6, "pula a 112");
        assert!((x(0.8) - 108.0).abs() < 1e-6, "assenta em 108");
        let d = pulso.cor_destaque;
        let cor = [d[0], d[1], d[2]];
        let (x_um, n_um) = pixels_da_cor(&proj, comp, 0.25, cor);
        let (x_tres, n_tres) = pixels_da_cor(&proj, comp, 1.25, cor);
        assert!(n_um > 100 && n_tres > 100, "{n_um} {n_tres}");
        assert!(x_tres > x_um + 100.0, "o destaque andou para a direita: {x_um} -> {x_tres}");
    }

    #[test]
    fn caixa_desliza_ate_a_palavra_falada() {
        let caixa = presets().into_iter().find(|p| p.id == "caixa").unwrap().estilo;
        let p = falas(&[("um", 0.0, 0.5), ("dois", 0.5, 1.0), ("tres", 1.0, 1.5)]);
        let (proj, comp, _) = motion_legendas(1280, 720, (30, 1), &p, &caixa).unwrap();
        let c = proj.comp(comp).unwrap();
        assert_eq!(c.layers.len(), 2);
        assert_eq!(c.layers[1].name, "Caixa", "a caixa fica embaixo do texto");
        let k = caixa.cor_caixa;
        let cor = [k[0], k[1], k[2]];
        let (x0, n0) = pixels_da_cor(&proj, comp, 0.25, cor);
        let (x1, _) = pixels_da_cor(&proj, comp, 0.75, cor);
        let (x2, _) = pixels_da_cor(&proj, comp, 1.25, cor);
        assert!(n0 > 500, "a caixa aparece: {n0}");
        assert!(x1 > x0 + 50.0 && x2 > x1 + 50.0, "{x0} {x1} {x2}");
        // no meio do deslize (1 q depois do início) ela está entre as duas palavras
        let (xm, _) = pixels_da_cor(&proj, comp, 0.5, cor);
        assert!(xm > x0 && xm < x1, "{x0} {xm} {x1}");
        // 3 q depois ela já chegou
        let (xc, _) = pixels_da_cor(&proj, comp, 0.5 + 2.0 / 30.0 + 0.001, cor);
        assert!((xc - x1).abs() < 3.0, "{xc} {x1}");
    }

}
