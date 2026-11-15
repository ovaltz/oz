//! Ferramentas do After dentro do motion, pelos comandos do EffectCraft: pré-compor camadas,
//! tremor (expressão wiggle) e traço que se desenha (Trim Paths animado).

use std::sync::Arc;

use effectcraft_keyframe::{Keyframe, Value};
use effectcraft_project::{ItemId as EcItemId, Project as EcProject};
use serde_json::json;

/// Roda comandos do EffectCraft numa cópia do projeto; só grava de volta se der certo.
fn com_motor(p: &mut EcProject, f: impl FnOnce(&mut effectcraft_engine::Session) -> Result<(), String>) -> bool {
    let mut s = effectcraft_engine::Session::new();
    s.project = Arc::new(p.clone());
    match f(&mut s) {
        Ok(()) => {
            *p = (*s.project).clone();
            true
        }
        Err(_) => false,
    }
}

fn id_da_camada(p: &EcProject, comp: EcItemId, i: usize) -> Option<u64> {
    p.comp(comp)?.layers.get(i).map(|l| l.id.0)
}

/// Junta as camadas num motion dentro do motion (pré-composição). As camadas saem e entra uma
/// camada só no lugar delas.
pub fn precompor(p: &mut EcProject, comp: EcItemId, camadas: &[usize], nome: &str) -> bool {
    let ids: Vec<u64> = camadas.iter().filter_map(|i| id_da_camada(p, comp, *i)).collect();
    if ids.is_empty() {
        return false;
    }
    let nome = if nome.trim().is_empty() { "Grupo" } else { nome };
    com_motor(p, |s| s.execute("layer.precompose", json!({"comp": comp.0, "layers": ids, "name": nome, "mode": "move"})).map(|_| ()).map_err(|e| e.to_string()))
}

/// A expressão de tremor da posição da camada, se houver.
pub fn tremor(p: &EcProject, comp: EcItemId, i: usize) -> Option<(f64, f64)> {
    let l = p.comp(comp)?.layers.get(i)?;
    let e = l.props.prop("transform/position")?.expr.as_ref()?;
    let t = e.text.trim();
    let dentro = t.strip_prefix("wiggle(")?.strip_suffix(')')?;
    let mut v = dentro.split(',').map(|x| x.trim().parse::<f64>().ok());
    Some((v.next()??, v.next()??))
}

/// A posição tem uma expressão que não é o tremor (não pode ser apagada sem querer).
pub fn outra_expressao(p: &EcProject, comp: EcItemId, i: usize) -> bool {
    let e = p.comp(comp).and_then(|c| c.layers.get(i)).and_then(|l| l.props.prop("transform/position")).and_then(|pr| pr.expr.as_ref());
    e.is_some_and(|e| !e.text.trim().is_empty() && tremor(p, comp, i).is_none())
}

/// Liga (`Some((vezes por segundo, quanto em px))`) ou desliga (`None`) o tremor da posição.
pub fn definir_tremor(p: &mut EcProject, comp: EcItemId, i: usize, t: Option<(f64, f64)>) -> bool {
    let Some(lid) = id_da_camada(p, comp, i) else { return false };
    if outra_expressao(p, comp, i) {
        return false;
    }
    let texto = t.map_or(String::new(), |(f, a)| format!("wiggle({f}, {a})"));
    com_motor(p, |s| s.execute("prop.setExpression", json!({"comp": comp.0, "layer": lid, "path": "transform/position", "expression": texto})).map(|_| ()).map_err(|e| e.to_string()))
}

/// Traço que se desenha: põe um Trim Paths na forma e anima o fim de 0 a 100% em `segundos`,
/// a partir do começo da camada. Só em camadas de forma.
pub fn traco_que_desenha(p: &mut EcProject, comp: EcItemId, i: usize, segundos: f64) -> bool {
    traco_que_desenha_em(p, comp, i, None, segundos)
}

/// O mesmo, começando em `inicio` (tempo da composição); `None` = começo da camada.
pub fn traco_que_desenha_em(p: &mut EcProject, comp: EcItemId, i: usize, inicio: Option<effectcraft_time::Tick>, segundos: f64) -> bool {
    use effectcraft_project::build::{self, Ids};
    let mut next = p.next_id;
    let mut g = build::shape_trim(&mut Ids(&mut next), 0.0, 100.0, 0.0);
    let Some(l) = p.comp_mut(comp).and_then(|c| c.layers.get_mut(i)) else { return false };
    let inicio = inicio.map_or(l.in_point, |t| l.layer_time(t));
    let fim = effectcraft_time::Tick(inicio.0 + (segundos.max(0.1) * effectcraft_time::TICKS_PER_SECOND as f64) as i64);
    // o fim do traço vai de 0 a 100% no tempo pedido
    let Some(pr) = g.prop_mut("end") else { return false };
    effectcraft_keyframe::set_key(&mut pr.keys, Keyframe::new(inicio, Value::Scalar(0.0)));
    effectcraft_keyframe::set_key(&mut pr.keys, Keyframe::new(fim, Value::Scalar(100.0)));
    // só em camadas de forma (com "contents")
    let Some(conteudo) = l.props.sub_mut("contents") else { return false };
    conteudo.children.push(g.into());
    p.next_id = next;
    true
}

fn eh_trim(n: &effectcraft_project::props::Node) -> bool {
    matches!(n, effectcraft_project::props::Node::Group(g) if g.match_id == "trim")
}

/// A forma já tem um traço que se desenha (Trim Paths no conteúdo).
pub fn tem_traco(p: &EcProject, comp: EcItemId, i: usize) -> bool {
    p.comp(comp).and_then(|c| c.layers.get(i)).and_then(|l| l.props.sub("contents")).is_some_and(|g| g.children.iter().any(eh_trim))
}

/// Tira o traço que se desenha da forma.
pub fn tirar_traco(p: &mut EcProject, comp: EcItemId, i: usize) -> bool {
    let Some(g) = p.comp_mut(comp).and_then(|c| c.layers.get_mut(i)).and_then(|l| l.props.sub_mut("contents")) else { return false };
    let antes = g.children.len();
    g.children.retain(|n| !eh_trim(n));
    g.children.len() != antes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tremor_traco_e_precompor() {
        let (mut p, comp) = crate::formas::motion_forma(1920, 1080, (30, 1), 3.0, crate::formas::TipoForma::Retangulo);
        assert!(definir_tremor(&mut p, comp, 0, Some((2.0, 30.0))));
        assert_eq!(tremor(&p, comp, 0), Some((2.0, 30.0)));
        assert!(definir_tremor(&mut p, comp, 0, None));
        assert_eq!(tremor(&p, comp, 0), None);
        assert!(traco_que_desenha(&mut p, comp, 0, 1.0), "forma ganha o traço que se desenha");
        assert!(tem_traco(&p, comp, 0));
        assert!(tirar_traco(&mut p, comp, 0) && !tem_traco(&p, comp, 0), "liga/desliga");
        assert!(traco_que_desenha(&mut p, comp, 0, 1.0));
        let antes = p.comp(comp).unwrap().layers.len();
        let i2 = crate::camadas::adicionar_solido(&mut p, comp, "Fundo", [0.0, 0.0, 0.0]).unwrap();
        assert!(precompor(&mut p, comp, &[0, 1], "Juntas"), "pré-compõe");
        assert_eq!(p.comp(comp).unwrap().layers.len(), antes + 1 - 1, "duas viram uma: {i2}");
    }
}
