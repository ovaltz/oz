//! Downloads rápidos com o aria2c (o mesmo motor do OZ Downloader).
//!
//! O aria2c vai embutido no app (programa separado, só chamado por nós). Ele baixa o arquivo em
//! vários pedaços ao mesmo tempo e continua de onde parou se a internet cair.
//! Aqui ficam: os argumentos da chamada e a leitura do progresso que ele imprime.

use serde::Serialize;
use std::path::Path;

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

    #[test]
    fn ignora_linhas_sem_progresso() {
        assert_eq!(ler_progresso("Download complete: /m/y.safetensors"), None);
        assert_eq!(ler_progresso("[#a1 lixo]"), None);
    }
}
