//! Movimentos de câmera prontos para um clipe de vídeo ou imagem: zoom lento, soco, panorâmica,
//! tremor de mão, chicote… Cada movimento vira keyframes de Posição, Escala e Rotação no efeito
//! fixo "Motion" do FilmCraft (e, no chicote, do Desfoque direcional), ao longo da duração do
//! clipe, com curvas suaves. Aplicar é um passo só no Ctrl+Z.
//!
//! As ideias (que movimentos existem e como costumam ser feitos) vêm das receitas de câmera do
//! projeto video-shotcraft (Apache-2.0); os nomes, números e o código são nossos.
//!
//! Sem interface: [`plano`] calcula os keyframes (testável sozinho) e [`aplicar`] grava no clipe.

use filmcraft_engine::Session;
use filmcraft_geom::Vec2;
use filmcraft_project::keyframe::{Interpolation, Keyframe, Param, ParamValue};
use filmcraft_project::ClipId;
use filmcraft_time::{Tick, TICKS_PER_SECOND};
use serde_json::json;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Movimento {
    ZoomLento,
    ZoomSaindo,
    Soco,
    PanEsquerda,
    PanDireita,
    Subir,
    Descer,
    Deriva,
    TremorMao,
    TremorImpacto,
    Batida,
    GiroLeve,
    ZoomDramatico,
    Respiro,
    Aproximacao,
    Paralaxe,
    ChicoteEntrada,
    ChicoteSaida,
    MergulhoEntrada,
    MergulhoSaida,
    Balanco,
    ZoomDegraus,
    ZoomRapidoSaindo,
}

impl Movimento {
    pub const TODOS: [Movimento; 23] = [
        Movimento::ZoomLento,
        Movimento::ZoomSaindo,
        Movimento::Soco,
        Movimento::PanEsquerda,
        Movimento::PanDireita,
        Movimento::Subir,
        Movimento::Descer,
        Movimento::Deriva,
        Movimento::TremorMao,
        Movimento::TremorImpacto,
        Movimento::Batida,
        Movimento::GiroLeve,
        Movimento::ZoomDramatico,
        Movimento::Respiro,
        Movimento::Aproximacao,
        Movimento::Paralaxe,
        Movimento::ChicoteEntrada,
        Movimento::ChicoteSaida,
        Movimento::MergulhoEntrada,
        Movimento::MergulhoSaida,
        Movimento::Balanco,
        Movimento::ZoomDegraus,
        Movimento::ZoomRapidoSaindo,
    ];

    pub fn nome(self) -> &'static str {
        match self {
            Movimento::ZoomLento => "Zoom lento",
            Movimento::ZoomSaindo => "Zoom saindo",
            Movimento::Soco => "Soco",
            Movimento::PanEsquerda => "Panorâmica esquerda",
            Movimento::PanDireita => "Panorâmica direita",
            Movimento::Subir => "Subir",
            Movimento::Descer => "Descer",
            Movimento::Deriva => "Deriva",
            Movimento::TremorMao => "Tremor de mão",
            Movimento::TremorImpacto => "Tremor de impacto",
            Movimento::Batida => "Batida",
            Movimento::GiroLeve => "Giro leve",
            Movimento::ZoomDramatico => "Zoom dramático",
            Movimento::Respiro => "Respiro",
            Movimento::Aproximacao => "Aproximação lenta",
            Movimento::Paralaxe => "Paralaxe",
            Movimento::ChicoteEntrada => "Chicote (entrada)",
            Movimento::ChicoteSaida => "Chicote (saída)",
            Movimento::MergulhoEntrada => "Mergulho (entrada)",
            Movimento::MergulhoSaida => "Mergulho (saída)",
            Movimento::Balanco => "Balanço",
            Movimento::ZoomDegraus => "Zoom em degraus",
            Movimento::ZoomRapidoSaindo => "Soco saindo",
        }
    }

    pub fn dica(self) -> &'static str {
        match self {
            Movimento::ZoomLento => "Aproxima devagar do começo ao fim (Ken Burns)",
            Movimento::ZoomSaindo => "Começa perto e se afasta devagar",
            Movimento::Soco => "Aproximação rápida de 100% a 115% em 4 quadros",
            Movimento::PanEsquerda => "A câmera corre para a esquerda",
            Movimento::PanDireita => "A câmera corre para a direita",
            Movimento::Subir => "A câmera sobe (tilt para cima)",
            Movimento::Descer => "A câmera desce (tilt para baixo)",
            Movimento::Deriva => "Pequeno movimento na diagonal, quase parado",
            Movimento::TremorMao => "Câmera na mão: balanço suave e contínuo",
            Movimento::TremorImpacto => "Tremida curta e forte no começo (ou em cada batida)",
            Movimento::Batida => "Pulso de escala no ritmo",
            Movimento::GiroLeve => "Gira poucos graus ao longo do clipe",
            Movimento::ZoomDramatico => "Zoom que acelera até 140%",
            Movimento::Respiro => "A escala vai e volta, como respirando",
            Movimento::Aproximacao => "Chega perto bem devagar, subindo um pouco",
            Movimento::Paralaxe => "Desliza de lado enquanto aproxima: sensação de profundidade",
            Movimento::ChicoteEntrada => "Entra correndo de lado, com desfoque de movimento",
            Movimento::ChicoteSaida => "Sai correndo de lado, com desfoque de movimento",
            Movimento::MergulhoEntrada => "Começa muito perto e assenta rápido",
            Movimento::MergulhoSaida => "Mergulha para dentro da imagem no fim",
            Movimento::Balanco => "Inclina de um lado para o outro, devagar",
            Movimento::ZoomDegraus => "Aproxima em saltos (nas batidas, se houver)",
            Movimento::ZoomRapidoSaindo => "Começa perto (125%) e abre rápido até 100% em 6 quadros",
        }
    }

    /// Pode seguir as batidas da música.
    pub fn segue_batida(self) -> bool {
        matches!(self, Movimento::Soco | Movimento::Batida | Movimento::TremorImpacto | Movimento::ZoomDegraus)
    }
}

/// Como o valor sai de um keyframe até o próximo.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Curva {
    Linear,
    /// Começa e termina devagar.
    Suave,
    /// Começa devagar e acelera.
    Acelera,
    /// Sai rápido e freia.
    Freia,
    /// Fica parado até o próximo.
    Parado,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Chave<T> {
    /// Segundos desde o começo do clipe na timeline.
    pub t: f64,
    pub v: T,
    pub curva: Curva,
}

fn ch<T>(t: f64, v: T, curva: Curva) -> Chave<T> {
    Chave { t, v, curva }
}

/// Keyframes de um movimento, relativos ao estado do clipe: posição em pixels somados à posição
/// dele, escala em % multiplicando a escala dele (100 = igual), rotação em graus somados,
/// desfoque direcional (comprimento) quando há.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Plano {
    pub posicao: Vec<Chave<[f64; 2]>>,
    pub escala: Vec<Chave<f64>>,
    pub rotacao: Vec<Chave<f64>>,
    pub desfoque: Vec<Chave<f64>>,
}

#[derive(Clone, Debug)]
pub struct Parametros {
    /// Duração do clipe (s).
    pub duracao: f64,
    pub fps: f64,
    pub largura: f64,
    pub altura: f64,
    /// 1.0 = 100% (0 a 2).
    pub intensidade: f64,
    /// Batidas dentro do clipe (s desde o começo dele), para os movimentos que seguem a batida.
    pub batidas: Option<Vec<f64>>,
}

/// Ruído suave e repetível (mesma semente → mesmo tremor).
fn ruido(semente: u32, i: u32) -> f64 {
    let mut x = semente.wrapping_mul(0x9E37_79B9) ^ i.wrapping_mul(0x85EB_CA6B);
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    (x & 0xFFFF) as f64 / 32767.5 - 1.0
}

/// Escala mínima (%) para uma imagem deslocada `d` px não mostrar a borda.
fn cobre(d: f64, lado: f64) -> f64 {
    100.0 * (1.0 + 2.0 * d.abs() / lado) + 0.5
}

/// Calcula os keyframes do movimento.
pub fn plano(m: Movimento, p: &Parametros) -> Plano {
    let k = p.intensidade.clamp(0.0, 2.0);
    let d = p.duracao.max(1.0 / p.fps.max(1.0));
    let q = 1.0 / p.fps.max(1.0);
    let (w, h) = (p.largura, p.altura);
    let esc = |pct: f64| 100.0 + (pct - 100.0) * k;
    let batidas: Option<Vec<f64>> = p.batidas.as_ref().map(|b| b.iter().copied().filter(|t| *t >= 0.0 && *t < d).collect::<Vec<_>>()).filter(|b| !b.is_empty());
    let mut pl = Plano::default();
    match m {
        Movimento::ZoomLento => pl.escala = vec![ch(0.0, 100.0, Curva::Suave), ch(d, esc(112.0), Curva::Suave)],
        Movimento::ZoomSaindo => pl.escala = vec![ch(0.0, esc(112.0), Curva::Suave), ch(d, 100.0, Curva::Suave)],
        Movimento::ZoomRapidoSaindo => pl.escala = vec![ch(0.0, esc(125.0), Curva::Freia), ch((6.0 * q).min(d), 100.0, Curva::Parado)],
        Movimento::Soco => match &batidas {
            Some(b) => {
                for (i, t) in b.iter().enumerate() {
                    let prox = b.get(i + 1).copied().unwrap_or(d);
                    pl.escala.push(ch(*t, 100.0, Curva::Freia));
                    pl.escala.push(ch((t + 4.0 * q).min(prox), esc(115.0), Curva::Suave));
                    let volta = (t + 14.0 * q).min(prox - q);
                    if volta > t + 4.0 * q {
                        pl.escala.push(ch(volta, 100.0, Curva::Parado));
                    }
                }
            }
            None => pl.escala = vec![ch(0.0, 100.0, Curva::Freia), ch((4.0 * q).min(d), esc(115.0), Curva::Parado)],
        },
        Movimento::PanEsquerda | Movimento::PanDireita => {
            let dx = 0.05 * w * k;
            let sinal = if m == Movimento::PanEsquerda { 1.0 } else { -1.0 };
            // a câmera vai para a esquerda: a imagem anda para a direita
            pl.posicao = vec![ch(0.0, [-sinal * dx, 0.0], Curva::Suave), ch(d, [sinal * dx, 0.0], Curva::Suave)];
            pl.escala = vec![ch(0.0, cobre(dx, w), Curva::Parado)];
        }
        Movimento::Subir | Movimento::Descer => {
            let dy = 0.05 * h * k;
            let sinal = if m == Movimento::Subir { 1.0 } else { -1.0 };
            pl.posicao = vec![ch(0.0, [0.0, -sinal * dy], Curva::Suave), ch(d, [0.0, sinal * dy], Curva::Suave)];
            pl.escala = vec![ch(0.0, cobre(dy, h), Curva::Parado)];
        }
        Movimento::Deriva => {
            let (dx, dy) = (0.02 * w * k, 0.015 * h * k);
            pl.posicao = vec![ch(0.0, [-dx, dy], Curva::Linear), ch(d, [dx, -dy], Curva::Linear)];
            pl.escala = vec![ch(0.0, cobre(dx.max(dy * w / h), w), Curva::Parado)];
        }
        Movimento::TremorMao => {
            let amp = 0.006 * w * k;
            let passo = 6.0 * q;
            let n = (d / passo).ceil() as u32;
            for i in 0..=n {
                let t = (i as f64 * passo).min(d);
                pl.posicao.push(ch(t, [ruido(1, i) * amp, ruido(2, i) * amp * 0.7], Curva::Suave));
                pl.rotacao.push(ch(t, ruido(3, i) * 0.4 * k, Curva::Suave));
            }
            pl.escala = vec![ch(0.0, cobre(amp * 1.2, w), Curva::Parado)];
        }
        Movimento::TremorImpacto => {
            let amp = 0.03 * w * k;
            let inicios = batidas.clone().unwrap_or_else(|| vec![0.0]);
            for (j, t0) in inicios.iter().enumerate() {
                let fim = inicios.get(j + 1).copied().unwrap_or(d);
                for i in 0..=10u32 {
                    let t = t0 + i as f64 * q;
                    if t >= fim - q * 0.5 && i > 0 {
                        break;
                    }
                    let queda = 1.0 - i as f64 / 10.0;
                    let a = if i == 0 || i == 10 { 0.0 } else { queda };
                    pl.posicao.push(ch(t, [ruido(4 + j as u32, i) * amp * a, ruido(9 + j as u32, i) * amp * a], Curva::Linear));
                    pl.rotacao.push(ch(t, ruido(13 + j as u32, i) * 2.0 * k * a, Curva::Linear));
                }
            }
            pl.escala = vec![ch(0.0, cobre(amp, w), Curva::Parado)];
        }
        Movimento::Batida => {
            let pulsos = batidas.clone().unwrap_or_else(|| (0..).map(|i| i as f64 * 0.5).take_while(|t| *t < d).collect());
            for (i, t) in pulsos.iter().enumerate() {
                let prox = pulsos.get(i + 1).copied().unwrap_or(d);
                pl.escala.push(ch(*t, esc(108.0), Curva::Freia));
                pl.escala.push(ch((t + 8.0 * q).min((prox - q).max(t + q)), 100.0, Curva::Parado));
            }
        }
        Movimento::GiroLeve => {
            pl.rotacao = vec![ch(0.0, -2.0 * k, Curva::Suave), ch(d, 2.0 * k, Curva::Suave)];
            pl.escala = vec![ch(0.0, esc(106.0), Curva::Parado)];
        }
        Movimento::ZoomDramatico => pl.escala = vec![ch(0.0, 100.0, Curva::Acelera), ch(d, esc(140.0), Curva::Acelera)],
        Movimento::Respiro => {
            let ciclo = 2.0_f64.min(d);
            let n = (d / ciclo).round().max(1.0) as usize;
            let meio = d / n as f64 / 2.0;
            for i in 0..n {
                pl.escala.push(ch(2.0 * meio * i as f64, 100.0, Curva::Suave));
                pl.escala.push(ch(2.0 * meio * i as f64 + meio, esc(106.0), Curva::Suave));
            }
            pl.escala.push(ch(d, 100.0, Curva::Suave));
        }
        Movimento::Aproximacao => {
            pl.escala = vec![ch(0.0, 100.0, Curva::Suave), ch(d, esc(118.0), Curva::Suave)];
            pl.posicao = vec![ch(0.0, [0.0, 0.0], Curva::Suave), ch(d, [0.0, 0.02 * h * k], Curva::Suave)];
        }
        Movimento::Paralaxe => {
            let dx = 0.04 * w * k;
            pl.posicao = vec![ch(0.0, [dx, 0.0], Curva::Suave), ch(d, [-dx, 0.0], Curva::Suave)];
            pl.escala = vec![ch(0.0, cobre(dx, w), Curva::Suave), ch(d, cobre(dx, w) + 6.0 * k, Curva::Suave)];
        }
        Movimento::ChicoteEntrada | Movimento::ChicoteSaida => {
            let dur = (8.0 * q).min(d);
            let dx = 0.6 * w * k;
            let borrao = 120.0 * k;
            if m == Movimento::ChicoteEntrada {
                pl.posicao = vec![ch(0.0, [dx, 0.0], Curva::Freia), ch(dur, [0.0, 0.0], Curva::Parado)];
                pl.desfoque = vec![ch(0.0, borrao, Curva::Freia), ch(dur, 0.0, Curva::Parado)];
            } else {
                let ini = (d - dur).max(0.0);
                pl.posicao = vec![ch(ini, [0.0, 0.0], Curva::Acelera), ch(d, [-dx, 0.0], Curva::Parado)];
                pl.desfoque = vec![ch(ini, 0.0, Curva::Acelera), ch(d, borrao, Curva::Parado)];
            }
        }
        Movimento::MergulhoEntrada => {
            let dur = (10.0 * q).min(d);
            pl.escala = vec![ch(0.0, esc(180.0), Curva::Freia), ch(dur, 100.0, Curva::Parado)];
        }
        Movimento::MergulhoSaida => {
            let dur = (10.0 * q).min(d);
            pl.escala = vec![ch((d - dur).max(0.0), 100.0, Curva::Acelera), ch(d, esc(250.0), Curva::Parado)];
        }
        Movimento::Balanco => {
            let ciclo = 3.0_f64.min(d);
            let n = (d / ciclo).round().max(1.0) as usize;
            let quarto = d / n as f64 / 4.0;
            for i in 0..n {
                let base = 4.0 * quarto * i as f64;
                pl.rotacao.push(ch(base, 0.0, Curva::Suave));
                pl.rotacao.push(ch(base + quarto, 1.5 * k, Curva::Suave));
                pl.rotacao.push(ch(base + 3.0 * quarto, -1.5 * k, Curva::Suave));
            }
            pl.rotacao.push(ch(d, 0.0, Curva::Suave));
            pl.escala = vec![ch(0.0, esc(104.0), Curva::Parado)];
        }
        Movimento::ZoomDegraus => {
            let saltos = batidas.clone().unwrap_or_else(|| (0..4).map(|i| d * i as f64 / 4.0).collect());
            for (i, t) in saltos.iter().enumerate() {
                let alvo = esc(100.0 + 5.0 * i.min(8) as f64);
                if i == 0 {
                    pl.escala.push(ch(*t, alvo, Curva::Parado));
                } else {
                    let antes = esc(100.0 + 5.0 * (i - 1).min(8) as f64);
                    pl.escala.push(ch(*t, antes, Curva::Freia));
                    pl.escala.push(ch(t + 3.0 * q, alvo, Curva::Parado));
                }
            }
        }
    }
    // tudo dentro do clipe, em quadros inteiros, sem dois keyframes no mesmo quadro
    fn arrumar<T: Clone>(v: &mut Vec<Chave<T>>, d: f64, fps: f64) {
        for c in v.iter_mut() {
            c.t = ((c.t.clamp(0.0, d)) * fps).round() / fps;
        }
        v.sort_by(|a, b| a.t.total_cmp(&b.t));
        let mut out: Vec<Chave<T>> = Vec::with_capacity(v.len());
        for c in v.drain(..) {
            match out.last_mut() {
                Some(u) if (u.t - c.t).abs() < 1e-9 => *u = c,
                _ => out.push(c),
            }
        }
        *v = out;
    }
    let fps = p.fps.max(1.0);
    arrumar(&mut pl.posicao, d, fps);
    arrumar(&mut pl.escala, d, fps);
    arrumar(&mut pl.rotacao, d, fps);
    arrumar(&mut pl.desfoque, d, fps);
    pl
}

// ---------------------------------------------------------------- gravar no clipe

const DESFOQUE: &str = "directional_blur";

fn keyframe(t: Tick, v: ParamValue, c: Curva) -> Keyframe {
    let mut k = Keyframe::new(t, v);
    let (interp, saida, entrada) = match c {
        Curva::Linear => (Interpolation::Linear, 1.0 / 3.0, 1.0 / 3.0),
        Curva::Parado => (Interpolation::Hold, 1.0 / 3.0, 1.0 / 3.0),
        Curva::Suave => (Interpolation::Bezier, 0.4, 0.4),
        Curva::Acelera => (Interpolation::Bezier, 0.75, 0.1),
        Curva::Freia => (Interpolation::Bezier, 0.1, 0.75),
    };
    k.interp = interp;
    k.out_influence = saida;
    // a influência de chegada vale no keyframe seguinte; aqui guardamos a de quem chega nele
    k.in_influence = entrada;
    k
}

/// Converte as chaves em keyframes do FilmCraft; `in_influence` de cada um vem da curva de quem
/// chega nele (assim "Acelera" e "Freia" valem para o trecho inteiro).
fn keyframes<T: Clone>(v: &[Chave<T>], tempo: impl Fn(f64) -> Tick, valor: impl Fn(&T) -> ParamValue) -> Vec<Keyframe> {
    let mut out: Vec<Keyframe> = v.iter().map(|c| keyframe(tempo(c.t), valor(&c.v), c.curva)).collect();
    for i in 1..out.len() {
        let chegada = keyframe(Tick(0), ParamValue::Float(0.0), v[i - 1].curva).in_influence;
        out[i].in_influence = chegada;
    }
    out
}

/// Grava o movimento no clipe (troca qualquer animação de Posição/Escala/Rotação que ele tinha
/// pela do movimento, partindo do valor fixo dele). Um passo só no Ctrl+Z.
pub fn aplicar(s: &mut Session, clipe: ClipId, m: Movimento, intensidade: f64, batidas: Option<Vec<f64>>) -> Result<(), String> {
    let q = s.active_sequence().ok_or("sem sequência aberta")?;
    let (w, h) = (q.settings.width as f64, q.settings.height as f64);
    let fr = q.settings.frame_rate;
    let fps = fr.num as f64 / fr.den.max(1) as f64;
    let (_, it) = q.find_item(clipe).ok_or("clipe não encontrado")?;
    let duracao = it.duration.0 as f64 / TICKS_PER_SECOND as f64;
    let pl = plano(m, &Parametros { duracao, fps, largura: w, altura: h, intensidade, batidas });
    let blur_idx = it.effects.iter().position(|e| e.effect == DESFOQUE && e.param("length").is_some_and(Param::is_animated));
    s.edit_group(&format!("Movimento: {}", m.nome()), |s| {
        // desfoque direcional: só o chicote usa; tira o de um chicote anterior
        if pl.desfoque.is_empty() {
            if let Some(i) = blur_idx {
                s.execute("effects.remove", json!({"clip": clipe.0, "index": i}))?;
            }
        } else if blur_idx.is_none() {
            s.execute("effects.apply", json!({"clips": [clipe.0], "effect": DESFOQUE}))?;
        }
        s.edit_sequence("Movimento", |q, _, _| {
            let Some((_, it)) = q.find_item_mut(clipe) else { return Ok(()) };
            let (inicio, fim) = (it.start, it.end());
            let tempo_clipe = |seg: f64| {
                let t = Tick((inicio.0 + (seg * TICKS_PER_SECOND as f64).round() as i64).min(fim.0 - 1).max(inicio.0));
                it.source_time_at(t)
            };
            let tempos_p: Vec<Tick> = pl.posicao.iter().map(|c| tempo_clipe(c.t)).collect();
            let tempos_e: Vec<Tick> = pl.escala.iter().map(|c| tempo_clipe(c.t)).collect();
            let tempos_r: Vec<Tick> = pl.rotacao.iter().map(|c| tempo_clipe(c.t)).collect();
            let tempos_d: Vec<Tick> = pl.desfoque.iter().map(|c| tempo_clipe(c.t)).collect();
            let por_indice = |ts: Vec<Tick>| move |seg_idx: f64| ts[seg_idx as usize];
            if let Some(e) = it.effects.iter_mut().find(|e| e.effect == "motion") {
                if let Some(p) = e.param_mut("position") {
                    let base = p.value.as_vec2().unwrap_or(Vec2::new(f64::NAN, f64::NAN));
                    let (bx, by) = (if base.x.is_nan() { w / 2.0 } else { base.x }, if base.y.is_nan() { h / 2.0 } else { base.y });
                    let idx: Vec<Chave<[f64; 2]>> = pl.posicao.iter().enumerate().map(|(i, c)| Chave { t: i as f64, v: c.v, curva: c.curva }).collect();
                    p.keyframes = keyframes(&idx, por_indice(tempos_p), |v| ParamValue::Vec2(Vec2::new(bx + v[0], by + v[1])));
                }
                if let Some(p) = e.param_mut("scale") {
                    let base = p.value.as_f64().unwrap_or(100.0);
                    let idx: Vec<Chave<f64>> = pl.escala.iter().enumerate().map(|(i, c)| Chave { t: i as f64, v: c.v, curva: c.curva }).collect();
                    p.keyframes = keyframes(&idx, por_indice(tempos_e), |v| ParamValue::Float(base * v / 100.0));
                }
                if let Some(p) = e.param_mut("rotation") {
                    let base = p.value.as_f64().unwrap_or(0.0);
                    let idx: Vec<Chave<f64>> = pl.rotacao.iter().enumerate().map(|(i, c)| Chave { t: i as f64, v: c.v, curva: c.curva }).collect();
                    p.keyframes = keyframes(&idx, por_indice(tempos_r), |v| ParamValue::Float(base + v));
                }
            }
            if !pl.desfoque.is_empty() {
                if let Some(e) = it.effects.iter_mut().rev().find(|e| e.effect == DESFOQUE) {
                    if let Some(p) = e.param_mut("direction") {
                        p.keyframes.clear();
                        p.value = ParamValue::Float(90.0);
                    }
                    if let Some(p) = e.param_mut("length") {
                        p.value = ParamValue::Float(0.0);
                        let idx: Vec<Chave<f64>> = pl.desfoque.iter().enumerate().map(|(i, c)| Chave { t: i as f64, v: c.v, curva: c.curva }).collect();
                        p.keyframes = keyframes(&idx, por_indice(tempos_d), |v| ParamValue::Float(*v));
                    }
                }
            }
            Ok(())
        })
    })
    .map_err(|e| e.to_string())
}

/// Tira o movimento: Posição, Escala e Rotação voltam ao valor fixo e o desfoque do chicote sai.
/// Um passo só no Ctrl+Z.
pub fn tirar(s: &mut Session, clipe: ClipId) -> Result<(), String> {
    let q = s.active_sequence().ok_or("sem sequência aberta")?;
    let (_, it) = q.find_item(clipe).ok_or("clipe não encontrado")?;
    let blur_idx = it.effects.iter().position(|e| e.effect == DESFOQUE && e.param("length").is_some_and(Param::is_animated));
    s.edit_group("Tirar movimento", |s| {
        if let Some(i) = blur_idx {
            s.execute("effects.remove", json!({"clip": clipe.0, "index": i}))?;
        }
        s.edit_sequence("Tirar movimento", |q, _, _| {
            if let Some(e) = q.find_item_mut(clipe).and_then(|(_, it)| it.effects.iter_mut().find(|e| e.effect == "motion")) {
                for nome in ["position", "scale", "rotation"] {
                    if let Some(p) = e.param_mut(nome) {
                        p.keyframes.clear();
                    }
                }
            }
            Ok(())
        })
    })
    .map_err(|e| e.to_string())
}

/// O clipe tem algum keyframe de Posição, Escala ou Rotação.
pub fn tem_movimento(s: &Session, clipe: ClipId) -> bool {
    s.active_sequence()
        .and_then(|q| q.find_item(clipe))
        .and_then(|(_, it)| it.effects.iter().find(|e| e.effect == "motion"))
        .is_some_and(|e| ["position", "scale", "rotation"].iter().any(|n| e.param(n).is_some_and(Param::is_animated)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn par(intensidade: f64, batidas: Option<Vec<f64>>) -> Parametros {
        Parametros { duracao: 4.0, fps: 30.0, largura: 1920.0, altura: 1080.0, intensidade, batidas }
    }

    #[test]
    fn todos_os_movimentos_tem_keyframes_dentro_do_clipe() {
        assert!(Movimento::TODOS.len() >= 20);
        for m in Movimento::TODOS {
            let pl = plano(m, &par(1.0, None));
            let total = pl.posicao.len() + pl.escala.len() + pl.rotacao.len();
            assert!(total >= 1, "{} sem keyframes", m.nome());
            let tudo: Vec<f64> = pl.posicao.iter().map(|c| c.t).chain(pl.escala.iter().map(|c| c.t)).chain(pl.rotacao.iter().map(|c| c.t)).chain(pl.desfoque.iter().map(|c| c.t)).collect();
            assert!(tudo.iter().all(|t| (0.0..=4.0).contains(t)), "{}: {tudo:?}", m.nome());
            assert!(tudo.iter().all(|t| ((t * 30.0) - (t * 30.0).round()).abs() < 1e-6), "{} fora do quadro", m.nome());
            // nada se mexe com intensidade zero
            let zero = plano(m, &par(0.0, None));
            assert!(zero.escala.iter().all(|c| (c.v - 100.0).abs() < 0.6), "{} escala com 0%", m.nome());
            assert!(zero.posicao.iter().all(|c| c.v[0].abs() < 1e-9 && c.v[1].abs() < 1e-9), "{}", m.nome());
            assert!(zero.rotacao.iter().all(|c| c.v.abs() < 1e-9), "{}", m.nome());
        }
    }

    #[test]
    fn zoom_lento_comeca_e_termina_certo() {
        let pl = plano(Movimento::ZoomLento, &par(1.0, None));
        assert_eq!(pl.escala.first().unwrap().t, 0.0);
        assert_eq!(pl.escala.first().unwrap().v, 100.0);
        assert_eq!(pl.escala.last().unwrap().t, 4.0);
        assert!((pl.escala.last().unwrap().v - 112.0).abs() < 1e-9);
        let forte = plano(Movimento::ZoomLento, &par(2.0, None));
        assert!((forte.escala.last().unwrap().v - 124.0).abs() < 1e-9, "200% dobra o quanto mexe");
        let fraco = plano(Movimento::ZoomLento, &par(0.5, None));
        assert!((fraco.escala.last().unwrap().v - 106.0).abs() < 1e-9);
    }

    #[test]
    fn soco_chega_a_115_em_4_quadros() {
        let pl = plano(Movimento::Soco, &par(1.0, None));
        assert_eq!(pl.escala[0].v, 100.0);
        assert!((pl.escala[1].t - 4.0 / 30.0).abs() < 1e-9);
        assert!((pl.escala[1].v - 115.0).abs() < 1e-9);
    }

    #[test]
    fn sincronizar_com_batidas() {
        let b = vec![0.5, 1.0, 1.5, 9.0];
        let pl = plano(Movimento::Soco, &par(1.0, Some(b.clone())));
        let picos: Vec<f64> = pl.escala.iter().filter(|c| (c.v - 115.0).abs() < 1e-9).map(|c| c.t).collect();
        assert_eq!(picos.len(), 3, "uma batida fora do clipe é ignorada: {picos:?}");
        for (p, t) in picos.iter().zip(&b) {
            assert!((p - t - 4.0 / 30.0).abs() < 1e-6);
        }
        let pulso = plano(Movimento::Batida, &par(1.0, Some(b.clone())));
        assert_eq!(pulso.escala.iter().filter(|c| c.v > 100.0).count(), 3);
        let tremor = plano(Movimento::TremorImpacto, &par(1.0, Some(b)));
        assert!(tremor.posicao.iter().any(|c| c.t > 0.5 && c.t < 0.9 && c.v[0].abs() > 1.0), "tremor começa na batida");
    }

    #[test]
    fn pan_cobre_a_borda() {
        let pl = plano(Movimento::PanEsquerda, &par(1.0, None));
        let dx = pl.posicao[0].v[0].abs();
        assert!(pl.escala[0].v >= 100.0 * (1920.0 + 2.0 * dx) / 1920.0);
        assert!(pl.posicao[0].v[0] < 0.0 && pl.posicao[1].v[0] > 0.0);
    }

    fn demo() -> (Session, ClipId) {
        let mut s = oz_motor::nova_sessao();
        s.execute("file.openDemoProject", json!({})).unwrap();
        let c = s.active_sequence().unwrap().video_tracks[0].items[0].id;
        (s, c)
    }

    fn motion(s: &Session, c: ClipId, nome: &str) -> Param {
        s.active_sequence().unwrap().find_item(c).unwrap().1.effects.iter().find(|e| e.effect == "motion").unwrap().param(nome).unwrap().clone()
    }

    #[test]
    fn aplicar_grava_keyframes_e_desfaz_num_passo() {
        let (mut s, c) = demo();
        let it = s.active_sequence().unwrap().find_item(c).unwrap().1.clone();
        let undo0 = s.history.undo.len();
        aplicar(&mut s, c, Movimento::ZoomLento, 1.0, None).unwrap();
        assert_eq!(s.history.undo.len(), undo0 + 1, "um passo só");
        let e = motion(&s, c, "scale");
        assert_eq!(e.keyframes.len(), 2);
        assert_eq!(e.keyframes[0].time, it.source_time_at(it.start));
        assert!((e.f64_at(e.keyframes[0].time) - 100.0).abs() < 1e-6);
        assert!((e.f64_at(e.keyframes[1].time) - 112.0).abs() < 1e-6);
        assert!(tem_movimento(&s, c));
        // o quadro muda no fim do clipe
        let t = Tick(it.end().0 - TICKS_PER_SECOND / 10);
        s.execute("edit.undo", json!({})).unwrap();
        let antes = s.try_render_program_with_offline_at(0.1, t).unwrap().0.px;
        s.execute("edit.redo", json!({})).unwrap();
        let depois = s.try_render_program_with_offline_at(0.1, t).unwrap().0.px;
        assert_ne!(antes, depois, "a imagem mudou");
        s.execute("edit.undo", json!({})).unwrap();
        assert!(!tem_movimento(&s, c), "Ctrl+Z tira tudo");
    }

    #[test]
    fn reaplicar_parte_do_valor_fixo_e_tirar_limpa() {
        let (mut s, c) = demo();
        aplicar(&mut s, c, Movimento::ZoomSaindo, 1.0, None).unwrap();
        aplicar(&mut s, c, Movimento::ZoomLento, 1.0, None).unwrap();
        let e = motion(&s, c, "scale");
        assert!((e.keyframes[0].value.as_f64().unwrap() - 100.0).abs() < 1e-6, "não acumula o anterior");
        aplicar(&mut s, c, Movimento::ChicoteSaida, 1.5, None).unwrap();
        let it = s.active_sequence().unwrap().find_item(c).unwrap().1.clone();
        assert!(it.effects.iter().any(|e| e.effect == DESFOQUE), "chicote põe o desfoque");
        assert!(motion(&s, c, "position").is_animated());
        tirar(&mut s, c).unwrap();
        assert!(!tem_movimento(&s, c));
        let it = s.active_sequence().unwrap().find_item(c).unwrap().1.clone();
        assert!(!it.effects.iter().any(|e| e.effect == DESFOQUE), "o desfoque sai junto");
    }

    #[test]
    fn todos_aplicam_no_clipe_sem_erro() {
        let (mut s, c) = demo();
        for m in Movimento::TODOS {
            aplicar(&mut s, c, m, 1.0, if m.segue_batida() { Some(vec![0.2, 0.7]) } else { None }).unwrap_or_else(|e| panic!("{}: {e}", m.nome()));
        }
    }
}
