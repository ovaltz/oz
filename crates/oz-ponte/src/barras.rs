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

/// Muda a duração do motion inteiro para `nova` (tempo do motion), como esticar o clipe na
/// timeline: a entrada fica no começo e a saída vai para o fim novo. Camadas que iam até o fim
/// acompanham; keyframes depois da metade (a saída) andam junto; os da primeira metade (a
/// entrada) ficam; camadas que só começam depois da metade andam inteiras. Encolher faz o
/// contrário, até um pouco depois da metade (para a saída não passar por cima da entrada).
/// Devolve a duração que ficou.
pub fn esticar_motion(p: &mut EcProject, comp: EcItemId, nova: Tick) -> Option<Tick> {
    let q = quadro(p, comp);
    let c = p.comp_mut(comp)?;
    let velha = c.duration.0;
    // onde termina a entrada e começa a saída: no meio do maior intervalo sem keyframes (sem
    // keyframes, na metade). Assim esticar e encolher de volta dá o mesmo resultado.
    let mut tempos: Vec<i64> = vec![0, velha];
    for l in &c.layers {
        tempos.push(l.in_point.0.clamp(0, velha));
        l.props.walk("", &mut |_, pr| {
            for k in &pr.keys {
                tempos.push(l.comp_time(k.time).0.clamp(0, velha));
            }
        });
    }
    tempos.sort_unstable();
    tempos.dedup();
    let metade = if tempos.len() > 2 {
        let (a, b) = tempos.windows(2).map(|w| (w[0], w[1])).max_by_key(|(a, b)| b - a).unwrap_or((0, velha));
        if b - a > 0 && (a, b) != (0, velha) { (a + b) / 2 } else { velha / 2 }
    } else {
        velha / 2
    };
    // o que anda (a saída) não pode passar para antes do que fica (a entrada)
    let ultimo_que_fica = tempos.iter().copied().filter(|t| *t <= metade).max().unwrap_or(0);
    let primeiro_que_anda = tempos.iter().copied().filter(|t| *t > metade).min().unwrap_or(velha);
    let nova = no_quadro(nova.0, q).max(velha - (primeiro_que_anda - ultimo_que_fica) + q).max(q);
    let d = nova - velha;
    if d == 0 {
        return Some(Tick(velha));
    }
    for l in &mut c.layers {
        if l.in_point.0 >= metade {
            // a camada inteira é da saída: anda junto (com a animação)
            l.start_time = effectcraft_time::Tick(l.start_time.0 + d);
            l.in_point = effectcraft_time::Tick(l.in_point.0 + d);
            l.out_point = effectcraft_time::Tick(l.out_point.0 + d);
            continue;
        }
        let (start, stretch) = (l.start_time.0, l.stretch);
        let comp_t = |t: i64| if (stretch - 100.0).abs() < 1e-9 { start + t } else { start + (t as f64 * stretch / 100.0) as i64 };
        let dl = if (stretch - 100.0).abs() < 1e-9 { d } else { (d as f64 * 100.0 / stretch) as i64 };
        l.props.walk_mut(&mut |pr| {
            for k in &mut pr.keys {
                if comp_t(k.time.0) > metade {
                    k.time = effectcraft_time::Tick(k.time.0 + dl);
                }
            }
        });
        if l.out_point.0 >= velha - q {
            l.out_point = effectcraft_time::Tick(nova);
        } else if l.out_point.0 > metade {
            l.out_point = effectcraft_time::Tick(l.out_point.0 + d);
        }
    }
    c.duration = effectcraft_time::Tick(nova);
    Some(Tick(nova))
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

    #[test]
    fn esticar_leva_a_saida_para_o_fim_e_a_entrada_fica() {
        use crate::propriedades::{self, Prop, Valor};
        let (mut p, comp) = motion_texto(1920, 1080, (30, 1), 3.0, "A");
        // entrada em 0,5 s e saída em 2,5 s (keyframes de opacidade)
        let m = MapaTempo { inicio_clipe: Tick(0), corte_inicio: Tick(0), duracao: Tick(3 * S) };
        propriedades::animar(&mut p, comp, 0, Prop::Opacidade, &m, Tick(S / 2), true);
        propriedades::escrever(&mut p, comp, 0, Prop::Opacidade, &m, Tick(S / 2), Valor::Um(100.0));
        propriedades::escrever(&mut p, comp, 0, Prop::Opacidade, &m, Tick(5 * S / 2), Valor::Um(0.0));
        let antes = propriedades::keys(&p, comp, 0, Prop::Opacidade, &m);
        assert_eq!(esticar_motion(&mut p, comp, Tick(8 * S)), Some(Tick(8 * S)));
        let c = p.comp(comp).unwrap();
        assert_eq!(c.duration.0, 8 * S);
        assert_eq!(c.layers[0].out_point.0, 8 * S, "a camada vai até o fim novo");
        let m8 = MapaTempo { duracao: Tick(8 * S), ..m };
        let depois = propriedades::keys(&p, comp, 0, Prop::Opacidade, &m8);
        assert!(depois.contains(&antes[0]), "a entrada não muda: {depois:?}");
        assert!(depois.contains(&Tick(antes[antes.len() - 1].0 + 5 * S)), "a saída vai 5 s para frente: {depois:?}");
        // encolher de volta
        esticar_motion(&mut p, comp, Tick(3 * S));
        assert_eq!(propriedades::keys(&p, comp, 0, Prop::Opacidade, &m), antes);
    }
}
