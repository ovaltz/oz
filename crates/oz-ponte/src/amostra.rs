//! Amostras animadas para as dicas do catálogo: o efeito aplicado num "oz" grande, com o
//! parâmetro principal indo do padrão até um valor típico e voltando (ou, sem parâmetro numérico,
//! alternando sem e com o efeito). Roda fora da thread da tela; quem chama converte para imagem.

use std::sync::Arc;

use effectcraft_keyframe::Value;
use filmcraft_frame::VideoFrame;
use filmcraft_time::Tick;

use crate::efeitos::{self, Tipo};
use crate::timeline_motion::MapaTempo;
use crate::{FonteMotion, criar};

/// Parâmetros que mais mostram o efeito (pelo nome do After), em ordem de preferência.
const PREFERIDOS: &[&str] = &["Blurriness", "Blur Radius", "Glow Intensity", "Amount", "Intensity", "Strength", "Radius", "Brightness", "Saturation", "Master Saturation", "Hue", "Master Hue", "Amount to Tint"];

/// Segundo do motion de amostra em que o texto já entrou e ainda não saiu.
const MEIO: f64 = 1.5;

fn tick(s: f64) -> Tick {
    Tick((s * effectcraft_time::TICKS_PER_SECOND as f64) as i64)
}

/// O valor típico para animar um parâmetro numérico: do padrão até 60% do caminho para a ponta
/// do controle deslizante (ou um passo fixo, se o controle não tiver ponta).
fn alvo(padrao: f64, min: f64, max: f64) -> f64 {
    if max.is_finite() && max > padrao + 1e-9 {
        padrao + (max - padrao) * 0.6
    } else if min.is_finite() && min < padrao - 1e-9 {
        padrao - (padrao - min) * 0.6
    } else {
        padrao + padrao.abs().max(10.0)
    }
}

/// `n` quadros (`largura`×`altura`) do efeito `id` aplicado num "oz" grande, em loop.
/// `None` se o efeito não existe.
pub fn quadros_efeito(id: &str, n: usize, largura: u32, altura: u32) -> Option<Vec<VideoFrame>> {
    let n = n.max(2);
    let (mut p, comp) = criar::motion_texto(largura, altura, (12, 1), 3.0, "oz");
    if let Some(mut t) = criar::ler_texto(&p, comp, 0) {
        t.tamanho = (altura as f64 * 0.62).round();
        criar::escrever_texto(&mut p, comp, 0, &t);
    }
    let uid = efeitos::adicionar(&mut p, comp, 0, id)?;
    let dur = p.comp(comp).map(|c| c.duration.0).unwrap_or(0);
    let mapa = MapaTempo { inicio_clipe: Tick(0), corte_inicio: Tick(0), duracao: Tick(dur) };
    let t = tick(MEIO);
    let principal = efeitos::listar(&p, comp, 0, &mapa, t).into_iter().find(|e| e.uid == uid).and_then(|e| {
        let numericos: Vec<_> = e
            .params
            .into_iter()
            .filter_map(|pr| match (&pr.tipo, &pr.valor) {
                (Tipo::Numero { min, max, .. }, Value::Scalar(v)) if pr.animavel => Some((pr.nome_after.clone(), (pr.uid, *v, alvo(*v, *min, *max)))),
                _ => None,
            })
            .collect();
        // o parâmetro que mais "mostra" o efeito; senão o primeiro número
        PREFERIDOS.iter().find_map(|n| numericos.iter().find(|(nome, _)| nome == n)).or(numericos.first()).map(|(_, v)| *v)
    });
    let mut quadros = Vec::with_capacity(n);
    for k in 0..n {
        // vai e volta suave (0 → 1 → 0)
        let fase = (1.0 - (std::f64::consts::TAU * k as f64 / n as f64).cos()) / 2.0;
        let mut q = p.clone();
        match principal {
            Some((puid, de, ate)) => {
                efeitos::escrever(&mut q, comp, 0, puid, &mapa, t, Value::Scalar(de + (ate - de) * fase));
            }
            // sem número para animar: metade do loop sem o efeito, metade com
            None => {
                efeitos::ligar(&mut q, comp, 0, uid, k >= n / 2);
            }
        }
        let f = FonteMotion::new("amostra", Arc::new(q), comp).ok()?;
        quadros.push(f.quadro_com(t, 1.0, false));
    }
    Some(quadros)
}

/// `n` quadros espalhados pela duração de um motion (para tocar um preset ao passar o mouse).
pub fn quadros_motion(f: &FonteMotion, n: usize, escala: f32) -> Vec<VideoFrame> {
    let n = n.max(1);
    let dur = f.projeto().comp(f.comp()).map(|c| c.duration.0).unwrap_or(0);
    (0..n).map(|k| f.quadro_com(Tick((dur as f64 * k as f64 / n as f64) as i64), escala, false)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id_de(nome: &str) -> &'static str {
        effectcraft_effects::all().into_iter().find(|s| s.name == nome).map(|s| s.id).expect("efeito existe")
    }

    fn assinatura(f: &VideoFrame) -> Vec<u32> {
        let filmcraft_frame::PixelData::RgbaF32(px) = &f.data else { panic!("rgba f32") };
        px.chunks(4 * 97).map(|c| c.iter().map(|v| (v * 255.0) as u32).sum()).collect()
    }

    #[test]
    fn amostra_de_desfoque_muda_ao_longo_do_loop() {
        let q = quadros_efeito(id_de("Gaussian Blur"), 6, 160, 90).expect("gera");
        assert_eq!(q.len(), 6);
        assert_eq!((q[0].width, q[0].height), (160, 90));
        let a: Vec<_> = q.iter().map(assinatura).collect();
        assert!(a[0].iter().any(|v| *v > 0), "o texto aparece");
        assert_ne!(a[0], a[3], "no meio do loop o desfoque está forte");
    }

    #[test]
    fn efeito_inexistente_nao_gera() {
        assert!(quadros_efeito("nao.existe", 4, 64, 36).is_none());
    }
}
