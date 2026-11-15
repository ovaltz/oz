//! Linha de comando do motor do OZ AI Studio (testes sem abrir a interface).
//!
//! oz-ai maquina                 → placa de vídeo e memória
//! oz-ai modelos <pasta>         → modelos na pasta e problemas encontrados
//! oz-ai selo <vram_gb> <ram_gb> → selo de um modelo nesta máquina
//! oz-ai comfy-yaml <pasta>      → extra_model_paths.yaml para a pasta de modelos

use oz_ai_motor::{comfy, maquina, pasta_modelos, selo};
use std::path::Path;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        ["maquina"] => {
            let m = maquina::detectar();
            println!("{}", m.resumo());
        }
        ["modelos", pasta] => match pasta_modelos::ler(Path::new(pasta)) {
            Ok(lista) => println!("{}", serde_json::to_string_pretty(&lista).unwrap()),
            Err(e) => {
                eprintln!("Não consegui ler a pasta: {e}");
                return ExitCode::FAILURE;
            }
        },
        ["selo", vram, ram] => {
            let (Ok(vram), Ok(ram)) = (vram.parse::<u64>(), ram.parse::<u64>()) else {
                eprintln!("Use números em GB, ex.: oz-ai selo 24 16");
                return ExitCode::FAILURE;
            };
            let m = maquina::detectar();
            let s = selo::avaliar(
                &m,
                &selo::Requisitos {
                    vram_mb: vram * 1024,
                    ram_mb: ram * 1024,
                },
            );
            println!("{} ({})", s.texto(), m.resumo());
        }
        ["comfy-yaml", pasta] => print!("{}", comfy::yaml_caminhos(Path::new(pasta))),
        _ => {
            eprintln!(
                "Uso: oz-ai maquina | modelos <pasta> | selo <vram_gb> <ram_gb> | comfy-yaml <pasta>"
            );
            return ExitCode::FAILURE;
        }
    }
    ExitCode::SUCCESS
}
