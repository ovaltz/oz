//! O selo de compatibilidade de um modelo com a máquina: 🟢 roda bem, 🟡 roda devagar, 🔴 não recomendado.
//!
//! Regra (estimativa, a calibrar com o banco de testes na máquina do dono):
//! - 🟢 o modelo cabe inteiro na placa de vídeo e a RAM pedida existe;
//! - 🟡 não cabe na placa, mas cabe somando metade da RAM (o ComfyUI joga o resto para a RAM, mais lento);
//! - 🔴 nem assim cabe: lento a ponto de travar o computador.

use crate::maquina::Maquina;
use serde::{Deserialize, Serialize};

/// O que um modelo precisa para rodar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Requisitos {
    /// Memória de vídeo para rodar sem jogar nada para a RAM, em MB.
    pub vram_mb: u64,
    /// RAM mínima do computador, em MB.
    pub ram_mb: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Selo {
    Verde,
    Amarelo,
    Vermelho,
}

impl Selo {
    pub fn texto(self) -> &'static str {
        match self {
            Selo::Verde => "Roda bem no seu PC",
            Selo::Amarelo => "Roda devagar no seu PC",
            Selo::Vermelho => "Pesado demais para o seu PC",
        }
    }
}

pub fn avaliar(m: &Maquina, r: &Requisitos) -> Selo {
    let vram = m.vram_mb();
    if m.ram_mb < r.ram_mb {
        return Selo::Vermelho;
    }
    if vram >= r.vram_mb {
        Selo::Verde
    } else if vram > 0 && vram + m.ram_mb / 2 >= r.vram_mb {
        Selo::Amarelo
    } else {
        Selo::Vermelho
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::maquina::Placa;

    fn pc_do_dono() -> Maquina {
        Maquina {
            placas: vec![Placa {
                nome: "NVIDIA GeForce RTX 3060".into(),
                vram_mb: 12 * 1024,
            }],
            ram_mb: 16 * 1024,
        }
    }

    fn req(vram_gb: u64, ram_gb: u64) -> Requisitos {
        Requisitos {
            vram_mb: vram_gb * 1024,
            ram_mb: ram_gb * 1024,
        }
    }

    #[test]
    fn wan_5b_roda_bem_na_3060() {
        assert_eq!(avaliar(&pc_do_dono(), &req(10, 16)), Selo::Verde);
    }

    #[test]
    fn modelo_um_pouco_maior_roda_devagar() {
        assert_eq!(avaliar(&pc_do_dono(), &req(18, 16)), Selo::Amarelo);
    }

    #[test]
    fn minimax_h3_e_vermelho_na_3060() {
        assert_eq!(avaliar(&pc_do_dono(), &req(24, 16)), Selo::Vermelho);
    }

    #[test]
    fn falta_de_ram_e_vermelho_mesmo_com_placa_boa() {
        assert_eq!(avaliar(&pc_do_dono(), &req(8, 64)), Selo::Vermelho);
    }

    #[test]
    fn sem_placa_nvidia_so_cabe_se_nao_pedir_placa() {
        let m = Maquina {
            placas: vec![],
            ram_mb: 32 * 1024,
        };
        assert_eq!(avaliar(&m, &req(4, 8)), Selo::Vermelho);
        assert_eq!(avaliar(&m, &req(0, 8)), Selo::Verde);
    }
}
