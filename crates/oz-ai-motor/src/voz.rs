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
    /// Onde o uv guarda o Python (dentro da pasta do app; BUG-0023).
    pub fn pythons(&self) -> PathBuf {
        self.raiz.join("python")
    }
    pub fn cache(&self) -> PathBuf {
        self.raiz.join("cache")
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
    /// Variáveis de ambiente só deste comando.
    pub ambiente: Vec<(String, String)>,
}

/// Variáveis do uv: Python e cache dentro da pasta do app, nunca a pasta global do usuário.
/// No Windows, apps empacotados (MSIX) têm o `AppData\Roaming` redirecionado e o uv se perdia
/// no atalho que cria para o Python (BUG-0023).
fn ambiente_uv(p: &Pastas) -> Vec<(String, String)> {
    vec![
        (
            "UV_PYTHON_INSTALL_DIR".into(),
            p.pythons().display().to_string(),
        ),
        ("UV_CACHE_DIR".into(), p.cache().display().to_string()),
        ("UV_PYTHON_PREFERENCE".into(), "only-managed".into()),
    ]
}

/// Conferência final: o marca-d'água do Chatterbox (resemble-perth) carrega? Sem o
/// `pkg_resources` ele vira `None` em silêncio e a voz falha ao gerar (BUG-0024).
const CONFERIR_PERTH: &str = "import perth, sys; sys.exit(0 if perth.PerthImplicitWatermarker else \"o marca-d'água (perth) não carregou\")";

/// O `python` do Python 3.11 que o uv baixou para a pasta do app, pela pasta com a versão
/// completa (`cpython-3.11.18-…`), sem passar pelo atalho `cpython-3.11-…` (BUG-0023).
pub fn python_baixado(p: &Pastas) -> Option<PathBuf> {
    let exe = if cfg!(windows) {
        "python.exe"
    } else {
        "bin/python3"
    };
    let mut achados: Vec<PathBuf> = std::fs::read_dir(p.pythons())
        .ok()?
        .flatten()
        .filter(|e| {
            let n = e.file_name().to_string_lossy().to_string();
            // "cpython-3.11.18-…": tem a versão de correção (o atalho é só "cpython-3.11-…").
            n.strip_prefix("cpython-3.11.")
                .is_some_and(|r| r.starts_with(|c: char| c.is_ascii_digit()))
        })
        .map(|e| e.path().join(exe))
        .filter(|py| py.is_file())
        .collect();
    achados.sort();
    achados.pop()
}

/// O mesmo "Preparando o Python da voz", mas com o caminho do Python em vez da versão.
pub fn passo_venv_com(p: &Pastas, python: &Path) -> Passo {
    Passo {
        titulo: "Preparando o Python da voz".into(),
        programa: p.uv(),
        args: vec![
            "venv".into(),
            "--python".into(),
            python.display().to_string(),
            "--allow-existing".into(),
            p.ambiente().display().to_string(),
        ],
        ambiente: ambiente_uv(p),
    }
}

/// Passos depois de o `uv` estar na pasta.
pub fn passos(p: &Pastas) -> Vec<Passo> {
    let amb = p.ambiente().display().to_string();
    let py = p.python().display().to_string();
    let uv = p.uv();
    let env = ambiente_uv(p);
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
            ambiente: env.clone(),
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
            ambiente: env.clone(),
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
                // O resemble-perth usa pkg_resources, que saiu do setuptools 81 (BUG-0024).
                "setuptools<81".into(),
                "--extra-index-url".into(),
                TORCH_INDICE.into(),
                "--index-strategy".into(),
                "unsafe-best-match".into(),
            ],
            ambiente: env.clone(),
        },
        Passo {
            titulo: "Conferindo a instalação".into(),
            programa: p.python(),
            args: vec!["-c".into(), CONFERIR_PERTH.into()],
            ambiente: env,
        },
    ]
}

/// Versão fixa do modelo Chatterbox Multilingual no Hugging Face (commit), conferida em 2026-11-16.
pub const REVISAO_MODELO: &str = "5bb1f6ee58e50c3b8d408bc82a6d3740c2db6e18";

/// Um arquivo do modelo de voz.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArquivoModelo {
    pub nome: &'static str,
    pub bytes: u64,
}

impl ArquivoModelo {
    pub fn url(&self) -> String {
        format!(
            "https://huggingface.co/ResembleAI/chatterbox/resolve/{REVISAO_MODELO}/{}",
            self.nome
        )
    }
}

/// Os arquivos que o Chatterbox Multilingual lê (os mesmos do `from_pretrained` dele), com o
/// tamanho exato para saber se o download terminou.
pub fn arquivos_modelo() -> [ArquivoModelo; 6] {
    [
        ArquivoModelo {
            nome: "ve.pt",
            bytes: 5_698_626,
        },
        ArquivoModelo {
            nome: "t3_mtl23ls_v2.safetensors",
            bytes: 2_143_989_752,
        },
        ArquivoModelo {
            nome: "s3gen.pt",
            bytes: 1_057_165_844,
        },
        ArquivoModelo {
            nome: "grapheme_mtl_merged_expanded_v1.json",
            bytes: 69_989,
        },
        ArquivoModelo {
            nome: "conds.pt",
            bytes: 107_374,
        },
        ArquivoModelo {
            nome: "Cangjie5_TC.json",
            bytes: 1_920_163,
        },
    ]
}

/// Pasta do modelo dentro da pasta de modelos de voz.
pub fn pasta_modelo(pasta_modelos_voz: &Path) -> PathBuf {
    pasta_modelos_voz.join("chatterbox")
}

/// Arquivos que ainda faltam (ou estão com tamanho errado) em `pasta`.
pub fn faltando(pasta: &Path) -> Vec<ArquivoModelo> {
    arquivos_modelo()
        .into_iter()
        .filter(|a| std::fs::metadata(pasta.join(a.nome)).map(|m| m.len()).ok() != Some(a.bytes))
        .collect()
}

/// Aproveita arquivos que o baixador do Hugging Face já deixou em `pasta_modelos_voz/hub/…`
/// (versões antigas do app, ou baixados à mão pelo dono): move os de tamanho certo para a pasta
/// nova, sem baixar de novo.
pub fn aproveitar_cache(pasta_modelos_voz: &Path) -> usize {
    let destino = pasta_modelo(pasta_modelos_voz);
    let snapshots = pasta_modelos_voz
        .join("hub")
        .join("models--ResembleAI--chatterbox")
        .join("snapshots");
    let Ok(versoes) = std::fs::read_dir(&snapshots) else {
        return 0;
    };
    let _ = std::fs::create_dir_all(&destino);
    let mut movidos = 0;
    for v in versoes.filter_map(Result::ok) {
        for a in faltando(&destino) {
            let origem = v.path().join(a.nome);
            let certo = std::fs::metadata(&origem).map(|m| m.len()).ok() == Some(a.bytes);
            if certo && std::fs::rename(&origem, destino.join(a.nome)).is_ok() {
                movidos += 1;
            }
        }
    }
    movidos
}

/// Baixa o modelo pelo aria2c, como a Loja faz com os outros (o baixador do Hugging Face ficava
/// preso em laço no PC do dono; BUG-0022).
pub fn baixar_modelo(
    aria2c: &Path,
    pasta_modelos_voz: &Path,
    mut ao_andar: impl FnMut(&str),
) -> Result<(), String> {
    let pasta = pasta_modelo(pasta_modelos_voz);
    aproveitar_cache(pasta_modelos_voz);
    for a in faltando(&pasta) {
        let _ = std::fs::remove_file(pasta.join(a.nome)); // tamanho errado: recomeça limpo
        ao_andar(a.nome);
        match crate::download::baixar(aria2c, &a.url(), &pasta, a.nome, |_| {}) {
            crate::download::Fim::Concluido => {}
            crate::download::Fim::Falhou { motivo } => {
                return Err(format!("Baixar {} falhou: {motivo}", a.nome));
            }
        }
    }
    match faltando(&pasta).first() {
        None => Ok(()),
        Some(a) => Err(format!("{} baixou com tamanho errado", a.nome)),
    }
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
    cmd.envs(passo.ambiente.iter().map(|(k, v)| (k, v)));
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

/// Instala tudo (uv, Python, PyTorch, Chatterbox, conferência e o modelo). Pode levar vários
/// minutos. Fora da thread da tela.
pub fn instalar(
    p: &Pastas,
    aria2c: &Path,
    pasta_modelos_voz: &Path,
    mut ao_andar: impl FnMut(usize, usize, &str),
) -> Result<(), String> {
    let ps = passos(p);
    let total = ps.len() + 2;
    ao_andar(1, total, "Baixando o instalador (uv)");
    instalar_uv(p)?;
    for (i, passo) in ps.iter().enumerate() {
        ao_andar(i + 2, total, &passo.titulo);
        match rodar(passo, |_| {}) {
            Ok(()) => {}
            // BUG-0023: num app empacotado (MSIX) o atalho "cpython-3.11-…" que o uv cria aponta
            // para o AppData real, que está vazio. O Python em si foi baixado; usa ele direto.
            Err(e) if i == 0 => match python_baixado(p) {
                Some(py) => rodar(&passo_venv_com(p, &py), |_| {})?,
                None => return Err(e),
            },
            Err(e) => return Err(e),
        }
    }
    ao_andar(total, total, "Baixando o modelo de voz (uns 3,2 GB)");
    baixar_modelo(aria2c, pasta_modelos_voz, |_| {})?;
    std::fs::write(
        p.marca(),
        format!("chatterbox {CHATTERBOX} · uv {UV_VERSAO} · modelo {REVISAO_MODELO}\n"),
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
        assert_eq!(ps.len(), 4);
        assert!(ps[0].args.contains(&"3.11".to_string()));
        assert!(ps[1].args.contains(&"torch==2.6.0".to_string()));
        assert!(ps[1].args.contains(&TORCH_INDICE.to_string()));
        assert!(ps[2].args.contains(&CHATTERBOX.to_string()));
        assert!(ps[..3].iter().all(|x| x.programa == p.uv()));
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

    /// BUG-0023: o Python e o cache do uv têm de ficar dentro da pasta do app.
    #[test]
    fn uv_usa_so_a_pasta_do_app() {
        let p = Pastas::em(Path::new("d"));
        for passo in passos(&p) {
            let env: std::collections::HashMap<_, _> = passo.ambiente.iter().cloned().collect();
            assert_eq!(
                env.get("UV_PYTHON_INSTALL_DIR").map(PathBuf::from),
                Some(p.raiz.join("python")),
                "{}",
                passo.titulo
            );
            assert_eq!(
                env.get("UV_CACHE_DIR").map(PathBuf::from),
                Some(p.raiz.join("cache"))
            );
            assert_eq!(
                env.get("UV_PYTHON_PREFERENCE").map(String::as_str),
                Some("only-managed")
            );
        }
    }

    /// BUG-0023 (2ª parte): com o atalho do uv quebrado, acha o Python baixado pela pasta com
    /// a versão completa e cria o ambiente com ele.
    #[test]
    fn acha_o_python_baixado_sem_o_atalho() {
        let dir = tempfile::tempdir().unwrap();
        let p = Pastas::em(dir.path());
        assert_eq!(python_baixado(&p), None);
        let exe = if cfg!(windows) {
            "python.exe"
        } else {
            "bin/python3"
        };
        // O atalho "cpython-3.11-…" quebrado (pasta vazia) não conta.
        std::fs::create_dir_all(p.pythons().join("cpython-3.11-windows-x86_64-none")).unwrap();
        let certo = p
            .pythons()
            .join("cpython-3.11.18-windows-x86_64-none")
            .join(exe);
        std::fs::create_dir_all(certo.parent().unwrap()).unwrap();
        std::fs::write(&certo, "").unwrap();
        // Outra versão do Python não serve.
        let outro = p
            .pythons()
            .join("cpython-3.12.9-windows-x86_64-none")
            .join(exe);
        std::fs::create_dir_all(outro.parent().unwrap()).unwrap();
        std::fs::write(&outro, "").unwrap();
        assert_eq!(python_baixado(&p), Some(certo.clone()));
        let passo = passo_venv_com(&p, &certo);
        assert_eq!(passo.programa, p.uv());
        assert_eq!(
            passo.args[0..3],
            [
                "venv".to_string(),
                "--python".into(),
                certo.display().to_string()
            ]
        );
        assert_eq!(
            passo.args.last().unwrap(),
            &p.ambiente().display().to_string()
        );
    }

    /// BUG-0024: o resemble-perth precisa do pkg_resources (setuptools < 81), e a instalação só
    /// termina depois de conferir que o marca-d'água carrega.
    #[test]
    fn instala_setuptools_e_confere_o_perth() {
        let p = Pastas::em(Path::new("d"));
        let ps = passos(&p);
        assert!(
            ps.iter()
                .any(|x| x.args.contains(&"setuptools<81".to_string()))
        );
        let conferir = ps.last().unwrap();
        assert_eq!(conferir.programa, p.python());
        assert!(
            conferir
                .args
                .iter()
                .any(|a| a.contains("PerthImplicitWatermarker"))
        );
    }

    /// BUG-0022: o modelo vem pelo aria2c (versão fixa), não pelo baixador do Hugging Face.
    #[test]
    fn modelo_tem_links_fixos() {
        let a = arquivos_modelo();
        let nomes: Vec<&str> = a.iter().map(|x| x.nome).collect();
        for n in [
            "ve.pt",
            "t3_mtl23ls_v2.safetensors",
            "s3gen.pt",
            "grapheme_mtl_merged_expanded_v1.json",
            "conds.pt",
            "Cangjie5_TC.json",
        ] {
            assert!(nomes.contains(&n), "{n}");
        }
        for x in &a {
            assert!(x.url().starts_with(&format!(
                "https://huggingface.co/ResembleAI/chatterbox/resolve/{REVISAO_MODELO}/"
            )));
            assert!(x.url().ends_with(x.nome));
        }
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(faltando(dir.path()).len(), a.len());
        std::fs::write(dir.path().join("conds.pt"), vec![0u8; 107_374]).unwrap();
        std::fs::write(dir.path().join("ve.pt"), b"pela metade").unwrap();
        let f: Vec<&str> = faltando(dir.path()).iter().map(|x| x.nome).collect();
        assert!(!f.contains(&"conds.pt"), "tamanho certo conta como baixado");
        assert!(f.contains(&"ve.pt"), "tamanho errado baixa de novo");
    }

    #[test]
    fn aproveita_o_que_o_dono_ja_baixou() {
        let dir = tempfile::tempdir().unwrap();
        let snap = dir
            .path()
            .join("hub/models--ResembleAI--chatterbox/snapshots/5bb1f6ee");
        std::fs::create_dir_all(&snap).unwrap();
        std::fs::write(snap.join("conds.pt"), vec![0u8; 107_374]).unwrap();
        std::fs::write(snap.join("ve.pt"), b"incompleto").unwrap();
        assert_eq!(aproveitar_cache(dir.path()), 1);
        let pasta = pasta_modelo(dir.path());
        assert!(pasta.join("conds.pt").is_file());
        assert!(
            !pasta.join("ve.pt").exists(),
            "tamanho errado não é aproveitado"
        );
        assert_eq!(aproveitar_cache(Path::new("/nao/existe")), 0);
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
                ambiente: vec![],
            },
            |l| linhas.push(l.to_string()),
        )
        .unwrap_err();
        assert!(e.contains("sem internet"), "{e}");
        assert!(linhas.contains(&"andando".to_string()));
    }
}
