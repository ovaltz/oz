//! Mola (overshoot) nas animações.
//!
//! O motor do EffectCraft só tem curvas de Bézier entre dois keyframes (influência e velocidade):
//! a Bézier passa do destino no máximo uma vez e não oscila. Para a mola de verdade (passa do
//! destino, volta, assenta), o trecho entre o keyframe no cursor (A) e o próximo (B) recebe um
//! keyframe por quadro, com o valor de um **oscilador harmônico amortecido** (fórmula fechada) e
//! interpolação linear entre eles. A e B continuam onde estavam e com os mesmos valores: a animação
//! termina exatamente no destino, no mesmo quadro.
//!
//! A mola é descrita como no repertório (seção 3): rigidez e amortecimento (massa 1). O formato
//! da mola é encaixado na duração do trecho (a mola "acomoda" no keyframe B), então esticar o
//! trecho deixa o movimento mais lento sem mudar o caráter.
//!
//! Aplicar de novo no mesmo keyframe troca a mola (os keyframes intermediários de antes são
//! reconhecidos e saem); escolher uma curva de Bézier no editor também os tira ([`remover`]).

use effectcraft_keyframe::{Interp, Keyframe, Value};
use effectcraft_project::{ItemId as EcItemId, Layer, Project as EcProject, Property};
use filmcraft_time::Tick;

use crate::timeline_motion::MapaTempo;

/// Uma mola: rigidez e amortecimento (massa 1). `quicar` reflete a passagem do destino, como uma
/// bola que bate no chão (nunca passa do valor final).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mola {
    pub rigidez: f64,
    pub amortecimento: f64,
    pub quicar: bool,
}

impl Mola {
    /// Assenta com um passe pequeno (~5%): tarja, CTA, UI.
    pub const SUAVE: Mola = Mola { rigidez: 400.0, amortecimento: 28.0, quicar: false };
    /// O "pop" padrão (~11%): palavra, ícone, título enérgico.
    pub const POP: Mola = Mola { rigidez: 300.0, amortecimento: 20.0, quicar: false };
    /// Passa bem do destino e oscila algumas vezes (~30%).
    pub const ELASTICA: Mola = Mola { rigidez: 180.0, amortecimento: 10.0, quicar: false };
    /// Quica no destino (queda e quique).
    pub const QUIQUE: Mola = Mola { rigidez: 220.0, amortecimento: 9.0, quicar: true };

    /// Os modelos do painel.
    pub const MODELOS: [(&'static str, Mola); 3] = [("Mola suave", Mola::SUAVE), ("Mola elástica", Mola::ELASTICA), ("Quique", Mola::QUIQUE)];

    /// Pelo nome usado no roteiro da IA ("mola_suave", "mola_elastica", "quique", "mola_pop").
    pub fn pelo_nome(nome: &str) -> Option<Mola> {
        Some(match nome.trim().to_lowercase().as_str() {
            "mola_suave" | "mola suave" => Mola::SUAVE,
            "mola_elastica" | "mola elástica" | "mola_elástica" => Mola::ELASTICA,
            "quique" => Mola::QUIQUE,
            "mola_pop" | "mola" | "pop" => Mola::POP,
            _ => return None,
        })
    }

    fn omega(&self) -> f64 {
        self.rigidez.max(1.0).sqrt()
    }

    fn zeta(&self) -> f64 {
        (self.amortecimento.max(0.01) / (2.0 * self.rigidez.max(1.0).sqrt())).max(0.01)
    }

    /// Posição física (0 → 1) no tempo `t` em segundos.
    fn bruto(&self, t: f64) -> f64 {
        let (w, z) = (self.omega(), self.zeta());
        if z < 1.0 {
            let wd = w * (1.0 - z * z).sqrt();
            1.0 - (-z * w * t).exp() * ((wd * t).cos() + (z * w / wd) * (wd * t).sin())
        } else {
            1.0 - (-w * t).exp() * (1.0 + w * t)
        }
    }

    /// Tempo (s) até a oscilação ficar menor que 0,5% do caminho.
    fn acomodar(&self) -> f64 {
        let (w, z) = (self.omega(), self.zeta());
        if z < 1.0 { (200.0f64).ln() / (z * w) } else { 9.0 / w }
    }

    /// Progresso da mola na fração `f` do trecho (0 = keyframe A, 1 = keyframe B). Passa de 1 e
    /// volta (ou quica); vale exatamente 0 em f = 0 e 1 em f = 1.
    pub fn progresso(&self, f: f64) -> f64 {
        if f <= 0.0 {
            return 0.0;
        }
        if f >= 1.0 {
            return 1.0;
        }
        let tt = self.acomodar();
        // o resto que falta no fim é distribuído suavemente (sem degrau no último quadro)
        let resto = 1.0 - self.bruto(tt);
        let s = f * f * (3.0 - 2.0 * f);
        let p = self.bruto(f * tt) + resto * s;
        if self.quicar { 1.0 - (1.0 - p).abs() } else { p }
    }

    /// O maior valor do progresso (1,1 = passa 10% do destino).
    pub fn pico(&self) -> f64 {
        (0..=400).map(|k| self.progresso(k as f64 / 400.0)).fold(0.0, f64::max)
    }
}

fn camada_mut(p: &mut EcProject, comp: EcItemId, i: usize) -> Option<&mut Layer> {
    p.comp_mut(comp)?.layers.get_mut(i)
}

const TOLERANCIA: i64 = 2;

/// Duração de um quadro do motion, em ticks.
fn quadro(p: &EcProject, comp: EcItemId) -> i64 {
    p.comp(comp).map_or(effectcraft_time::TICKS_PER_SECOND / 30, |c| effectcraft_time::TICKS_PER_SECOND * c.frame_rate.den.max(1) / c.frame_rate.num.max(1))
}

fn linear(k: &Keyframe) -> bool {
    k.in_interp == Interp::Linear && k.out_interp == Interp::Linear
}

/// O keyframe `k` parece um intermediário de mola: linear dos dois lados, a ~1 quadro do anterior.
fn e_amostra(pr: &Property, k: usize, q: i64) -> bool {
    k > 0 && k + 1 < pr.keys.len() && linear(&pr.keys[k]) && (pr.keys[k].time.0 - pr.keys[k - 1].time.0 - q).abs() <= q / 2
}

/// O par (A, B) da propriedade no instante `lt`, pulando intermediários de uma mola anterior.
fn trecho(pr: &Property, lt: effectcraft_time::Tick, q: i64) -> Option<(usize, usize)> {
    let a = pr.keys.iter().rposition(|k| k.time.0 <= lt.0 + TOLERANCIA)?;
    if a + 1 >= pr.keys.len() {
        return None;
    }
    let mut b = a + 1;
    while e_amostra(pr, b, q) {
        b += 1;
    }
    Some((a, b))
}

fn tempo_camada(l: &Layer, mapa: &MapaTempo, t: Tick) -> effectcraft_time::Tick {
    l.layer_time(effectcraft_time::Tick(mapa.video_para_motion(t).0))
}

/// Põe a mola numa propriedade entre os keyframes `a` e `b` (que já existem). Devolve se mudou.
pub fn na_propriedade(pr: &mut Property, a: usize, b: usize, q: i64, mola: Mola) -> bool {
    if pr.hold_only || b <= a || b >= pr.keys.len() || pr.keys[a].out_interp == Interp::Hold {
        return false;
    }
    let (va, vb) = (pr.keys[a].value.clone(), pr.keys[b].value.clone());
    if !va.interpolates() || matches!(va, Value::Path(_) | Value::Gradient(_)) || va.dims() != vb.dims() {
        return false;
    }
    let (ta, tb) = (pr.keys[a].time.0, pr.keys[b].time.0);
    let dur = tb - ta;
    if dur <= q {
        return false;
    }
    let opacidade = pr.match_id.to_lowercase().contains("opacity");
    let n = ((dur as f64 / q as f64).round() as i64).max(2);
    let mut novos: Vec<Keyframe> = Vec::new();
    for j in 1..n {
        let f = j as f64 / n as f64;
        let t = ta + (dur as f64 * f).round() as i64;
        let mut v = va.lerp(&vb, mola.progresso(f));
        if opacidade {
            v = Value::Scalar(v.as_f64().clamp(0.0, 100.0));
        }
        let mut k = Keyframe::new(effectcraft_time::Tick(t), v);
        k.spatial_auto = false;
        k.spatial_in = [0.0; 3];
        k.spatial_out = [0.0; 3];
        novos.push(k);
    }
    let ka = &mut pr.keys[a];
    ka.out_interp = Interp::Linear;
    ka.out_ease.clear();
    ka.spatial_out = [0.0; 3];
    ka.spatial_auto = false;
    let kb = &mut pr.keys[b];
    kb.in_interp = Interp::Linear;
    kb.in_ease.clear();
    kb.spatial_in = [0.0; 3];
    kb.spatial_auto = false;
    pr.keys.splice(a + 1..b, novos);
    true
}

/// Aplica a mola em todas as propriedades da camada `i` que têm keyframe no cursor (ou antes dele)
/// e um depois. Devolve quantas propriedades mudaram.
pub fn aplicar(p: &mut EcProject, comp: EcItemId, i: usize, mapa: &MapaTempo, t: Tick, mola: Mola) -> usize {
    let q = quadro(p, comp);
    let Some(l) = camada_mut(p, comp, i) else { return 0 };
    let lt = tempo_camada(l, mapa, t);
    let mut n = 0;
    l.props.walk_mut(&mut |pr| {
        if pr.hold_only {
            return;
        }
        if let Some((a, b)) = trecho(pr, lt, q)
            && na_propriedade(pr, a, b, q, mola)
        {
            n += 1;
        }
    });
    n
}

/// Tira os keyframes intermediários de uma mola entre o keyframe no cursor e o próximo
/// (para voltar a uma curva de Bézier). Devolve quantas propriedades mudaram.
pub fn remover(p: &mut EcProject, comp: EcItemId, i: usize, mapa: &MapaTempo, t: Tick) -> usize {
    let q = quadro(p, comp);
    let Some(l) = camada_mut(p, comp, i) else { return 0 };
    let lt = tempo_camada(l, mapa, t);
    let mut n = 0;
    l.props.walk_mut(&mut |pr| {
        if let Some((a, b)) = trecho(pr, lt, q)
            && b > a + 1
        {
            pr.keys.drain(a + 1..b);
            n += 1;
        }
    });
    n
}

/// A camada tem mola entre o keyframe no cursor e o próximo.
pub fn tem_mola(p: &EcProject, comp: EcItemId, i: usize, mapa: &MapaTempo, t: Tick) -> bool {
    let q = quadro(p, comp);
    let Some(l) = p.comp(comp).and_then(|c| c.layers.get(i)) else { return false };
    let lt = tempo_camada(l, mapa, t);
    let mut tem = false;
    l.props.walk("", &mut |_, pr| {
        if !tem && let Some((a, b)) = trecho(pr, lt, q) {
            tem = b > a + 2;
        }
    });
    tem
}

/// Mola num trecho de keyframes dado em tempo de camada (para quem monta presets em código):
/// o trecho entre o keyframe em `de` e o seguinte.
pub fn no_trecho(pr: &mut Property, de: effectcraft_time::Tick, q: i64, mola: Mola) -> bool {
    let Some(a) = pr.keys.iter().position(|k| (k.time.0 - de.0).abs() <= TOLERANCIA) else { return false };
    na_propriedade(pr, a, a + 1, q, mola)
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

    /// Escala de 0 a 100 entre 1 s e 1,5 s.
    fn com_dois_keys() -> (EcProject, EcItemId) {
        let (mut p, comp) = motion_texto(640, 360, (30, 1), 4.0, "Oi");
        let m = mapa();
        for prop in Prop::TODAS {
            propriedades::animar(&mut p, comp, 0, prop, &m, Tick(0), false);
        }
        propriedades::animar(&mut p, comp, 0, Prop::Escala, &m, Tick(S), true);
        propriedades::escrever(&mut p, comp, 0, Prop::Escala, &m, Tick(S), Valor::XY(0.0, 0.0));
        propriedades::escrever(&mut p, comp, 0, Prop::Escala, &m, Tick(S + S / 2), Valor::XY(100.0, 100.0));
        (p, comp)
    }

    fn escala(p: &EcProject, comp: EcItemId, seg: f64) -> f64 {
        match propriedades::ler(p, comp, 0, Prop::Escala, &mapa(), Tick((seg * S as f64) as i64)).unwrap().valor {
            Valor::XY(v, _) => v,
            Valor::Um(v) => v,
        }
    }

    #[test]
    fn progresso_comeca_em_zero_passa_do_destino_e_termina_em_um() {
        for (nome, m) in Mola::MODELOS {
            assert_eq!(m.progresso(0.0), 0.0);
            assert_eq!(m.progresso(1.0), 1.0);
            assert!((m.progresso(0.999) - 1.0).abs() < 0.01, "{nome}: chega suave no fim");
        }
        assert!(Mola::SUAVE.pico() > 1.02 && Mola::SUAVE.pico() < 1.09, "{}", Mola::SUAVE.pico());
        assert!(Mola::ELASTICA.pico() > 1.2, "{}", Mola::ELASTICA.pico());
        assert!(Mola::QUIQUE.pico() <= 1.0 + 1e-9, "quique não passa do chão");
        // o quique toca o destino e volta (desce de novo depois de chegar perto de 1)
        let vals: Vec<f64> = (0..=100).map(|k| Mola::QUIQUE.progresso(k as f64 / 100.0)).collect();
        let primeiro_toque = vals.iter().position(|v| *v > 0.97).unwrap();
        assert!(vals[primeiro_toque..].iter().any(|v| *v < 0.9), "quica");
    }

    #[test]
    fn mola_passa_do_destino_volta_e_termina_exato() {
        let (mut p, comp) = com_dois_keys();
        let m = mapa();
        assert_eq!(aplicar(&mut p, comp, 0, &m, Tick(S), Mola::ELASTICA), 1);
        let maior = (0..=15).map(|k| escala(&p, comp, 1.0 + k as f64 / 30.0)).fold(0.0, f64::max);
        assert!(maior > 115.0, "passa do destino: {maior}");
        let depois_do_pico: Vec<f64> = (0..=15).map(|k| escala(&p, comp, 1.0 + k as f64 / 30.0)).collect();
        let ip = depois_do_pico.iter().position(|v| *v == maior).unwrap();
        assert!(depois_do_pico[ip..].iter().any(|v| *v < 100.0), "volta abaixo do destino");
        assert!((escala(&p, comp, 1.5) - 100.0).abs() < 1e-6, "termina exatamente no destino");
        assert!((escala(&p, comp, 1.0)).abs() < 1e-6);
        assert!(tem_mola(&p, comp, 0, &m, Tick(S)));
        // aplicar de novo troca a mola sem multiplicar os keyframes
        let n = p.comp(comp).unwrap().layers[0].props.prop("transform/scale").unwrap().keys.len();
        aplicar(&mut p, comp, 0, &m, Tick(S), Mola::SUAVE);
        let n2 = p.comp(comp).unwrap().layers[0].props.prop("transform/scale").unwrap().keys.len();
        assert_eq!(n, n2);
        let maior = (0..=15).map(|k| escala(&p, comp, 1.0 + k as f64 / 30.0)).fold(0.0, f64::max);
        assert!(maior < 110.0, "a mola suave passa pouco: {maior}");
        // remover volta aos dois keyframes
        assert_eq!(remover(&mut p, comp, 0, &m, Tick(S)), 1);
        assert_eq!(p.comp(comp).unwrap().layers[0].props.prop("transform/scale").unwrap().keys.len(), 2);
        assert!(!tem_mola(&p, comp, 0, &m, Tick(S)));
    }

    #[test]
    fn opacidade_nao_passa_de_100() {
        let (mut p, comp) = motion_texto(640, 360, (30, 1), 4.0, "Oi");
        let m = mapa();
        for prop in Prop::TODAS {
            propriedades::animar(&mut p, comp, 0, prop, &m, Tick(0), false);
        }
        propriedades::animar(&mut p, comp, 0, Prop::Opacidade, &m, Tick(0), true);
        propriedades::escrever(&mut p, comp, 0, Prop::Opacidade, &m, Tick(0), Valor::Um(0.0));
        propriedades::escrever(&mut p, comp, 0, Prop::Opacidade, &m, Tick(S / 2), Valor::Um(100.0));
        aplicar(&mut p, comp, 0, &m, Tick(0), Mola::ELASTICA);
        let pr = p.comp(comp).unwrap().layers[0].props.prop("transform/opacity").unwrap();
        assert!(pr.keys.iter().all(|k| k.value.as_f64() <= 100.0));
    }

    #[test]
    fn sem_proximo_keyframe_nada_muda() {
        let (mut p, comp) = com_dois_keys();
        assert_eq!(aplicar(&mut p, comp, 0, &mapa(), Tick(3 * S), Mola::POP), 0);
    }
}
