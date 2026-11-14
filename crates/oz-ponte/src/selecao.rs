//! Vários elementos do motion de uma vez (o "feeling do Illustrator"): a caixa do grupo, quem
//! fica dentro de uma seleção por caixa, alinhar e distribuir, e mover / escalar / girar o grupo
//! em volta do centro. Sem interface: só a conta, em pixels da composição.

use effectcraft_project::{ItemId as EcItemId, Project as EcProject};
use filmcraft_time::Tick;

use crate::propriedades::{self, Prop, Valor};
use crate::timeline_motion::MapaTempo;

pub type Cantos = [[f64; 2]; 4];

/// Retângulo alinhado aos eixos: [x0, y0, x1, y1].
pub type Ret = [f64; 4];

pub fn ret_de(c: &Cantos) -> Ret {
    let xs = c.iter().map(|p| p[0]);
    let ys = c.iter().map(|p| p[1]);
    [xs.clone().fold(f64::INFINITY, f64::min), ys.clone().fold(f64::INFINITY, f64::min), xs.fold(f64::NEG_INFINITY, f64::max), ys.fold(f64::NEG_INFINITY, f64::max)]
}

/// A caixa que abraça todas as caixas.
pub fn ret_do_grupo<'a>(caixas: impl IntoIterator<Item = &'a Cantos>) -> Option<Ret> {
    caixas.into_iter().map(ret_de).reduce(|a, b| [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])])
}

pub fn cantos_de(r: Ret) -> Cantos {
    [[r[0], r[1]], [r[2], r[1]], [r[2], r[3]], [r[0], r[3]]]
}

pub fn centro(r: Ret) -> [f64; 2] {
    [(r[0] + r[2]) / 2.0, (r[1] + r[3]) / 2.0]
}

/// Quem a caixa de seleção pega: basta encostar (como no After e no Illustrator).
pub fn dentro_da_caixa(caixas: &[(usize, Cantos)], a: [f64; 2], b: [f64; 2]) -> Vec<usize> {
    let sel = [a[0].min(b[0]), a[1].min(b[1]), a[0].max(b[0]), a[1].max(b[1])];
    caixas
        .iter()
        .filter(|(_, c)| {
            let r = ret_de(c);
            r[0] <= sel[2] && r[2] >= sel[0] && r[1] <= sel[3] && r[3] >= sel[1]
        })
        .map(|(i, _)| *i)
        .collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Alinhar {
    Esquerda,
    CentroH,
    Direita,
    Topo,
    CentroV,
    Base,
}

impl Alinhar {
    pub const TODOS: [Alinhar; 6] = [Alinhar::Esquerda, Alinhar::CentroH, Alinhar::Direita, Alinhar::Topo, Alinhar::CentroV, Alinhar::Base];
    pub fn nome(self) -> &'static str {
        match self {
            Alinhar::Esquerda => "Alinhar à esquerda",
            Alinhar::CentroH => "Centralizar na horizontal",
            Alinhar::Direita => "Alinhar à direita",
            Alinhar::Topo => "Alinhar em cima",
            Alinhar::CentroV => "Centralizar na vertical",
            Alinhar::Base => "Alinhar embaixo",
        }
    }
}

/// Quanto cada elemento anda para alinhar. `quadro`: alinhar ao vídeo (largura, altura) em vez de
/// à seleção (com um elemento só, é sempre ao vídeo, como no Illustrator).
pub fn alinhar(caixas: &[(usize, Cantos)], modo: Alinhar, quadro: Option<(f64, f64)>) -> Vec<(usize, f64, f64)> {
    let alvo = match quadro {
        Some((w, h)) => [0.0, 0.0, w, h],
        None => match ret_do_grupo(caixas.iter().map(|(_, c)| c)) {
            Some(r) => r,
            None => return Vec::new(),
        },
    };
    caixas
        .iter()
        .map(|(i, c)| {
            let r = ret_de(c);
            let (dx, dy) = match modo {
                Alinhar::Esquerda => (alvo[0] - r[0], 0.0),
                Alinhar::CentroH => ((alvo[0] + alvo[2]) / 2.0 - (r[0] + r[2]) / 2.0, 0.0),
                Alinhar::Direita => (alvo[2] - r[2], 0.0),
                Alinhar::Topo => (0.0, alvo[1] - r[1]),
                Alinhar::CentroV => (0.0, (alvo[1] + alvo[3]) / 2.0 - (r[1] + r[3]) / 2.0),
                Alinhar::Base => (0.0, alvo[3] - r[3]),
            };
            (*i, dx.round(), dy.round())
        })
        .filter(|(_, dx, dy)| *dx != 0.0 || *dy != 0.0)
        .collect()
}

/// Distribui os centros com o mesmo espaço entre eles (os das pontas ficam onde estão).
pub fn distribuir(caixas: &[(usize, Cantos)], horizontal: bool) -> Vec<(usize, f64, f64)> {
    if caixas.len() < 3 {
        return Vec::new();
    }
    let eixo = if horizontal { 0 } else { 1 };
    let mut v: Vec<(usize, f64)> = caixas.iter().map(|(i, c)| (*i, centro(ret_de(c))[eixo])).collect();
    v.sort_by(|a, b| a.1.total_cmp(&b.1));
    let (a, b) = (v[0].1, v[v.len() - 1].1);
    let passo = (b - a) / (v.len() - 1) as f64;
    v.iter()
        .enumerate()
        .map(|(k, (i, c))| {
            let d = (a + passo * k as f64 - c).round();
            if horizontal { (*i, d, 0.0) } else { (*i, 0.0, d) }
        })
        .filter(|(_, dx, dy)| *dx != 0.0 || *dy != 0.0)
        .collect()
}

/// Tira da lista quem tem um "pai" (ou avô…) também na lista: esses andam junto com o pai e
/// não podem ser movidos de novo.
pub fn raizes(p: &EcProject, comp: EcItemId, sel: &[usize]) -> Vec<usize> {
    let Some(c) = p.comp(comp) else { return Vec::new() };
    let ids: Vec<_> = sel.iter().filter_map(|i| c.layers.get(*i).map(|l| l.id)).collect();
    sel.iter()
        .copied()
        .filter(|i| {
            let Some(l) = c.layers.get(*i) else { return false };
            let mut atual = l.parent;
            let mut voltas = 0;
            while let Some(id) = atual {
                if ids.contains(&id) {
                    return false;
                }
                voltas += 1;
                if voltas > c.layers.len() {
                    break;
                }
                atual = c.layers.iter().find(|x| x.id == id).and_then(|x| x.parent);
            }
            true
        })
        .collect()
}

/// Posição, escala e rotação de um elemento no começo de um gesto de grupo.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Base {
    pub camada: usize,
    pub pos: [f64; 2],
    pub escala: f64,
    pub rot: f64,
}

pub fn bases(p: &EcProject, comp: EcItemId, sel: &[usize], mapa: &MapaTempo, t: Tick) -> Vec<Base> {
    raizes(p, comp, sel)
        .into_iter()
        .filter_map(|i| {
            let pos = match propriedades::ler(p, comp, i, Prop::Posicao, mapa, t)?.valor {
                Valor::XY(x, y) => [x, y],
                Valor::Um(_) => return None,
            };
            let um = |prop: Prop, padrao: f64| match propriedades::ler(p, comp, i, prop, mapa, t).map(|e| e.valor) {
                Some(Valor::Um(v)) => v,
                _ => padrao,
            };
            Some(Base { camada: i, pos, escala: um(Prop::Escala, 100.0), rot: um(Prop::Rotacao, 0.0) })
        })
        .collect()
}

/// Escala o grupo em volta de `centro` (fator 1 = como estava no começo do gesto).
pub fn escalar(p: &mut EcProject, comp: EcItemId, bases: &[Base], mapa: &MapaTempo, t: Tick, centro: [f64; 2], fator: f64) -> bool {
    let f = fator.max(0.01);
    let mut mudou = false;
    for b in bases {
        let pos = Valor::XY(centro[0] + (b.pos[0] - centro[0]) * f, centro[1] + (b.pos[1] - centro[1]) * f);
        mudou |= propriedades::escrever(p, comp, b.camada, Prop::Posicao, mapa, t, pos);
        mudou |= propriedades::escrever(p, comp, b.camada, Prop::Escala, mapa, t, Valor::Um((b.escala * f * 10.0).round() / 10.0));
    }
    mudou
}

/// Gira o grupo em volta de `centro` (`graus` desde o começo do gesto).
pub fn girar(p: &mut EcProject, comp: EcItemId, bases: &[Base], mapa: &MapaTempo, t: Tick, centro: [f64; 2], graus: f64) -> bool {
    let (s, c) = graus.to_radians().sin_cos();
    let mut mudou = false;
    for b in bases {
        let (dx, dy) = (b.pos[0] - centro[0], b.pos[1] - centro[1]);
        let pos = Valor::XY(centro[0] + dx * c - dy * s, centro[1] + dx * s + dy * c);
        mudou |= propriedades::escrever(p, comp, b.camada, Prop::Posicao, mapa, t, pos);
        mudou |= propriedades::escrever(p, comp, b.camada, Prop::Rotacao, mapa, t, Valor::Um(b.rot + graus));
    }
    mudou
}

/// Desloca todos (com a animação inteira junto, como arrastar na imagem).
pub fn deslocar(p: &mut EcProject, comp: EcItemId, sel: &[usize], dx: f64, dy: f64) -> bool {
    let mut mudou = false;
    for i in raizes(p, comp, sel) {
        let (x, y) = no_espaco_do_pai(p, comp, i, dx, dy);
        mudou |= propriedades::deslocar(p, comp, i, x, y);
    }
    mudou
}

/// Aplica as mudanças de `alinhar` / `distribuir`.
pub fn aplicar_deslocamentos(p: &mut EcProject, comp: EcItemId, d: &[(usize, f64, f64)]) -> bool {
    let mut mudou = false;
    for (i, dx, dy) in d {
        let (x, y) = no_espaco_do_pai(p, comp, *i, *dx, *dy);
        mudou |= propriedades::deslocar(p, comp, *i, x, y);
    }
    mudou
}

/// Um deslocamento na tela (pixels do motion) no espaço do pai da camada: a posição de um filho
/// é medida no pai, então com o pai em 50% ou girado o filho andava pela metade ou torto no
/// arraste (BUG-0013). Sem pai, igual.
fn no_espaco_do_pai(p: &EcProject, comp: EcItemId, i: usize, dx: f64, dy: f64) -> (f64, f64) {
    let Some(c) = p.comp(comp) else { return (dx, dy) };
    let Some(pai) = c.layers.get(i).and_then(|l| l.parent).and_then(|id| c.layers.iter().find(|l| l.id == id)) else { return (dx, dy) };
    let ctx = effectcraft_render::EvalCtx::new(p, comp, c, effectcraft_time::Tick(c.duration.0 / 2));
    let Some(inv) = ctx.layer_to_comp(pai).0.inverse() else { return (dx, dy) };
    let v = inv.apply_vec(effectcraft_geom::vec2(dx, dy));
    (v.x, v.y)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::criar::{adicionar_texto, motion_texto};
    use crate::formas::{TipoForma, adicionar_forma};

    fn q(x: f64, y: f64, w: f64, h: f64) -> Cantos {
        cantos_de([x, y, x + w, y + h])
    }

    #[test]
    fn caixa_de_selecao_pega_quem_encosta() {
        let cx = vec![(0, q(0.0, 0.0, 10.0, 10.0)), (1, q(50.0, 50.0, 10.0, 10.0)), (2, q(100.0, 0.0, 10.0, 10.0))];
        assert_eq!(dentro_da_caixa(&cx, [5.0, 5.0], [55.0, 55.0]), vec![0, 1]);
        assert_eq!(dentro_da_caixa(&cx, [200.0, 200.0], [150.0, 150.0]), Vec::<usize>::new());
    }

    #[test]
    fn alinha_a_selecao_e_ao_quadro() {
        let cx = vec![(0, q(10.0, 0.0, 20.0, 10.0)), (1, q(50.0, 30.0, 40.0, 10.0))];
        assert_eq!(alinhar(&cx, Alinhar::Esquerda, None), vec![(1, -40.0, 0.0)]);
        assert_eq!(alinhar(&cx, Alinhar::Base, None), vec![(0, 0.0, 30.0)]);
        // centro do grupo é x = 50: o primeiro (centro 20) anda 30, o segundo (centro 70) volta 20
        assert_eq!(alinhar(&cx, Alinhar::CentroH, None), vec![(0, 30.0, 0.0), (1, -20.0, 0.0)]);
        assert_eq!(alinhar(&cx[..1], Alinhar::Direita, Some((100.0, 100.0))), vec![(0, 70.0, 0.0)]);
    }

    #[test]
    fn distribui_com_o_mesmo_espaco() {
        let cx = vec![(0, q(0.0, 0.0, 10.0, 10.0)), (1, q(20.0, 0.0, 10.0, 10.0)), (2, q(90.0, 0.0, 10.0, 10.0))];
        // centros 5, 25, 95 → 5, 50, 95
        assert_eq!(distribuir(&cx, true), vec![(1, 25.0, 0.0)]);
        assert!(distribuir(&cx[..2], true).is_empty());
    }

    fn mapa() -> MapaTempo {
        MapaTempo { inicio_clipe: Tick(0), corte_inicio: Tick(0), duracao: Tick(filmcraft_time::TICKS_PER_SECOND * 3) }
    }

    fn pos(p: &EcProject, comp: EcItemId, i: usize) -> [f64; 2] {
        match propriedades::ler(p, comp, i, Prop::Posicao, &mapa(), Tick(filmcraft_time::TICKS_PER_SECOND * 2)).unwrap().valor {
            Valor::XY(x, y) => [x, y],
            _ => panic!(),
        }
    }

    #[test]
    fn grupo_escala_e_gira_em_volta_do_centro() {
        let (mut p, comp) = motion_texto(1920, 1080, (30, 1), 3.0, "A");
        adicionar_forma(&mut p, comp, TipoForma::Retangulo);
        let t = Tick(filmcraft_time::TICKS_PER_SECOND * 2);
        let m = mapa();
        // a forma 200 px à esquerda do centro, o texto 200 px à direita
        propriedades::escrever(&mut p, comp, 0, Prop::Posicao, &m, t, Valor::XY(760.0, 540.0));
        propriedades::escrever(&mut p, comp, 1, Prop::Posicao, &m, t, Valor::XY(1160.0, 540.0));
        let b = bases(&p, comp, &[0, 1], &m, t);
        assert_eq!(b.len(), 2);
        assert!(escalar(&mut p, comp, &b, &m, t, [960.0, 540.0], 2.0));
        assert_eq!(pos(&p, comp, 0), [560.0, 540.0]);
        assert_eq!(pos(&p, comp, 1), [1360.0, 540.0]);
        assert!(girar(&mut p, comp, &b, &m, t, [960.0, 540.0], 90.0));
        let a = pos(&p, comp, 0);
        assert!((a[0] - 960.0).abs() < 0.01 && (a[1] - 340.0).abs() < 0.01, "{a:?}");
        match propriedades::ler(&p, comp, 0, Prop::Rotacao, &m, t).unwrap().valor {
            Valor::Um(r) => assert!((r - 90.0).abs() < 0.01),
            _ => panic!(),
        }
    }

    #[test]
    fn filho_do_grupo_nao_anda_duas_vezes() {
        let (mut p, comp) = motion_texto(1920, 1080, (30, 1), 3.0, "Filho");
        crate::camadas::adicionar_nulo(&mut p, comp);
        let mut cfg = crate::camadas::ler(&p, comp, 1).unwrap();
        cfg.pai = Some(0);
        crate::camadas::escrever(&mut p, comp, 1, &cfg);
        assert_eq!(raizes(&p, comp, &[0, 1]), vec![0]);
        let antes = pos(&p, comp, 1);
        assert!(deslocar(&mut p, comp, &[0, 1], 10.0, 0.0));
        assert_eq!(pos(&p, comp, 1), antes, "o filho segue o pai, a posição dele não muda");
        adicionar_texto(&mut p, comp, "Solto");
        assert_eq!(raizes(&p, comp, &[0, 1, 2]).len(), 2);
    }

    /// BUG-0013: arrastar o filho de um pai em 50% anda o mesmo tanto que o mouse.
    #[test]
    fn arrastar_filho_de_pai_escalado_segue_o_mouse() {
        let (mut p, comp) = motion_texto(640, 360, (30, 1), 2.0, "Filho");
        crate::camadas::adicionar_nulo(&mut p, comp);
        p.comp_mut(comp).unwrap().layers[0].props.prop_mut("transform/scale").unwrap().value = effectcraft_keyframe::Value::Vec3([50.0, 50.0, 100.0]);
        let mut c = crate::camadas::ler(&p, comp, 1).unwrap();
        c.pai = Some(0);
        crate::camadas::escrever(&mut p, comp, 1, &c);
        let t = effectcraft_time::Tick(effectcraft_time::TICKS_PER_SECOND);
        let x = |p: &EcProject| crate::timeline_motion::caixas_camadas(p, comp, t).into_iter().find(|(i, _)| *i == 1).unwrap().1[0][0];
        let antes = x(&p);
        assert!(deslocar(&mut p, comp, &[1], 40.0, 0.0));
        assert!((x(&p) - antes - 40.0).abs() < 0.01, "andou {} em vez de 40", x(&p) - antes);
        // o nulo aparece na seleção do visor (para ser arrastado)
        assert!(crate::timeline_motion::caixas_para_selecao(&p, comp, t).iter().any(|(i, _)| *i == 0));
    }
}
