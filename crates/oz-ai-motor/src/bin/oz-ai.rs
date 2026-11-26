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
//! oz-ai loja <pasta_modelos>             → pacotes da Loja e o que falta baixar
//! oz-ai baixar <pacote> <pasta_modelos>   → baixa o que falta de um pacote (aria2c), como o botão da Loja
//! oz-ai voz-instalar <pasta_dados> <pasta_modelos> → instala o motor de voz (uv, Python, PyTorch, Chatterbox, modelo)
//! oz-ai falar <pasta_dados> <pasta_modelos> <texto> <saida.wav> → narra em português
//! oz-ai comfy-testar <pasta>    → acha o ComfyUI instalado, liga escondido, lista os modelos e desliga

use oz_ai_motor::{
    aria2, cerebro, comfy, comfy_api, download, geracao, loja, maquina, pasta_modelos, selo, voz,
};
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
        // Imagem com o FLUX.2 Klein a partir de imagens de referência (personagem fixo).
        [
            "gerar-imagem-ref",
            comfy_pasta,
            modelos,
            texto,
            saida,
            refs @ ..,
        ] => {
            let Some(cfg) = oz_ai_motor::comfy::localizar(Path::new(comfy_pasta), 8188) else {
                eprintln!("Não achei o ComfyUI em {comfy_pasta}");
                return ExitCode::FAILURE;
            };
            let destino = cfg.pasta_comfy.join("input").join("oz");
            let _ = std::fs::create_dir_all(&destino);
            let mut nomes = Vec::new();
            for r in refs {
                let origem = Path::new(r);
                let nome = origem
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_default();
                if let Err(e) = std::fs::copy(origem, destino.join(&nome)) {
                    eprintln!("Não consegui copiar {r}: {e}");
                    return ExitCode::FAILURE;
                }
                nomes.push(format!("oz/{nome}"));
            }
            let nomes: Vec<&str> = nomes.iter().map(String::as_str).collect();
            let fluxo = geracao::fluxo_flux2_klein(
                texto,
                geracao::Proporcao::Paisagem,
                semente(),
                &nomes,
                "OZ",
            );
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
        ["loja", pasta] => {
            let m = maquina::detectar();
            for (p, n) in loja::situacao(Path::new(pasta), &m) {
                println!(
                    "{:<16} {:<22} {:>6.1} GB  {}  {}",
                    p.id,
                    p.nome,
                    p.tamanho_mb() as f64 / 1024.0,
                    n.selo.texto(),
                    if n.instalado {
                        "instalado".to_string()
                    } else {
                        format!("faltam {:.1} GB", n.faltam_mb as f64 / 1024.0)
                    }
                );
            }
        }
        ["voz-instalar", dados, modelos] => {
            let p = voz::Pastas::em(Path::new(dados));
            let lugares = aria2::Lugares::desta_maquina(None, Some(Path::new(dados).to_path_buf()));
            let aria2c = match aria2::localizar(&lugares) {
                Some((a, _)) => a,
                None => match aria2::instalar(Path::new(dados)) {
                    Ok(a) => a,
                    Err(e) => {
                        eprintln!("{e}");
                        return ExitCode::FAILURE;
                    }
                },
            };
            let modelos_voz = Path::new(modelos).join("voz");
            return match voz::instalar(&p, &aria2c, &modelos_voz, |i, n, t| {
                println!("[{i}/{n}] {t}…")
            }) {
                Ok(()) => {
                    println!("Motor de voz instalado em {}", p.raiz.display());
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("{e}");
                    ExitCode::FAILURE
                }
            };
        }
        ["falar", dados, modelos, texto, saida] => {
            return falar(
                Path::new(dados),
                Path::new(modelos),
                texto,
                Path::new(saida),
            );
        }
        ["roteiro", json, pasta] => {
            // Confere um roteiro (JSON no formato da ferramenta) e grava o roteiro.md.
            let lido = std::fs::read_to_string(json)
                .map_err(|e| e.to_string())
                .and_then(|t| {
                    serde_json::from_str::<serde_json::Value>(&t).map_err(|e| e.to_string())
                })
                .and_then(|v| oz_ai_motor::roteiro::validar_pedido(Some(&v)));
            return match lido {
                Ok(r) => match oz_ai_motor::roteiro::salvar(Path::new(pasta), &r) {
                    Ok(()) => {
                        print!("{}", r.markdown());
                        ExitCode::SUCCESS
                    }
                    Err(e) => {
                        eprintln!("{e}");
                        ExitCode::FAILURE
                    }
                },
                Err(e) => {
                    eprintln!("{e}");
                    ExitCode::FAILURE
                }
            };
        }
        ["baixar", id, pasta] => return baixar_pacote(id, Path::new(pasta)),
        ["chat", modelo, mensagem] => return chat(modelo, mensagem),
        ["chat-ferramentas", modelo, mensagem] => {
            return chat_ferramentas(modelo, mensagem, "(tela vazia)");
        }
        ["chat-ferramentas", modelo, mensagem, tela] => {
            return chat_ferramentas(modelo, mensagem, tela);
        }
        ["aria2"] => return achar_ou_instalar_aria2(None),
        ["aria2", pasta] => return achar_ou_instalar_aria2(Some(Path::new(pasta))),
        ["comfy-testar", pasta] => return testar_comfy(Path::new(pasta)),
        ["comfy-yaml", pasta] => print!("{}", comfy::yaml_caminhos(Path::new(pasta))),
        _ => {
            eprintln!(
                "Uso: oz-ai maquina | modelos <pasta> | selo <vram_gb> <ram_gb> | comfy-yaml <pasta> | comfy-testar <pasta> | aria2 [pasta_dados] | loja <pasta> | baixar <pacote> <pasta> | voz-instalar <dados> <modelos> | falar <dados> <modelos> <texto> <saida.wav> | chat <modelo> <mensagem> | roteiro <arquivo.json> <pasta> | gerar-imagem|gerar-video|gerar-musica <comfy> <modelos> <texto> <saida>"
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

/// Chat igual ao do app (memória vazia + ferramentas), mostrando as ferramentas pedidas.
fn chat_ferramentas(modelo: &str, mensagem: &str, tela: &str) -> ExitCode {
    let msgs = [cerebro::Mensagem {
        papel: cerebro::Papel::Pessoa,
        texto: mensagem.to_string(),
    }];
    let sistema = oz_ai_motor::memoria::prompt_sistema("", tela);
    let mostrar = |t: &str| {
        use std::io::Write;
        print!("{t}");
        let _ = std::io::stdout().flush();
    };
    let r = if let Some(local) = modelo.strip_prefix("local:") {
        oz_ai_motor::cerebro_local::garantir_ligado(oz_ai_motor::cerebro_local::ENDERECO_PADRAO);
        let pedido = oz_ai_motor::cerebro_local::montar_pedido(
            local,
            &sistema,
            &msgs,
            Some(&cerebro::ferramentas()),
            true,
        );
        oz_ai_motor::cerebro_local::conversar(
            oz_ai_motor::cerebro_local::ENDERECO_PADRAO,
            &pedido,
            mostrar,
        )
    } else {
        let Ok(chave) = std::env::var("ANTHROPIC_API_KEY") else {
            eprintln!("Defina ANTHROPIC_API_KEY ou use local:<modelo>.");
            return ExitCode::FAILURE;
        };
        let m = match modelo {
            "opus" => cerebro::Modelo::Opus,
            "haiku" => cerebro::Modelo::Haiku,
            _ => cerebro::Modelo::Sonnet,
        };
        let pedido = cerebro::com_ferramentas(cerebro::montar_pedido(m, &sistema, &msgs, true));
        cerebro::conversar(cerebro::URL, &chave, &pedido, mostrar)
    };
    match r {
        Ok(r) => {
            println!("\n[{}]", r.modelo);
            for f in &r.ferramentas {
                println!(
                    "ferramenta: {} {}",
                    f.nome,
                    f.entrada
                        .as_ref()
                        .map(|e| serde_json::to_string_pretty(e).unwrap_or_default())
                        .unwrap_or_else(|| "(entrada quebrada)".into())
                );
                if f.nome == "escrever_textos" {
                    match oz_ai_motor::textos::validar_pedido(f.entrada.as_ref()) {
                        Ok(t) => println!("--- {}\n{}", t.titulo_do_bloco(), t.texto_do_bloco()),
                        Err(e) => println!("(recusado: {e})"),
                    }
                }
            }
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("\n{e}");
            ExitCode::FAILURE
        }
    }
}

fn chat(modelo: &str, mensagem: &str) -> ExitCode {
    if let Some(local) = modelo.strip_prefix("local:") {
        oz_ai_motor::cerebro_local::garantir_ligado(oz_ai_motor::cerebro_local::ENDERECO_PADRAO);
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

fn baixar_pacote(id: &str, pasta: &Path) -> ExitCode {
    let Some(pacote) = loja::catalogo().into_iter().find(|p| p.id == id) else {
        let ids: Vec<String> = loja::catalogo().into_iter().map(|p| p.id).collect();
        eprintln!("Pacote desconhecido. Use um destes: {}", ids.join(", "));
        return ExitCode::FAILURE;
    };
    if let Some(modelo) = pacote.modelo_ollama() {
        use oz_ai_motor::cerebro_local as local;
        if local::tem_modelo(&local::modelos(local::ENDERECO_PADRAO), modelo) {
            println!("{} já está instalado.", pacote.nome);
            return ExitCode::SUCCESS;
        }
        let mut ultimo = String::new();
        return match local::baixar(local::ENDERECO_PADRAO, modelo, |_, etapa| {
            if etapa != ultimo {
                println!("{etapa}");
                ultimo = etapa.to_string();
            }
        }) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("{e}");
                ExitCode::FAILURE
            }
        };
    }
    let presentes = oz_ai_motor::pasta_modelos::ler(pasta).unwrap_or_default();
    let n = loja::na_maquina(&pacote, &maquina::detectar(), &presentes);
    if n.instalado {
        println!("{} já está instalado.", pacote.nome);
        return ExitCode::SUCCESS;
    }
    let dados = std::env::temp_dir().join("oz-ai-dados");
    let aria2c = match aria2::localizar(&aria2::Lugares::desta_maquina(None, Some(dados.clone()))) {
        Some((p, _)) => p,
        None => match aria2::instalar(&dados) {
            Ok(p) => p,
            Err(e) => {
                eprintln!("{e}");
                return ExitCode::FAILURE;
            }
        },
    };
    for a in &n.faltam {
        println!(
            "Baixando {} ({:.1} GB) para {}…",
            a.nome,
            a.tamanho_mb as f64 / 1024.0,
            a.pasta
        );
        let mut ultimo = 255u8;
        let fim = download::baixar(&aria2c, &a.url, &pasta.join(&a.pasta), &a.nome, |p| {
            if p.porcento / 10 != ultimo / 10 || ultimo == 255 {
                ultimo = p.porcento;
                println!("  {}% · {:.0} MB/s", p.porcento, p.velocidade_mb_s);
            }
        });
        match fim {
            download::Fim::Concluido => println!("  pronto."),
            download::Fim::Falhou { motivo } => {
                eprintln!("  falhou: {motivo}");
                return ExitCode::FAILURE;
            }
        }
    }
    println!("{} instalado.", pacote.nome);
    ExitCode::SUCCESS
}

fn falar(dados: &Path, modelos: &Path, texto: &str, saida: &Path) -> ExitCode {
    let p = voz::Pastas::em(dados);
    if !p.instalado() {
        eprintln!(
            "Motor de voz não instalado. Rode antes: oz-ai voz-instalar {}",
            dados.display()
        );
        return ExitCode::FAILURE;
    }
    let script = Path::new("apps/oz-ai-studio/voz/servidor_voz.py");
    if !script.is_file() {
        eprintln!(
            "Rode na raiz do repositório (não achei {}).",
            script.display()
        );
        return ExitCode::FAILURE;
    }
    let mut ligado_aqui = None;
    if !voz::pronto(&voz::endereco()) {
        let (prog, args) = voz::comando_servidor(&p, script, &modelos.join("voz"));
        let mut cmd = std::process::Command::new(prog);
        cmd.args(args).stdin(std::process::Stdio::null());
        comfy::esconder_janela(&mut cmd);
        match cmd.spawn() {
            Ok(f) => ligado_aqui = Some(f),
            Err(e) => {
                eprintln!("Não consegui ligar o motor de voz: {e}");
                return ExitCode::FAILURE;
            }
        }
        println!("Ligando o motor de voz…");
        let inicio = std::time::Instant::now();
        while !voz::pronto(&voz::endereco()) {
            if inicio.elapsed() > std::time::Duration::from_secs(180) {
                eprintln!("O motor de voz não respondeu em 3 minutos.");
                return ExitCode::FAILURE;
            }
            std::thread::sleep(std::time::Duration::from_millis(500));
        }
    }
    println!("Falando (a primeira vez baixa o modelo, uns 3 GB)…");
    let inicio = std::time::Instant::now();
    let saida_abs = std::path::absolute(saida).unwrap_or_else(|_| saida.to_path_buf());
    let r = voz::falar(&voz::endereco(), texto, "pt", None, 0.5, &saida_abs);
    let codigo = match r {
        Ok(s) => {
            println!(
                "Pronto em {:.0} s: {} ({s:.1} s de áudio)",
                inicio.elapsed().as_secs_f32(),
                saida_abs.display()
            );
            ExitCode::SUCCESS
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
