//! Linha de comando do motor do OZ AI Studio (testes sem abrir a interface).
//!
//! oz-ai maquina                 → placa de vídeo e memória
//! oz-ai modelos <pasta>         → modelos na pasta e problemas encontrados
//! oz-ai selo <vram_gb> <ram_gb> → selo de um modelo nesta máquina
//! oz-ai comfy-yaml <pasta>      → extra_model_paths.yaml para a pasta de modelos
//! oz-ai aria2 [pasta_dados]      → acha o aria2c; se não houver, instala em <pasta_dados>/aria2
//! oz-ai chat <opus|sonnet|haiku|local:modelo> <mensagem> → pergunta ao Claude (chave em
//!   ANTHROPIC_API_KEY) ou à IA local do Ollama (ex.: local:qwen3.5:9b)
//! oz-ai gerar-imagem <pasta_comfy> <pasta_modelos> <texto> <saida.png> → gera com o Z-Image Turbo
//! oz-ai gerar-video <pasta_comfy> <pasta_modelos> <texto> <saida.mp4> → gera 3 s com o Wan 2.2 5B
//! oz-ai gerar-musica <pasta_comfy> <pasta_modelos> <estilo> <saida.mp3> → 30 s instrumental com o ACE-Step
//! oz-ai comfy-testar <pasta>    → acha o ComfyUI instalado, liga escondido, lista os modelos e desliga

use oz_ai_motor::{aria2, cerebro, comfy, comfy_api, geracao, maquina, pasta_modelos, selo};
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
        ["gerar-imagem", comfy_pasta, modelos, texto, saida] => {
            let fluxo =
                geracao::fluxo_z_image(texto, geracao::Proporcao::Paisagem, semente(), "OZ");
            return gerar(
                Path::new(comfy_pasta),
                Path::new(modelos),
                fluxo,
                Path::new(saida),
                900,
            );
        }
        ["gerar-musica", comfy_pasta, modelos, estilo, saida] => {
            let fluxo = geracao::fluxo_ace_step(estilo, "", 30, 100, "en", semente(), "OZ");
            return gerar(
                Path::new(comfy_pasta),
                Path::new(modelos),
                fluxo,
                Path::new(saida),
                1800,
            );
        }
        ["gerar-video", comfy_pasta, modelos, texto, saida] => {
            let fluxo = geracao::fluxo_wan_5b(
                texto,
                geracao::Proporcao::Paisagem,
                3,
                semente(),
                None,
                "OZ",
            );
            return gerar(
                Path::new(comfy_pasta),
                Path::new(modelos),
                fluxo,
                Path::new(saida),
                3600,
            );
        }
        ["chat", modelo, mensagem] => return chat(modelo, mensagem),
        ["aria2"] => return achar_ou_instalar_aria2(None),
        ["aria2", pasta] => return achar_ou_instalar_aria2(Some(Path::new(pasta))),
        ["comfy-testar", pasta] => return testar_comfy(Path::new(pasta)),
        ["comfy-yaml", pasta] => print!("{}", comfy::yaml_caminhos(Path::new(pasta))),
        _ => {
            eprintln!(
                "Uso: oz-ai maquina | modelos <pasta> | selo <vram_gb> <ram_gb> | comfy-yaml <pasta> | comfy-testar <pasta> | aria2 [pasta_dados] | chat <modelo> <mensagem> | gerar-imagem|gerar-video|gerar-musica <comfy> <modelos> <texto> <saida>"
            );
            return ExitCode::FAILURE;
        }
    }
    ExitCode::SUCCESS
}

fn testar_comfy(pasta: &Path) -> ExitCode {
    let Some(cfg) = comfy::localizar(pasta, comfy::PORTA_PADRAO) else {
        eprintln!("Não achei o ComfyUI (main.py) em {}", pasta.display());
        return ExitCode::FAILURE;
    };
    println!("ComfyUI: {}", cfg.pasta_comfy.display());
    println!("Python:  {}", cfg.python.display());
    let log = std::env::temp_dir().join("oz-ai-comfy.log");
    let mut filho = match cfg.ligar(&log) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("Não consegui ligar: {e}");
            return ExitCode::FAILURE;
        }
    };
    println!("Ligando (registro em {})…", log.display());
    let codigo =
        match comfy_api::esperar_pronto(&cfg.endereco(), std::time::Duration::from_secs(180)) {
            Some(e) => {
                println!(
                    "Pronto: versão {} · {}",
                    e.versao,
                    e.placa.unwrap_or_default()
                );
                for tipo in pasta_modelos::SUBPASTAS {
                    if let Ok(lista) = comfy_api::modelos(&cfg.endereco(), tipo)
                        && !lista.is_empty()
                    {
                        println!("  {tipo}: {}", lista.join(", "));
                    }
                }
                ExitCode::SUCCESS
            }
            None => {
                eprintln!("O ComfyUI não respondeu em 3 minutos. Veja o registro.");
                ExitCode::FAILURE
            }
        };
    let _ = filho.kill();
    codigo
}

fn achar_ou_instalar_aria2(dados: Option<&Path>) -> ExitCode {
    let lugares = aria2::Lugares::desta_maquina(None, dados.map(Path::to_path_buf));
    if let Some((p, origem)) = aria2::localizar(&lugares) {
        println!("aria2c encontrado ({origem:?}): {}", p.display());
        return ExitCode::SUCCESS;
    }
    let Some(dados) = dados else {
        eprintln!("Não achei o aria2c. Passe uma pasta para instalar: oz-ai aria2 <pasta>");
        return ExitCode::FAILURE;
    };
    println!(
        "Não achei o aria2c; instalando a versão oficial {}…",
        aria2::VERSAO
    );
    match aria2::instalar(dados) {
        Ok(p) => {
            println!("Instalado: {}", p.display());
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

fn chat(modelo: &str, mensagem: &str) -> ExitCode {
    if let Some(local) = modelo.strip_prefix("local:") {
        let msgs = [cerebro::Mensagem {
            papel: cerebro::Papel::Pessoa,
            texto: mensagem.to_string(),
        }];
        let pedido = oz_ai_motor::cerebro_local::montar_pedido(
            local,
            "Responda em português do Brasil, em uma ou duas frases.",
            &msgs,
            None,
            true,
        );
        let r = oz_ai_motor::cerebro_local::conversar(
            oz_ai_motor::cerebro_local::ENDERECO_PADRAO,
            &pedido,
            |t| {
                use std::io::Write;
                print!("{t}");
                let _ = std::io::stdout().flush();
            },
        );
        return match r {
            Ok(r) => {
                println!("\n[{} · local]", r.modelo);
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("\n{e}");
                ExitCode::FAILURE
            }
        };
    }
    let modelo = match modelo {
        "opus" => cerebro::Modelo::Opus,
        "sonnet" => cerebro::Modelo::Sonnet,
        "haiku" => cerebro::Modelo::Haiku,
        _ => {
            eprintln!("Modelo: opus, sonnet ou haiku");
            return ExitCode::FAILURE;
        }
    };
    let Ok(chave) = std::env::var("ANTHROPIC_API_KEY") else {
        eprintln!("Defina a variável ANTHROPIC_API_KEY com a sua chave.");
        return ExitCode::FAILURE;
    };
    let msgs = [cerebro::Mensagem {
        papel: cerebro::Papel::Pessoa,
        texto: mensagem.to_string(),
    }];
    let pedido = cerebro::montar_pedido(
        modelo,
        "Responda em português do Brasil, em uma ou duas frases.",
        &msgs,
        true,
    );
    let r = cerebro::conversar(cerebro::URL, &chave, &pedido, |t| {
        use std::io::Write;
        print!("{t}");
        let _ = std::io::stdout().flush();
    });
    match r {
        Ok(r) => {
            println!("\n[{} · {}]", r.modelo, r.motivo);
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("\n{e}");
            ExitCode::FAILURE
        }
    }
}

fn semente() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(1)
}

fn gerar(
    pasta_comfy: &Path,
    modelos: &Path,
    fluxo: serde_json::Value,
    saida: &Path,
    limite_s: u64,
) -> ExitCode {
    let Some(mut cfg) = comfy::localizar(pasta_comfy, comfy::PORTA_PADRAO) else {
        eprintln!("Não achei o ComfyUI em {}", pasta_comfy.display());
        return ExitCode::FAILURE;
    };
    cfg.pasta_modelos = Some(modelos.to_path_buf());
    // Usa o ComfyUI se já estiver ligado; senão liga e desliga no fim.
    let mut ligado_aqui = None;
    if comfy_api::estado(&cfg.endereco()).is_none() {
        let log = std::env::temp_dir().join("oz-ai-comfy.log");
        match cfg.ligar(&log) {
            Ok(f) => ligado_aqui = Some(f),
            Err(e) => {
                eprintln!("Não consegui ligar o ComfyUI: {e}");
                return ExitCode::FAILURE;
            }
        }
        println!("Ligando o ComfyUI…");
        if comfy_api::esperar_pronto(&cfg.endereco(), std::time::Duration::from_secs(240)).is_none()
        {
            eprintln!("O ComfyUI não respondeu. Registro em {}", log.display());
            return ExitCode::FAILURE;
        }
    }
    println!("Gerando (a primeira vez carrega o modelo e demora mais)…");
    let inicio = std::time::Instant::now();
    let r = geracao::gerar(
        &cfg.endereco(),
        &fluxo,
        "oz-ai-cli",
        std::time::Duration::from_secs(limite_s),
    );
    let codigo = match r {
        Ok(arquivos) if !arquivos.is_empty() => match std::fs::write(saida, &arquivos[0].1) {
            Ok(()) => {
                println!(
                    "Pronto em {:.0} s: {}",
                    inicio.elapsed().as_secs_f32(),
                    saida.display()
                );
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("Não consegui gravar: {e}");
                ExitCode::FAILURE
            }
        },
        Ok(_) => {
            eprintln!("Terminou sem arquivo.");
            ExitCode::FAILURE
        }
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    };
    if let Some(mut f) = ligado_aqui {
        let _ = f.kill();
    }
    codigo
}
