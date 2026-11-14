//! A timeline de motion "por cima" do vídeo.
//!
//! Quando o usuário dá dois cliques num clipe de motion, abre uma timeline só do motion,
//! mas com a régua no tempo do **vídeo inteiro**: embaixo fica o vídeo completo como uma
//! faixa única de referência, e as camadas do motion aparecem alinhadas com o ponto em que
//! o clipe está na timeline principal. Editar um keyframe "aos 12 s do vídeo" grava no
//! tempo do motion correspondente.
//!
//! Aqui fica só a conta de tempo e a lista de faixas a desenhar, sem interface, para
//! poder ser testada sozinha.

use effectcraft_project::{ItemId as EcItemId, Project as EcProject};
use filmcraft_time::Tick;

/// Onde o clipe de motion está na timeline principal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MapaTempo {
    /// Começo do clipe na timeline principal.
    pub inicio_clipe: Tick,
    /// Quanto do começo do motion foi cortado (o "source in" do clipe).
    pub corte_inicio: Tick,
    /// Duração do clipe na timeline principal.
    pub duracao: Tick,
}

impl MapaTempo {
    /// Tempo do vídeo → tempo do motion.
    pub fn video_para_motion(&self, t: Tick) -> Tick {
        Tick(t.0 - self.inicio_clipe.0 + self.corte_inicio.0)
    }
    /// Tempo do motion → tempo do vídeo.
    pub fn motion_para_video(&self, t: Tick) -> Tick {
        Tick(t.0 - self.corte_inicio.0 + self.inicio_clipe.0)
    }
    /// Fim do clipe na timeline principal.
    pub fn fim_clipe(&self) -> Tick {
        Tick(self.inicio_clipe.0 + self.duracao.0)
    }
    /// Se o motion aparece neste ponto do vídeo (fora disso a timeline mostra a área escurecida).
    pub fn visivel_em(&self, t: Tick) -> bool {
        t >= self.inicio_clipe && t < self.fim_clipe()
    }
}

/// Uma camada do motion pronta para desenhar, já no tempo do vídeo.
#[derive(Clone, Debug, PartialEq)]
pub struct FaixaCamada {
    pub nome: String,
    pub inicio: Tick,
    pub fim: Tick,
    /// Keyframes de todas as propriedades da camada, sem repetir o mesmo instante.
    pub keyframes: Vec<Tick>,
}

/// As camadas da composição, de cima para baixo, com início, fim e keyframes no tempo do vídeo.
pub fn faixas(projeto: &EcProject, comp: EcItemId, mapa: &MapaTempo) -> Vec<FaixaCamada> {
    let Some(c) = projeto.comp(comp) else { return Vec::new() };
    c.layers
        .iter()
        .map(|l| {
            let mut keys = Vec::new();
            l.props.walk("", &mut |_, p| {
                for k in &p.keys {
                    keys.push(mapa.motion_para_video(Tick(l.comp_time(k.time).0)));
                }
            });
            keys.sort();
            keys.dedup();
            FaixaCamada { nome: l.name.clone(), inicio: mapa.motion_para_video(Tick(l.in_point.0)), fim: mapa.motion_para_video(Tick(l.out_point.0)), keyframes: keys }
        })
        .collect()
}

/// Move os keyframes de uma camada que estão num instante do vídeo (`de`) para outro (`para`),
/// em todas as propriedades da camada de uma vez (é o que a timeline mostra como um losango só).
/// Devolve quantos keyframes mudaram. Não deixa o keyframe sair de dentro da camada nem cair em
/// cima de outro keyframe da mesma propriedade.
pub fn mover_keyframes(projeto: &mut EcProject, comp: EcItemId, camada: usize, mapa: &MapaTempo, de: Tick, para: Tick) -> usize {
    let Some(c) = projeto.comp_mut(comp) else { return 0 };
    let Some(l) = c.layers.get_mut(camada) else { return 0 };
    let tempo_camada = |l: &effectcraft_project::Layer, t: Tick| l.layer_time(effectcraft_time::Tick(mapa.video_para_motion(t).0));
    let (origem, mut destino) = (tempo_camada(l, de), tempo_camada(l, para));
    let (min, max) = (l.layer_time(l.in_point), l.layer_time(l.out_point));
    destino = destino.max(min).min(max);
    if origem == destino {
        return 0;
    }
    // tolerância de meio quadro de 60 fps: o losango foi desenhado a partir do tempo arredondado
    let tolerancia = effectcraft_time::TICKS_PER_SECOND / 120;
    let mut mudou = 0;
    l.props.walk_mut(&mut |p| {
        let Some(i) = p.keys.iter().position(|k| (k.time.0 - origem.0).abs() <= tolerancia) else { return };
        if p.keys.iter().any(|k| k.time == destino) {
            return;
        }
        p.keys[i].time = destino;
        p.keys.sort_by_key(|k| k.time);
        mudou += 1;
    });
    mudou
}

#[cfg(test)]
mod tests {
    use super::*;
    use filmcraft_time::TICKS_PER_SECOND;

    fn s(seg: f64) -> Tick {
        Tick((seg * TICKS_PER_SECOND as f64) as i64)
    }

    #[test]
    fn tempo_vai_e_volta_entre_video_e_motion() {
        // clipe começa aos 10 s do vídeo, com o primeiro 1 s do motion cortado
        let m = MapaTempo { inicio_clipe: s(10.0), corte_inicio: s(1.0), duracao: s(4.0) };
        assert_eq!(m.video_para_motion(s(10.0)), s(1.0));
        assert_eq!(m.video_para_motion(s(12.5)), s(3.5));
        assert_eq!(m.motion_para_video(s(1.0)), s(10.0));
        assert_eq!(m.motion_para_video(m.video_para_motion(s(13.2))), s(13.2));
    }

    #[test]
    fn visivel_so_dentro_do_clipe() {
        let m = MapaTempo { inicio_clipe: s(10.0), corte_inicio: Tick::ZERO, duracao: s(4.0) };
        assert!(!m.visivel_em(s(9.99)));
        assert!(m.visivel_em(s(10.0)));
        assert!(m.visivel_em(s(13.99)));
        assert!(!m.visivel_em(s(14.0)), "o fim do clipe já é fora");
    }

    fn tarja() -> (EcProject, EcItemId) {
        let p = effectcraft_engine::demo::demo_project();
        let comp = p.items.values().find(|i| i.name == "Lower Third" && p.comp(i.id).is_some()).unwrap().id;
        (p, comp)
    }

    #[test]
    fn arrastar_keyframe_move_no_tempo_do_motion() {
        let (mut p, comp) = tarja();
        let mapa = MapaTempo { inicio_clipe: s(10.0), corte_inicio: Tick::ZERO, duracao: Tick(p.comp(comp).unwrap().duration.0) };
        let antes = faixas(&p, comp, &mapa);
        let (i, f) = antes.iter().enumerate().find(|(_, f)| f.keyframes.len() >= 2).expect("camada animada");
        let de = f.keyframes[1];
        let para = Tick(de.0 + s(0.5).0);
        assert!(mover_keyframes(&mut p, comp, i, &mapa, de, para) > 0);
        let depois = faixas(&p, comp, &mapa);
        assert!(depois[i].keyframes.contains(&para), "{:?}", depois[i].keyframes);
        assert!(!depois[i].keyframes.contains(&de));
        assert_eq!(depois[i].keyframes[0], f.keyframes[0], "o outro keyframe não mexe");
    }

    #[test]
    fn apagar_keyframes_no_instante() {
        let (mut p, comp) = tarja();
        let mapa = MapaTempo { inicio_clipe: Tick::ZERO, corte_inicio: Tick::ZERO, duracao: Tick(p.comp(comp).unwrap().duration.0) };
        let antes = faixas(&p, comp, &mapa);
        let (i, f) = antes.iter().enumerate().find(|(_, f)| f.keyframes.len() >= 2).unwrap();
        assert!(apagar_keyframes(&mut p, comp, i, &mapa, f.keyframes[0]) > 0);
        let depois = faixas(&p, comp, &mapa);
        assert!(!depois[i].keyframes.contains(&f.keyframes[0]));
        assert!(depois[i].keyframes.contains(&f.keyframes[1]), "o outro fica");
    }

    #[test]
    fn keyframe_nao_sai_da_camada() {
        let (mut p, comp) = tarja();
        let mapa = MapaTempo { inicio_clipe: Tick::ZERO, corte_inicio: Tick::ZERO, duracao: Tick(p.comp(comp).unwrap().duration.0) };
        let antes = faixas(&p, comp, &mapa);
        let (i, f) = antes.iter().enumerate().find(|(_, f)| !f.keyframes.is_empty()).unwrap();
        mover_keyframes(&mut p, comp, i, &mapa, f.keyframes[0], s(-50.0));
        let depois = faixas(&p, comp, &mapa);
        assert!(depois[i].keyframes.iter().all(|k| *k >= depois[i].inicio), "{:?}", depois[i]);
    }

    #[test]
    fn camadas_da_tarja_ficam_alinhadas_ao_video() {
        let p = effectcraft_engine::demo::demo_project();
        let comp = p.items.values().find(|i| i.name == "Lower Third" && p.comp(i.id).is_some()).unwrap().id;
        let c = p.comp(comp).unwrap();
        let em_zero = faixas(&p, comp, &MapaTempo { inicio_clipe: Tick::ZERO, corte_inicio: Tick::ZERO, duracao: Tick(c.duration.0) });
        let em_dez = faixas(&p, comp, &MapaTempo { inicio_clipe: s(10.0), corte_inicio: Tick::ZERO, duracao: Tick(c.duration.0) });

        assert_eq!(em_zero.len(), c.layers.len());
        assert!(em_zero.iter().any(|f| !f.keyframes.is_empty()), "a tarja é animada");
        // mover o clipe 10 s para frente move tudo 10 s, camada por camada, keyframe por keyframe
        for (a, b) in em_zero.iter().zip(&em_dez) {
            assert_eq!(b.inicio.0 - a.inicio.0, s(10.0).0, "{}", a.nome);
            assert_eq!(b.fim.0 - a.fim.0, s(10.0).0);
            let desloc: Vec<i64> = a.keyframes.iter().zip(&b.keyframes).map(|(x, y)| y.0 - x.0).collect();
            assert!(desloc.iter().all(|d| *d == s(10.0).0));
        }
    }
}

/// Apaga os keyframes de uma camada que estão num instante do vídeo (em todas as propriedades,
/// como o losango único da timeline). Devolve quantos saíram.
pub fn apagar_keyframes(projeto: &mut EcProject, comp: EcItemId, camada: usize, mapa: &MapaTempo, t: Tick) -> usize {
    let Some(l) = projeto.comp_mut(comp).and_then(|c| c.layers.get_mut(camada)) else { return 0 };
    let alvo = l.layer_time(effectcraft_time::Tick(mapa.video_para_motion(t).0));
    let tolerancia = effectcraft_time::TICKS_PER_SECOND / 120;
    let mut n = 0;
    l.props.walk_mut(&mut |p| {
        let antes = p.keys.len();
        p.keys.retain(|k| (k.time.0 - alvo.0).abs() > tolerancia);
        let tirou = antes - p.keys.len();
        if tirou > 0 && p.keys.is_empty() {
            // sem keyframes, a propriedade fica com o valor daquele instante
            p.value = p.value_at(alvo);
        }
        n += tirou;
    });
    n
}

/// A caixa de cada camada visível no instante `t` (tempo do motion), em pixels da composição:
/// (índice da camada, 4 cantos). A primeira da lista é a de cima.
pub fn caixas_camadas(projeto: &EcProject, comp: EcItemId, t: effectcraft_time::Tick) -> Vec<(usize, [[f64; 2]; 4])> {
    let Some(c) = projeto.comp(comp) else { return Vec::new() };
    let ctx = effectcraft_render::EvalCtx::new(projeto, comp, c, t);
    c.layers
        .iter()
        .enumerate()
        .filter(|(_, l)| l.is_active_at(t) && l.switches.video)
        .filter_map(|(i, l)| {
            let [x0, y0, x1, y1] = effectcraft_render::content_bounds(&ctx, l)?;
            if x1 <= x0 || y1 <= y0 {
                return None;
            }
            let (m, _) = ctx.layer_to_comp(l);
            let canto = |x: f64, y: f64| {
                let p = m.apply(effectcraft_geom::vec2(x, y));
                [p.x, p.y]
            };
            Some((i, [canto(x0, y0), canto(x1, y0), canto(x1, y1), canto(x0, y1)]))
        })
        .collect()
}

/// Como [`caixas_camadas`], com os **nulos** também (um quadrado de 100×100 na âncora, como o
/// After desenha): o nulo não tem pixels, mas precisa ser clicado e arrastado no visor para levar
/// os filhos (BUG-0013). Só para a seleção no visor; a adaptação de conteúdo usa a outra.
pub fn caixas_para_selecao(projeto: &EcProject, comp: EcItemId, t: effectcraft_time::Tick) -> Vec<(usize, [[f64; 2]; 4])> {
    let mut v = caixas_camadas(projeto, comp, t);
    let Some(c) = projeto.comp(comp) else { return v };
    let ctx = effectcraft_render::EvalCtx::new(projeto, comp, c, t);
    for (i, l) in c.layers.iter().enumerate() {
        if !matches!(l.source, effectcraft_project::LayerSource::Null) || !l.is_active_at(t) || !l.switches.video {
            continue;
        }
        let (m, _) = ctx.layer_to_comp(l);
        let canto = |x: f64, y: f64| {
            let p = m.apply(effectcraft_geom::vec2(x, y));
            [p.x, p.y]
        };
        v.push((i, [canto(0.0, 0.0), canto(100.0, 0.0), canto(100.0, 100.0), canto(0.0, 100.0)]));
    }
    v.sort_by_key(|(i, _)| *i);
    v
}

#[cfg(test)]
mod tests_caixas {
    use super::*;

    #[test]
    fn caixa_do_texto_fica_onde_o_texto_esta() {
        let (p, comp) = crate::criar::motion_texto(1920, 1080, (30, 1), 3.0, "Teste");
        let t = effectcraft_time::Tick(effectcraft_time::TICKS_PER_SECOND); // depois da entrada
        let cx = caixas_camadas(&p, comp, t);
        assert_eq!(cx.len(), 1);
        let (_, k) = cx[0];
        let centro = [(k[0][0] + k[2][0]) / 2.0, (k[0][1] + k[2][1]) / 2.0];
        assert!((centro[0] - 960.0).abs() < 60.0, "centralizado na horizontal: {centro:?}");
        assert!((centro[1] - 540.0).abs() < 120.0, "perto do meio na vertical: {centro:?}");
        assert!(k[1][0] - k[0][0] > 100.0, "largura de texto de verdade");
    }

    #[test]
    fn camada_fora_do_tempo_nao_tem_caixa() {
        let p = effectcraft_engine::demo::demo_project();
        let comp = p.items.values().find(|i| i.name == "Lower Third" && p.comp(i.id).is_some()).unwrap().id;
        let c = p.comp(comp).unwrap();
        let depois = effectcraft_time::Tick(c.duration.0 + effectcraft_time::TICKS_PER_SECOND);
        assert!(caixas_camadas(&p, comp, depois).is_empty());
    }
}
