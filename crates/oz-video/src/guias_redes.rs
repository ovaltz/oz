//! Guias das redes no visor: as áreas que a interface do Reels, do TikTok e do Shorts cobre num
//! vídeo vertical (nome do perfil, legenda, botões de curtir/comentar). Medidas aproximadas, em
//! fração do quadro, desenhadas por nós a partir do layout público de cada app; não saem no vídeo.

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Rede {
    #[default]
    Nenhuma,
    Reels,
    TikTok,
    Shorts,
}

impl Rede {
    pub const TODAS: [Rede; 4] = [Rede::Nenhuma, Rede::Reels, Rede::TikTok, Rede::Shorts];

    pub fn nome(self) -> &'static str {
        match self {
            Rede::Nenhuma => "Sem guia",
            Rede::Reels => "Reels",
            Rede::TikTok => "TikTok",
            Rede::Shorts => "Shorts",
        }
    }

    /// Retângulos cobertos, como (x0, y0, x1, y1) em fração do quadro.
    pub fn areas(self) -> &'static [[f32; 4]] {
        match self {
            Rede::Nenhuma => &[],
            // topo (câmera/abas), rodapé (perfil, legenda, áudio), coluna de botões à direita
            Rede::Reels => &[[0.0, 0.0, 1.0, 0.10], [0.0, 0.78, 1.0, 1.0], [0.86, 0.45, 1.0, 0.78]],
            Rede::TikTok => &[[0.0, 0.0, 1.0, 0.08], [0.0, 0.80, 1.0, 1.0], [0.84, 0.38, 1.0, 0.80], [0.0, 0.70, 0.84, 0.80]],
            Rede::Shorts => &[[0.0, 0.0, 1.0, 0.07], [0.0, 0.82, 1.0, 1.0], [0.85, 0.48, 1.0, 0.82]],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn areas_dentro_do_quadro_e_centro_livre() {
        for r in Rede::TODAS {
            for a in r.areas() {
                assert!(a[0] >= 0.0 && a[1] >= 0.0 && a[2] <= 1.0 && a[3] <= 1.0 && a[0] < a[2] && a[1] < a[3], "{}", r.nome());
                // o meio do vídeo fica sempre livre
                assert!(!(a[0] <= 0.5 && a[2] >= 0.5 && a[1] <= 0.5 && a[3] >= 0.5), "{}", r.nome());
            }
        }
    }
}
