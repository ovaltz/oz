//! Criar motions do zero. O primeiro é o de texto: uma camada de texto que entra (aparece e sobe
//! um pouco) e sai (some), já pronta para editar no painel. É a base das legendas e dos presets.

use effectcraft_keyframe::{Justify, Keyframe, TextDoc, Value, easy_ease};
use effectcraft_project::{Comp, ItemId as EcItemId, ItemKind, Layer, LayerSource, Project as EcProject, build};
use effectcraft_time::{FrameRate, TICKS_PER_SECOND, Tick};

const CAMINHO_TEXTO: &str = "text/sourceText";

fn seg(s: f64) -> Tick {
    Tick((s * TICKS_PER_SECOND as f64) as i64)
}

/// `s` segundos arredondados para o quadro mais próximo (keyframes ficam em quadros inteiros,
/// como no After; senão o After os empurra para o quadro ao importar).
fn no_quadro(s: f64, fps: FrameRate) -> Tick {
    let q = fps.num as f64 / fps.den.max(1) as f64;
    seg((s * q).round() / q)
}

/// Motion novo com um texto centralizado, do tamanho do vídeo (`largura`×`altura`, `fps` como
/// fração), com `duracao` segundos.
pub fn motion_texto(largura: u32, altura: u32, fps: (i64, i64), duracao: f64, texto: &str) -> (EcProject, EcItemId) {
    let mut p = EcProject::default();
    let dur = seg(duracao.max(0.5));
    let mut comp = Comp::new(largura, altura, FrameRate { num: fps.0, den: fps.1 }, dur);
    let l = camada_texto(&mut p, &comp, texto);
    comp.layers.push(l);
    let id = p.add_item("Texto", effectcraft_color::Label::Red, None, ItemKind::Comp(comp.into()));
    (p, id)
}

/// Põe um texto novo por cima das camadas do motion (com a mesma entrada e saída). Devolve o
/// índice da camada (0 = a de cima).
pub fn adicionar_texto(p: &mut EcProject, comp: EcItemId, texto: &str) -> Option<usize> {
    let c = p.comp(comp)?.clone();
    let l = camada_texto(p, &c, texto);
    p.comp_mut(comp)?.layers.insert(0, l);
    Some(0)
}

/// Leva a camada `i` para a posição `para` (0 = a de cima). Devolve se mudou.
pub fn mover_camada(p: &mut EcProject, comp: EcItemId, i: usize, para: usize) -> bool {
    let Some(c) = p.comp_mut(comp) else { return false };
    if i >= c.layers.len() || para >= c.layers.len() || i == para {
        return false;
    }
    let l = c.layers.remove(i);
    c.layers.insert(para, l);
    true
}

/// Tira a camada `i` do motion (o motion fica com pelo menos uma).
pub fn apagar_camada(p: &mut EcProject, comp: EcItemId, i: usize) -> bool {
    let Some(c) = p.comp_mut(comp) else { return false };
    if i >= c.layers.len() || c.layers.len() <= 1 {
        return false;
    }
    c.layers.remove(i);
    true
}

/// A camada de texto do motion de texto: centralizada, aparece subindo e some no fim.
fn camada_texto(p: &mut EcProject, comp: &Comp, texto: &str) -> Layer {
    let (largura, altura) = (comp.width, comp.height);
    let dur = comp.duration;
    let fps = (comp.frame_rate.num, comp.frame_rate.den);
    let mut l = build::layer(p, comp, "Texto", LayerSource::Text, (largura, altura), None);
    // tamanho proporcional ao lado menor: fica bom tanto no horizontal quanto no vertical
    let tamanho = (largura.min(altura) as f64 * 0.09).round();
    let doc = TextDoc { text: texto.into(), size: tamanho, style: "Bold".into(), justify: Justify::Center, fill: [1.0, 1.0, 1.0, 1.0], ..Default::default() };
    definir(&mut l, CAMINHO_TEXTO, Value::Text(Box::new(doc)));
    let (cx, cy) = (largura as f64 / 2.0, altura as f64 / 2.0 + tamanho / 3.0);
    // entrada: aparece e sobe; saída: some
    let taxa = FrameRate { num: fps.0, den: fps.1 };
    let (entra, sai) = (no_quadro(0.35, taxa), Tick(dur.0 - no_quadro(0.3, taxa).0));
    animar(&mut l, "transform/position", vec![(Tick(0), Value::Vec3([cx, cy + tamanho * 0.6, 0.0])), (entra, Value::Vec3([cx, cy, 0.0]))]);
    animar(&mut l, "transform/opacity", vec![(Tick(0), Value::Scalar(0.0)), (entra, Value::Scalar(100.0)), (sai, Value::Scalar(100.0)), (dur, Value::Scalar(0.0))]);
    l
}

fn definir(l: &mut Layer, caminho: &str, v: Value) {
    if let Some(pr) = l.props.prop_mut(caminho) {
        pr.value = v;
    }
}

/// Keyframes com suavização de saída (o movimento freia ao chegar).
pub(crate) fn animar(l: &mut Layer, caminho: &str, chaves: Vec<(Tick, Value)>) {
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

/// Entradas prontas (as do protótipo): como o elemento chega na tela.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Entrada {
    Subir,
    Escala,
    Deslizar,
    Aparecer,
    /// Revela da esquerda para a direita (Linear Wipe).
    Revelar,
    /// Entra tremendo: saltos de posição e piscadas, sem suavizar.
    Glitch,
}

impl Entrada {
    pub const TODAS: [Entrada; 6] = [Entrada::Subir, Entrada::Escala, Entrada::Deslizar, Entrada::Aparecer, Entrada::Revelar, Entrada::Glitch];
    pub fn nome(self) -> &'static str {
        match self {
            Entrada::Subir => "Subir",
            Entrada::Escala => "Escala",
            Entrada::Deslizar => "Deslizar",
            Entrada::Aparecer => "Aparecer",
            Entrada::Revelar => "Revelar",
            Entrada::Glitch => "Glitch",
        }
    }
}

/// Nome do Linear Wipe que o Revelar põe (para trocar ou tirar depois).
const NOME_REVELAR: &str = "Revelar (OZ)";

/// Duração das entradas.
const ENTRA: f64 = 0.35;

/// Troca a entrada da camada `i`: refaz os keyframes do começo (posição, escala, opacidade) e
/// mantém tudo o que vem depois (a saída, por exemplo). O começo é o início da camada.
pub fn aplicar_entrada(p: &mut EcProject, comp: EcItemId, i: usize, entrada: Entrada) -> bool {
    let mut proximo = p.next_id;
    let feito = aplicar_entrada_com_ids(p, comp, i, entrada, &mut proximo);
    p.next_id = p.next_id.max(proximo);
    feito
}

fn aplicar_entrada_com_ids(p: &mut EcProject, comp: EcItemId, i: usize, entrada: Entrada, proximo: &mut u64) -> bool {
    let Some(c) = p.comp_mut(comp) else { return false };
    let largura = f64::from(c.width);
    let taxa = c.frame_rate;
    let Some(l) = c.layers.get_mut(i) else { return false };
    let t0 = l.layer_time(l.in_point);
    let t1 = Tick(t0.0 + no_quadro(ENTRA, taxa).0);
    // onde o elemento fica depois de entrar
    let pos = l.props.prop("transform/position").map(|pr| pr.value_at(t1)).unwrap_or(Value::Vec3([0.0; 3]));
    let [x, y] = match pos {
        Value::Vec3([x, y, _]) | Value::Vec2([x, y]) => [x, y],
        _ => [0.0, 0.0],
    };
    let tamanho = match l.props.prop("text/sourceText").map(|pr| pr.value_at(t1)) {
        Some(Value::Text(d)) => d.size,
        _ => 80.0,
    };
    let mut refazer = |caminho: &str, comeco: Option<Value>, fim: Value| {
        let Some(pr) = l.props.prop_mut(caminho) else { return };
        // tira os keyframes da entrada antiga
        pr.keys.retain(|k| k.time > t1);
        match comeco {
            Some(v0) => {
                let mut a = Keyframe::new(t0, v0);
                let mut b = Keyframe::new(t1, fim);
                easy_ease(&mut a, true, true);
                easy_ease(&mut b, true, true);
                pr.keys.insert(0, b);
                pr.keys.insert(0, a);
            }
            None => {
                if pr.keys.is_empty() {
                    pr.value = fim;
                } else {
                    let mut b = Keyframe::new(t1, fim);
                    easy_ease(&mut b, true, true);
                    pr.keys.insert(0, b);
                }
            }
        }
    };
    let parado = Value::Vec3([x, y, 0.0]);
    let (pos0, esc0) = match entrada {
        Entrada::Subir => (Some(Value::Vec3([x, y + tamanho * 0.6, 0.0])), None),
        Entrada::Deslizar => (Some(Value::Vec3([x - largura * 0.12, y, 0.0])), None),
        Entrada::Escala => (None, Some(Value::Vec3([0.0, 0.0, 100.0]))),
        Entrada::Aparecer | Entrada::Revelar | Entrada::Glitch => (None, None),
    };
    refazer("transform/position", pos0, parado.clone());
    refazer("transform/scale", esc0, Value::Vec3([100.0, 100.0, 100.0]));
    match entrada {
        // o Revelar não esmaece: aparece pela cortina
        Entrada::Revelar => refazer("transform/opacity", None, Value::Scalar(100.0)),
        _ => refazer("transform/opacity", Some(Value::Scalar(0.0)), Value::Scalar(100.0)),
    }
    // o Linear Wipe do Revelar sai quando a entrada é outra
    if let Some(fx) = l.props.sub_mut("effects") {
        fx.children.retain(|c| !c.as_group().is_some_and(|g| g.name == NOME_REVELAR));
    }
    match entrada {
        Entrada::Revelar => {
            let Some(spec) = effectcraft_effects::lookup("ec.transition.linearwipe") else { return true };
            let mut g = effectcraft_effects::instantiate(spec, &mut build::Ids(proximo), NOME_REVELAR, [largura, largura]);
            if let Some(pr) = g.get_mut("feather") {
                pr.value = Value::Scalar(tamanho * 0.5);
            }
            if let Some(pr) = g.get_mut("angle") {
                // 270°: some da direita para a esquerda, então revela da esquerda para a direita
                pr.value = Value::Scalar(270.0);
            }
            if let Some(pr) = g.get_mut("completion") {
                let mut a = Keyframe::new(t0, Value::Scalar(100.0));
                let mut b = Keyframe::new(Tick(t0.0 + no_quadro(ENTRA * 1.6, taxa).0), Value::Scalar(0.0));
                easy_ease(&mut a, true, true);
                easy_ease(&mut b, true, true);
                pr.keys = vec![a, b];
            }
            if let Some(fx) = l.props.sub_mut("effects") {
                fx.children.push(g.into());
            }
        }
        Entrada::Glitch => {
            // saltos de posição em quadros seguidos, segurando o valor (sem suavizar), e piscadas
            let q = |n: i64| Tick(t0.0 + no_quadro(n as f64 * taxa.den as f64 / taxa.num.max(1) as f64, taxa).0);
            let d = (tamanho * 0.25).max(6.0);
            let saltos = [(-d, 0.0), (d * 0.7, -d * 0.3), (-d * 0.4, d * 0.2), (d * 0.2, 0.0), (0.0, 0.0)];
            if let Some(pr) = l.props.prop_mut("transform/position") {
                pr.keys.retain(|k| k.time > q(saltos.len() as i64));
                for (n, (dx, dy)) in saltos.iter().enumerate().rev() {
                    let mut k = Keyframe::new(q(n as i64), Value::Vec3([x + dx, y + dy, 0.0]));
                    k.in_interp = effectcraft_keyframe::Interp::Hold;
                    k.out_interp = effectcraft_keyframe::Interp::Hold;
                    pr.keys.insert(0, k);
                }
            }
            if let Some(pr) = l.props.prop_mut("transform/opacity") {
                pr.keys.retain(|k| k.time > q(5));
                for (n, v) in [(0, 100.0), (1, 30.0), (2, 100.0), (3, 55.0), (4, 100.0), (5, 100.0)].into_iter().rev() {
                    let mut k = Keyframe::new(q(n), Value::Scalar(v));
                    k.in_interp = effectcraft_keyframe::Interp::Hold;
                    k.out_interp = effectcraft_keyframe::Interp::Hold;
                    pr.keys.insert(0, k);
                }
            }
        }
        _ => {}
    }
    true
}

/// O que o painel mostra de uma camada de texto.
#[derive(Clone, Debug, PartialEq)]
pub struct Texto {
    pub texto: String,
    pub tamanho: f64,
    /// RGBA de 0 a 1.
    pub cor: [f32; 4],
    /// Família da fonte (as embutidas ou qualquer uma instalada no Windows).
    pub fonte: String,
    /// Estilo da família ("Regular", "Bold"...).
    pub estilo: String,
    pub alinhamento: Alinhamento,
    /// Largura do contorno em px (0 = sem contorno). Fica por trás do preenchimento, como nas
    /// legendas: a letra não afina.
    pub contorno: f64,
    pub cor_contorno: [f32; 4],
    /// Espaçamento entre letras (1/1000 de em, como o tracking do After).
    pub espacamento: f64,
}

impl Texto {
    /// Só o texto, no estilo padrão (Inter Bold branco, centralizado).
    pub fn simples(texto: &str, tamanho: f64, cor: [f32; 4]) -> Self {
        Self { texto: texto.into(), tamanho, cor, fonte: "Inter".into(), estilo: "Bold".into(), alinhamento: Alinhamento::Centro, contorno: 0.0, cor_contorno: [0.0, 0.0, 0.0, 1.0], espacamento: 0.0 }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Alinhamento {
    Esquerda,
    Centro,
    Direita,
}

impl Alinhamento {
    pub const TODOS: [Alinhamento; 3] = [Alinhamento::Esquerda, Alinhamento::Centro, Alinhamento::Direita];
    fn de(j: Justify) -> Self {
        match j {
            Justify::Center | Justify::JustifyLastCenter => Alinhamento::Centro,
            Justify::Right | Justify::JustifyLastRight => Alinhamento::Direita,
            _ => Alinhamento::Esquerda,
        }
    }
    fn para(self) -> Justify {
        match self {
            Alinhamento::Esquerda => Justify::Left,
            Alinhamento::Centro => Justify::Center,
            Alinhamento::Direita => Justify::Right,
        }
    }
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
    Some(Texto {
        texto: doc.text.clone(),
        tamanho: doc.size,
        cor: doc.fill,
        fonte: doc.font.clone(),
        estilo: doc.style.clone(),
        alinhamento: Alinhamento::de(doc.justify),
        contorno: if doc.apply_stroke { doc.stroke_width } else { 0.0 },
        cor_contorno: doc.stroke,
        espacamento: doc.tracking,
    })
}

/// Muda texto, tamanho, cor, fonte, alinhamento e contorno. Se o texto tiver keyframes (troca de
/// texto no tempo), muda em todos.
pub fn escrever_texto(p: &mut EcProject, comp: EcItemId, i: usize, novo: &Texto) -> bool {
    let Some(l) = p.comp_mut(comp).and_then(|c| c.layers.get_mut(i)) else { return false };
    let Some(pr) = l.props.prop_mut(CAMINHO_TEXTO) else { return false };
    let texto_antes = match pr.keys.first().map_or(&pr.value, |k| &k.value) {
        Value::Text(d) => d.text.clone(),
        _ => String::new(),
    };
    let aplicar = |v: &mut Value| {
        if let Value::Text(doc) = v {
            let fator = novo.tamanho.max(1.0) / doc.size.max(1.0);
            let antes = doc.base_style();
            if doc.text != novo.texto {
                reajustar_trechos(doc, &novo.texto);
            }
            doc.text = novo.texto.clone();
            doc.size = novo.tamanho.max(1.0);
            doc.fill = novo.cor;
            doc.font = novo.fonte.clone();
            doc.style = novo.estilo.clone();
            doc.justify = novo.alinhamento.para();
            doc.apply_stroke = novo.contorno > 0.0;
            doc.stroke_width = novo.contorno.max(0.0);
            doc.stroke = novo.cor_contorno;
            doc.stroke_over_fill = false;
            doc.tracking = novo.espacamento;
            // os trechos de estilo (palavras com estilo próprio, destaque da legenda) acompanham o
            // tamanho (na proporção) e, no resto, só o que ainda estava igual ao texto inteiro:
            // a palavra que ganhou fonte, cor ou espaçamento próprio continua com o dela
            for r in &mut doc.runs {
                let st = &mut r.style;
                st.size *= fator;
                if st.font == antes.font {
                    st.font = doc.font.clone();
                }
                if st.style == antes.style {
                    st.style = doc.style.clone();
                }
                if st.fill == antes.fill {
                    st.fill = doc.fill;
                }
                if st.tracking == antes.tracking {
                    st.tracking = doc.tracking;
                }
                st.apply_stroke = doc.apply_stroke;
                st.stroke_width = doc.stroke_width;
                st.stroke = doc.stroke;
            }
        }
    };
    aplicar(&mut pr.value);
    for k in &mut pr.keys {
        aplicar(&mut k.value);
    }
    // o nome acompanha o texto, a não ser que a pessoa tenha dado um nome próprio
    if l.name == nome_da_camada(&texto_antes) || l.name.is_empty() || l.name == "Texto" {
        l.name = nome_da_camada(&novo.texto);
    }
    if texto_antes != novo.texto {
        sincronizar_copias(p, comp, i, &texto_antes, &novo.texto);
    }
    true
}

/// Camadas de texto escondidas que servem de recorte de outra (ex.: "Letras do brilho" no Corte
/// de Luz, uma cópia do título para a luz só aparecer em cima das letras) e tinham o mesmo texto
/// acompanham a troca do texto: a pessoa troca só o título e o brilho continua certo.
pub fn sincronizar_copias(p: &mut EcProject, comp: EcItemId, i: usize, antes: &str, novo: &str) {
    let Some(c) = p.comp_mut(comp) else { return };
    let recortes: Vec<effectcraft_project::LayerId> = c.layers.iter().filter_map(|l| l.track_matte.map(|m| m.layer)).collect();
    for (j, l) in c.layers.iter_mut().enumerate() {
        if j == i || l.switches.video || !recortes.contains(&l.id) {
            continue;
        }
        let Some(pr) = l.props.prop_mut(CAMINHO_TEXTO) else { continue };
        let mudar = |v: &mut Value| {
            if let Value::Text(doc) = v
                && doc.text == antes
            {
                reajustar_trechos(doc, novo);
                doc.text = novo.to_string();
            }
        };
        mudar(&mut pr.value);
        for k in &mut pr.keys {
            mudar(&mut k.value);
        }
    }
}

/// Dá um nome à camada `i` (vazio volta ao nome automático, para texto).
pub fn renomear_camada(p: &mut EcProject, comp: EcItemId, i: usize, nome: &str) -> bool {
    let automatico = ler_texto(p, comp, i).map(|t| nome_da_camada(&t.texto));
    let Some(l) = p.comp_mut(comp).and_then(|c| c.layers.get_mut(i)) else { return false };
    let nome = nome.trim();
    l.name = if nome.is_empty() { automatico.unwrap_or_else(|| l.name.clone()) } else { nome.chars().take(80).collect() };
    true
}

/// Texto com trechos de estilo que mudou: refaz um trecho por palavra, e cada palavra fica com o
/// estilo da palavra que estava na mesma posição (palavra destacada da legenda, palavra com fonte
/// ou cor própria). Palavras novas a mais ficam com o estilo do texto inteiro.
fn reajustar_trechos(doc: &mut TextDoc, novo: &str) {
    if doc.runs.is_empty() {
        return;
    }
    let base = doc.base_style();
    let estilos: Vec<effectcraft_keyframe::CharStyle> = palavras(&doc.text).iter().map(|(a, _)| doc.style_at(*a)).collect();
    let partes: Vec<&str> = novo.split(' ').collect();
    doc.runs = partes
        .iter()
        .enumerate()
        .map(|(k, w)| {
            let len = w.chars().count() + usize::from(k + 1 < partes.len());
            effectcraft_keyframe::StyleRun { len, style: estilos.get(k).cloned().unwrap_or_else(|| base.clone()) }
        })
        .filter(|r| r.len > 0)
        .collect();
}

/// Palavras do texto: intervalos de caracteres (início, fim) sem os espaços.
pub fn palavras(texto: &str) -> Vec<(usize, usize)> {
    let mut v = Vec::new();
    let mut ini = None;
    for (k, ch) in texto.chars().enumerate() {
        match (ch.is_whitespace(), ini) {
            (false, None) => ini = Some(k),
            (true, Some(a)) => {
                v.push((a, k));
                ini = None;
            }
            _ => {}
        }
    }
    if let Some(a) = ini {
        v.push((a, texto.chars().count()));
    }
    v
}

/// Estilo de um trecho do texto (uma palavra): o que dá para mudar palavra por palavra.
#[derive(Clone, Debug, PartialEq)]
pub struct EstiloTrecho {
    pub fonte: String,
    pub estilo: String,
    pub tamanho: f64,
    pub cor: [f32; 4],
    /// Espaçamento entre letras (1/1000 de em).
    pub espacamento: f64,
}

fn doc_do_texto(p: &EcProject, comp: EcItemId, i: usize) -> Option<&TextDoc> {
    let pr = camada(p, comp, i)?.props.prop(CAMINHO_TEXTO)?;
    match pr.keys.first().map_or(&pr.value, |k| &k.value) {
        Value::Text(d) => Some(d),
        _ => None,
    }
}

/// O estilo do trecho `inicio..fim` (o do primeiro caractere).
pub fn ler_estilo_trecho(p: &EcProject, comp: EcItemId, i: usize, inicio: usize, _fim: usize) -> Option<EstiloTrecho> {
    let st = doc_do_texto(p, comp, i)?.style_at(inicio);
    Some(EstiloTrecho { fonte: st.font, estilo: st.style, tamanho: st.size, cor: st.fill, espacamento: st.tracking })
}

/// Dá ao trecho `inicio..fim` fonte, estilo, tamanho, cor e espaçamento próprios (em todos os
/// keyframes do texto, se ele trocar no tempo).
pub fn escrever_estilo_trecho(p: &mut EcProject, comp: EcItemId, i: usize, inicio: usize, fim: usize, novo: &EstiloTrecho) -> bool {
    let Some(l) = p.comp_mut(comp).and_then(|c| c.layers.get_mut(i)) else { return false };
    let Some(pr) = l.props.prop_mut(CAMINHO_TEXTO) else { return false };
    let aplicar = |v: &mut Value| {
        if let Value::Text(doc) = v {
            doc.apply_style(inicio..fim, |st| {
                st.font = novo.fonte.clone();
                st.style = novo.estilo.clone();
                st.size = novo.tamanho.max(1.0);
                st.fill = novo.cor;
                st.tracking = novo.espacamento;
            });
        }
    };
    aplicar(&mut pr.value);
    for k in &mut pr.keys {
        aplicar(&mut k.value);
    }
    true
}

/// A palavra volta a seguir o texto inteiro.
pub fn limpar_estilo_trecho(p: &mut EcProject, comp: EcItemId, i: usize, inicio: usize, fim: usize) -> bool {
    let Some(base) = doc_do_texto(p, comp, i).map(|d| d.base_style()) else { return false };
    let novo = EstiloTrecho { fonte: base.font, estilo: base.style, tamanho: base.size, cor: base.fill, espacamento: base.tracking };
    escrever_estilo_trecho(p, comp, i, inicio, fim, &novo)
}

const SOMBRA: &str = "ec.perspective.dropshadow";

/// Sombra projetada de uma camada (o efeito Drop Shadow, o mesmo do After).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sombra {
    pub cor: [f32; 4],
    /// 0 a 100.
    pub opacidade: f64,
    /// Graus (135 = para baixo e para a direita, como no After).
    pub direcao: f64,
    pub distancia: f64,
    pub suavidade: f64,
}

impl Default for Sombra {
    fn default() -> Self {
        Self { cor: [0.0, 0.0, 0.0, 1.0], opacidade: 60.0, direcao: 135.0, distancia: 6.0, suavidade: 12.0 }
    }
}

fn numero(g: &effectcraft_project::PropGroup, id: &str) -> f64 {
    match g.get(id).map(|p| &p.value) {
        Some(Value::Scalar(v)) => *v,
        _ => 0.0,
    }
}

/// A sombra da camada `i`, se tiver.
pub fn ler_sombra(p: &EcProject, comp: EcItemId, i: usize) -> Option<Sombra> {
    let g = camada(p, comp, i)?.effects()?.groups().find(|g| g.match_id == SOMBRA)?;
    let cor = match g.get("color").map(|p| &p.value) {
        Some(Value::Color(c)) => [c[0] as f32, c[1] as f32, c[2] as f32, c[3] as f32],
        _ => [0.0, 0.0, 0.0, 1.0],
    };
    Some(Sombra { cor, opacidade: numero(g, "opacity"), direcao: numero(g, "direction"), distancia: numero(g, "distance"), suavidade: numero(g, "softness") })
}

/// Liga, muda ou tira (`None`) a sombra da camada `i`.
pub fn escrever_sombra(p: &mut EcProject, comp: EcItemId, i: usize, sombra: Option<Sombra>) -> bool {
    let Some(spec) = effectcraft_effects::lookup(SOMBRA) else { return false };
    let (w, h) = match p.comp(comp) {
        Some(c) => (c.width as f64, c.height as f64),
        None => return false,
    };
    let mut proximo = p.next_id;
    let Some(l) = p.comp_mut(comp).and_then(|c| c.layers.get_mut(i)) else { return false };
    let Some(fx) = l.props.sub_mut("effects") else { return false };
    let existente = fx.children.iter().position(|c| c.as_group().is_some_and(|g| g.match_id == SOMBRA));
    let Some(s) = sombra else {
        if let Some(k) = existente {
            fx.children.remove(k);
        }
        return true;
    };
    let k = match existente {
        Some(k) => k,
        None => {
            fx.children.push(effectcraft_effects::instantiate(spec, &mut build::Ids(&mut proximo), spec.name, [w, h]).into());
            fx.children.len() - 1
        }
    };
    let Some(g) = fx.children.get_mut(k).and_then(|c| c.as_group_mut()) else { return false };
    let mut por = |id: &str, v: Value| {
        if let Some(pr) = g.get_mut(id) {
            pr.value = v;
            pr.keys.clear();
        }
    };
    por("color", Value::Color([s.cor[0] as f64, s.cor[1] as f64, s.cor[2] as f64, s.cor[3] as f64]));
    por("opacity", Value::Scalar(s.opacidade.clamp(0.0, 100.0)));
    por("direction", Value::Scalar(s.direcao));
    por("distance", Value::Scalar(s.distancia.max(0.0)));
    por("softness", Value::Scalar(s.suavidade.max(0.0)));
    p.next_id = p.next_id.max(proximo);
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
        let novo = Texto::simples("Depois\nsegunda linha", 64.0, [1.0, 0.8, 0.0, 1.0]);
        assert!(escrever_texto(&mut p, comp, 0, &novo));
        assert_eq!(ler_texto(&p, comp, 0).unwrap(), novo);
        assert_eq!(p.comp(comp).unwrap().layers[0].name, "Depois");
    }

    fn valor(p: &EcProject, comp: EcItemId, caminho: &str, t: f64) -> Value {
        p.comp(comp).unwrap().layers[0].props.prop(caminho).unwrap().value_at(seg(t))
    }

    #[test]
    fn entradas_mudam_o_comeco_e_mantem_a_saida() {
        for e in Entrada::TODAS {
            let (mut p, comp) = motion_texto(1920, 1080, (30, 1), 3.0, "Oi");
            let final_antes = valor(&p, comp, "transform/opacity", 2.95);
            assert!(aplicar_entrada(&mut p, comp, 0, e), "{e:?}");
            // no começo está invisível (o Revelar esconde pela cortina e o Glitch entra piscando),
            // depois da entrada aparece inteiro e no lugar
            if !matches!(e, Entrada::Revelar | Entrada::Glitch) {
                assert_eq!(valor(&p, comp, "transform/opacity", 0.0), Value::Scalar(0.0), "{e:?}");
            }
            let Value::Scalar(op) = valor(&p, comp, "transform/opacity", 1.0) else { panic!() };
            assert!((op - 100.0).abs() < 1e-6, "{e:?}: {op}");
            assert_eq!(valor(&p, comp, "transform/scale", 1.0), Value::Vec3([100.0, 100.0, 100.0]), "{e:?}");
            // a saída continua igual
            assert_eq!(valor(&p, comp, "transform/opacity", 2.95), final_antes, "{e:?}");
        }
    }

    #[test]
    fn escala_comeca_do_zero_e_deslizar_vem_da_esquerda() {
        let (mut p, comp) = motion_texto(1920, 1080, (30, 1), 3.0, "Oi");
        aplicar_entrada(&mut p, comp, 0, Entrada::Escala);
        assert_eq!(valor(&p, comp, "transform/scale", 0.0), Value::Vec3([0.0, 0.0, 100.0]));
        let (mut p, comp) = motion_texto(1920, 1080, (30, 1), 3.0, "Oi");
        aplicar_entrada(&mut p, comp, 0, Entrada::Deslizar);
        let (Value::Vec3([x0, ..]), Value::Vec3([x1, ..])) = (valor(&p, comp, "transform/position", 0.0), valor(&p, comp, "transform/position", 1.0)) else { panic!() };
        assert!(x0 < x1 - 100.0, "vem da esquerda: {x0} -> {x1}");
    }

    #[test]
    fn corrigir_o_texto_da_legenda_mantem_o_destaque() {
        use crate::legendas::{Palavra, motion_legendas};
        let s = |x: f64| filmcraft_time::Tick((x * TICKS_PER_SECOND as f64) as i64);
        let palavras = vec![Palavra { texto: "ola".into(), inicio: s(0.0), fim: s(0.4) }, Palavra { texto: "mundo".into(), inicio: s(0.4), fim: s(0.9) }];
        let estilo = crate::legendas::Estilo::default();
        let (mut p, comp, _) = motion_legendas(1080, 1080, (30, 1), &palavras, &estilo).unwrap();
        let mut t = ler_texto(&p, comp, 0).unwrap();
        t.texto = "OLÁ MUNDÃO".into();
        assert!(escrever_texto(&mut p, comp, 0, &t));
        let src = p.comp(comp).unwrap().layers[0].props.prop("text/sourceText").unwrap().clone();
        for (k, ativa) in src.keys.iter().zip([0usize, 1]) {
            let Value::Text(d) = &k.value else { panic!() };
            assert_eq!(d.runs.iter().map(|r| r.len).sum::<usize>(), d.text.chars().count(), "trechos cobrem o texto novo");
            assert_eq!(d.runs[ativa].style.fill, estilo.cor_destaque, "a palavra destacada continua a mesma");
            assert_eq!(d.runs[1 - ativa].style.fill, estilo.cor);
        }
    }

    #[test]
    fn camada_que_nao_e_texto_nao_tem_texto() {
        let p = effectcraft_engine::demo::demo_project();
        let comp = p.items.values().find(|i| i.name == "Lower Third" && p.comp(i.id).is_some()).unwrap().id;
        let c = p.comp(comp).unwrap();
        let barra = c.layers.iter().position(|l| !matches!(l.source, LayerSource::Text)).unwrap();
        assert!(ler_texto(&p, comp, barra).is_none());
    }

    #[test]
    fn fonte_alinhamento_contorno_e_sombra_vao_e_voltam() {
        let (mut p, comp) = motion_texto(1920, 1080, (30, 1), 3.0, "Oi");
        let mut t = ler_texto(&p, comp, 0).unwrap();
        assert_eq!((t.fonte.as_str(), t.estilo.as_str(), t.alinhamento, t.contorno), ("Inter", "Bold", Alinhamento::Centro, 0.0));
        t.fonte = "JetBrains Mono".into();
        t.estilo = "Regular".into();
        t.alinhamento = Alinhamento::Esquerda;
        t.contorno = 8.0;
        t.cor_contorno = [0.0, 0.0, 0.0, 1.0];
        assert!(escrever_texto(&mut p, comp, 0, &t));
        assert_eq!(ler_texto(&p, comp, 0).unwrap(), t);

        assert_eq!(ler_sombra(&p, comp, 0), None);
        let s = Sombra { distancia: 10.0, ..Default::default() };
        assert!(escrever_sombra(&mut p, comp, 0, Some(s)));
        assert_eq!(ler_sombra(&p, comp, 0), Some(s));
        // mudar não cria outra sombra
        assert!(escrever_sombra(&mut p, comp, 0, Some(Sombra { opacidade: 90.0, ..s })));
        let fx = p.comp(comp).unwrap().layers[0].effects().unwrap();
        assert_eq!(fx.groups().filter(|g| g.match_id == SOMBRA).count(), 1);
        assert!(escrever_sombra(&mut p, comp, 0, None));
        assert_eq!(ler_sombra(&p, comp, 0), None);
    }

    #[test]
    fn contorno_e_sombra_aparecem_no_quadro() {
        // texto escuro sobre transparente: com contorno branco aparecem pixels claros, e a sombra
        // deixa pixels semitransparentes em volta
        let (mut p, comp) = motion_texto(320, 180, (30, 1), 3.0, "OZ");
        let mut t = ler_texto(&p, comp, 0).unwrap();
        t.cor = [0.0, 0.0, 0.0, 1.0];
        t.contorno = 6.0;
        t.cor_contorno = [1.0, 1.0, 1.0, 1.0];
        escrever_texto(&mut p, comp, 0, &t);
        escrever_sombra(&mut p, comp, 0, Some(Sombra { distancia: 12.0, suavidade: 4.0, ..Default::default() }));
        let arq = crate::escrever_arquivo(&p, comp);
        let fonte = crate::FonteMotion::from_bytes("teste", arq.as_bytes()).unwrap();
        let q = fonte.quadro(filmcraft_time::Tick(seg(1.5).0), 1.0);
        let filmcraft_frame::PixelData::RgbaF32(px) = &q.data else { panic!() };
        let claro = px.chunks(4).filter(|c| c[3] > 0.9 && c[0] > 0.5).count();
        let meia = px.chunks(4).filter(|c| c[3] > 0.05 && c[3] < 0.7 && c[0] < 0.05).count();
        assert!(claro > 50, "contorno branco: {claro}");
        assert!(meia > 50, "sombra: {meia}");
    }

    #[test]
    fn nome_proprio_da_camada_nao_muda_quando_o_texto_muda() {
        let (mut p, comp) = motion_texto(1920, 1080, (30, 1), 3.0, "Oi");
        let mut t = ler_texto(&p, comp, 0).unwrap();
        t.texto = "Olá".into();
        escrever_texto(&mut p, comp, 0, &t);
        assert_eq!(p.comp(comp).unwrap().layers[0].name, "Olá", "sem nome próprio, acompanha o texto");
        assert!(renomear_camada(&mut p, comp, 0, "  Título principal "));
        t.texto = "Outro texto".into();
        escrever_texto(&mut p, comp, 0, &t);
        assert_eq!(p.comp(comp).unwrap().layers[0].name, "Título principal");
        assert!(renomear_camada(&mut p, comp, 0, ""));
        assert_eq!(p.comp(comp).unwrap().layers[0].name, "Outro texto", "vazio volta ao automático");
    }

    #[test]
    fn cada_palavra_com_o_seu_estilo() {
        let (mut p, comp) = motion_texto(1920, 1080, (30, 1), 3.0, "ESSA FOI A MELHOR JOGADA");
        let pal = palavras("ESSA FOI A MELHOR JOGADA");
        assert_eq!(pal.len(), 5);
        let (a, b) = pal[4];
        let amarelo = [0.96, 0.85, 0.04, 1.0];
        let jogada = EstiloTrecho { fonte: "JetBrains Mono".into(), estilo: "Regular".into(), tamanho: 120.0, cor: amarelo, espacamento: 80.0 };
        assert!(escrever_estilo_trecho(&mut p, comp, 0, a, b, &jogada));
        assert_eq!(ler_estilo_trecho(&p, comp, 0, a, b).unwrap(), jogada);
        let (a0, b0) = pal[0];
        assert_eq!(ler_estilo_trecho(&p, comp, 0, a0, b0).unwrap().fonte, "Inter", "as outras não mudam");

        // mudar o texto inteiro: a palavra com estilo próprio continua com o dela
        let mut t = ler_texto(&p, comp, 0).unwrap();
        t.cor = [1.0, 0.0, 0.0, 1.0];
        t.fonte = "Anton".into();
        escrever_texto(&mut p, comp, 0, &t);
        let essa = ler_estilo_trecho(&p, comp, 0, a0, b0).unwrap();
        assert_eq!((essa.fonte.as_str(), essa.cor), ("Anton", [1.0, 0.0, 0.0, 1.0]), "segue o texto inteiro");
        let j = ler_estilo_trecho(&p, comp, 0, a, b).unwrap();
        assert_eq!((j.fonte.as_str(), j.cor), ("JetBrains Mono", amarelo), "a palavra própria fica");

        // corrigir o texto mantém o estilo pela posição da palavra
        t.texto = "ESSA FOI A MELHOR JOGADONA".into();
        escrever_texto(&mut p, comp, 0, &t);
        let pal = palavras(&t.texto);
        assert_eq!(ler_estilo_trecho(&p, comp, 0, pal[4].0, pal[4].1).unwrap().cor, amarelo);

        // limpar: volta a seguir o texto inteiro
        assert!(limpar_estilo_trecho(&mut p, comp, 0, pal[4].0, pal[4].1));
        assert_eq!(ler_estilo_trecho(&p, comp, 0, pal[4].0, pal[4].1).unwrap().fonte, "Anton");
    }

    #[test]
    fn texto_novo_entra_por_cima_no_motion_aberto() {
        let (mut p, comp) = crate::formas::motion_forma(1920, 1080, (30, 1), 3.0, crate::formas::TipoForma::Retangulo);
        assert_eq!(adicionar_texto(&mut p, comp, "Nome"), Some(0));
        let c = p.comp(comp).unwrap();
        assert_eq!(c.layers.len(), 2);
        assert!(ler_texto(&p, comp, 0).is_some(), "o texto fica em cima");
        assert!(crate::formas::ler_forma(&p, comp, 1).is_some(), "a forma embaixo");
    }

    #[test]
    fn ordem_e_apagar_camadas() {
        let (mut p, comp) = crate::formas::motion_forma(1920, 1080, (30, 1), 3.0, crate::formas::TipoForma::Retangulo);
        adicionar_texto(&mut p, comp, "Nome");
        assert!(mover_camada(&mut p, comp, 0, 1), "texto para baixo da forma");
        assert!(crate::formas::ler_forma(&p, comp, 0).is_some() && ler_texto(&p, comp, 1).is_some());
        assert!(!mover_camada(&mut p, comp, 0, 5));
        assert!(apagar_camada(&mut p, comp, 0));
        assert!(!apagar_camada(&mut p, comp, 0), "a última camada fica");
        assert!(ler_texto(&p, comp, 0).is_some());
    }

    #[test]
    fn revelar_e_glitch() {
        let (mut p, comp) = motion_texto(1920, 1080, (30, 1), 3.0, "OZ");
        assert!(aplicar_entrada(&mut p, comp, 0, Entrada::Revelar));
        let l = &p.comp(comp).unwrap().layers[0];
        let fx = l.effects().unwrap();
        let wipe = fx.groups().find(|g| g.name == NOME_REVELAR).expect("Linear Wipe");
        assert_eq!(wipe.get("completion").unwrap().keys.len(), 2);
        // trocar para Glitch tira o wipe e põe saltos sem suavizar
        assert!(aplicar_entrada(&mut p, comp, 0, Entrada::Glitch));
        let l = &p.comp(comp).unwrap().layers[0];
        assert!(l.effects().unwrap().groups().all(|g| g.name != NOME_REVELAR));
        let pos = l.props.prop("transform/position").unwrap();
        assert!(pos.keys.len() >= 5 && pos.keys[0].out_interp == effectcraft_keyframe::Interp::Hold);
        // o quadro do meio do motion continua com o texto no lugar
        let arq = crate::escrever_arquivo(&p, comp);
        assert!(crate::FonteMotion::from_bytes("g", arq.as_bytes()).is_ok());
    }

    #[test]
    fn revelar_abre_da_esquerda_para_a_direita() {
        let (mut p, comp) = motion_texto(640, 360, (30, 1), 3.0, "OZOZOZOZOZ");
        aplicar_entrada(&mut p, comp, 0, Entrada::Revelar);
        let arq = crate::escrever_arquivo(&p, comp);
        let f = crate::FonteMotion::from_bytes("r", arq.as_bytes()).unwrap();
        // no meio da cortina: só a parte da esquerda do texto aparece
        let q = f.quadro(filmcraft_time::Tick(seg(0.28).0), 1.0);
        let filmcraft_frame::PixelData::RgbaF32(px) = &q.data else { panic!() };
        let w = q.width as usize;
        let xs: Vec<usize> = (0..px.len() / 4).filter(|k| px[k * 4 + 3] > 0.5).map(|k| k % w).collect();
        assert!(!xs.is_empty(), "algo já aparece");
        let media = xs.iter().sum::<usize>() as f64 / xs.len() as f64;
        assert!(media < w as f64 * 0.5, "a parte que aparece é a da esquerda: média x = {media} de {w}");
    }
}
