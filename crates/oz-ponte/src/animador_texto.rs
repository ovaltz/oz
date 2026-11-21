//! Animar o texto por parte (letra, palavra ou linha), como o Animador de Texto do After.
//!
//! O motor do EffectCraft desenha os animadores de texto do After (`text/animators`): cada
//! animador tem propriedades (opacidade, posição, escala, desfoque, rotação) que valem **na
//! medida em que** a letra/palavra/linha está selecionada por um seletor de intervalo (Range
//! Selector). Aqui o animador guarda o estado "de onde a parte vem" (transparente, 60% da letra
//! abaixo, desfocada…) e um seletor em rampa anda pelo texto: cada parte sai da seleção (chega no
//! lugar) uma depois da outra.
//!
//! A conta da rampa: com N partes, atraso `a` (quadros) entre uma e a próxima e duração `d`
//! (quadros) de cada uma, a rampa tem largura W = d / (a·N) do texto e o deslocamento (Offset)
//! anda 1/N do texto a cada `a` quadros, em linha reta (keyframes lineares). A curva de cada parte
//! vem do Ease High / Ease Low do seletor (Chegada = Ease Low 100%). Limite do motor: a rampa não
//! passa de 100% do texto, então a duração de cada parte fica no máximo N·a quadros.
//!
//! Ordens: da esquerda (rampa subindo), da direita (rampa descendo), do centro (duas rampas
//! combinadas pelo modo Máximo) e aleatória (da esquerda com "Randomize Order").
//!
//! Tudo fica editável depois: o animador aparece no motion como um animador comum ("Animar por
//! parte"), com o seletor e os keyframes do Offset.

use effectcraft_keyframe::{Keyframe, Value, easy_ease};
use effectcraft_project::build::{self, Ids};
use effectcraft_project::{ItemId as EcItemId, LayerSource, PropGroup, Project as EcProject};
use effectcraft_time::{TICKS_PER_SECOND, Tick};

/// Nome do animador criado aqui (aplicar de novo troca este, os outros ficam).
pub const NOME_ANIMADOR: &str = "Animar por parte";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Unidade {
    #[default]
    Letra,
    Palavra,
    Linha,
}

impl Unidade {
    pub const TODAS: [Unidade; 3] = [Unidade::Letra, Unidade::Palavra, Unidade::Linha];
    pub fn nome(self) -> &'static str {
        match self {
            Unidade::Letra => "Letra",
            Unidade::Palavra => "Palavra",
            Unidade::Linha => "Linha",
        }
    }
    /// "Based On" do seletor: letras sem espaços, palavras, linhas.
    fn based_on(self) -> u32 {
        match self {
            Unidade::Letra => 1,
            Unidade::Palavra => 2,
            Unidade::Linha => 3,
        }
    }
    pub fn pelo_nome(n: &str) -> Option<Unidade> {
        Some(match n.trim().to_lowercase().as_str() {
            "letra" | "letras" => Unidade::Letra,
            "palavra" | "palavras" => Unidade::Palavra,
            "linha" | "linhas" => Unidade::Linha,
            _ => return None,
        })
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Ordem {
    #[default]
    Esquerda,
    Direita,
    Centro,
    Aleatoria,
}

impl Ordem {
    pub const TODAS: [Ordem; 4] = [Ordem::Esquerda, Ordem::Direita, Ordem::Centro, Ordem::Aleatoria];
    pub fn nome(self) -> &'static str {
        match self {
            Ordem::Esquerda => "Da esquerda",
            Ordem::Direita => "Da direita",
            Ordem::Centro => "Do centro",
            Ordem::Aleatoria => "Aleatória",
        }
    }
    pub fn pelo_nome(n: &str) -> Option<Ordem> {
        Some(match n.trim().to_lowercase().as_str() {
            "esquerda" | "da esquerda" => Ordem::Esquerda,
            "direita" | "da direita" => Ordem::Direita,
            "centro" | "do centro" => Ordem::Centro,
            "aleatoria" | "aleatória" => Ordem::Aleatoria,
            _ => return None,
        })
    }
}

/// Efeitos prontos: de onde cada parte vem.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Efeito {
    #[default]
    Subir,
    Aparecer,
    Desfocar,
    Escalar,
    MaquinaDeEscrever,
}

impl Efeito {
    pub const TODOS: [Efeito; 5] = [Efeito::Subir, Efeito::Aparecer, Efeito::Desfocar, Efeito::Escalar, Efeito::MaquinaDeEscrever];
    pub fn nome(self) -> &'static str {
        match self {
            Efeito::Subir => "Subir",
            Efeito::Aparecer => "Aparecer",
            Efeito::Desfocar => "Desfocar",
            Efeito::Escalar => "Escalar",
            Efeito::MaquinaDeEscrever => "Máquina de escrever",
        }
    }
    pub fn pelo_nome(n: &str) -> Option<Efeito> {
        Some(match n.trim().to_lowercase().as_str() {
            "subir" => Efeito::Subir,
            "aparecer" => Efeito::Aparecer,
            "desfocar" => Efeito::Desfocar,
            "escalar" => Efeito::Escalar,
            "maquina" | "máquina" | "maquina_de_escrever" | "máquina de escrever" | "maquina de escrever" => Efeito::MaquinaDeEscrever,
            _ => return None,
        })
    }
    /// O estado de onde a parte vem.
    pub fn partes(self) -> Partes {
        match self {
            Efeito::Subir => Partes { opacidade: 0.0, y: 0.6, ..Partes::NADA },
            Efeito::Aparecer => Partes { opacidade: 0.0, ..Partes::NADA },
            Efeito::Desfocar => Partes { opacidade: 0.0, desfoque: 0.35, escala: 115.0, ..Partes::NADA },
            Efeito::Escalar => Partes { opacidade: 0.0, escala: 0.0, ..Partes::NADA },
            Efeito::MaquinaDeEscrever => Partes { opacidade: 0.0, ..Partes::NADA },
        }
    }
}

/// Curva de cada parte (Ease High / Ease Low do seletor).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum CurvaParte {
    Linear,
    /// Chega suave (o padrão das entradas).
    #[default]
    Chegada,
    /// Sai e chega suave.
    Suave,
}

impl CurvaParte {
    fn eases(self) -> (f64, f64) {
        // (Ease High, Ease Low): Low é o lado "já chegou"
        match self {
            CurvaParte::Linear => (0.0, 0.0),
            CurvaParte::Chegada => (0.0, 100.0),
            CurvaParte::Suave => (100.0, 100.0),
        }
    }
}

/// O estado de onde cada parte vem (o animador aplica isto na parte ainda não chegada).
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Partes {
    /// Opacidade de partida (%); 100 = não mexe.
    pub opacidade: f64,
    /// Deslocamento vertical em fração do tamanho da letra (0,6 = 60% abaixo).
    pub y: f64,
    /// Escala de partida (%); 100 = não mexe.
    pub escala: f64,
    /// Desfoque em fração do tamanho da letra.
    pub desfoque: f64,
    /// Rotação de partida (graus).
    pub rotacao: f64,
    /// Deslocamento horizontal em fração do tamanho da letra (-2 = vem de 2 letras à esquerda).
    #[serde(default)]
    pub x: f64,
    /// Largura de partida (%) sobre a escala: 300 = chega esticada na horizontal ("stretch").
    #[serde(default = "cem")]
    pub largura: f64,
}

fn cem() -> f64 {
    100.0
}

impl Partes {
    pub const NADA: Partes = Partes { opacidade: 100.0, y: 0.0, escala: 100.0, desfoque: 0.0, rotacao: 0.0, x: 0.0, largura: 100.0 };
}

/// O pedido completo.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Config {
    pub unidade: Unidade,
    pub efeito: Efeito,
    pub partes: Partes,
    /// Quadros entre uma parte e a próxima.
    pub atraso: f64,
    /// Quadros de cada parte.
    pub duracao: f64,
    pub ordem: Ordem,
    pub curva: CurvaParte,
}

impl Config {
    /// Os tempos padrão de cada efeito e unidade (seção 5 do repertório: letras 1–2 q, palavras
    /// 3–4 q, linhas 5–6 q de atraso).
    pub fn novo(unidade: Unidade, efeito: Efeito) -> Config {
        let atraso = match unidade {
            Unidade::Letra => 2.0,
            Unidade::Palavra => 4.0,
            Unidade::Linha => 6.0,
        };
        let (duracao, curva) = match efeito {
            Efeito::Subir => (12.0, CurvaParte::Chegada),
            Efeito::Aparecer => (10.0, CurvaParte::Suave),
            Efeito::Desfocar => (14.0, CurvaParte::Suave),
            Efeito::Escalar => (9.0, CurvaParte::Chegada),
            Efeito::MaquinaDeEscrever => (0.5, CurvaParte::Linear),
        };
        let atraso = if efeito == Efeito::MaquinaDeEscrever && unidade == Unidade::Letra { 2.0 } else { atraso };
        Config { unidade, efeito, partes: efeito.partes(), atraso, duracao, ordem: Ordem::Esquerda, curva }
    }

    /// Duração total (quadros) para `n` partes.
    pub fn total(&self, n: usize) -> f64 {
        let n = n.max(1) as f64;
        if self.atraso < 0.05 {
            return self.duracao;
        }
        // a duração de cada parte é limitada a N·atraso (largura máxima da rampa)
        let d = self.duracao.min(n * self.atraso);
        match self.ordem {
            Ordem::Centro => ((n / 2.0).ceil() - 1.0) * self.atraso + d,
            _ => (n - 1.0) * self.atraso + d,
        }
    }
}

/// Quantas partes o texto tem (letras sem espaços, palavras ou linhas).
pub fn contar(texto: &str, u: Unidade) -> usize {
    match u {
        Unidade::Letra => texto.chars().filter(|c| !c.is_whitespace()).count(),
        Unidade::Palavra => texto.split_whitespace().count(),
        Unidade::Linha => texto.split(['\n', '\r']).count(),
    }
    .max(1)
}

fn por(g: &mut PropGroup, m: &str, v: Value) {
    if let Some(pr) = g.get_mut(m) {
        pr.value = v;
        pr.keys.clear();
    }
}

/// Seletor de intervalo em rampa com o Offset animado em linha reta de `o0` a `o1` (frações).
#[allow(clippy::too_many_arguments)]
fn seletor(ids: &mut Ids, nome: &str, unidade: Unidade, shape: u32, modo: u32, largura: f64, o: (f64, f64), tempo: (Tick, Tick), curva: CurvaParte, aleatorio: bool) -> PropGroup {
    let mut s = build::range_selector(ids, nome);
    por(&mut s, "start", Value::Scalar(0.0));
    por(&mut s, "end", Value::Scalar((largura * 100.0).clamp(0.0001, 100.0)));
    if let Some(pr) = s.get_mut("offset") {
        pr.value = Value::Scalar(o.0 * 100.0);
        pr.keys = vec![Keyframe::new(tempo.0, Value::Scalar(o.0 * 100.0)), Keyframe::new(tempo.1, Value::Scalar(o.1 * 100.0))];
    }
    if let Some(adv) = s.sub_mut("advanced") {
        por(adv, "basedOn", Value::Enum(unidade.based_on()));
        por(adv, "mode", Value::Enum(modo));
        por(adv, "shape", Value::Enum(shape));
        let (alto, baixo) = curva.eases();
        por(adv, "easeHigh", Value::Scalar(alto));
        por(adv, "easeLow", Value::Scalar(baixo));
        por(adv, "randomize", Value::Bool(aleatorio));
    }
    s
}

/// Cria (ou troca) o animador "Animar por parte" na camada de texto `i`. `inicio` é o instante
/// (no tempo do motion) em que a primeira parte começa. Devolve a duração total em quadros.
pub fn aplicar(p: &mut EcProject, comp: EcItemId, i: usize, inicio: Tick, cfg: &Config) -> Option<f64> {
    let c = p.comp(comp)?;
    let fps = c.frame_rate.num as f64 / c.frame_rate.den.max(1) as f64;
    let l = c.layers.get(i)?;
    if !matches!(l.source, LayerSource::Text) {
        return None;
    }
    let lt = l.layer_time(inicio);
    let doc = l.props.prop("text/sourceText").and_then(|pr| pr.value_at(lt).as_text().cloned())?;
    let tamanho = doc.size.max(1.0);
    let n = contar(&doc.text, cfg.unidade);
    let nf = n as f64;
    let em = |q: f64| Tick(lt.0 + (q / fps * TICKS_PER_SECOND as f64).round() as i64);

    let mut proximo = p.next_id;
    let mut ids = Ids(&mut proximo);
    let mut props = Vec::new();
    let pt = cfg.partes;
    if (pt.opacidade - 100.0).abs() > 1e-6 {
        let mut v = build::text_anim_props(&mut ids, "opacity", false);
        if let Some(pr) = v.first_mut() {
            pr.value = Value::Scalar(pt.opacidade.clamp(0.0, 100.0));
        }
        props.extend(v);
    }
    if pt.y.abs() > 1e-6 || pt.x.abs() > 1e-6 {
        let mut v = build::text_anim_props(&mut ids, "position", false);
        if let Some(pr) = v.first_mut() {
            pr.value = pr.value.with_components(&[pt.x * tamanho, pt.y * tamanho, 0.0][..pr.value.dims()]);
        }
        props.extend(v);
    }
    if (pt.escala - 100.0).abs() > 1e-6 || (pt.largura - 100.0).abs() > 1e-6 {
        let mut v = build::text_anim_props(&mut ids, "scale", false);
        if let Some(pr) = v.first_mut() {
            pr.value = pr.value.with_components(&[pt.escala * pt.largura / 100.0, pt.escala, 100.0][..pr.value.dims()]);
        }
        props.extend(v);
    }
    if pt.desfoque.abs() > 1e-6 {
        let mut v = build::text_anim_props(&mut ids, "blur", false);
        if let Some(pr) = v.first_mut() {
            let b = pt.desfoque * tamanho;
            pr.value = Value::Vec2([b, b]);
        }
        props.extend(v);
    }
    if pt.rotacao.abs() > 1e-6 {
        let mut v = build::text_anim_props(&mut ids, "rotation", false);
        if let Some(pr) = v.first_mut() {
            pr.value = Value::Scalar(pt.rotacao);
        }
        props.extend(v);
    }
    if props.is_empty() {
        // sem nada para animar: pelo menos aparece
        let mut v = build::text_anim_props(&mut ids, "opacity", false);
        if let Some(pr) = v.first_mut() {
            pr.value = Value::Scalar(0.0);
        }
        props.extend(v);
    }
    let mut anim = build::text_animator(&mut ids, NOME_ANIMADOR, props);
    let total = cfg.total(n);
    let sels = anim.sub_mut("selectors")?;
    sels.children.clear();
    if cfg.atraso < 0.05 {
        // tudo junto: seleção inteira e a quantidade (Amount) cai de 100% a 0%
        let mut s = build::range_selector(&mut ids, "Seletor");
        if let Some(adv) = s.sub_mut("advanced") {
            por(adv, "basedOn", Value::Enum(cfg.unidade.based_on()));
            if let Some(pr) = adv.get_mut("amount") {
                let mut a = Keyframe::new(em(0.0), Value::Scalar(100.0));
                let mut b = Keyframe::new(em(cfg.duracao.max(1.0)), Value::Scalar(0.0));
                if cfg.curva != CurvaParte::Linear {
                    easy_ease(&mut a, cfg.curva == CurvaParte::Suave, true);
                    easy_ease(&mut b, true, cfg.curva == CurvaParte::Suave);
                }
                pr.keys = vec![a, b];
            }
        }
        sels.children.push(s.into());
    } else {
        let w = (cfg.duracao.max(0.01) / (cfg.atraso * nf)).min(1.0);
        let meio = 0.5 / nf;
        let t0 = em(0.0);
        let aleatorio = cfg.ordem == Ordem::Aleatoria;
        match cfg.ordem {
            Ordem::Esquerda | Ordem::Aleatoria => {
                let (o0, o1) = (meio - w, 1.0 - meio);
                let t1 = em((o1 - o0) * nf * cfg.atraso);
                sels.children.push(seletor(&mut ids, "Seletor", cfg.unidade, 1, 0, w, (o0, o1), (t0, t1), cfg.curva, aleatorio).into());
            }
            Ordem::Direita => {
                let (o0, o1) = (1.0 - meio, meio - w);
                let t1 = em((o0 - o1) * nf * cfg.atraso);
                sels.children.push(seletor(&mut ids, "Seletor", cfg.unidade, 2, 0, w, (o0, o1), (t0, t1), cfg.curva, false).into());
            }
            Ordem::Centro => {
                // metade direita: rampa subindo a partir do meio; metade esquerda: o espelho
                let c_meio = if n % 2 == 1 { 0.5 } else { 0.5 + meio };
                let (r0, r1) = (c_meio - w, 1.0 - meio);
                let t1 = em((r1 - r0) * nf * cfg.atraso);
                let espelho = |s: f64| 1.0 - s - w;
                sels.children.push(seletor(&mut ids, "Seletor (direita)", cfg.unidade, 1, 4, w, (r0, r1), (t0, t1), cfg.curva, false).into());
                sels.children.push(seletor(&mut ids, "Seletor (esquerda)", cfg.unidade, 2, 4, w, (espelho(r0), espelho(r1)), (t0, t1), cfg.curva, false).into());
            }
        }
    }
    p.next_id = proximo;
    let l = p.comp_mut(comp)?.layers.get_mut(i)?;
    let anims = l.props.group_mut("text/animators")?;
    anims.children.retain(|c| !matches!(c, effectcraft_project::Node::Group(g) if g.name == NOME_ANIMADOR));
    anims.children.push(anim.into());
    Some(total)
}

/// A camada tem o animador "Animar por parte".
pub fn tem(p: &EcProject, comp: EcItemId, i: usize) -> bool {
    p.comp(comp).and_then(|c| c.layers.get(i)).and_then(|l| l.props.group("text/animators")).is_some_and(|a| a.groups().any(|g| g.name == NOME_ANIMADOR))
}

/// Tira o animador "Animar por parte" (os outros animadores ficam).
pub fn remover(p: &mut EcProject, comp: EcItemId, i: usize) -> bool {
    let Some(a) = p.comp_mut(comp).and_then(|c| c.layers.get_mut(i)).and_then(|l| l.props.group_mut("text/animators")) else { return false };
    let antes = a.children.len();
    a.children.retain(|c| !matches!(c, effectcraft_project::Node::Group(g) if g.name == NOME_ANIMADOR));
    a.children.len() != antes
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::criar::{self, motion_texto};

    const FPS: f64 = 30.0;

    fn q(n: f64) -> Tick {
        Tick((n / FPS * TICKS_PER_SECOND as f64).round() as i64)
    }

    /// Texto parado (sem a entrada padrão) no meio de um motion 640×360.
    fn texto(t: &str) -> (EcProject, EcItemId) {
        let (mut p, comp) = motion_texto(640, 360, (30, 1), 4.0, t);
        let l = &mut p.comp_mut(comp).unwrap().layers[0];
        for (cam, v) in [("transform/position", Value::Vec3([320.0, 200.0, 0.0])), ("transform/scale", Value::Vec3([100.0, 100.0, 100.0])), ("transform/opacity", Value::Scalar(100.0)), ("transform/rotation", Value::Scalar(0.0))] {
            let pr = l.props.prop_mut(cam).unwrap();
            pr.keys.clear();
            pr.value = pr.value.with_components(&v.components()[..pr.value.dims()]);
        }
        if let Some(a) = l.props.group_mut("text/animators") {
            a.children.clear();
        }
        if let Some(fx) = l.props.sub_mut("effects") {
            fx.children.clear();
        }
        if let Some(mut tx) = criar::ler_texto(&p, comp, 0) {
            tx.tamanho = 60.0;
            criar::escrever_texto(&mut p, comp, 0, &tx);
        }
        (p, comp)
    }

    /// Soma do alfa por faixa vertical da imagem (esquerda → direita).
    fn alfa_por_coluna(p: &EcProject, comp: EcItemId, quadro: f64, faixas: usize) -> Vec<f32> {
        let img = effectcraft_render::render_frame(p, comp, q(quadro), 1.0);
        let mut v = vec![0.0f32; faixas];
        for y in 0..img.height as usize {
            for x in 0..img.width as usize {
                let a = img.data[y * img.width as usize + x][3];
                v[x * faixas / img.width as usize] += a;
            }
        }
        v
    }

    fn alfa_total(p: &EcProject, comp: EcItemId, quadro: f64) -> f32 {
        alfa_por_coluna(p, comp, quadro, 1)[0]
    }

    #[test]
    fn letras_aparecem_em_momentos_diferentes_da_esquerda() {
        let (mut p, comp) = texto("ABCDEFGH");
        let cheio = alfa_total(&p, comp, 30.0);
        let cfg = Config::novo(Unidade::Letra, Efeito::Aparecer);
        let total = aplicar(&mut p, comp, 0, Tick(0), &cfg).unwrap();
        assert!((total - (7.0 * 2.0 + 10.0)).abs() < 1e-9, "{total}");
        assert!(alfa_total(&p, comp, 0.0) < cheio * 0.02, "começa invisível");
        // no meio da cascata: a esquerda já apareceu, a direita ainda não
        let meio = alfa_por_coluna(&p, comp, 10.0, 8);
        let (esq, dir) = (meio[1] + meio[2], meio[5] + meio[6]);
        assert!(esq > dir * 3.0 + 1.0, "esquerda {esq} × direita {dir}");
        assert!((alfa_total(&p, comp, total + 1.0) - cheio).abs() < cheio * 0.01, "no fim está tudo lá");
    }

    #[test]
    fn da_direita_e_do_centro() {
        let (mut p, comp) = texto("ABCDEFGH");
        let mut cfg = Config::novo(Unidade::Letra, Efeito::Aparecer);
        cfg.ordem = Ordem::Direita;
        aplicar(&mut p, comp, 0, Tick(0), &cfg).unwrap();
        let v = alfa_por_coluna(&p, comp, 10.0, 8);
        assert!(v[5] + v[6] > (v[1] + v[2]) * 3.0 + 1.0, "da direita: {v:?}");
        cfg.ordem = Ordem::Centro;
        let total = aplicar(&mut p, comp, 0, Tick(0), &cfg).unwrap();
        assert_eq!(p.comp(comp).unwrap().layers[0].props.group("text/animators").unwrap().groups().count(), 1, "trocou, não somou");
        let v = alfa_por_coluna(&p, comp, 6.0, 8);
        assert!(v[3] + v[4] > (v[1] + v[6]) * 2.0 + 1.0, "do centro: {v:?}");
        let cheio = {
            let (p2, c2) = texto("ABCDEFGH");
            alfa_total(&p2, c2, 0.0)
        };
        assert!((alfa_total(&p, comp, total + 1.0) - cheio).abs() < cheio * 0.01);
    }

    #[test]
    fn por_palavra_e_aleatoria_terminam_completas() {
        let (mut p, comp) = texto("um dois tres");
        let cheio = alfa_total(&p, comp, 0.0);
        let mut cfg = Config::novo(Unidade::Palavra, Efeito::Subir);
        let total = aplicar(&mut p, comp, 0, Tick(0), &cfg).unwrap();
        // a palavra do meio começa 4 q depois da primeira
        let v = alfa_por_coluna(&p, comp, 5.0, 3);
        assert!(v[0] > v[2] * 3.0 + 1.0, "{v:?}");
        assert!((alfa_total(&p, comp, total + 1.0) - cheio).abs() < cheio * 0.01);
        cfg.ordem = Ordem::Aleatoria;
        let total = aplicar(&mut p, comp, 0, Tick(0), &cfg).unwrap();
        assert!((alfa_total(&p, comp, total + 1.0) - cheio).abs() < cheio * 0.01);
        assert!(alfa_total(&p, comp, 0.0) < cheio * 0.05);
        assert!(remover(&mut p, comp, 0));
        assert!(!tem(&p, comp, 0));
    }

    #[test]
    fn todos_os_efeitos_renderizam_e_terminam_no_lugar() {
        for e in Efeito::TODOS {
            let (mut p, comp) = texto("Teste");
            let cheio = alfa_total(&p, comp, 0.0);
            let total = aplicar(&mut p, comp, 0, q(3.0), &Config::novo(Unidade::Letra, e)).unwrap();
            assert!(alfa_total(&p, comp, 2.0) < cheio * 0.05, "{}: antes de começar está escondido", e.nome());
            let fim = alfa_total(&p, comp, 3.0 + total + 1.0);
            assert!((fim - cheio).abs() < cheio * 0.02, "{}: {fim} × {cheio}", e.nome());
        }
    }

    #[test]
    fn contar_partes() {
        assert_eq!(contar("Oi mundo", Unidade::Letra), 7);
        assert_eq!(contar("Oi  mundo", Unidade::Palavra), 2);
        assert_eq!(contar("a\rb\rc", Unidade::Linha), 3);
    }
}
