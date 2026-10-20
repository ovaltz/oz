//! Conversão entre tempo e posição na tela da timeline (zoom e rolagem).

use filmcraft_time::{TICKS_PER_SECOND, Tick};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Regua {
    /// Posição x (na tela) onde a timeline começa.
    pub x0: f32,
    /// Pixels por segundo (zoom).
    pub px_por_seg: f32,
    /// Segundo que aparece em `x0` (rolagem).
    pub inicio_seg: f64,
}

impl Regua {
    pub fn x(&self, t: Tick) -> f32 {
        self.x0 + ((seg(t) - self.inicio_seg) as f32) * self.px_por_seg
    }
    pub fn tempo(&self, x: f32) -> Tick {
        tick(self.inicio_seg + f64::from((x - self.x0) / self.px_por_seg))
    }
    /// Zoom mantendo fixo o instante que está sob o ponteiro.
    pub fn zoom_em(&mut self, x: f32, fator: f32) {
        let fixo = self.tempo(x);
        self.px_por_seg = (self.px_por_seg * fator).clamp(4.0, 2000.0);
        self.inicio_seg = seg(fixo) - f64::from((x - self.x0) / self.px_por_seg);
    }
    /// Intervalo entre marcas da régua, em segundos, para não ficar nem apertado nem vazio.
    pub fn passo_marcas(&self) -> f64 {
        const PASSOS: [f64; 10] = [0.1, 0.25, 0.5, 1.0, 2.0, 5.0, 10.0, 15.0, 30.0, 60.0];
        PASSOS.into_iter().find(|p| (*p as f32) * self.px_por_seg >= 70.0).unwrap_or(120.0)
    }
}

pub fn seg(t: Tick) -> f64 {
    t.0 as f64 / TICKS_PER_SECOND as f64
}

pub fn tick(s: f64) -> Tick {
    Tick((s * TICKS_PER_SECOND as f64).round() as i64)
}

/// "00:12.5" para rótulos curtos.
pub fn rotulo(s: f64) -> String {
    let m = (s / 60.0).floor();
    let r = s - m * 60.0;
    if (r - r.round()).abs() < 1e-6 { format!("{:02}:{:02}", m as i64, r.round() as i64) } else { format!("{:02}:{:04.1}", m as i64, r) }
}

/// Timecode completo (minutos, segundos, quadros) para o visor.
pub fn timecode(t: Tick, fps: f64) -> String {
    let total = seg(t).max(0.0);
    let q = ((total.fract()) * fps).floor() as i64;
    let s = total.floor() as i64;
    format!("{:02}:{:02}:{:02}:{:02}", s / 3600, (s / 60) % 60, s % 60, q)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tempo_e_posicao_vao_e_voltam() {
        let r = Regua { x0: 100.0, px_por_seg: 50.0, inicio_seg: 2.0 };
        assert_eq!(r.x(tick(2.0)), 100.0);
        assert_eq!(r.x(tick(4.0)), 200.0);
        assert!((seg(r.tempo(225.0)) - 4.5).abs() < 1e-6);
    }

    #[test]
    fn zoom_mantem_o_ponto_sob_o_ponteiro() {
        let mut r = Regua { x0: 0.0, px_por_seg: 50.0, inicio_seg: 0.0 };
        let antes = seg(r.tempo(300.0));
        r.zoom_em(300.0, 2.0);
        assert!((seg(r.tempo(300.0)) - antes).abs() < 1e-6);
        assert_eq!(r.px_por_seg, 100.0);
    }

    #[test]
    fn marcas_e_rotulos() {
        assert_eq!(Regua { x0: 0.0, px_por_seg: 100.0, inicio_seg: 0.0 }.passo_marcas(), 1.0);
        assert_eq!(Regua { x0: 0.0, px_por_seg: 10.0, inicio_seg: 0.0 }.passo_marcas(), 10.0);
        assert_eq!(rotulo(75.0), "01:15");
        assert_eq!(rotulo(2.5), "00:02.5");
        assert_eq!(timecode(tick(61.5), 30.0), "00:01:01:15");
    }
}
