//! Editor de curva (como o Graph Editor do After, em versão simples): a suavização entre o
//! keyframe no cursor e o próximo vira uma curva de Bézier normalizada (de 0,0 a 1,1), com duas
//! alças. A alça de saída é a influência e a velocidade do keyframe de saída; a de entrada, a do
//! próximo. Vale para todas as propriedades da camada que têm keyframe naquele instante.

use effectcraft_keyframe::{Ease, Interp, Value};
use effectcraft_project::{ItemId as EcItemId, Layer, Project as EcProject, Property};
use filmcraft_time::Tick;

use crate::timeline_motion::MapaTempo;

/// Curva normalizada: alça de saída (x1, y1) e alça de entrada (x2, y2), como `cubic-bezier`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Curva {
    pub x1: f64,
    pub y1: f64,
    pub x2: f64,
    pub y2: f64,
}

impl Curva {
    pub const LINEAR: Curva = Curva { x1: 1.0 / 3.0, y1: 1.0 / 3.0, x2: 2.0 / 3.0, y2: 2.0 / 3.0 };
    /// O "Easy Ease" do After (velocidade 0, influência 33%).
    pub const SUAVE: Curva = Curva { x1: 1.0 / 3.0, y1: 0.0, x2: 2.0 / 3.0, y2: 1.0 };
    pub const SAIDA: Curva = Curva { x1: 1.0 / 3.0, y1: 1.0 / 3.0, x2: 2.0 / 3.0, y2: 1.0 };
    pub const ENTRADA: Curva = Curva { x1: 1.0 / 3.0, y1: 0.0, x2: 2.0 / 3.0, y2: 2.0 / 3.0 };
    /// Arranca rápido e chega bem devagar (o "chegar" dos títulos).
    pub const FORTE: Curva = Curva { x1: 0.05, y1: 0.7, x2: 0.1, y2: 1.0 };
    /// Sai devagar e para seco.
    pub const ACELERA: Curva = Curva { x1: 0.7, y1: 0.0, x2: 0.84, y2: 0.0 };

    /// Os nomes dos modelos prontos, para o painel.
    pub const MODELOS: [(&'static str, Curva); 6] = [("Linear", Curva::LINEAR), ("Suave", Curva::SUAVE), ("Chega suave", Curva::SAIDA), ("Sai suave", Curva::ENTRADA), ("Forte", Curva::FORTE), ("Acelera", Curva::ACELERA)];

    /// Mantém as alças dentro do quadro (influência de 1% a 100%; valor sem passar do destino).
    pub fn limitada(self) -> Curva {
        Curva { x1: self.x1.clamp(0.01, 1.0), y1: self.y1.clamp(0.0, 1.0), x2: self.x2.clamp(0.0, 0.99), y2: self.y2.clamp(0.0, 1.0) }
    }

    /// O ponto da curva no parâmetro `s` (0 a 1).
    pub fn ponto(&self, s: f64) -> (f64, f64) {
        let u = 1.0 - s;
        let b = |p1: f64, p2: f64| 3.0 * u * u * s * p1 + 3.0 * u * s * s * p2 + s * s * s;
        (b(self.x1, self.x2), b(self.y1, self.y2))
    }
}

fn camada(p: &EcProject, comp: EcItemId, i: usize) -> Option<&Layer> {
    p.comp(comp)?.layers.get(i)
}

fn camada_mut(p: &mut EcProject, comp: EcItemId, i: usize) -> Option<&mut Layer> {
    p.comp_mut(comp)?.layers.get_mut(i)
}

const TOLERANCIA: i64 = 2;

/// O keyframe no cursor (ou o último antes dele) e o seguinte, numa propriedade.
fn par(pr: &Property, lt: effectcraft_time::Tick) -> Option<(usize, usize)> {
    let a = pr.keys.iter().rposition(|k| k.time.0 <= lt.0 + TOLERANCIA)?;
    (a + 1 < pr.keys.len()).then_some((a, a + 1))
}

/// Quanto a propriedade anda entre os dois keyframes, por dimensão (posição: o tamanho do
/// caminho, numa dimensão só, como o After faz com propriedades espaciais).
fn deltas(pr: &Property, a: &Value, b: &Value) -> Vec<f64> {
    let (ca, cb) = (a.components(), b.components());
    if pr.spatial {
        let d: f64 = ca.iter().zip(&cb).map(|(x, y)| (y - x) * (y - x)).sum::<f64>().sqrt();
        return vec![d];
    }
    ca.iter().zip(&cb).map(|(x, y)| (y - x).abs()).collect()
}

fn tempo_camada(l: &Layer, mapa: &MapaTempo, t: Tick) -> effectcraft_time::Tick {
    l.layer_time(effectcraft_time::Tick(mapa.video_para_motion(t).0))
}

/// A curva entre o keyframe no cursor e o próximo (da primeira propriedade que tem os dois).
pub fn ler(p: &EcProject, comp: EcItemId, i: usize, mapa: &MapaTempo, t: Tick) -> Option<Curva> {
    let l = camada(p, comp, i)?;
    let lt = tempo_camada(l, mapa, t);
    let mut achada = None;
    l.props.walk("", &mut |_, pr| {
        if achada.is_some() || pr.hold_only {
            return;
        }
        let Some((a, b)) = par(pr, lt) else { return };
        let (ka, kb) = (&pr.keys[a], &pr.keys[b]);
        if ka.out_interp == Interp::Hold {
            achada = Some(Curva { x1: 1.0, y1: 0.0, x2: 1.0, y2: 0.0 });
            return;
        }
        let dur = (kb.time.0 - ka.time.0) as f64 / effectcraft_time::TICKS_PER_SECOND as f64;
        let ds = deltas(pr, &ka.value, &kb.value);
        let Some(d) = ds.iter().position(|x| *x > 1e-9) else { return };
        let media = ds[d] / dur.max(1e-9);
        let lado = |interp: Interp, eases: &[Ease], padrao: (f64, f64)| -> (f64, f64) {
            match (interp, eases.get(d).or(eases.first())) {
                (Interp::Bezier, Some(e)) => (e.influence, (e.speed / media) * e.influence),
                _ => padrao,
            }
        };
        let (inf_s, sub_s) = lado(ka.out_interp, &ka.out_ease, (1.0 / 3.0, 1.0 / 3.0));
        let (inf_e, sub_e) = lado(kb.in_interp, &kb.in_ease, (1.0 / 3.0, 1.0 / 3.0));
        achada = Some(Curva { x1: inf_s, y1: sub_s, x2: 1.0 - inf_e, y2: 1.0 - sub_e }.limitada());
    });
    achada
}

/// Grava a curva em todas as propriedades da camada `i` que têm keyframe no cursor e um depois.
/// Devolve quantas propriedades mudaram.
pub fn escrever(p: &mut EcProject, comp: EcItemId, i: usize, mapa: &MapaTempo, t: Tick, c: Curva) -> usize {
    let c = c.limitada();
    let Some(l) = camada_mut(p, comp, i) else { return 0 };
    let lt = tempo_camada(l, mapa, t);
    let mut n = 0;
    l.props.walk_mut(&mut |pr| {
        if pr.hold_only {
            return;
        }
        let Some((a, b)) = par(pr, lt) else { return };
        let dur = (pr.keys[b].time.0 - pr.keys[a].time.0) as f64 / effectcraft_time::TICKS_PER_SECOND as f64;
        let ds = deltas(pr, &pr.keys[a].value, &pr.keys[b].value);
        let (inf_s, inf_e) = (c.x1, 1.0 - c.x2);
        let saida: Vec<Ease> = ds.iter().map(|d| Ease { speed: (c.y1 / inf_s) * d / dur.max(1e-9), influence: inf_s }).collect();
        let entrada: Vec<Ease> = ds.iter().map(|d| Ease { speed: ((1.0 - c.y2) / inf_e) * d / dur.max(1e-9), influence: inf_e }).collect();
        let ka = &mut pr.keys[a];
        ka.out_interp = Interp::Bezier;
        ka.out_ease = saida;
        ka.auto_bezier = false;
        let kb = &mut pr.keys[b];
        kb.in_interp = Interp::Bezier;
        kb.in_ease = entrada;
        kb.auto_bezier = false;
        n += 1;
    });
    n
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::criar::motion_texto;
    use crate::propriedades::{self, Prop, Valor};

    const S: i64 = filmcraft_time::TICKS_PER_SECOND;

    fn mapa() -> MapaTempo {
        MapaTempo { inicio_clipe: Tick(0), corte_inicio: Tick(0), duracao: Tick(4 * S) }
    }

    /// Opacidade de 0 a 100 entre 1 s e 2 s, sem outra animação na camada.
    fn com_dois_keys() -> (EcProject, EcItemId) {
        let (mut p, comp) = motion_texto(640, 360, (30, 1), 4.0, "Oi");
        let m = mapa();
        for prop in Prop::TODAS {
            propriedades::animar(&mut p, comp, 0, prop, &m, Tick(0), false);
        }
        propriedades::animar(&mut p, comp, 0, Prop::Opacidade, &m, Tick(S), true);
        propriedades::escrever(&mut p, comp, 0, Prop::Opacidade, &m, Tick(S), Valor::Um(0.0));
        propriedades::escrever(&mut p, comp, 0, Prop::Opacidade, &m, Tick(2 * S), Valor::Um(100.0));
        (p, comp)
    }

    fn opacidade(p: &EcProject, comp: EcItemId, seg: f64) -> f64 {
        match propriedades::ler(p, comp, 0, Prop::Opacidade, &mapa(), Tick((seg * S as f64) as i64)).unwrap().valor {
            Valor::Um(v) => v,
            _ => panic!(),
        }
    }

    #[test]
    fn grava_e_le_a_mesma_curva() {
        let (mut p, comp) = com_dois_keys();
        let m = mapa();
        let c = Curva { x1: 0.2, y1: 0.6, x2: 0.7, y2: 0.95 };
        assert_eq!(escrever(&mut p, comp, 0, &m, Tick(S), c), 1);
        let lida = ler(&p, comp, 0, &m, Tick(S)).unwrap();
        for (a, b) in [(lida.x1, c.x1), (lida.y1, c.y1), (lida.x2, c.x2), (lida.y2, c.y2)] {
            assert!((a - b).abs() < 1e-6, "{lida:?} × {c:?}");
        }
        // o cursor no meio do trecho também acha o mesmo par
        assert!(ler(&p, comp, 0, &m, Tick(S + S / 2)).is_some());
    }

    #[test]
    fn a_curva_muda_o_valor_no_meio() {
        let (mut p, comp) = com_dois_keys();
        let m = mapa();
        escrever(&mut p, comp, 0, &m, Tick(S), Curva::FORTE);
        let forte = opacidade(&p, comp, 1.25);
        escrever(&mut p, comp, 0, &m, Tick(S), Curva::ACELERA);
        let acelera = opacidade(&p, comp, 1.25);
        assert!(forte > 50.0, "arranca rápido: {forte}");
        assert!(acelera < 15.0, "sai devagar: {acelera}");
        // as pontas não mudam
        assert!((opacidade(&p, comp, 2.0) - 100.0).abs() < 0.5);
    }

    #[test]
    fn sem_proximo_keyframe_nao_ha_curva() {
        let (p, comp) = com_dois_keys();
        assert!(ler(&p, comp, 0, &mapa(), Tick(3 * S)).is_none());
    }
}
