//! Alças no visor (o "feeling do Illustrator"): onde cada clipe está desenhado no quadro, para
//! clicar na imagem e selecionar, arrastar para mover e puxar os cantos para mudar a escala.
//! Sem interface: só geometria, em pixels da sequência.

use filmcraft_engine::Session;
use filmcraft_geom::Vec2;
use filmcraft_project::ClipId;
use filmcraft_time::Tick;

use crate::modelo::{Tipo, Trilha};

/// A caixa de um clipe no quadro: os 4 cantos (em sentido horário a partir do canto de cima à
/// esquerda da imagem de origem) e o centro, em pixels da sequência.
#[derive(Clone, Debug, PartialEq)]
pub struct Caixa {
    pub clip: ClipId,
    pub cantos: [[f64; 2]; 4],
}

impl Caixa {
    pub fn centro(&self) -> [f64; 2] {
        let (x, y) = self.cantos.iter().fold((0.0, 0.0), |(x, y), c| (x + c[0] / 4.0, y + c[1] / 4.0));
        [x, y]
    }

    /// O ponto está dentro da caixa (vale também com rotação).
    pub fn contem(&self, p: [f64; 2]) -> bool {
        let mut sinal = 0.0;
        for i in 0..4 {
            let (a, b) = (self.cantos[i], self.cantos[(i + 1) % 4]);
            let cruz = (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0]);
            if cruz != 0.0 {
                if sinal != 0.0 && cruz.signum() != sinal {
                    return false;
                }
                sinal = cruz.signum();
            }
        }
        true
    }
}

/// Caixas dos clipes visíveis no instante `t`, de cima para baixo (o primeiro é o que está por
/// cima na imagem). Áudio fica de fora.
pub fn caixas(s: &Session, trilhas: &[Trilha], t: Tick) -> Vec<Caixa> {
    let Some(seq) = s.active_sequence() else { return Vec::new() };
    let mut out = Vec::new();
    // `trilhas` já vem de cima para baixo (V3, V2, V1…)
    for tr in trilhas.iter().filter(|t| t.sigla.starts_with('V')) {
        for c in tr.clipes.iter().filter(|c| c.tipo != Tipo::Audio && c.inicio <= t && t < c.fim) {
            let Some((_, item)) = seq.find_item(c.id) else { continue };
            let Some(src) = s.source(item.item) else { continue };
            let Some(v) = src.info().video.as_ref() else { continue };
            let (w, h) = (f64::from(v.width), f64::from(v.height));
            let mt = item.source_time_at(t);
            let m = filmcraft_engine::render::motion_matrix(seq, item, (v.width, v.height), filmcraft_engine::render::source_par(&s.project, item.item), mt);
            let canto = |x: f64, y: f64| {
                let p = m.apply(Vec2::new(x, y));
                [p.x, p.y]
            };
            out.push(Caixa { clip: c.id, cantos: [canto(0.0, 0.0), canto(w, 0.0), canto(w, h), canto(0.0, h)] });
        }
    }
    out
}

/// A transformação de um clipe no instante `t`: leva pixels da imagem de origem (para um motion,
/// pixels da composição) para pixels da sequência. Devolve também o tamanho da origem.
pub fn matriz_do_clipe(s: &Session, clip: ClipId, t: Tick) -> Option<(filmcraft_geom::Affine, (u32, u32))> {
    let seq = s.active_sequence()?;
    let (_, item) = seq.find_item(clip)?;
    let src = s.source(item.item)?;
    let v = src.info().video.as_ref()?;
    let mt = item.source_time_at(t);
    let m = filmcraft_engine::render::motion_matrix(seq, item, (v.width, v.height), filmcraft_engine::render::source_par(&s.project, item.item), mt);
    Some((m, (v.width, v.height)))
}

/// O clipe de cima que está sob o ponto.
pub fn clipe_em(caixas: &[Caixa], p: [f64; 2]) -> Option<ClipId> {
    caixas.iter().find(|c| c.contem(p)).map(|c| c.clip)
}

/// Fator de escala ao puxar um canto: a distância do centro até o ponteiro agora, dividida pela
/// distância quando o arraste começou.
pub fn fator_escala(centro: [f64; 2], de: [f64; 2], para: [f64; 2]) -> f64 {
    let d = |p: [f64; 2]| ((p[0] - centro[0]).powi(2) + (p[1] - centro[1]).powi(2)).sqrt();
    let inicio = d(de);
    if inicio < 1.0 { 1.0 } else { d(para) / inicio }
}

/// Quanto o ponteiro girou em volta do centro, em graus (positivo = sentido horário na tela),
/// de -180 a 180.
pub fn giro(centro: [f64; 2], de: [f64; 2], para: [f64; 2]) -> f64 {
    let a = |p: [f64; 2]| (p[1] - centro[1]).atan2(p[0] - centro[0]);
    let mut d = (a(para) - a(de)).to_degrees();
    while d > 180.0 {
        d -= 360.0;
    }
    while d < -180.0 {
        d += 360.0;
    }
    d
}

/// Ângulo final do giro: com Shift, de 15 em 15 graus.
pub fn angulo_girado(inicio: f64, giro: f64, travar: bool) -> f64 {
    let v = inicio + giro;
    if travar { (v / 15.0).round() * 15.0 } else { (v * 10.0).round() / 10.0 }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modelo;
    use crate::propriedades_clipe;
    use oz_ponte::propriedades::{Prop, Valor};
    use serde_json::json;

    fn demo() -> (Session, Vec<Trilha>) {
        let mut s = oz_motor::nova_sessao();
        s.execute("file.openDemoProject", json!({})).unwrap();
        let t = modelo::trilhas(&s.project, s.active_sequence().unwrap());
        (s, t)
    }

    fn quadrado(x0: f64, y0: f64, x1: f64, y1: f64) -> Caixa {
        Caixa { clip: ClipId(1), cantos: [[x0, y0], [x1, y0], [x1, y1], [x0, y1]] }
    }

    #[test]
    fn contem_dentro_e_fora() {
        let c = quadrado(10.0, 10.0, 110.0, 60.0);
        assert!(c.contem([50.0, 30.0]));
        assert!(!c.contem([5.0, 30.0]));
        assert!(!c.contem([50.0, 70.0]));
        assert_eq!(c.centro(), [60.0, 35.0]);
    }

    #[test]
    fn fator_de_escala_pelo_canto() {
        assert_eq!(fator_escala([0.0, 0.0], [10.0, 0.0], [20.0, 0.0]), 2.0);
        assert_eq!(fator_escala([0.0, 0.0], [10.0, 0.0], [5.0, 0.0]), 0.5);
    }

    #[test]
    fn video_no_canto_da_demo_fica_por_cima_e_menor_que_o_quadro() {
        let (s, t) = demo();
        let seq = s.active_sequence().unwrap();
        let (w, h) = (f64::from(seq.settings.width), f64::from(seq.settings.height));
        let v2 = t.iter().find(|t| t.sigla == "V2").unwrap().clipes[0].clone();
        let meio = Tick((v2.inicio.0 + v2.fim.0) / 2);
        let cx = caixas(&s, &t, meio);
        let pip = cx.iter().find(|c| c.clip == v2.id).expect("a caixa do vídeo do canto");
        let [x, y] = pip.centro();
        assert!(x > w / 2.0 && y > h / 2.0, "fica no canto de baixo à direita: {x},{y}");
        // clicar no centro dele pega ele, não o vídeo de baixo (que ocupa o quadro todo)
        assert_eq!(clipe_em(&cx, [x, y]), Some(v2.id));
        // clicar no canto de cima à esquerda pega outro clipe (o de baixo)
        let outro = clipe_em(&cx, [10.0, 10.0]);
        assert!(outro.is_some() && outro != Some(v2.id));
    }

    #[test]
    fn caixa_acompanha_a_escala() {
        let (mut s, t) = demo();
        let v1 = t.iter().find(|t| t.sigla == "V1").unwrap().clipes[0].clone();
        let meio = Tick((v1.inicio.0 + v1.fim.0) / 2);
        let largura = |s: &Session| {
            let c = caixas(s, &t, meio).into_iter().find(|c| c.clip == v1.id).unwrap();
            c.cantos[1][0] - c.cantos[0][0]
        };
        let antes = largura(&s);
        propriedades_clipe::escrever(&mut s, v1.id, Prop::Escala, meio, Valor::Um(50.0), true).unwrap();
        assert!((largura(&s) - antes / 2.0).abs() < 1.0, "metade da largura");
    }

    #[test]
    fn giro_em_volta_do_centro() {
        let c = [100.0, 100.0];
        assert!((giro(c, [200.0, 100.0], [100.0, 200.0]) - 90.0).abs() < 1e-9, "da direita para baixo = horário");
        assert!((giro(c, [200.0, 100.0], [100.0, 0.0]) + 90.0).abs() < 1e-9);
        assert!((giro(c, [0.0, 99.0], [0.0, 101.0]).abs() - 1.15).abs() < 0.1, "passa pelo 180 sem pular");
        assert_eq!(angulo_girado(10.0, 37.0, true), 45.0);
        assert_eq!(angulo_girado(10.0, 3.04, false), 13.0);
    }
}
