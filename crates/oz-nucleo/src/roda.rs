//! Roda de ferramentas do Studio (veio do OZ Vídeo): segura a tecla, a roda abre em volta do ponteiro, aponta e solta.
//! Sempre 8 posições fixas (4 direções + 4 diagonais), para criar memória muscular.

// Posições, no sentido do relógio a partir de cima: 0 cima, 1 cima-direita, 2 direita,
// 3 baixo-direita, 4 baixo, 5 baixo-esquerda, 6 esquerda, 7 cima-esquerda.

/// Distância mínima (pixels) do centro para escolher uma posição; mais perto = nenhuma.
pub const RAIO_MORTO: f32 = 28.0;

/// Qual das 8 posições o ponteiro aponta (`None` perto demais do centro).
pub fn posicao(centro: [f32; 2], ponteiro: [f32; 2]) -> Option<usize> {
    let (dx, dy) = (ponteiro[0] - centro[0], ponteiro[1] - centro[1]);
    if (dx * dx + dy * dy).sqrt() < RAIO_MORTO {
        return None;
    }
    // ângulo a partir de cima, no sentido do relógio (y da tela cresce para baixo)
    let angulo = dx.atan2(-dy).to_degrees().rem_euclid(360.0);
    Some(((angulo / 45.0).round() as usize) % 8)
}

/// Centro de cada posição, a `raio` do centro da roda.
pub fn ponto_da_posicao(centro: [f32; 2], i: usize, raio: f32) -> [f32; 2] {
    let a = (i as f32 * 45.0).to_radians();
    [centro[0] + raio * a.sin(), centro[1] - raio * a.cos()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn as_oito_direcoes() {
        let c = [100.0, 100.0];
        assert_eq!(posicao(c, [100.0, 40.0]), Some(0), "cima");
        assert_eq!(posicao(c, [150.0, 50.0]), Some(1), "cima-direita");
        assert_eq!(posicao(c, [170.0, 100.0]), Some(2), "direita");
        assert_eq!(posicao(c, [150.0, 150.0]), Some(3));
        assert_eq!(posicao(c, [100.0, 170.0]), Some(4), "baixo");
        assert_eq!(posicao(c, [50.0, 150.0]), Some(5));
        assert_eq!(posicao(c, [30.0, 100.0]), Some(6), "esquerda");
        assert_eq!(posicao(c, [50.0, 50.0]), Some(7));
    }

    #[test]
    fn perto_do_centro_nao_escolhe() {
        assert_eq!(posicao([0.0, 0.0], [10.0, 10.0]), None);
    }

    #[test]
    fn ponto_e_posicao_batem() {
        for i in 0..8 {
            let p = ponto_da_posicao([50.0, 50.0], i, 80.0);
            assert_eq!(posicao([50.0, 50.0], p), Some(i));
        }
    }
}
