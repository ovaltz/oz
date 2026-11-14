//! Estilos de texto do After/Illustrator: Tudo em maiúsculas (All Caps), Versalete (Small Caps),
//! Itálico, Sobrescrito, Subscrito, Sublinhado e Tachado. Valem para o texto inteiro ou para uma
//! palavra.
//!
//! - **Maiúsculas, versalete, sobrescrito e subscrito** são do próprio motor (o `TextDoc` do
//!   EffectCraft tem `all_caps`, `small_caps` e `baseline`): o texto **não é reescrito**, só
//!   desenhado assim.
//! - **Itálico**: se a família da fonte tem o estilo itálico (Italic, Bold Italic, Oblique…), ele é
//!   usado; senão o motor inclina as letras (`faux_italic`, o "falso itálico" do After).
//! - **Sublinhado e tachado**: o motor do EffectCraft (versão usada) não desenha nenhum dos dois
//!   (o layout calcula o sublinhado, mas o `TextDoc` não guarda a opção e o render não pinta). Então
//!   cada texto com sublinhado/tachado ganha uma **camada de forma fina amarrada a ele**
//!   ("Sublinhado · Nome"): filha do texto (segue posição, escala e rotação), travada, com a mesma
//!   opacidade, entrada e saída e a cor de cada palavra. Ela é refeita a cada mudança no motion
//!   ([`refazer_decoracoes`]), então acompanha troca de texto, fonte, tamanho e cor. Limite: não
//!   acompanha a animação letra por letra (animadores de texto).

use effectcraft_keyframe::{BaselineOption, TextDoc, Value};
use effectcraft_project::{ItemId as EcItemId, Layer, LayerId, LayerSource, Project as EcProject, build, build::Ids};

use crate::criar::palavras;

const CAMINHO_TEXTO: &str = "text/sourceText";
/// Marca (no comentário da camada) das camadas de sublinhado/tachado.
const MARCA: &str = "oz-deco";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Posicao {
    #[default]
    Normal,
    Sobrescrito,
    Subscrito,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EstilosTexto {
    pub maiusculas: bool,
    pub versalete: bool,
    pub italico: bool,
    pub sublinhado: bool,
    pub tachado: bool,
    pub posicao: Posicao,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Deco {
    Sub,
    Tachado,
}

impl Deco {
    fn chave(self) -> &'static str {
        match self {
            Deco::Sub => "sub",
            Deco::Tachado => "tachado",
        }
    }
    fn nome(self) -> &'static str {
        match self {
            Deco::Sub => "Sublinhado",
            Deco::Tachado => "Tachado",
        }
    }
}

/// Quais palavras a decoração cobre: todas (texto inteiro) ou algumas (índices de palavra).
#[derive(Clone, Debug, PartialEq)]
enum Alcance {
    Tudo,
    Palavras(Vec<usize>),
}

fn ler_marca(l: &Layer) -> Option<(Deco, LayerId, Alcance)> {
    let mut partes = l.comment.split(':');
    if partes.next()? != MARCA {
        return None;
    }
    let deco = match partes.next()? {
        "sub" => Deco::Sub,
        "tachado" => Deco::Tachado,
        _ => return None,
    };
    let id = LayerId(partes.next()?.parse().ok()?);
    let alc = match partes.next()? {
        "*" => Alcance::Tudo,
        s => Alcance::Palavras(s.split(',').filter_map(|x| x.parse().ok()).collect()),
    };
    Some((deco, id, alc))
}

fn escrever_marca(deco: Deco, id: LayerId, alc: &Alcance) -> String {
    let a = match alc {
        Alcance::Tudo => "*".to_string(),
        Alcance::Palavras(v) => v.iter().map(|k| k.to_string()).collect::<Vec<_>>().join(","),
    };
    format!("{MARCA}:{}:{}:{a}", deco.chave(), id.0)
}

/// A camada `i` é uma decoração (sublinhado/tachado) feita por este módulo.
pub fn eh_decoracao(p: &EcProject, comp: EcItemId, i: usize) -> bool {
    p.comp(comp).and_then(|c| c.layers.get(i)).is_some_and(|l| ler_marca(l).is_some())
}

fn doc(l: &Layer) -> Option<&TextDoc> {
    let pr = l.props.prop(CAMINHO_TEXTO)?;
    match pr.keys.first().map_or(&pr.value, |k| &k.value) {
        Value::Text(d) => Some(d),
        _ => None,
    }
}

fn tem_italico(estilo: &str) -> bool {
    let e = estilo.to_lowercase();
    e.contains("italic") || e.contains("oblique") || e.contains("itálico")
}

/// Índice da palavra que começa no caractere `inicio`.
fn palavra_em(texto: &str, inicio: usize) -> Option<usize> {
    palavras(texto).iter().position(|(a, b)| *a <= inicio && inicio < *b)
}

fn alcance_de(c: &effectcraft_project::Comp, deco: Deco, id: LayerId) -> Option<Alcance> {
    c.layers.iter().filter_map(ler_marca).find(|(d, t, _)| *d == deco && *t == id).map(|(_, _, a)| a)
}

/// Os estilos do texto inteiro (`trecho` = None) ou do trecho `inicio..fim` (uma palavra).
pub fn ler(p: &EcProject, comp: EcItemId, i: usize, trecho: Option<(usize, usize)>) -> Option<EstilosTexto> {
    let c = p.comp(comp)?;
    let l = c.layers.get(i)?;
    if !matches!(l.source, LayerSource::Text) {
        return None;
    }
    let d = doc(l)?;
    let st = match trecho {
        Some((a, _)) => d.style_at(a),
        None => d.base_style(),
    };
    let coberto = |deco: Deco| match (alcance_de(c, deco, l.id), trecho) {
        (Some(Alcance::Tudo), _) => true,
        (Some(Alcance::Palavras(v)), Some((a, _))) => palavra_em(&d.text, a).is_some_and(|k| v.contains(&k)),
        _ => false,
    };
    Some(EstilosTexto {
        maiusculas: st.all_caps,
        versalete: st.small_caps,
        italico: st.faux_italic || tem_italico(&st.style),
        sublinhado: coberto(Deco::Sub),
        tachado: coberto(Deco::Tachado),
        posicao: match st.baseline {
            BaselineOption::Normal => Posicao::Normal,
            BaselineOption::Superscript => Posicao::Sobrescrito,
            BaselineOption::Subscript => Posicao::Subscrito,
        },
    })
}

/// O estilo itálico (ou sem itálico) da família que combina com `estilo` (mesmo peso), se existir
/// em `estilos_da_familia`.
pub fn estilo_italico(estilo: &str, italico: bool, estilos_da_familia: &[String]) -> Option<String> {
    let achar = |nome: &str| estilos_da_familia.iter().find(|e| e.eq_ignore_ascii_case(nome)).cloned();
    if italico {
        if tem_italico(estilo) {
            return Some(estilo.to_string());
        }
        let peso = estilo.trim();
        let candidatos: Vec<String> = if peso.is_empty() || peso.eq_ignore_ascii_case("regular") || peso.eq_ignore_ascii_case("normal") {
            vec!["Italic".into(), "Oblique".into(), "Regular Italic".into()]
        } else {
            vec![format!("{peso} Italic"), format!("{peso} Oblique"), format!("{peso}Italic")]
        };
        candidatos.iter().find_map(|n| achar(n))
    } else {
        if !tem_italico(estilo) {
            return Some(estilo.to_string());
        }
        let sem: String = estilo.split_whitespace().filter(|w| !tem_italico(w)).collect::<Vec<_>>().join(" ");
        let sem = sem.replace("Italic", "").replace("Oblique", "").trim().to_string();
        if sem.is_empty() { achar("Regular").or_else(|| achar("Normal")).or(Some("Regular".into())) } else { achar(&sem).or(Some(sem)) }
    }
}

/// Grava os estilos no texto inteiro ou no trecho. `estilos_da_familia`: estilos que a família da
/// fonte tem (para usar o itálico de verdade; vazio = sempre inclinar).
pub fn escrever(p: &mut EcProject, comp: EcItemId, i: usize, trecho: Option<(usize, usize)>, novo: &EstilosTexto, estilos_da_familia: &[String]) -> bool {
    let Some(atual) = ler(p, comp, i, trecho) else { return false };
    if &atual == novo {
        return false;
    }
    let Some(c) = p.comp_mut(comp) else { return false };
    let Some(l) = c.layers.get_mut(i) else { return false };
    let id = l.id;
    let texto = doc(l).map(|d| d.text.clone()).unwrap_or_default();
    let Some(pr) = l.props.prop_mut(CAMINHO_TEXTO) else { return false };
    let base = novo.posicao;
    let muda_italico = atual.italico != novo.italico;
    let aplicar = |v: &mut Value| {
        let Value::Text(d) = v else { return };
        let mudar = |st: &mut effectcraft_keyframe::CharStyle| {
            st.all_caps = novo.maiusculas;
            st.small_caps = novo.versalete;
            st.baseline = match base {
                Posicao::Normal => BaselineOption::Normal,
                Posicao::Sobrescrito => BaselineOption::Superscript,
                Posicao::Subscrito => BaselineOption::Subscript,
            };
            if muda_italico {
                match estilo_italico(&st.style, novo.italico, estilos_da_familia) {
                    Some(e) if tem_italico(&e) == novo.italico => {
                        st.style = e;
                        st.faux_italic = false;
                    }
                    Some(e) => {
                        st.style = e;
                        st.faux_italic = novo.italico;
                    }
                    None => st.faux_italic = novo.italico,
                }
            }
        };
        match trecho {
            Some((a, b)) => d.apply_style(a..b, mudar),
            None => {
                let mut s = d.base_style();
                mudar(&mut s);
                d.all_caps = s.all_caps;
                d.small_caps = s.small_caps;
                d.baseline = s.baseline;
                d.style = s.style.clone();
                d.faux_italic = s.faux_italic;
                if !d.runs.is_empty() {
                    d.apply_style_all(mudar);
                }
            }
        }
    };
    aplicar(&mut pr.value);
    for k in &mut pr.keys {
        aplicar(&mut k.value);
    }
    let pal = palavras(&texto).len();
    let palavra = trecho.and_then(|(a, _)| palavra_em(&texto, a));
    for (deco, ligar, antes) in [(Deco::Sub, novo.sublinhado, atual.sublinhado), (Deco::Tachado, novo.tachado, atual.tachado)] {
        if ligar != antes {
            mudar_alcance(p, comp, i, id, deco, palavra, ligar, pal);
        }
    }
    refazer_decoracoes(p, comp);
    true
}

/// Liga/desliga a decoração no texto inteiro (`palavra` = None) ou numa palavra.
fn mudar_alcance(p: &mut EcProject, comp: EcItemId, i: usize, id: LayerId, deco: Deco, palavra: Option<usize>, ligar: bool, n_palavras: usize) {
    let Some(c) = p.comp(comp) else { return };
    let atual = alcance_de(c, deco, id);
    let novo = match (atual, palavra, ligar) {
        (_, None, true) => Some(Alcance::Tudo),
        (_, None, false) => None,
        (Some(Alcance::Tudo), Some(_), true) => Some(Alcance::Tudo),
        (Some(Alcance::Tudo), Some(k), false) => Some(Alcance::Palavras((0..n_palavras).filter(|x| *x != k).collect())),
        (Some(Alcance::Palavras(mut v)), Some(k), true) => {
            if !v.contains(&k) {
                v.push(k);
                v.sort_unstable();
            }
            Some(if v.len() >= n_palavras { Alcance::Tudo } else { Alcance::Palavras(v) })
        }
        (Some(Alcance::Palavras(v)), Some(k), false) => Some(Alcance::Palavras(v.into_iter().filter(|x| *x != k).collect())),
        (None, Some(k), true) => Some(Alcance::Palavras(vec![k])),
        (None, Some(_), false) => None,
    };
    let novo = novo.filter(|a| !matches!(a, Alcance::Palavras(v) if v.is_empty()));
    let Some(c) = p.comp_mut(comp) else { return };
    let existente = c.layers.iter().position(|l| ler_marca(l).is_some_and(|(d, t, _)| d == deco && t == id));
    match (existente, novo) {
        (Some(k), None) => {
            c.layers.remove(k);
        }
        (Some(k), Some(a)) => c.layers[k].comment = escrever_marca(deco, id, &a),
        (None, Some(a)) => {
            let cc = c.clone();
            let nome = format!("{} · {}", deco.nome(), cc.layers[i].name);
            let mut l = build::layer(p, &cc, &nome, LayerSource::Shape, (cc.width, cc.height), None);
            l.comment = escrever_marca(deco, id, &a);
            l.parent = Some(id);
            l.switches.locked = true;
            // logo abaixo do texto: o índice do texto (o escolhido no painel) não muda
            if let Some(c) = p.comp_mut(comp) {
                c.layers.insert((i + 1).min(c.layers.len()), l);
            }
        }
        (None, None) => {}
    }
}

/// Retângulos (layer space do texto) de uma decoração: [x0, y0, x1, y1] e a cor.
fn retangulos(p: &EcProject, comp: EcItemId, texto: &Layer, deco: Deco, alc: &Alcance) -> Vec<([f64; 4], [f32; 4])> {
    let Some(c) = p.comp(comp) else { return Vec::new() };
    let ctx = effectcraft_render::EvalCtx::new(p, comp, c, texto.in_point);
    let Some(geom) = effectcraft_render::text::text_geom(&ctx, texto) else { return Vec::new() };
    let pal = palavras(&geom.doc.text);
    let palavra_de = |ci: usize| pal.iter().position(|(a, b)| *a <= ci && ci < *b);
    let quer = |ci: usize| match alc {
        Alcance::Tudo => true,
        Alcance::Palavras(v) => palavra_de(ci).is_some_and(|k| v.contains(&k)),
    };
    // um segmento por linha e por trecho contínuo de palavras escolhidas
    struct Seg {
        x0: f64,
        x1: f64,
        base: f64,
        tam: f64,
        cor: [f32; 4],
        palavra: Option<usize>,
    }
    let mut segs: Vec<Seg> = Vec::new();
    for g in &geom.glyphs {
        if !quer(g.char_index) {
            continue;
        }
        let Some(r) = effectcraft_path::bounds(&[g.path()]) else { continue };
        let st = geom.doc.style_at(g.char_index);
        // linha de base sem sobrescrito/subscrito: o traço fica na linha do texto
        let base = g.rest[1];
        let tam = st.size;
        let k = palavra_de(g.char_index);
        let mesma_linha = |s: &Seg| (s.base - base).abs() < tam * 0.6 && r.x0 >= s.x0 - tam * 0.1;
        let contiguo = |s: &Seg| matches!(alc, Alcance::Tudo) || s.palavra == k || k.is_some_and(|k| s.palavra.is_some_and(|w| w + 1 == k));
        match segs.last_mut() {
            Some(s) if mesma_linha(s) && contiguo(s) => {
                s.x1 = s.x1.max(r.x1);
                s.x0 = s.x0.min(r.x0);
                s.palavra = k;
            }
            _ => segs.push(Seg { x0: r.x0, x1: r.x1, base, tam, cor: st.fill, palavra: k }),
        }
    }
    segs.into_iter()
        .map(|s| {
            let esp = (s.tam * 0.065).max(1.0);
            let y = match deco {
                Deco::Sub => s.base + s.tam * 0.12,
                Deco::Tachado => s.base - s.tam * 0.3,
            };
            ([s.x0, y - esp / 2.0, s.x1, y + esp / 2.0], s.cor)
        })
        .collect()
}

/// Refaz todas as camadas de sublinhado/tachado do motion: posição e tamanho dos traços, cor,
/// opacidade, entrada e saída iguais às do texto. Decorações cujo texto sumiu saem. Devolve se
/// algo mudou.
pub fn refazer_decoracoes(p: &mut EcProject, comp: EcItemId) -> bool {
    let Some(c) = p.comp(comp) else { return false };
    let decos: Vec<(usize, Deco, LayerId, Alcance)> = c.layers.iter().enumerate().filter_map(|(k, l)| ler_marca(l).map(|(d, t, a)| (k, d, t, a))).collect();
    if decos.is_empty() {
        return false;
    }
    let mut mudou = false;
    let mut apagar = Vec::new();
    for (k, deco, id, alc) in decos {
        let Some(c) = p.comp(comp) else { return mudou };
        let Some(texto) = c.layers.iter().find(|l| l.id == id && matches!(l.source, LayerSource::Text)).cloned() else {
            apagar.push(k);
            continue;
        };
        let rets = retangulos(p, comp, &texto, deco, &alc);
        let mut next = p.next_id;
        let mut grupos = Vec::new();
        {
            let mut ids = Ids(&mut next);
            for ([x0, y0, x1, y1], cor) in &rets {
                let r = build::shape_rect(&mut ids, [x1 - x0, y1 - y0], [(x0 + x1) / 2.0, (y0 + y1) / 2.0], 0.0);
                let f = build::shape_fill(&mut ids, [cor[0] as f64, cor[1] as f64, cor[2] as f64, cor[3] as f64]);
                grupos.push(build::shape_group(&mut ids, deco.nome(), vec![r, f]));
            }
        }
        p.next_id = p.next_id.max(next);
        let Some(c) = p.comp_mut(comp) else { return mudou };
        let Some(l) = c.layers.get_mut(k) else { continue };
        if let Some(cont) = l.props.sub_mut("contents") {
            cont.children = grupos.into_iter().map(Into::into).collect();
        }
        // filha do texto, no espaço dele: âncora, posição e transformações neutras
        l.parent = Some(id);
        for (cam, v) in [("transform/anchor", Value::Vec3([0.0; 3])), ("transform/position", Value::Vec3([0.0; 3])), ("transform/scale", Value::Vec3([100.0, 100.0, 100.0])), ("transform/rotation", Value::Scalar(0.0))] {
            if let Some(pr) = l.props.prop_mut(cam) {
                pr.keys.clear();
                pr.value = match (&pr.value, v) {
                    (Value::Vec2(_), Value::Vec3([x, y, _])) => Value::Vec2([x, y]),
                    (_, v) => v,
                };
            }
        }
        if let (Some(op), Some(pr)) = (texto.props.prop("transform/opacity").cloned(), l.props.prop_mut("transform/opacity")) {
            *pr = op;
        }
        l.in_point = texto.in_point;
        l.out_point = texto.out_point;
        l.start_time = texto.start_time;
        l.switches.video = texto.switches.video;
        mudou = true;
    }
    if let Some(c) = p.comp_mut(comp) {
        for k in apagar.into_iter().rev() {
            c.layers.remove(k);
            mudou = true;
        }
    }
    mudou
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::criar::motion_texto;
    use effectcraft_time::{TICKS_PER_SECOND, Tick};

    fn quadro(p: &EcProject, comp: EcItemId) -> effectcraft_render::Image {
        effectcraft_render::render_frame(p, comp, Tick(TICKS_PER_SECOND), 1.0)
    }

    /// Pixels "acesos" (alfa > 0,5) do quadro.
    fn acesos(img: &effectcraft_render::Image) -> usize {
        img.data.iter().filter(|px| px[3] > 0.5).count()
    }

    /// Caixa dos pixels acesos: (x0, y0, x1, y1).
    fn caixa(img: &effectcraft_render::Image) -> (u32, u32, u32, u32) {
        let mut c = (u32::MAX, u32::MAX, 0, 0);
        for y in 0..img.height {
            for x in 0..img.width {
                if img.get(x as i64, y as i64)[3] > 0.5 {
                    c = (c.0.min(x), c.1.min(y), c.2.max(x), c.3.max(y));
                }
            }
        }
        c
    }

    #[test]
    fn maiusculas_e_versalete_mudam_o_desenho_sem_reescrever_o_texto() {
        let (mut p, comp) = motion_texto(480, 200, (30, 1), 2.0, "uma casa");
        let a = quadro(&p, comp);
        let mut e = ler(&p, comp, 0, None).unwrap();
        e.maiusculas = true;
        assert!(escrever(&mut p, comp, 0, None, &e, &[]));
        assert_eq!(crate::criar::ler_texto(&p, comp, 0).unwrap().texto, "uma casa", "o texto não é reescrito");
        let b = quadro(&p, comp);
        assert!(caixa(&b).1 < caixa(&a).1, "maiúsculas são mais altas: {:?} x {:?}", caixa(&b), caixa(&a));
        e.maiusculas = false;
        e.versalete = true;
        escrever(&mut p, comp, 0, None, &e, &[]);
        assert!(ler(&p, comp, 0, None).unwrap().versalete);
        let c = quadro(&p, comp);
        assert_ne!(acesos(&c), acesos(&a), "versalete muda o desenho");
    }

    #[test]
    fn italico_usa_o_estilo_da_familia_ou_inclina() {
        let (mut p, comp) = motion_texto(480, 200, (30, 1), 2.0, "Ital");
        let a = quadro(&p, comp);
        let mut e = ler(&p, comp, 0, None).unwrap();
        e.italico = true;
        // sem lista de estilos: falso itálico (inclinado)
        escrever(&mut p, comp, 0, None, &e, &[]);
        let d = doc(&p.comp(comp).unwrap().layers[0]).unwrap().clone();
        assert!(d.faux_italic);
        assert!(ler(&p, comp, 0, None).unwrap().italico);
        assert_ne!(caixa(&quadro(&p, comp)), caixa(&a), "inclinado muda o desenho");
        e.italico = false;
        escrever(&mut p, comp, 0, None, &e, &[]);
        assert!(!doc(&p.comp(comp).unwrap().layers[0]).unwrap().faux_italic);
        // com a família tendo "Bold Italic": usa o estilo de verdade
        assert_eq!(estilo_italico("Bold", true, &["Bold".into(), "Bold Italic".into()]), Some("Bold Italic".into()));
        assert_eq!(estilo_italico("Regular", true, &["Regular".into(), "Italic".into()]), Some("Italic".into()));
        assert_eq!(estilo_italico("Bold Italic", false, &["Bold".into(), "Bold Italic".into()]), Some("Bold".into()));
        assert_eq!(estilo_italico("Bold", true, &["Bold".into()]), None);
    }

    #[test]
    fn sobrescrito_e_subscrito_sobem_e_descem() {
        let (mut p, comp) = motion_texto(480, 200, (30, 1), 2.0, "x2");
        let a = caixa(&quadro(&p, comp));
        let mut e = ler(&p, comp, 0, None).unwrap();
        e.posicao = Posicao::Sobrescrito;
        escrever(&mut p, comp, 0, None, &e, &[]);
        let s = caixa(&quadro(&p, comp));
        e.posicao = Posicao::Subscrito;
        escrever(&mut p, comp, 0, None, &e, &[]);
        let b = caixa(&quadro(&p, comp));
        assert!(s.3 < b.3, "sobrescrito fica mais alto que subscrito: {s:?} x {b:?} (normal {a:?})");
        assert_eq!(ler(&p, comp, 0, None).unwrap().posicao, Posicao::Subscrito);
    }

    #[test]
    fn sublinhado_e_tachado_desenham_um_traco_que_segue_o_texto() {
        let (mut p, comp) = motion_texto(480, 200, (30, 1), 2.0, "Oi casa");
        let a = quadro(&p, comp);
        let mut e = ler(&p, comp, 0, None).unwrap();
        e.sublinhado = true;
        assert!(escrever(&mut p, comp, 0, None, &e, &[]));
        let c = p.comp(comp).unwrap();
        assert_eq!(c.layers.len(), 2, "uma camada de traço");
        assert!(matches!(c.layers[0].source, LayerSource::Text), "o texto continua no índice 0");
        assert!(ler(&p, comp, 0, None).unwrap().sublinhado);
        let b = quadro(&p, comp);
        assert!(acesos(&b) > acesos(&a), "o traço aparece");
        let (ca, cb) = (caixa(&a), caixa(&b));
        assert!(cb.3 > ca.3, "o traço fica abaixo das letras: {cb:?} x {ca:?}");
        assert!(cb.0 + 3 >= ca.0 && cb.2 <= ca.2 + 3, "da largura do texto: {cb:?} x {ca:?}");
        // mover o texto leva o traço junto
        let pos = |p: &mut EcProject, x: f64| {
            let pr = p.comp_mut(comp).unwrap().layers[0].props.prop_mut("transform/position").unwrap();
            pr.keys.clear();
            pr.value = Value::Vec3([x, 100.0, 0.0]);
        };
        pos(&mut p, 140.0);
        let m = caixa(&quadro(&p, comp));
        pos(&mut p, 340.0);
        let n = caixa(&quadro(&p, comp));
        assert_eq!(n.0 - m.0, 200, "traço e texto andam juntos: {m:?} {n:?}");
        // trocar o texto refaz o traço
        let mut t = crate::criar::ler_texto(&p, comp, 0).unwrap();
        t.texto = "Oi casa bonita demais".into();
        crate::criar::escrever_texto(&mut p, comp, 0, &t);
        refazer_decoracoes(&mut p, comp);
        assert!(caixa(&quadro(&p, comp)).2 > n.2, "o traço cresce com o texto");
        // tachado: no meio das letras
        e.tachado = true;
        escrever(&mut p, comp, 0, None, &e, &[]);
        assert_eq!(p.comp(comp).unwrap().layers.len(), 3);
        // desligar tira as camadas
        e.sublinhado = false;
        e.tachado = false;
        escrever(&mut p, comp, 0, None, &e, &[]);
        assert_eq!(p.comp(comp).unwrap().layers.len(), 1);
    }

    #[test]
    fn estilos_por_palavra() {
        let (mut p, comp) = motion_texto(640, 200, (30, 1), 2.0, "uma palavra so");
        let pal = palavras("uma palavra so");
        let (a, b) = pal[1];
        let mut e = ler(&p, comp, 0, Some((a, b))).unwrap();
        e.maiusculas = true;
        e.sublinhado = true;
        e.italico = true;
        escrever(&mut p, comp, 0, Some((a, b)), &e, &[]);
        assert!(ler(&p, comp, 0, Some((a, b))).unwrap().maiusculas);
        assert!(ler(&p, comp, 0, Some((a, b))).unwrap().sublinhado);
        assert!(ler(&p, comp, 0, Some((a, b))).unwrap().italico);
        let outra = ler(&p, comp, 0, Some(pal[0])).unwrap();
        assert!(!outra.maiusculas && !outra.sublinhado && !outra.italico, "as outras palavras não mudam");
        assert!(!ler(&p, comp, 0, None).unwrap().sublinhado);
        // o traço cobre só a palavra do meio
        let c = p.comp(comp).unwrap();
        let deco = &c.layers[1];
        let n = deco.props.sub("contents").unwrap().children.len();
        assert_eq!(n, 1);
        // o .ozmotion guarda tudo
        let arq = crate::escrever_arquivo(&p, comp);
        let (p2, c2) = crate::ler_arquivo(arq.as_bytes()).unwrap();
        assert!(ler(&p2, c2, 0, Some((a, b))).unwrap().sublinhado);
    }
}
