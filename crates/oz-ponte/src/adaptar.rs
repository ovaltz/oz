//! Adaptar um motion a outro tamanho de quadro (um preset 16:9 num projeto 9:16, por exemplo).
//!
//! - Fundo de tela cheia (forma do tamanho do quadro) estica para o quadro novo.
//! - Os outros elementos ficam presos à borda mais perto: o que estava no terço esquerdo continua
//!   à mesma distância da esquerda, o do meio continua no meio, o da direita perto da direita (e o
//!   mesmo no alto, no meio e embaixo).
//! - Se o conteúdo não cabe na largura (ou altura) nova, tudo diminui na mesma proporção.
//!
//! A animação vai junto: a posição anda inteira (valor e keyframes) e a escala multiplica.

use effectcraft_keyframe::Value;
use effectcraft_project::{ItemId as EcItemId, Project as EcProject};

use crate::formas;
use crate::propriedades::{self, Prop};

/// Folga mínima das bordas no quadro novo, em fração do lado menor.
const FOLGA: f64 = 0.05;

/// Muda o motion para `largura` × `altura`. Devolve `false` se não deu (sem composição).
pub fn adaptar(p: &mut EcProject, comp: EcItemId, largura: u32, altura: u32) -> bool {
    let Some(c) = p.comp(comp) else { return false };
    let (w, h) = (f64::from(c.width), f64::from(c.height));
    let (w2, h2) = (f64::from(largura), f64::from(altura));
    if (w, h) == (w2, h2) {
        return true;
    }
    // onde cada camada está quando a entrada já terminou
    let t = effectcraft_time::Tick((c.duration.0 as f64 * 0.6) as i64);
    let caixas = crate::timeline_motion::caixas_camadas(p, comp, t);
    let n = c.layers.len();
    let tela_cheia: Vec<bool> = (0..n).map(|i| formas::ler_forma(p, comp, i).is_some_and(|f| f.tipo != formas::TipoForma::Desenho && f.largura >= w * 0.98 && f.altura >= h * 0.98)).collect();
    // o tamanho do conteúdo (sem os fundos) decide se precisa diminuir
    let (mut x0, mut y0, mut x1, mut y1) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
    for (i, cantos) in &caixas {
        if tela_cheia.get(*i).copied().unwrap_or(false) {
            continue;
        }
        for k in cantos {
            (x0, y0, x1, y1) = (x0.min(k[0]), y0.min(k[1]), x1.max(k[0]), y1.max(k[1]));
        }
    }
    let folga = FOLGA * w2.min(h2);
    let k = if x1 > x0 { ((w2 - 2.0 * folga) / (x1 - x0)).min((h2 - 2.0 * folga) / (y1 - y0)).min(1.0) } else { 1.0 };
    // presa à borda: terço esquerdo / meio / terço direito
    let mapear = |v: f64, lado: f64, lado2: f64| {
        let rel = v / lado;
        if rel < 1.0 / 3.0 {
            v * k
        } else if rel > 2.0 / 3.0 {
            lado2 - (lado - v) * k
        } else {
            lado2 / 2.0 + (v - lado / 2.0) * k
        }
    };
    let mapa = crate::timeline_motion::MapaTempo { inicio_clipe: filmcraft_time::Tick::ZERO, corte_inicio: filmcraft_time::Tick::ZERO, duracao: filmcraft_time::Tick(c.duration.0) };
    let tv = filmcraft_time::Tick(t.0);
    for (i, cantos) in caixas {
        let Some(propriedades::Valor::XY(px, py)) = propriedades::ler(p, comp, i, Prop::Posicao, &mapa, tv).map(|e| e.valor) else { continue };
        if tela_cheia[i] {
            if let Some(mut f) = formas::ler_forma(p, comp, i) {
                (f.largura, f.altura) = (w2, h2);
                formas::escrever_forma(p, comp, i, &f);
            }
            // a forma é desenhada em volta da posição: o centro vai para o centro novo
            let centro = [cantos.iter().map(|k| k[0]).sum::<f64>() / 4.0, cantos.iter().map(|k| k[1]).sum::<f64>() / 4.0];
            propriedades::deslocar(p, comp, i, w2 / 2.0 - centro[0], h2 / 2.0 - centro[1]);
            continue;
        }
        let centro = [cantos.iter().map(|k| k[0]).sum::<f64>() / 4.0, cantos.iter().map(|k| k[1]).sum::<f64>() / 4.0];
        if k < 1.0 {
            escalar(p, comp, i, k);
        }
        // depois de escalar em volta da posição, o centro fica em P + (c - P)·k
        let depois = [px + (centro[0] - px) * k, py + (centro[1] - py) * k];
        let alvo = [mapear(centro[0], w, w2), mapear(centro[1], h, h2)];
        propriedades::deslocar(p, comp, i, alvo[0] - depois[0], alvo[1] - depois[1]);
    }
    if let Some(c) = p.comp_mut(comp) {
        c.width = largura;
        c.height = altura;
    }
    true
}

/// Multiplica a escala da camada (valor e keyframes) por `k`.
fn escalar(p: &mut EcProject, comp: EcItemId, i: usize, k: f64) {
    let Some(l) = p.comp_mut(comp).and_then(|c| c.layers.get_mut(i)) else { return };
    let Some(pr) = l.props.prop_mut(Prop::Escala.caminho()) else { return };
    let vezes = |v: &mut Value| match v {
        Value::Vec3([x, y, _]) | Value::Vec2([x, y]) => {
            *x *= k;
            *y *= k;
        }
        Value::Scalar(s) => *s *= k,
        _ => {}
    };
    vezes(&mut pr.value);
    for kf in &mut pr.keys {
        vezes(&mut kf.value);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::criar;

    /// Tarja no canto de baixo à esquerda + fundo de tela cheia, em 1920×1080.
    fn tarja() -> (EcProject, EcItemId) {
        let (mut p, comp) = formas::motion_forma(1920, 1080, (30, 1), 3.0, formas::TipoForma::Retangulo);
        let mut f = formas::ler_forma(&p, comp, 0).unwrap();
        (f.largura, f.altura) = (1920.0, 1080.0);
        formas::escrever_forma(&mut p, comp, 0, &f);
        formas::adicionar_forma(&mut p, comp, formas::TipoForma::Retangulo).unwrap();
        let mut b = formas::ler_forma(&p, comp, 0).unwrap();
        (b.largura, b.altura) = (640.0, 100.0);
        formas::escrever_forma(&mut p, comp, 0, &b);
        criar::aplicar_entrada(&mut p, comp, 0, criar::Entrada::Deslizar);
        propriedades::deslocar(&mut p, comp, 0, 440.0 - 960.0, 900.0 - 540.0);
        (p, comp)
    }

    fn caixa(p: &EcProject, comp: EcItemId, i: usize) -> [f64; 4] {
        let c = p.comp(comp).unwrap();
        let t = effectcraft_time::Tick((c.duration.0 as f64 * 0.6) as i64);
        let (_, k) = crate::timeline_motion::caixas_camadas(p, comp, t).into_iter().find(|(j, _)| *j == i).unwrap();
        [k.iter().map(|v| v[0]).fold(f64::MAX, f64::min), k.iter().map(|v| v[1]).fold(f64::MAX, f64::min), k.iter().map(|v| v[0]).fold(f64::MIN, f64::max), k.iter().map(|v| v[1]).fold(f64::MIN, f64::max)]
    }

    #[test]
    fn tarja_16_9_vira_9_16_presa_embaixo_a_esquerda() {
        let (mut p, comp) = tarja();
        let antes = caixa(&p, comp, 0);
        assert!(adaptar(&mut p, comp, 1080, 1920));
        let c = p.comp(comp).unwrap();
        assert_eq!((c.width, c.height), (1080, 1920));
        let [x0, y0, x1, y1] = caixa(&p, comp, 0);
        assert!((x0 - antes[0]).abs() < 1.0 && (x1 - x0 - 640.0).abs() < 1.0, "cabe: mesma distância da esquerda e mesmo tamanho: {x0} {x1}");
        assert!((1920.0 - y1 - (1080.0 - antes[3])).abs() < 1.0, "mesma distância de baixo: {y0} {y1}");
        // o fundo estica para o quadro novo
        let f = formas::ler_forma(&p, comp, 1).unwrap();
        assert_eq!((f.largura, f.altura), (1080.0, 1920.0));
        let [a, b, cc, d] = caixa(&p, comp, 1);
        assert!(a.abs() < 1.0 && b.abs() < 1.0 && (cc - 1080.0).abs() < 1.0 && (d - 1920.0).abs() < 1.0, "{a} {b} {cc} {d}");
    }

    #[test]
    fn titulo_largo_diminui_para_caber_e_fica_no_meio() {
        let (mut p, comp) = formas::motion_forma(1920, 1080, (30, 1), 3.0, formas::TipoForma::Retangulo);
        let mut f = formas::ler_forma(&p, comp, 0).unwrap();
        (f.largura, f.altura) = (1600.0, 200.0);
        formas::escrever_forma(&mut p, comp, 0, &f);
        criar::aplicar_entrada(&mut p, comp, 0, criar::Entrada::Escala);
        assert!(adaptar(&mut p, comp, 1080, 1920));
        let [x0, _, x1, _] = caixa(&p, comp, 0);
        assert!(x0 >= 50.0 && x1 <= 1030.0, "cabe com folga: {x0} {x1}");
        assert!(((x0 + x1) / 2.0 - 540.0).abs() < 1.0, "no meio");
        assert!((x1 - x0 - (1080.0 - 2.0 * 54.0)).abs() < 2.0, "o maior que cabe: {}", x1 - x0);
    }
}
