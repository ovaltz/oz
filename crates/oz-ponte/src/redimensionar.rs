//! Redimensionar livre, como no Illustrator: 8 alças (4 cantos + 4 meios dos lados). Puxar um
//! lado muda só a largura ou só a altura; puxar um canto muda as duas (Shift mantém a proporção;
//! Alt redimensiona a partir do centro). O lado oposto fica parado.
//!
//! Formas feitas pelo app (retângulo, elipse, desenho) mudam de tamanho de verdade (largura e
//! altura da forma); texto, imagem e grupos ganham escala X/Y separadas. A conta é na caixa
//! alinhada aos eixos (elementos girados usam a caixa que os envolve).

use effectcraft_project::{ItemId as EcItemId, Project as EcProject};
use filmcraft_time::Tick;

use crate::formas;
use crate::propriedades::{self, Prop, Valor};
use crate::selecao::{Cantos, Ret, raizes};
use crate::timeline_motion::MapaTempo;

/// Qual alça: horizontal (-1 esquerda, 0 meio, 1 direita) e vertical (-1 cima, 0 meio, 1 baixo).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Alca {
    pub h: i8,
    pub v: i8,
}

impl Alca {
    /// As 8 alças, na ordem: cantos (sentido horário a partir de cima à esquerda) e meios.
    pub const TODAS: [Alca; 8] = [
        Alca { h: -1, v: -1 },
        Alca { h: 1, v: -1 },
        Alca { h: 1, v: 1 },
        Alca { h: -1, v: 1 },
        Alca { h: 0, v: -1 },
        Alca { h: 1, v: 0 },
        Alca { h: 0, v: 1 },
        Alca { h: -1, v: 0 },
    ];

    pub fn canto(self) -> bool {
        self.h != 0 && self.v != 0
    }
}

/// Onde fica cada alça numa caixa dada pelos 4 cantos (girada ou não).
pub fn posicoes(c: &Cantos) -> [[f64; 2]; 8] {
    let meio = |a: [f64; 2], b: [f64; 2]| [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
    [c[0], c[1], c[2], c[3], meio(c[0], c[1]), meio(c[1], c[2]), meio(c[2], c[3]), meio(c[3], c[0])]
}

/// A caixa nova ao puxar `alca` de `de` até `agora`.
pub fn nova_caixa(r: Ret, alca: Alca, de: [f64; 2], agora: [f64; 2], proporcao: bool, do_centro: bool) -> Ret {
    let (dx, dy) = (agora[0] - de[0], agora[1] - de[1]);
    let [mut x0, mut y0, mut x1, mut y1] = r;
    let (w0, h0) = (r[2] - r[0], r[3] - r[1]);
    let k = if do_centro { 2.0 } else { 1.0 };
    // quanto a largura e a altura mudam (positivo = cresce)
    let mut dw = f64::from(alca.h) * dx * k;
    let mut dh = f64::from(alca.v) * dy * k;
    if proporcao && alca.canto() && w0 > 0.0 && h0 > 0.0 {
        // segue o eixo que mais andou, o outro acompanha na mesma proporção
        let (fw, fh) = ((w0 + dw) / w0, (h0 + dh) / h0);
        let f = if (fw - 1.0).abs() >= (fh - 1.0).abs() { fw } else { fh };
        dw = w0 * f - w0;
        dh = h0 * f - h0;
    }
    let (nw, nh) = ((w0 + dw).max(1.0), (h0 + dh).max(1.0));
    if alca.h != 0 {
        if do_centro {
            let c = (x0 + x1) / 2.0;
            (x0, x1) = (c - nw / 2.0, c + nw / 2.0);
        } else if alca.h > 0 {
            x1 = x0 + nw;
        } else {
            x0 = x1 - nw;
        }
    }
    if alca.v != 0 || (proporcao && alca.canto()) {
        if do_centro {
            let c = (y0 + y1) / 2.0;
            (y0, y1) = (c - nh / 2.0, c + nh / 2.0);
        } else if alca.v > 0 {
            y1 = y0 + nh;
        } else {
            y0 = y1 - nh;
        }
    }
    [x0, y0, x1, y1]
}

/// Como cada elemento estava no começo do gesto.
#[derive(Clone, Debug, PartialEq)]
pub struct BaseTamanho {
    pub camada: usize,
    pub pos: [f64; 2],
    pub escala: [f64; 2],
    /// Largura e altura da forma (só formas feitas pelo app).
    pub forma: Option<formas::Forma>,
}

pub fn bases(p: &EcProject, comp: EcItemId, sel: &[usize], mapa: &MapaTempo, t: Tick) -> Vec<BaseTamanho> {
    raizes(p, comp, sel)
        .into_iter()
        .filter_map(|i| {
            let pos = match propriedades::ler(p, comp, i, Prop::Posicao, mapa, t)?.valor {
                Valor::XY(x, y) => [x, y],
                Valor::Um(_) => return None,
            };
            let escala = propriedades::ler_escala_xy(p, comp, i, mapa, t).unwrap_or([100.0, 100.0]);
            let forma = formas::ler_forma(p, comp, i).filter(|f| f.tipo != formas::TipoForma::Desenho && f.largura > 0.0 && f.altura > 0.0);
            Some(BaseTamanho { camada: i, pos, escala, forma })
        })
        .collect()
}

/// Leva os elementos da caixa `de` (no começo do gesto) para a caixa `para`.
pub fn aplicar(p: &mut EcProject, comp: EcItemId, bases: &[BaseTamanho], mapa: &MapaTempo, t: Tick, de: Ret, para: Ret) -> bool {
    let (w0, h0) = ((de[2] - de[0]).max(1e-6), (de[3] - de[1]).max(1e-6));
    let (sx, sy) = ((para[2] - para[0]) / w0, (para[3] - para[1]) / h0);
    let r1 = |v: f64| (v * 10.0).round() / 10.0;
    let mut mudou = false;
    for b in bases {
        let pos = Valor::XY(para[0] + (b.pos[0] - de[0]) * sx, para[1] + (b.pos[1] - de[1]) * sy);
        mudou |= propriedades::escrever(p, comp, b.camada, Prop::Posicao, mapa, t, pos);
        match &b.forma {
            Some(f) => {
                let mut nova = f.clone();
                nova.largura = r1((f.largura * sx).max(1.0));
                nova.altura = r1((f.altura * sy).max(1.0));
                mudou |= formas::escrever_forma(p, comp, b.camada, &nova);
            }
            None => {
                mudou |= propriedades::escrever_escala_xy(p, comp, b.camada, mapa, t, [r1(b.escala[0] * sx), r1(b.escala[1] * sy)]);
            }
        }
    }
    mudou
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::criar::motion_texto;
    use crate::formas::{TipoForma, adicionar_forma, ler_forma};

    const R: Ret = [100.0, 100.0, 300.0, 200.0];

    #[test]
    fn lado_muda_so_uma_medida_e_o_oposto_fica() {
        assert_eq!(nova_caixa(R, Alca { h: 1, v: 0 }, [300.0, 150.0], [350.0, 190.0], false, false), [100.0, 100.0, 350.0, 200.0]);
        assert_eq!(nova_caixa(R, Alca { h: 0, v: -1 }, [200.0, 100.0], [260.0, 60.0], false, false), [100.0, 60.0, 300.0, 200.0]);
    }

    #[test]
    fn canto_livre_shift_proporcao_alt_centro() {
        assert_eq!(nova_caixa(R, Alca { h: 1, v: 1 }, [300.0, 200.0], [400.0, 210.0], false, false), [100.0, 100.0, 400.0, 210.0]);
        // Shift: 2× na largura leva a altura junto
        assert_eq!(nova_caixa(R, Alca { h: 1, v: 1 }, [300.0, 200.0], [500.0, 210.0], true, false), [100.0, 100.0, 500.0, 300.0]);
        // Alt: cresce para os dois lados
        assert_eq!(nova_caixa(R, Alca { h: 1, v: 0 }, [300.0, 150.0], [320.0, 150.0], false, true), [80.0, 100.0, 320.0, 200.0]);
    }

    fn mapa() -> MapaTempo {
        MapaTempo { inicio_clipe: Tick(0), corte_inicio: Tick(0), duracao: Tick(filmcraft_time::TICKS_PER_SECOND * 3) }
    }

    #[test]
    fn forma_muda_largura_de_verdade_e_texto_ganha_escala_xy() {
        let (mut p, comp) = motion_texto(1920, 1080, (30, 1), 3.0, "A");
        let f = adicionar_forma(&mut p, comp, TipoForma::Retangulo).unwrap();
        let texto = if f == 0 { 1 } else { 0 };
        let t = Tick(filmcraft_time::TICKS_PER_SECOND * 2);
        let m = mapa();
        let antes = ler_forma(&p, comp, f).unwrap();
        let b = bases(&p, comp, &[f], &m, t);
        let pos0 = b[0].pos;
        // caixa da forma em volta da posição; puxar o lado direito dobra a largura
        let de = [pos0[0] - antes.largura / 2.0, pos0[1] - antes.altura / 2.0, pos0[0] + antes.largura / 2.0, pos0[1] + antes.altura / 2.0];
        let para = [de[0], de[1], de[0] + antes.largura * 2.0, de[3]];
        assert!(aplicar(&mut p, comp, &b, &m, t, de, para));
        let depois = ler_forma(&p, comp, f).unwrap();
        assert!((depois.largura - antes.largura * 2.0).abs() < 0.2 && (depois.altura - antes.altura).abs() < 0.01);
        let novo_pos = match propriedades::ler(&p, comp, f, Prop::Posicao, &m, t).unwrap().valor {
            Valor::XY(x, _) => x,
            _ => panic!(),
        };
        assert!((novo_pos - (pos0[0] + antes.largura / 2.0)).abs() < 0.01, "o lado esquerdo fica parado: o centro anda meia largura");
        let bt = bases(&p, comp, &[texto], &m, t);
        assert!(aplicar(&mut p, comp, &bt, &m, t, [0.0, 0.0, 100.0, 100.0], [0.0, 0.0, 150.0, 100.0]));
        let e = propriedades::ler_escala_xy(&p, comp, texto, &m, t).unwrap();
        assert!((e[0] - bt[0].escala[0] * 1.5).abs() < 0.2 && (e[1] - bt[0].escala[1]).abs() < 0.01, "escala X/Y separadas: {e:?}");
    }
}
