//! Voz falada com o Chatterbox (Resemble AI, MIT): o modelo aberto que ganhou do ElevenLabs em
//! teste cego (decisão do dono). O ComfyUI não tem voz local, e o Chatterbox pede uma versão
//! própria do PyTorch; por isso ele roda num ambiente Python só dele, instalado pelo app:
//!
//! 1. baixa o `uv` (instalador de Python, versão fixa, conferida pelo SHA-256);
//! 2. `uv venv` com Python 3.11 na pasta de dados do app;
//! 3. instala PyTorch 2.6 para placas NVIDIA e o `chatterbox-tts` (versões fixas);
//! 4. liga o servidor `servidor_voz.py` (só no próprio computador) e conversa por HTTP.

use serde::Serialize;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::time::Duration;

pub const UV_VERSAO: &str = "0.13.8";
pub const UV_URL: &str =
    "https://github.com/astral-sh/uv/releases/download/0.13.8/uv-x86_64-pc-windows-msvc.zip";
/// SHA-256 oficial do zip acima (arquivo .sha256 da release), conferido em 2026-11-16.
pub const UV_SHA256: &str = "529e78a9cec6cd7e3e014f7ecd8bda0c113969d4ed0f2efeedb85c30943325b8";
pub const CHATTERBOX: &str = "chatterbox-tts==0.1.7";
pub const TORCH_INDICE: &str = "https://download.pytorch.org/whl/cu124";
pub const PORTA: u16 = 8199;

/// Idiomas do Chatterbox Multilingual (o inglês usa o Turbo, mais rápido).
pub const IDIOMAS: [&str; 23] = [
    "ar", "da", "de", "el", "en", "es", "fi", "fr", "he", "hi", "it", "ja", "ko", "ms", "nl", "no",
    "pl", "pt", "ru", "sv", "sw", "tr", "zh",
];

/// Onde fica cada parte do motor de voz, dentro da pasta de dados do app.
#[derive(Debug, Clone)]
pub struct Pastas {
    pub raiz: PathBuf,
}

impl Pastas {
    pub fn em(dados_do_app: &Path) -> Pastas {
        Pastas {
            raiz: dados_do_app.join("voz"),
        }
    }
    pub fn uv(&self) -> PathBuf {
        self.raiz
            .join("uv")
            .join(if cfg!(windows) { "uv.exe" } else { "uv" })
    }
    pub fn ambiente(&self) -> PathBuf {
        self.raiz.join("ambiente")
    }
    pub fn python(&self) -> PathBuf {
        if cfg!(windows) {
            self.ambiente().join("Scripts").join("python.exe")
        } else {
            self.ambiente().join("bin").join("python")
        }
    }
    /// Marca de instalação completa (só é gravada depois do último passo dar certo).
    pub fn marca(&self) -> PathBuf {
        self.raiz.join("instalado.txt")
    }
    pub fn instalado(&self) -> bool {
        self.marca().is_file() && self.python().is_file()
    }
}

/// Um passo da instalação: o que mostrar na tela e o comando.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Passo {
    pub titulo: String,
    pub programa: PathBuf,
    pub args: Vec<String>,
}

/// Passos depois de o `uv` estar na pasta.
pub fn passos(p: &Pastas) -> Vec<Passo> {
    let amb = p.ambiente().display().to_string();
    let py = p.python().display().to_string();
    let uv = p.uv();
    vec![
        Passo {
            titulo: "Preparando o Python da voz".into(),
            programa: uv.clone(),
            args: vec![
                "venv".into(),
                "--python".into(),
                "3.11".into(),
                "--allow-existing".into(),
                amb,
            ],
        },
        Passo {
            titulo: "Baixando o PyTorch para a placa de vídeo (uns 2,5 GB)".into(),
            programa: uv.clone(),
            args: vec![
                "pip".into(),
                "install".into(),
                "--python".into(),
                py.clone(),
                "torch==2.6.0".into(),
                "torchaudio==2.6.0".into(),
                "--index-url".into(),
                TORCH_INDICE.into(),
            ],
        },
        Passo {
            titulo: "Instalando o Chatterbox".into(),
            programa: uv,
            args: vec![
                "pip".into(),
                "install".into(),
                "--python".into(),
                py,
                CHATTERBOX.into(),
                "--extra-index-url".into(),
                TORCH_INDICE.into(),
                "--index-strategy".into(),
                "unsafe-best-match".into(),
            ],
        },
    ]
}

/// Baixa o `uv` oficial, confere a impressão digital e extrai só o programa.
pub fn instalar_uv(p: &Pastas) -> Result<PathBuf, String> {
    if p.uv().is_file() {
        return Ok(p.uv());
    }
    let tls = ureq::tls::TlsConfig::builder().root_certs(ureq::tls::RootCerts::PlatformVerifier);
    #[cfg(windows)]
    let tls = tls.provider(ureq::tls::TlsProvider::NativeTls);
    let agente: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(300)))
        .tls_config(tls.build())
        .build()
        .into();
    let mut r = agente
        .get(UV_URL)
        .call()
        .map_err(|e| format!("não consegui baixar o uv: {e}"))?;
    let bytes = r
        .body_mut()
        .with_config()
        .limit(200 * 1024 * 1024)
        .read_to_vec()
        .map_err(|e| e.to_string())?;
    if !crate::aria2::confere_sha256(&bytes, UV_SHA256) {
        return Err("o uv baixado não confere com o oficial; não instalei".into());
    }
    extrair_uv(&bytes, &p.uv())
}

/// Tira o `uv.exe` do zip (sem seguir as pastas de dentro do zip).
pub fn extrair_uv(zip_bytes: &[u8], destino: &Path) -> Result<PathBuf, String> {
    use std::io::Read;
    let mut zip =
        zip::ZipArchive::new(std::io::Cursor::new(zip_bytes)).map_err(|e| e.to_string())?;
    for i in 0..zip.len() {
        let mut item = zip.by_index(i).map_err(|e| e.to_string())?;
        let nome = item
            .enclosed_name()
            .and_then(|n| n.file_name().map(|f| f.to_string_lossy().into_owned()));
        if nome
            .as_deref()
            .is_some_and(|n| n.eq_ignore_ascii_case("uv.exe"))
        {
            let mut c = Vec::new();
            item.read_to_end(&mut c).map_err(|e| e.to_string())?;
            std::fs::create_dir_all(destino.parent().unwrap_or(Path::new(".")))
                .map_err(|e| e.to_string())?;
            std::fs::write(destino, c).map_err(|e| e.to_string())?;
            return Ok(destino.to_path_buf());
        }
    }
    Err("o pacote do uv não tem o uv.exe".into())
}

/// Roda um passo, mandando cada linha de saída para `ao_escrever` (para mostrar o andamento).
pub fn rodar(passo: &Passo, mut ao_escrever: impl FnMut(&str)) -> Result<(), String> {
    use std::io::{BufRead, BufReader};
    let mut cmd = std::process::Command::new(&passo.programa);
    cmd.args(&passo.args)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    crate::comfy::esconder_janela(&mut cmd);
    let mut filho = cmd
        .spawn()
        .map_err(|e| format!("não consegui rodar {}: {e}", passo.programa.display()))?;
    let erros = filho.stderr.take().map(|e| {
        std::thread::spawn(move || {
            BufReader::new(e)
                .lines()
                .map_while(Result::ok)
                .collect::<Vec<_>>()
        })
    });
    if let Some(s) = filho.stdout.take() {
        for l in BufReader::new(s).lines().map_while(Result::ok) {
            ao_escrever(&l);
        }
    }
    let status = filho.wait().map_err(|e| e.to_string())?;
    let erros = erros.and_then(|t| t.join().ok()).unwrap_or_default();
    for l in &erros {
        ao_escrever(l);
    }
    if status.success() {
        Ok(())
    } else {
        let fim: Vec<&str> = erros
            .iter()
            .rev()
            .take(6)
            .rev()
            .map(String::as_str)
            .collect();
        Err(format!("{} falhou: {}", passo.titulo, fim.join(" / ")))
    }
}

/// Instala tudo (uv, Python, PyTorch, Chatterbox). Pode levar vários minutos. Fora da thread da tela.
pub fn instalar(p: &Pastas, mut ao_andar: impl FnMut(usize, usize, &str)) -> Result<(), String> {
    let total = 4;
    ao_andar(1, total, "Baixando o instalador (uv)");
    instalar_uv(p)?;
    for (i, passo) in passos(p).iter().enumerate() {
        ao_andar(i + 2, total, &passo.titulo);
        rodar(passo, |_| {})?;
    }
    std::fs::write(
        p.marca(),
        format!("chatterbox {CHATTERBOX} · uv {UV_VERSAO}\n"),
    )
    .map_err(|e| e.to_string())
}

/// Comando para ligar o servidor de voz.
pub fn comando_servidor(
    p: &Pastas,
    script: &Path,
    pasta_modelos_voz: &Path,
) -> (PathBuf, Vec<String>) {
    (
        p.python(),
        vec![
            script.display().to_string(),
            "--porta".into(),
            PORTA.to_string(),
            "--modelos".into(),
            pasta_modelos_voz.display().to_string(),
        ],
    )
}

pub fn endereco() -> String {
    format!("http://127.0.0.1:{PORTA}")
}

fn agente(segundos: u64) -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(segundos)))
        .http_status_as_error(false)
        .build()
        .into()
}

pub fn pronto(endereco: &str) -> bool {
    agente(2)
        .get(format!("{endereco}/estado"))
        .call()
        .is_ok_and(|r| r.status() == 200)
}

/// Pede a fala; o servidor grava o .wav em `saida`. A primeira vez baixa o modelo (~3 GB).
pub fn falar(
    endereco: &str,
    texto: &str,
    idioma: &str,
    referencia: Option<&Path>,
    emocao: f32,
    saida: &Path,
) -> Result<f64, String> {
    let corpo = json!({
        "texto": texto, "idioma": idioma, "emocao": emocao,
        "referencia": referencia.map(|r| r.display().to_string()),
        "saida": saida.display().to_string(),
    });
    let resp = agente(1800)
        .post(format!("{endereco}/falar"))
        .header("content-type", "application/json")
        .send(corpo.to_string())
        .map_err(|e| format!("O motor de voz não respondeu: {e}"))?;
    let status = resp.status().as_u16();
    let t = resp
        .into_body()
        .read_to_string()
        .map_err(|e| e.to_string())?;
    let v: Value = serde_json::from_str(&t).unwrap_or(Value::Null);
    if status != 200 {
        let erro = v["erro"].as_str().unwrap_or(&t).to_string();
        return Err(if erro.contains("out of memory") {
            "A placa de vídeo ficou sem memória para a voz. Feche o que estiver gerando e tente de novo.".into()
        } else {
            format!("Erro na voz: {erro}")
        });
    }
    Ok(v["segundos"].as_f64().unwrap_or(0.0))
}

/// Pedido de voz feito pelo chat (ferramenta `gerar_voz`).
#[derive(Debug, Clone, PartialEq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PedidoVoz {
    pub texto: String,
    pub idioma: String,
    pub titulo: String,
    /// 0 = neutra, 1 = bem expressiva.
    #[serde(default = "emocao_padrao")]
    pub emocao: f32,
    /// Bloco de áudio da tela cuja voz deve ser imitada (número do resumo da tela).
    #[serde(default)]
    pub bloco_voz: Option<u32>,
}

fn emocao_padrao() -> f32 {
    0.5
}

pub fn validar_pedido(entrada: Option<&Value>) -> Result<PedidoVoz, String> {
    let entrada = entrada.ok_or("o pedido veio quebrado")?;
    let p: PedidoVoz =
        serde_json::from_value(entrada.clone()).map_err(|e| format!("pedido inválido: {e}"))?;
    if p.texto.trim().is_empty() || p.texto.len() > 6000 {
        return Err("texto vazio ou longo demais".into());
    }
    let titulo: String = p.titulo.trim().chars().take(80).collect();
    Ok(PedidoVoz {
        titulo: if titulo.is_empty() {
            "Voz".into()
        } else {
            titulo
        },
        idioma: if IDIOMAS.contains(&p.idioma.as_str()) {
            p.idioma
        } else {
            "pt".into()
        },
        emocao: p.emocao.clamp(0.0, 1.0),
        ..p
    })
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::io::Write;

    #[test]
    fn pastas_ficam_dentro_dos_dados_do_app() {
        let p = Pastas::em(Path::new("dados"));
        assert!(p.ambiente().starts_with("dados/voz"));
        assert!(p.uv().starts_with("dados/voz/uv"));
        assert!(!p.instalado());
    }

    #[test]
    fn passos_com_versoes_fixas() {
        let p = Pastas::em(Path::new("d"));
        let ps = passos(&p);
        assert_eq!(ps.len(), 3);
        assert!(ps[0].args.contains(&"3.11".to_string()));
        assert!(ps[1].args.contains(&"torch==2.6.0".to_string()));
        assert!(ps[1].args.contains(&TORCH_INDICE.to_string()));
        assert!(ps[2].args.contains(&CHATTERBOX.to_string()));
        assert!(ps.iter().all(|x| x.programa == p.uv()));
    }

    #[test]
    fn extrai_so_o_uv() {
        let mut buf = std::io::Cursor::new(Vec::new());
        {
            let mut z = zip::ZipWriter::new(&mut buf);
            let op = zip::write::SimpleFileOptions::default();
            for (n, c) in [
                ("uv-x86_64/uv.exe", "programa"),
                ("uv-x86_64/uvx.exe", "outro"),
                ("../fora.exe", "ruim"),
            ] {
                z.start_file(n, op).unwrap();
                z.write_all(c.as_bytes()).unwrap();
            }
            z.finish().unwrap();
        }
        let dir = tempfile::tempdir().unwrap();
        let destino = dir.path().join("voz/uv/uv.exe");
        assert_eq!(extrair_uv(&buf.into_inner(), &destino).unwrap(), destino);
        assert_eq!(std::fs::read_to_string(&destino).unwrap(), "programa");
        assert!(!dir.path().join("fora.exe").exists());
    }

    #[test]
    fn valida_o_pedido() {
        let p = validar_pedido(Some(
            &json!({"texto": "Olá", "idioma": "xx", "titulo": " ", "emocao": 3.0}),
        ))
        .unwrap();
        assert_eq!(
            (p.idioma.as_str(), p.titulo.as_str(), p.emocao, p.bloco_voz),
            ("pt", "Voz", 1.0, None)
        );
        assert!(
            validar_pedido(Some(&json!({"texto": " ", "idioma": "pt", "titulo": "t"}))).is_err()
        );
        let com_bloco = validar_pedido(Some(
            &json!({"texto": "x", "idioma": "en", "titulo": "t", "bloco_voz": 3}),
        ))
        .unwrap();
        assert_eq!((com_bloco.bloco_voz, com_bloco.emocao), (Some(3), 0.5));
    }

    #[test]
    fn comando_do_servidor() {
        let p = Pastas::em(Path::new("d"));
        let (prog, args) =
            comando_servidor(&p, Path::new("voz/servidor_voz.py"), Path::new("m/voz"));
        assert_eq!(prog, p.python());
        assert_eq!(
            args,
            [
                "voz/servidor_voz.py",
                "--porta",
                "8199",
                "--modelos",
                "m/voz"
            ]
        );
    }

    #[cfg(unix)]
    #[test]
    fn rodar_mostra_o_motivo_da_falha() {
        let dir = tempfile::tempdir().unwrap();
        let s = dir.path().join("falha.sh");
        std::fs::write(
            &s,
            "#!/bin/sh\necho andando\necho 'erro: sem internet' >&2\nexit 1\n",
        )
        .unwrap();
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&s, std::fs::Permissions::from_mode(0o755)).unwrap();
        let mut linhas = vec![];
        let e = rodar(
            &Passo {
                titulo: "Teste".into(),
                programa: s,
                args: vec![],
            },
            |l| linhas.push(l.to_string()),
        )
        .unwrap_err();
        assert!(e.contains("sem internet"), "{e}");
        assert!(linhas.contains(&"andando".to_string()));
    }
}
