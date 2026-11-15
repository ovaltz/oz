//! Detecta a máquina: placa de vídeo (NVIDIA, via `nvidia-smi`) e memória RAM.

use serde::Serialize;
use std::process::Command;

/// Uma placa de vídeo encontrada.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Placa {
    pub nome: String,
    /// Memória de vídeo total, em MB.
    pub vram_mb: u64,
}

/// O que importa da máquina para rodar IA.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Maquina {
    /// Placas encontradas; a primeira é a que o app usa.
    pub placas: Vec<Placa>,
    /// Memória RAM total, em MB.
    pub ram_mb: u64,
}

impl Maquina {
    /// Memória de vídeo da placa principal (0 se não houver placa NVIDIA).
    pub fn vram_mb(&self) -> u64 {
        self.placas.first().map_or(0, |p| p.vram_mb)
    }

    /// Resumo curto para a tela: "RTX 3060 · 12 GB · 16 GB de RAM".
    pub fn resumo(&self) -> String {
        let ram = gb(self.ram_mb);
        match self.placas.first() {
            Some(p) => format!(
                "{} · {} GB · {} GB de RAM",
                nome_curto(&p.nome),
                gb(p.vram_mb),
                ram
            ),
            None => format!("Sem placa NVIDIA · {ram} GB de RAM"),
        }
    }
}

fn gb(mb: u64) -> u64 {
    (mb + 512) / 1024
}

/// "NVIDIA GeForce RTX 3060" → "RTX 3060".
fn nome_curto(nome: &str) -> &str {
    let sem_marca = nome.strip_prefix("NVIDIA ").unwrap_or(nome);
    sem_marca.strip_prefix("GeForce ").unwrap_or(sem_marca)
}

/// Lê a saída de `nvidia-smi --query-gpu=name,memory.total --format=csv,noheader,nounits`.
/// Linhas que não fazem sentido são ignoradas.
pub fn ler_nvidia_smi(saida: &str) -> Vec<Placa> {
    saida
        .lines()
        .filter_map(|linha| {
            let (nome, mem) = linha.rsplit_once(',')?;
            let vram_mb = mem.trim().parse().ok()?;
            let nome = nome.trim();
            (!nome.is_empty()).then(|| Placa {
                nome: nome.to_string(),
                vram_mb,
            })
        })
        .collect()
}

/// Detecta a máquina de verdade. Sem `nvidia-smi` (sem placa NVIDIA), a lista de placas vem vazia.
pub fn detectar() -> Maquina {
    let placas = Command::new("nvidia-smi")
        .args([
            "--query-gpu=name,memory.total",
            "--format=csv,noheader,nounits",
        ])
        .output()
        .ok()
        .filter(|s| s.status.success())
        .map(|s| ler_nvidia_smi(&String::from_utf8_lossy(&s.stdout)))
        .unwrap_or_default();
    let mut sys = sysinfo::System::new();
    sys.refresh_memory();
    Maquina {
        placas,
        ram_mb: sys.total_memory() / (1024 * 1024),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn le_a_saida_do_nvidia_smi() {
        let placas =
            ler_nvidia_smi("NVIDIA GeForce RTX 3060, 12288\nlixo\n, 10\nRTX A6000, 49140\n");
        assert_eq!(
            placas,
            vec![
                Placa {
                    nome: "NVIDIA GeForce RTX 3060".into(),
                    vram_mb: 12288
                },
                Placa {
                    nome: "RTX A6000".into(),
                    vram_mb: 49140
                },
            ]
        );
    }

    #[test]
    fn resumo_da_maquina_do_dono() {
        let m = Maquina {
            placas: vec![Placa {
                nome: "NVIDIA GeForce RTX 3060".into(),
                vram_mb: 12288,
            }],
            ram_mb: 16304,
        };
        assert_eq!(m.resumo(), "RTX 3060 · 12 GB · 16 GB de RAM");
        assert_eq!(m.vram_mb(), 12288);
    }

    #[test]
    fn resumo_sem_placa() {
        let m = Maquina {
            placas: vec![],
            ram_mb: 8192,
        };
        assert_eq!(m.resumo(), "Sem placa NVIDIA · 8 GB de RAM");
        assert_eq!(m.vram_mb(), 0);
    }
}
