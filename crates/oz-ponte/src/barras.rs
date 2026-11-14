//! As barras das camadas na timeline do motion (como no After): aparar o começo e o fim
//! (in/out), deslizar a camada inteira no tempo (com a animação junto) e escalonar várias
//! camadas (cada uma entra alguns quadros depois da anterior). Tempos no relógio do vídeo.

use effectcraft_project::{ItemId as EcItemId, Project as EcProject};
use filmcraft_time::Tick;

use crate::timeline_motion::MapaTempo;

/// Um quadro do motion, em ticks.
fn quadro(p: &EcProject, comp: EcItemId) -> i64 {
    p.comp(comp).map_or(effectcraft_time::TICKS_PER_SECOND / 30, |c| effectcraft_time::TICKS_PER_SECOND * c.frame_rate.den.max(1) / c.frame_rate.num.max(1))
}

/// Encaixa no quadro do motion.
fn no_quadro(t: i64, q: i64) -> i64 {
    ((t as f64 / q as f64).round() as i64) * q
}

/// Muda o começo e/ou o fim da camada `i` (tempo do vídeo). A camada fica com pelo menos um
/// quadro e dentro do motion. Os keyframes não andam (é aparar, não deslizar).
pub fn aparar(p: &mut EcProject, comp: EcItemId, i: usize, mapa: &MapaTempo, inicio: Option<Tick>, fim: Option<Tick>) -> bool {
    let q = quadro(p, comp);
    let Some(c) = p.comp_mut(comp) else { return false };
    let dur = c.duration.0;
    let Some(l) = c.layers.get_mut(i) else { return false };
    let (ini0, fim0) = (l.in_point.0, l.out_point.0);
    if let Some(t) = inicio {
        let v = no_quadro(mapa.video_para_motion(t).0, q).clamp(0, l.out_point.0 - q);
        l.in_point = effectcraft_time::Tick(v);
    }
    if let Some(t) = fim {
        let v = no_quadro(mapa.video_para_motion(t).0, q).clamp(l.in_point.0 + q, dur);
        l.out_point = effectcraft_time::Tick(v);
    }
    (l.in_point.0, l.out_point.0) != (ini0, fim0)
}

/// Desliza a camada `i` inteira (começo, fim e keyframes) por `delta`, sem sair do motion.
/// Devolve quanto andou de fato.
pub fn deslizar(p: &mut EcProject, comp: EcItemId, i: usize, delta: Tick) -> Tick {
    let q = quadro(p, comp);
    let Some(c) = p.comp_mut(comp) else { return Tick(0) };
    let dur = c.duration.0;
    let Some(l) = c.layers.get_mut(i) else { return Tick(0) };
    let d = no_quadro(delta.0, q).clamp(-l.in_point.0, dur - l.out_point.0);
    if d == 0 {
        return Tick(0);
    }
    // os keyframes ficam no tempo da camada: mover o "start" leva a animação junto
    l.start_time = effectcraft_time::Tick(l.start_time.0 + d);
    l.in_point = effectcraft_time::Tick(l.in_point.0 + d);
    l.out_point = effectcraft_time::Tick(l.out_point.0 + d);
    Tick(d)
}

/// Escalona: na ordem dada, cada camada começa `passo` depois da anterior (a primeira fica
/// onde está). É o "Sequence Layers" do After, com sobreposição.
pub fn escalonar(p: &mut EcProject, comp: EcItemId, camadas: &[usize], passo: Tick) -> bool {
    let Some(c) = p.comp(comp) else { return false };
    let Some(base) = camadas.first().and_then(|i| c.layers.get(*i)).map(|l| l.in_point.0) else { return false };
    let alvos: Vec<(usize, i64)> = camadas.iter().enumerate().filter_map(|(k, i)| c.layers.get(*i).map(|l| (*i, base + passo.0 * k as i64 - l.in_point.0))).collect();
    let mut mudou = false;
    for (i, d) in alvos {
        mudou |= deslizar(p, comp, i, Tick(d)).0 != 0;
    }
    mudou
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::criar::{adicionar_texto, motion_texto};
    use crate::timeline_motion::faixas;

    const S: i64 = filmcraft_time::TICKS_PER_SECOND;

    fn mapa() -> MapaTempo {
        // o motion está aos 10 s do vídeo
        MapaTempo { inicio_clipe: Tick(10 * S), corte_inicio: Tick(0), duracao: Tick(4 * S) }
    }

    #[test]
    fn apara_o_comeco_e_o_fim_sem_virar_do_avesso() {
        let (mut p, comp) = motion_texto(1280, 720, (30, 1), 4.0, "Oi");
        let m = mapa();
        assert!(aparar(&mut p, comp, 0, &m, Some(Tick(11 * S)), Some(Tick(13 * S))));
        let f = &faixas(&p, comp, &m)[0];
        assert_eq!((f.inicio, f.fim), (Tick(11 * S), Tick(13 * S)));
        // passar do fim deixa um quadro; fora do motion fica na borda
        aparar(&mut p, comp, 0, &m, Some(Tick(20 * S)), None);
        let f = &faixas(&p, comp, &m)[0];
        assert_eq!(f.fim.0 - f.inicio.0, S / 30);
        aparar(&mut p, comp, 0, &m, Some(Tick(0)), Some(Tick(99 * S)));
        let f = &faixas(&p, comp, &m)[0];
        assert_eq!((f.inicio, f.fim), (Tick(10 * S), Tick(14 * S)));
    }

    #[test]
    fn deslizar_leva_os_keyframes_junto_e_para_na_borda() {
        let (mut p, comp) = motion_texto(1280, 720, (30, 1), 4.0, "Oi");
        let m = mapa();
        aparar(&mut p, comp, 0, &m, None, Some(Tick(12 * S)));
        let antes = faixas(&p, comp, &m)[0].clone();
        assert_eq!(deslizar(&mut p, comp, 0, Tick(S)), Tick(S));
        let depois = faixas(&p, comp, &m)[0].clone();
        assert_eq!(depois.inicio.0 - antes.inicio.0, S);
        assert_eq!(depois.keyframes.iter().map(|k| k.0 - S).collect::<Vec<_>>(), antes.keyframes.iter().map(|k| k.0).collect::<Vec<_>>());
        // só cabe mais 1 s até o fim do motion
        assert_eq!(deslizar(&mut p, comp, 0, Tick(5 * S)), Tick(S));
    }

    #[test]
    fn escalona_na_ordem_com_o_passo() {
        let (mut p, comp) = motion_texto(1280, 720, (30, 1), 4.0, "A");
        adicionar_texto(&mut p, comp, "B");
        adicionar_texto(&mut p, comp, "C");
        let m = mapa();
        for i in 0..3 {
            aparar(&mut p, comp, i, &m, None, Some(Tick(12 * S)));
        }
        let passo = Tick(3 * S / 30);
        assert!(escalonar(&mut p, comp, &[2, 1, 0], passo));
        let f = faixas(&p, comp, &m);
        assert_eq!(f[1].inicio.0 - f[2].inicio.0, passo.0);
        assert_eq!(f[0].inicio.0 - f[2].inicio.0, 2 * passo.0);
    }
}
