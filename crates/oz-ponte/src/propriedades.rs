//! Propriedades de transformação de uma camada do motion (posição, escala, rotação, opacidade),
//! lidas e escritas no tempo do vídeo. É o que o painel de propriedades usa.
//!
//! Regra do After Effects, mantida aqui: se a propriedade não está animada, mudar o valor muda o
//! valor fixo; se está animada (cronômetro ligado), mudar o valor cria ou atualiza o keyframe no
//! instante do cursor.

use effectcraft_keyframe::{Interp, Keyframe, Value, easy_ease};
use effectcraft_project::{ItemId as EcItemId, Layer, Project as EcProject, Property};
use filmcraft_time::Tick;

use crate::timeline_motion::MapaTempo;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Prop {
    Posicao,
    Escala,
    Rotacao,
    Opacidade,
}

impl Prop {
    pub const TODAS: [Prop; 4] = [Prop::Posicao, Prop::Escala, Prop::Rotacao, Prop::Opacidade];

    pub fn caminho(self) -> &'static str {
        match self {
            Prop::Posicao => "transform/position",
            Prop::Escala => "transform/scale",
            Prop::Rotacao => "transform/rotation",
            Prop::Opacidade => "transform/opacity",
        }
    }

    pub fn nome(self) -> &'static str {
        match self {
            Prop::Posicao => "Posição",
            Prop::Escala => "Escala",
            Prop::Rotacao => "Rotação",
            Prop::Opacidade => "Opacidade",
        }
    }
}

/// O valor como o painel mostra: posição em X e Y; escala em % (uniforme); rotação em graus;
/// opacidade em %.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Valor {
    XY(f64, f64),
    Um(f64),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Estado {
    pub valor: Valor,
    /// Cronômetro ligado.
    pub animada: bool,
    /// Há keyframe exatamente no instante do cursor.
    pub key_no_cursor: bool,
    pub quantos_keys: usize,
}

/// Como o movimento chega e sai do keyframe.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Suavizacao {
    Linear,
    Entrada,
    Saida,
    EntradaESaida,
    /// Segura o valor até o próximo keyframe (corte seco).
    Hold,
}

/// Meio quadro a 60 fps: o cursor anda por quadros e o keyframe pode ter sido criado noutro.
const TOLERANCIA: i64 = effectcraft_time::TICKS_PER_SECOND / 120;

fn camada(p: &EcProject, comp: EcItemId, i: usize) -> Option<&Layer> {
    p.comp(comp)?.layers.get(i)
}

fn camada_mut(p: &mut EcProject, comp: EcItemId, i: usize) -> Option<&mut Layer> {
    p.comp_mut(comp)?.layers.get_mut(i)
}

/// Tempo da camada para um instante do vídeo.
fn tempo_camada(l: &Layer, mapa: &MapaTempo, t: Tick) -> effectcraft_time::Tick {
    l.layer_time(effectcraft_time::Tick(mapa.video_para_motion(t).0))
}

fn key_perto(p: &Property, t: effectcraft_time::Tick) -> Option<usize> {
    p.keys.iter().position(|k| (k.time.0 - t.0).abs() <= TOLERANCIA)
}

fn para_valor(prop: Prop, v: &Value) -> Valor {
    match (prop, v) {
        (Prop::Posicao, Value::Vec3([x, y, _]) | Value::Vec2([x, y])) => Valor::XY(*x, *y),
        (Prop::Escala, Value::Vec3([x, ..]) | Value::Vec2([x, _])) => Valor::Um(*x),
        (_, Value::Scalar(s)) => Valor::Um(*s),
        _ => Valor::Um(0.0),
    }
}

/// Monta o valor do EffectCraft a partir do valor do painel, mantendo o que o painel não mostra
/// (o Z da posição; escala sempre uniforme).
fn de_valor(atual: &Value, novo: Valor) -> Value {
    match (atual, novo) {
        (Value::Vec3([_, _, z]), Valor::XY(x, y)) => Value::Vec3([x, y, *z]),
        (Value::Vec2(_), Valor::XY(x, y)) => Value::Vec2([x, y]),
        (Value::Vec3(_), Valor::Um(s)) => Value::Vec3([s, s, s]),
        (Value::Vec2(_), Valor::Um(s)) => Value::Vec2([s, s]),
        (_, Valor::Um(s)) => Value::Scalar(s),
        (v, Valor::XY(..)) => v.clone(),
    }
}

pub fn ler(p: &EcProject, comp: EcItemId, i: usize, prop: Prop, mapa: &MapaTempo, t: Tick) -> Option<Estado> {
    let l = camada(p, comp, i)?;
    let pr = l.props.prop(prop.caminho())?;
    let lt = tempo_camada(l, mapa, t);
    Some(Estado { valor: para_valor(prop, &pr.value_at(lt)), animada: pr.is_animated(), key_no_cursor: key_perto(pr, lt).is_some(), quantos_keys: pr.keys.len() })
}

/// Instantes (no tempo do vídeo) dos keyframes de uma propriedade da camada `i`.
pub fn keys(p: &EcProject, comp: EcItemId, i: usize, prop: Prop, mapa: &MapaTempo) -> Vec<Tick> {
    let Some(l) = camada(p, comp, i) else { return Vec::new() };
    let Some(pr) = l.props.prop(prop.caminho()) else { return Vec::new() };
    pr.keys.iter().map(|k| mapa.motion_para_video(Tick(l.comp_time(k.time).0))).collect()
}

/// Muda o valor no instante do cursor (keyframe se animada; valor fixo se não).
pub fn escrever(p: &mut EcProject, comp: EcItemId, i: usize, prop: Prop, mapa: &MapaTempo, t: Tick, valor: Valor) -> bool {
    let Some(l) = camada_mut(p, comp, i) else { return false };
    let lt = tempo_camada(l, mapa, t);
    let Some(pr) = l.props.prop_mut(prop.caminho()) else { return false };
    let lt = key_perto(pr, lt).map_or(lt, |k| pr.keys[k].time);
    let novo = de_valor(&pr.value_at(lt), valor);
    pr.set_value_at(lt, novo);
    true
}

/// Escala X e Y separadas (em %) no instante do cursor; o painel mostra só a uniforme.
pub fn ler_escala_xy(p: &EcProject, comp: EcItemId, i: usize, mapa: &MapaTempo, t: Tick) -> Option<[f64; 2]> {
    let l = camada(p, comp, i)?;
    let pr = l.props.prop(Prop::Escala.caminho())?;
    match pr.value_at(tempo_camada(l, mapa, t)) {
        Value::Vec3([x, y, _]) | Value::Vec2([x, y]) => Some([x, y]),
        Value::Scalar(v) => Some([v, v]),
        _ => None,
    }
}

/// Escala não uniforme (X e Y separados), keyframe se a escala estiver animada.
pub fn escrever_escala_xy(p: &mut EcProject, comp: EcItemId, i: usize, mapa: &MapaTempo, t: Tick, xy: [f64; 2]) -> bool {
    let Some(l) = camada_mut(p, comp, i) else { return false };
    let lt = tempo_camada(l, mapa, t);
    let Some(pr) = l.props.prop_mut(Prop::Escala.caminho()) else { return false };
    let lt = key_perto(pr, lt).map_or(lt, |k| pr.keys[k].time);
    let novo = match pr.value_at(lt) {
        Value::Vec3([_, _, z]) => Value::Vec3([xy[0], xy[1], z]),
        Value::Vec2(_) => Value::Vec2(xy),
        _ => return false,
    };
    pr.set_value_at(lt, novo);
    true
}

/// Desloca a posição da camada inteira (o valor e todos os keyframes) por `dx`, `dy`: arrastar o
/// elemento na imagem leva a animação junto, em vez de criar um keyframe no cursor.
pub fn deslocar(p: &mut EcProject, comp: EcItemId, i: usize, dx: f64, dy: f64) -> bool {
    let Some(l) = camada_mut(p, comp, i) else { return false };
    let Some(pr) = l.props.prop_mut(Prop::Posicao.caminho()) else { return false };
    let mover = |v: &mut Value| match v {
        Value::Vec3([x, y, _]) | Value::Vec2([x, y]) => {
            *x += dx;
            *y += dy;
        }
        _ => {}
    };
    mover(&mut pr.value);
    for k in &mut pr.keys {
        mover(&mut k.value);
    }
    true
}

/// Liga ou desliga o cronômetro: ligar cria o primeiro keyframe no cursor; desligar mantém o
/// valor do cursor como valor fixo e apaga os keyframes.
pub fn animar(p: &mut EcProject, comp: EcItemId, i: usize, prop: Prop, mapa: &MapaTempo, t: Tick, ligar: bool) -> bool {
    let Some(l) = camada_mut(p, comp, i) else { return false };
    let lt = tempo_camada(l, mapa, t);
    let Some(pr) = l.props.prop_mut(prop.caminho()) else { return false };
    pr.set_animated(ligar, lt);
    true
}

/// Cria um keyframe no cursor com o valor atual (o losango "+"), ou apaga o que já estiver lá.
pub fn alternar_key(p: &mut EcProject, comp: EcItemId, i: usize, prop: Prop, mapa: &MapaTempo, t: Tick) -> bool {
    let Some(l) = camada_mut(p, comp, i) else { return false };
    let lt = tempo_camada(l, mapa, t);
    let Some(pr) = l.props.prop_mut(prop.caminho()) else { return false };
    match key_perto(pr, lt) {
        Some(k) => {
            pr.keys.remove(k);
        }
        None => {
            let v = pr.value_at(lt);
            effectcraft_keyframe::set_key(&mut pr.keys, Keyframe::new(lt, v));
        }
    }
    true
}

/// Suavização dos keyframes que estão no cursor, em todas as propriedades da camada.
/// Devolve quantos keyframes mudaram.
pub fn suavizar(p: &mut EcProject, comp: EcItemId, i: usize, mapa: &MapaTempo, t: Tick, s: Suavizacao) -> usize {
    let Some(l) = camada_mut(p, comp, i) else { return 0 };
    let lt = tempo_camada(l, mapa, t);
    let mut n = 0;
    l.props.walk_mut(&mut |pr| {
        let Some(k) = key_perto(pr, lt) else { return };
        let k = &mut pr.keys[k];
        match s {
            Suavizacao::Linear => {
                k.in_interp = Interp::Linear;
                k.out_interp = Interp::Linear;
                k.in_ease.clear();
                k.out_ease.clear();
            }
            Suavizacao::Entrada => easy_ease(k, true, false),
            Suavizacao::Saida => easy_ease(k, false, true),
            Suavizacao::EntradaESaida => easy_ease(k, true, true),
            Suavizacao::Hold => {
                k.out_interp = Interp::Hold;
            }
        }
        n += 1;
    });
    n
}

#[cfg(test)]
mod tests {
    use super::*;
    use filmcraft_time::TICKS_PER_SECOND;

    fn s(seg: f64) -> Tick {
        Tick((seg * TICKS_PER_SECOND as f64) as i64)
    }

    /// A tarja da demo, posta aos 10 s do vídeo. Camada 0.
    fn tarja() -> (EcProject, EcItemId, MapaTempo) {
        let p = effectcraft_engine::demo::demo_project();
        let comp = p.items.values().find(|i| i.name == "Lower Third" && p.comp(i.id).is_some()).unwrap().id;
        let d = p.comp(comp).unwrap().duration.0;
        (p, comp, MapaTempo { inicio_clipe: s(10.0), corte_inicio: Tick::ZERO, duracao: Tick(d) })
    }

    /// Uma camada da tarja cuja propriedade não tem keyframes.
    fn camada_parada(p: &EcProject, comp: EcItemId, prop: Prop) -> usize {
        p.comp(comp).unwrap().layers.iter().position(|l| l.props.prop(prop.caminho()).is_some_and(|x| !x.is_animated())).expect("camada sem animação")
    }

    #[test]
    fn le_as_quatro_propriedades() {
        let (p, comp, mapa) = tarja();
        for prop in Prop::TODAS {
            let e = ler(&p, comp, 0, prop, &mapa, s(11.0)).unwrap_or_else(|| panic!("{prop:?}"));
            match prop {
                Prop::Posicao => assert!(matches!(e.valor, Valor::XY(..))),
                _ => assert!(matches!(e.valor, Valor::Um(_))),
            }
        }
    }

    #[test]
    fn sem_cronometro_muda_o_valor_fixo() {
        let (mut p, comp, mapa) = tarja();
        let i = camada_parada(&p, comp, Prop::Rotacao);
        assert!(escrever(&mut p, comp, i, Prop::Rotacao, &mapa, s(11.0), Valor::Um(45.0)));
        let e = ler(&p, comp, i, Prop::Rotacao, &mapa, s(12.5)).unwrap();
        assert_eq!(e.valor, Valor::Um(45.0), "vale em qualquer instante");
        assert!(!e.animada);
    }

    #[test]
    fn com_cronometro_cria_keyframes_e_anima() {
        let (mut p, comp, mapa) = tarja();
        let i = camada_parada(&p, comp, Prop::Escala);
        animar(&mut p, comp, i, Prop::Escala, &mapa, s(10.5), true);
        escrever(&mut p, comp, i, Prop::Escala, &mapa, s(10.5), Valor::Um(50.0));
        escrever(&mut p, comp, i, Prop::Escala, &mapa, s(11.5), Valor::Um(150.0));
        let e = ler(&p, comp, i, Prop::Escala, &mapa, s(11.0)).unwrap();
        assert_eq!(e.quantos_keys, 2);
        assert!(!e.key_no_cursor);
        let Valor::Um(meio) = e.valor else { panic!() };
        assert!((meio - 100.0).abs() < 1.0, "no meio do caminho: {meio}");
        assert!(ler(&p, comp, i, Prop::Escala, &mapa, s(11.5)).unwrap().key_no_cursor);
        // desligar o cronômetro guarda o valor do cursor
        animar(&mut p, comp, i, Prop::Escala, &mapa, s(11.5), false);
        let e = ler(&p, comp, i, Prop::Escala, &mapa, s(10.0)).unwrap();
        assert_eq!((e.valor, e.quantos_keys), (Valor::Um(150.0), 0));
    }

    #[test]
    fn posicao_mantem_o_z() {
        let (mut p, comp, mapa) = tarja();
        let i = camada_parada(&p, comp, Prop::Posicao);
        escrever(&mut p, comp, i, Prop::Posicao, &mapa, s(11.0), Valor::XY(100.0, 200.0));
        assert_eq!(ler(&p, comp, i, Prop::Posicao, &mapa, s(11.0)).unwrap().valor, Valor::XY(100.0, 200.0));
    }

    #[test]
    fn deslocar_leva_a_animacao_inteira() {
        let (mut p, comp, mapa) = tarja();
        let i = camada_parada(&p, comp, Prop::Posicao);
        animar(&mut p, comp, i, Prop::Posicao, &mapa, s(10.2), true);
        escrever(&mut p, comp, i, Prop::Posicao, &mapa, s(10.2), Valor::XY(100.0, 100.0));
        escrever(&mut p, comp, i, Prop::Posicao, &mapa, s(11.2), Valor::XY(300.0, 100.0));
        assert!(deslocar(&mut p, comp, i, 50.0, -20.0));
        assert_eq!(ler(&p, comp, i, Prop::Posicao, &mapa, s(10.2)).unwrap().valor, Valor::XY(150.0, 80.0));
        assert_eq!(ler(&p, comp, i, Prop::Posicao, &mapa, s(11.2)).unwrap().valor, Valor::XY(350.0, 80.0));
    }

    #[test]
    fn alternar_key_cria_e_apaga() {
        let (mut p, comp, mapa) = tarja();
        let i = camada_parada(&p, comp, Prop::Opacidade);
        animar(&mut p, comp, i, Prop::Opacidade, &mapa, s(10.2), true);
        alternar_key(&mut p, comp, i, Prop::Opacidade, &mapa, s(11.0));
        assert_eq!(ler(&p, comp, i, Prop::Opacidade, &mapa, s(11.0)).unwrap().quantos_keys, 2);
        alternar_key(&mut p, comp, i, Prop::Opacidade, &mapa, s(11.0));
        assert_eq!(ler(&p, comp, i, Prop::Opacidade, &mapa, s(11.0)).unwrap().quantos_keys, 1);
    }

    #[test]
    fn suavizar_muda_a_interpolacao_do_keyframe_no_cursor() {
        let (mut p, comp, mapa) = tarja();
        let i = camada_parada(&p, comp, Prop::Escala);
        animar(&mut p, comp, i, Prop::Escala, &mapa, s(10.5), true);
        escrever(&mut p, comp, i, Prop::Escala, &mapa, s(11.5), Valor::Um(150.0));
        assert_eq!(suavizar(&mut p, comp, i, &mapa, s(11.5), Suavizacao::EntradaESaida), 1);
        let l = &p.comp(comp).unwrap().layers[i];
        let k = l.props.prop(Prop::Escala.caminho()).unwrap().keys.last().unwrap();
        assert_eq!((k.in_interp, k.out_interp), (Interp::Bezier, Interp::Bezier));
        suavizar(&mut p, comp, i, &mapa, s(11.5), Suavizacao::Hold);
        let k = p.comp(comp).unwrap().layers[i].props.prop(Prop::Escala.caminho()).unwrap().keys.last().unwrap().clone();
        assert_eq!(k.out_interp, Interp::Hold);
        suavizar(&mut p, comp, i, &mapa, s(11.5), Suavizacao::Linear);
        let k = p.comp(comp).unwrap().layers[i].props.prop(Prop::Escala.caminho()).unwrap().keys.last().unwrap().clone();
        assert_eq!(k.in_interp, Interp::Linear);
    }
}
