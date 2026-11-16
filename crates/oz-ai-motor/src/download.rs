//! Downloads rápidos com o aria2c (o mesmo motor do OZ Downloader).
//!
//! O aria2c vai embutido no app (programa separado, só chamado por nós). Ele baixa o arquivo em
//! vários pedaços ao mesmo tempo e continua de onde parou se a internet cair.
//! Aqui ficam: os argumentos da chamada e a leitura do progresso que ele imprime.

use serde::Serialize;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Command, Stdio};

/// Pedaços em paralelo por arquivo. 16 é o máximo do aria2c por servidor.
pub const CONEXOES: u32 = 16;

/// Argumentos do aria2c para baixar `url` em `pasta/nome`.
pub fn argumentos(url: &str, pasta: &Path, nome: &str) -> Vec<String> {
    vec![
        format!("--max-connection-per-server={CONEXOES}"),
        format!("--split={CONEXOES}"),
        "--min-split-size=1M".into(),
        "--continue=true".into(),
        "--file-allocation=none".into(),
        "--auto-file-renaming=false".into(),
        "--allow-overwrite=false".into(),
        "--summary-interval=1".into(),
        "--console-log-level=warn".into(),
        format!("--dir={}", pasta.display()),
        format!("--out={nome}"),
        url.to_string(),
    ]
}

/// Progresso lido de uma linha do aria2c.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Progresso {
    pub baixado_mb: f64,
    pub total_mb: f64,
    pub porcento: u8,
    /// Velocidade em MB/s.
    pub velocidade_mb_s: f64,
    /// Tempo restante em segundos, se o aria2c informou.
    pub restante_s: Option<u64>,
}

/// Lê linhas como `[#2089b0 400MiB/1.0GiB(39%) CN:16 DL:115MiB ETA:5s]`.
pub fn ler_progresso(linha: &str) -> Option<Progresso> {
    let ini = linha.find("[#")?;
    let corpo = linha[ini..].trim_start_matches('[').split(']').next()?;
    let mut partes = corpo.split_whitespace().skip(1);
    let tamanhos = partes.next()?;
    let (feito, resto) = tamanhos.split_once('/')?;
    let (total, pct) = resto.split_once('(')?;
    let porcento: u8 = pct
        .trim_end_matches(')')
        .trim_end_matches('%')
        .parse()
        .ok()?;
    let mut velocidade_mb_s = 0.0;
    let mut restante_s = None;
    for p in partes {
        if let Some(v) = p.strip_prefix("DL:") {
            velocidade_mb_s = tamanho_mb(v)?;
        } else if let Some(t) = p.strip_prefix("ETA:") {
            restante_s = segundos(t);
        }
    }
    Some(Progresso {
        baixado_mb: tamanho_mb(feito)?,
        total_mb: tamanho_mb(total)?,
        porcento,
        velocidade_mb_s,
        restante_s,
    })
}

/// Como terminou um download.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum Fim {
    Concluido,
    Falhou { motivo: String },
}

/// Baixa com o aria2c em `aria2c` (caminho do programa embutido), chamando `ao_progredir` a cada
/// atualização. Bloqueia até terminar: chamar fora da thread da tela.
pub fn baixar(
    aria2c: &Path,
    url: &str,
    pasta: &Path,
    nome: &str,
    mut ao_progredir: impl FnMut(Progresso),
) -> Fim {
    if let Err(e) = std::fs::create_dir_all(pasta) {
        return Fim::Falhou {
            motivo: format!("não consegui criar a pasta: {e}"),
        };
    }
    let mut cmd = Command::new(aria2c);
    cmd.args(argumentos(url, pasta, nome))
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    crate::comfy::esconder_janela(&mut cmd);
    let mut filho = match abrir(&mut cmd) {
        Ok(f) => f,
        Err(e) => {
            return Fim::Falhou {
                motivo: format!("não consegui abrir o aria2c: {e}"),
            };
        }
    };
    // O aria2c imprime o progresso na saída padrão; os erros vêm na de erro.
    let erros = filho.stderr.take().map(|e| {
        std::thread::spawn(move || {
            BufReader::new(e)
                .lines()
                .map_while(Result::ok)
                .collect::<Vec<_>>()
                .join("\n")
        })
    });
    if let Some(saida) = filho.stdout.take() {
        for linha in BufReader::new(saida).lines().map_while(Result::ok) {
            if let Some(p) = ler_progresso(&linha) {
                ao_progredir(p);
            }
        }
    }
    let status = filho.wait();
    let erros = erros.and_then(|t| t.join().ok()).unwrap_or_default();
    match status {
        Ok(s) if s.success() => Fim::Concluido,
        Ok(s) => Fim::Falhou {
            motivo: if erros.trim().is_empty() {
                format!("aria2c terminou com {s}")
            } else {
                erros
            },
        },
        Err(e) => Fim::Falhou {
            motivo: e.to_string(),
        },
    }
}

/// Abre o processo. No Linux, executar um arquivo recém-gravado pode falhar por um instante
/// ("Text file busy") se outro processo foi aberto ao mesmo tempo; aí tenta de novo.
fn abrir(cmd: &mut Command) -> std::io::Result<std::process::Child> {
    const TEXTO_OCUPADO: i32 = 26;
    let mut tentativa = 0;
    loop {
        match cmd.spawn() {
            Err(e) if e.raw_os_error() == Some(TEXTO_OCUPADO) && tentativa < 5 => {
                tentativa += 1;
                std::thread::sleep(std::time::Duration::from_millis(50));
            }
            outro => return outro,
        }
    }
}

/// "1.0GiB" → 1024.0; "400MiB" → 400.0; "512KiB" → 0.5; "10B" → ~0.
fn tamanho_mb(s: &str) -> Option<f64> {
    let (num, fator) = if let Some(n) = s.strip_suffix("GiB") {
        (n, 1024.0)
    } else if let Some(n) = s.strip_suffix("MiB") {
        (n, 1.0)
    } else if let Some(n) = s.strip_suffix("KiB") {
        (n, 1.0 / 1024.0)
    } else {
        (s.strip_suffix('B')?, 1.0 / (1024.0 * 1024.0))
    };
    num.parse::<f64>().ok().map(|v| v * fator)
}

/// "1h2m3s" → 3723; "5s" → 5.
fn segundos(s: &str) -> Option<u64> {
    let mut total = 0;
    let mut num = String::new();
    for c in s.chars() {
        if c.is_ascii_digit() {
            num.push(c);
        } else {
            let n: u64 = num.parse().ok()?;
            num.clear();
            total += n * match c {
                'h' => 3600,
                'm' => 60,
                's' => 1,
                _ => return None,
            };
        }
    }
    num.is_empty().then_some(total)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn argumentos_baixam_em_pedacos_e_retomam() {
        let a = argumentos(
            "https://huggingface.co/x/y.safetensors",
            Path::new("/m/vae"),
            "y.safetensors",
        );
        assert!(a.contains(&"--split=16".to_string()));
        assert!(a.contains(&"--max-connection-per-server=16".to_string()));
        assert!(a.contains(&"--continue=true".to_string()));
        assert!(
            a.contains(&"--auto-file-renaming=false".to_string()),
            "não cria .1"
        );
        assert!(a.contains(&"--out=y.safetensors".to_string()));
        assert_eq!(a.last().unwrap(), "https://huggingface.co/x/y.safetensors");
    }

    #[test]
    fn le_progresso_completo() {
        let p = ler_progresso("[#2089b0 400MiB/1.0GiB(39%) CN:16 DL:115MiB ETA:5s]").unwrap();
        assert_eq!(p.baixado_mb, 400.0);
        assert_eq!(p.total_mb, 1024.0);
        assert_eq!(p.porcento, 39);
        assert_eq!(p.velocidade_mb_s, 115.0);
        assert_eq!(p.restante_s, Some(5));
    }

    #[test]
    fn le_progresso_sem_eta_e_com_horas() {
        let p = ler_progresso(" *** [#a1 2.5GiB/21GiB(11%) CN:16 DL:40MiB ETA:1h2m3s]").unwrap();
        assert_eq!(p.restante_s, Some(3723));
        let p = ler_progresso("[#a1 512KiB/1.0MiB(50%) CN:1]").unwrap();
        assert_eq!(p.baixado_mb, 0.5);
        assert_eq!(p.restante_s, None);
        assert_eq!(p.velocidade_mb_s, 0.0);
    }

    /// Um "aria2c" de mentira (script) que imprime progresso e termina como pedido.
    #[cfg(unix)]
    fn aria2c_falso(dir: &Path, codigo: i32) -> std::path::PathBuf {
        use std::os::unix::fs::PermissionsExt;
        let p = dir.join("aria2c");
        std::fs::write(
            &p,
            format!(
                "#!/bin/sh\necho '[#a1 1.0MiB/2.0MiB(50%) CN:16 DL:10MiB ETA:1s]'\necho '[#a1 2.0MiB/2.0MiB(100%) CN:16 DL:10MiB]'\necho 'erro de rede' >&2\nexit {codigo}\n"
            ),
        )
        .unwrap();
        std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755)).unwrap();
        p
    }

    #[cfg(unix)]
    #[test]
    fn baixar_repassa_o_progresso_e_o_fim() {
        let dir = tempfile::tempdir().unwrap();
        let mut vistos = Vec::new();
        let fim = baixar(
            &aria2c_falso(dir.path(), 0),
            "http://x",
            &dir.path().join("m"),
            "a.gguf",
            |p| vistos.push(p.porcento),
        );
        assert_eq!(fim, Fim::Concluido);
        assert_eq!(vistos, vec![50, 100]);
        assert!(dir.path().join("m").is_dir());
    }

    #[cfg(unix)]
    #[test]
    fn baixar_conta_o_motivo_da_falha() {
        let dir = tempfile::tempdir().unwrap();
        let fim = baixar(
            &aria2c_falso(dir.path(), 3),
            "http://x",
            dir.path(),
            "a.gguf",
            |_| {},
        );
        assert_eq!(
            fim,
            Fim::Falhou {
                motivo: "erro de rede".into()
            }
        );
    }

    #[test]
    fn sem_aria2c_explica_o_problema() {
        let dir = tempfile::tempdir().unwrap();
        let fim = baixar(
            &dir.path().join("nao-existe"),
            "http://x",
            dir.path(),
            "a",
            |_| {},
        );
        assert!(matches!(fim, Fim::Falhou { motivo } if motivo.contains("aria2c")));
    }

    #[test]
    fn ignora_linhas_sem_progresso() {
        assert_eq!(ler_progresso("Download complete: /m/y.safetensors"), None);
        assert_eq!(ler_progresso("[#a1 lixo]"), None);
    }
}
