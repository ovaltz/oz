//! A pasta fácil de modelos.
//!
//! Uma pasta só, com subpastas por tipo (as mesmas do ComfyUI). Serve para os modelos baixados
//! pelo app e para os que a pessoa baixar por fora (OZ Downloader, navegador): é só colocar o
//! arquivo na subpasta certa. O ComfyUI lê essa pasta (ver [`crate::comfy`]).
//!
//! A leitura também acha arquivos com problema, como o `.safetensors.1` que o navegador cria
//! quando baixa duas vezes, ou downloads pela metade do aria2c (arquivo `.aria2` ao lado).

use serde::Serialize;
use std::path::{Path, PathBuf};

/// Subpastas criadas na pasta de modelos, no padrão do ComfyUI.
pub const SUBPASTAS: &[&str] = &[
    "checkpoints",
    "diffusion_models",
    "text_encoders",
    "vae",
    "loras",
    "upscale_models",
    "audio",
    "llm",
];

const EXTENSOES: &[&str] = &["safetensors", "gguf", "ckpt", "pt", "pth", "bin", "sft"];

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum Situacao {
    /// Pronto para usar.
    Ok,
    /// Download pela metade (o aria2c deixou o arquivo `.aria2` ao lado).
    Incompleto,
    /// Nome com sufixo de cópia (ex.: `.safetensors.1`); o ComfyUI não acha. Sugere o nome certo.
    NomeErrado { sugestao: String },
    /// Fora de uma subpasta conhecida: o ComfyUI pode não achar.
    PastaDesconhecida,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Arquivo {
    /// Caminho relativo à pasta de modelos, com `/`.
    pub caminho: String,
    /// Subpasta (tipo) em que está, se for uma das [`SUBPASTAS`].
    pub tipo: Option<String>,
    pub tamanho_mb: u64,
    pub situacao: Situacao,
    /// Para arquivo solto (fora de subpasta): a subpasta que parece certa pelo nome.
    pub sugestao_tipo: Option<String>,
}

/// Cria a pasta de modelos e as subpastas que faltarem.
pub fn preparar(raiz: &Path) -> std::io::Result<()> {
    for sub in SUBPASTAS {
        std::fs::create_dir_all(raiz.join(sub))?;
    }
    Ok(())
}

/// Lê a pasta de modelos e devolve os arquivos de modelo encontrados, em ordem de caminho.
pub fn ler(raiz: &Path) -> std::io::Result<Vec<Arquivo>> {
    let mut achados = Vec::new();
    visitar(raiz, raiz, &mut achados)?;
    achados.sort_by(|a, b| a.caminho.cmp(&b.caminho));
    Ok(achados)
}

fn visitar(raiz: &Path, dir: &Path, achados: &mut Vec<Arquivo>) -> std::io::Result<()> {
    for entrada in std::fs::read_dir(dir)? {
        let entrada = entrada?;
        let caminho = entrada.path();
        if entrada.file_type()?.is_dir() {
            visitar(raiz, &caminho, achados)?;
        } else if let Some(arq) = classificar(raiz, &caminho, entrada.metadata()?.len()) {
            achados.push(arq);
        }
    }
    Ok(())
}

fn classificar(raiz: &Path, caminho: &Path, bytes: u64) -> Option<Arquivo> {
    let nome = caminho.file_name()?.to_str()?;
    let (situacao, valido) = if let Some(sugestao) = nome_sem_copia(nome) {
        (Situacao::NomeErrado { sugestao }, true)
    } else {
        let ext = Path::new(nome)
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("");
        (
            Situacao::Ok,
            EXTENSOES.contains(&ext.to_ascii_lowercase().as_str()),
        )
    };
    if !valido {
        return None;
    }
    let relativo: PathBuf = caminho.strip_prefix(raiz).ok()?.to_path_buf();
    let partes: Vec<String> = relativo
        .iter()
        .map(|p| p.to_string_lossy().into_owned())
        .collect();
    let tipo =
        (partes.len() > 1 && SUBPASTAS.contains(&partes[0].as_str())).then(|| partes[0].clone());
    let situacao = if caminho.with_file_name(format!("{nome}.aria2")).exists() {
        Situacao::Incompleto
    } else if situacao == Situacao::Ok && tipo.is_none() {
        Situacao::PastaDesconhecida
    } else {
        situacao
    };
    let sugestao_tipo = if tipo.is_none() {
        adivinhar_tipo(nome).map(str::to_string)
    } else {
        None
    };
    Some(Arquivo {
        caminho: partes.join("/"),
        tipo,
        tamanho_mb: bytes / (1024 * 1024),
        situacao,
        sugestao_tipo,
    })
}

/// Subpasta provável de um modelo pelo nome do arquivo. É só um palpite: a pessoa confirma.
pub fn adivinhar_tipo(nome: &str) -> Option<&'static str> {
    let n = nome.to_ascii_lowercase();
    let tem = |partes: &[&str]| partes.iter().any(|p| n.contains(p));
    if n.ends_with(".ckpt") {
        Some("checkpoints")
    } else if tem(&["vae"]) {
        Some("vae")
    } else if tem(&["lora", "turbo"]) {
        Some("loras")
    } else if tem(&["esrgan", "upscale", "_x2", "_x4", "4x_", "2x_"]) {
        Some("upscale_models")
    } else if tem(&[
        "text_encoder",
        "t5xxl",
        "umt5",
        "clip_l",
        "clip_g",
        "qwen",
        "gemma",
        "llava",
        "llama",
    ]) {
        Some("text_encoders")
    } else if tem(&[
        "t2v",
        "i2v",
        "fl2v",
        "ti2v",
        "unet",
        "dit",
        "flux",
        "wan2",
        "wan_",
        "hunyuan",
        "ltx",
        "z_image",
        "z-image",
        "diffusion",
    ]) {
        Some("diffusion_models")
    } else {
        None
    }
}

/// Valida um caminho relativo vindo da tela: sem `..` e sem caminho absoluto.
fn dentro_da_pasta(raiz: &Path, relativo: &str) -> std::io::Result<PathBuf> {
    let rel = Path::new(relativo);
    let ok = !relativo.is_empty()
        && rel
            .components()
            .all(|c| matches!(c, std::path::Component::Normal(_)));
    if ok {
        Ok(raiz.join(rel))
    } else {
        Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "caminho fora da pasta de modelos",
        ))
    }
}

/// Move um arquivo da pasta de modelos para a subpasta `tipo`. Nunca sobrescreve: se já existir
/// um arquivo com o mesmo nome lá, devolve erro. Devolve o novo caminho relativo.
pub fn organizar(raiz: &Path, relativo: &str, tipo: &str) -> std::io::Result<String> {
    if !SUBPASTAS.contains(&tipo) {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "tipo desconhecido",
        ));
    }
    let origem = dentro_da_pasta(raiz, relativo)?;
    let nome = origem
        .file_name()
        .ok_or(std::io::ErrorKind::InvalidInput)?
        .to_owned();
    std::fs::create_dir_all(raiz.join(tipo))?;
    let destino = raiz.join(tipo).join(&nome);
    if destino.exists() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::AlreadyExists,
            "já existe um arquivo com esse nome lá",
        ));
    }
    std::fs::rename(&origem, &destino)?;
    Ok(format!("{tipo}/{}", nome.to_string_lossy()))
}

/// Tira o sufixo de cópia (`.safetensors.1` → `.safetensors`). Nunca sobrescreve.
pub fn corrigir_nome(raiz: &Path, relativo: &str) -> std::io::Result<String> {
    let origem = dentro_da_pasta(raiz, relativo)?;
    let nome = origem
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or(std::io::ErrorKind::InvalidInput)?;
    let novo = nome_sem_copia(nome).ok_or_else(|| {
        std::io::Error::new(std::io::ErrorKind::InvalidInput, "o nome já está certo")
    })?;
    let destino = origem.with_file_name(&novo);
    if destino.exists() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::AlreadyExists,
            "já existe um arquivo com o nome certo (pode ser o mesmo modelo baixado duas vezes)",
        ));
    }
    std::fs::rename(&origem, &destino)?;
    let pai = Path::new(relativo)
        .parent()
        .map(|p| p.to_string_lossy().replace('\\', "/"))
        .unwrap_or_default();
    Ok(if pai.is_empty() {
        novo
    } else {
        format!("{pai}/{novo}")
    })
}

/// `modelo.safetensors.1` → `Some("modelo.safetensors")`; nomes normais → `None`.
fn nome_sem_copia(nome: &str) -> Option<String> {
    let (base, sufixo) = nome.rsplit_once('.')?;
    if sufixo.is_empty() || !sufixo.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let ext = Path::new(base).extension()?.to_str()?.to_ascii_lowercase();
    EXTENSOES.contains(&ext.as_str()).then(|| base.to_string())
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::fs;

    fn criar(raiz: &Path, rel: &str, bytes: usize) {
        let p = raiz.join(rel);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, vec![0u8; bytes]).unwrap();
    }

    #[test]
    fn prepara_as_subpastas() {
        let dir = tempfile::tempdir().unwrap();
        preparar(dir.path()).unwrap();
        for sub in SUBPASTAS {
            assert!(dir.path().join(sub).is_dir(), "{sub}");
        }
    }

    #[test]
    fn le_modelos_e_aponta_problemas() {
        let dir = tempfile::tempdir().unwrap();
        let r = dir.path();
        criar(
            r,
            "vae/minimax_h3_audio_vae_fp32.safetensors",
            3 * 1024 * 1024,
        );
        criar(r, "vae/minimax_h3_video_vae_fp16.safetensors.1", 10);
        criar(r, "diffusion_models/wan.safetensors", 10);
        criar(r, "diffusion_models/wan.safetensors.aria2", 10);
        criar(r, "solto.gguf", 10);
        criar(r, "loras/leia-me.txt", 10);

        let lidos = ler(r).unwrap();
        let resumo: Vec<(&str, &Situacao)> = lidos
            .iter()
            .map(|a| (a.caminho.as_str(), &a.situacao))
            .collect();
        assert_eq!(
            resumo,
            vec![
                ("diffusion_models/wan.safetensors", &Situacao::Incompleto),
                ("solto.gguf", &Situacao::PastaDesconhecida),
                ("vae/minimax_h3_audio_vae_fp32.safetensors", &Situacao::Ok),
                (
                    "vae/minimax_h3_video_vae_fp16.safetensors.1",
                    &Situacao::NomeErrado {
                        sugestao: "minimax_h3_video_vae_fp16.safetensors".into()
                    }
                ),
            ]
        );
        assert_eq!(lidos[2].tipo.as_deref(), Some("vae"));
        assert_eq!(lidos[2].tamanho_mb, 3);
        assert_eq!(lidos[1].tipo, None);
    }

    #[test]
    fn adivinha_o_tipo_dos_modelos_do_dono() {
        let casos = [
            (
                "minimax_h3_fl2va_pruned_int8_convrot.safetensors",
                Some("diffusion_models"),
            ),
            (
                "qwen3vl_32b_minimax_h3_nvfp4_awq.safetensors",
                Some("text_encoders"),
            ),
            ("minimax_h3_video_vae_fp16.safetensors", Some("vae")),
            ("minimax_h3_audio_vae_fp32.safetensors", Some("vae")),
            (
                "minimax_h3_fl2v_turbo_8step_v1.0_comfyui_bf16.safetensors",
                Some("loras"),
            ),
            ("4x_NMKD-Siax_200k.pth", Some("upscale_models")),
            ("sd_xl_base_1.0.ckpt", Some("checkpoints")),
            ("modelo_misterioso.safetensors", None),
        ];
        for (nome, esperado) in casos {
            assert_eq!(adivinhar_tipo(nome), esperado, "{nome}");
        }
    }

    #[test]
    fn arquivo_solto_ganha_sugestao_de_pasta() {
        let dir = tempfile::tempdir().unwrap();
        criar(dir.path(), "minimax_h3_audio_vae_fp32.safetensors", 10);
        let a = &ler(dir.path()).unwrap()[0];
        assert_eq!(a.sugestao_tipo.as_deref(), Some("vae"));
    }

    #[test]
    fn organizar_move_sem_sobrescrever() {
        let dir = tempfile::tempdir().unwrap();
        let r = dir.path();
        criar(r, "a_vae.safetensors", 10);
        assert_eq!(
            organizar(r, "a_vae.safetensors", "vae").unwrap(),
            "vae/a_vae.safetensors"
        );
        assert!(r.join("vae/a_vae.safetensors").is_file());
        criar(r, "a_vae.safetensors", 10);
        assert!(
            organizar(r, "a_vae.safetensors", "vae").is_err(),
            "não sobrescreve"
        );
        assert!(
            r.join("a_vae.safetensors").is_file(),
            "original fica onde estava"
        );
        assert!(organizar(r, "a_vae.safetensors", "inventado").is_err());
        assert!(organizar(r, "../fora.safetensors", "vae").is_err());
    }

    #[test]
    fn corrigir_nome_tira_o_sufixo_de_copia() {
        let dir = tempfile::tempdir().unwrap();
        let r = dir.path();
        criar(r, "vae/b.safetensors.1", 10);
        assert_eq!(
            corrigir_nome(r, "vae/b.safetensors.1").unwrap(),
            "vae/b.safetensors"
        );
        assert!(r.join("vae/b.safetensors").is_file());
        criar(r, "vae/b.safetensors.1", 10);
        assert!(
            corrigir_nome(r, "vae/b.safetensors.1").is_err(),
            "não sobrescreve"
        );
        assert!(
            corrigir_nome(r, "vae/b.safetensors").is_err(),
            "nome já certo"
        );
    }

    #[test]
    fn nome_de_copia() {
        assert_eq!(
            nome_sem_copia("a.safetensors.1").as_deref(),
            Some("a.safetensors")
        );
        assert_eq!(
            nome_sem_copia("a.safetensors.12").as_deref(),
            Some("a.safetensors")
        );
        assert_eq!(nome_sem_copia("a.safetensors"), None);
        assert_eq!(nome_sem_copia("notas.txt.1"), None);
        assert_eq!(nome_sem_copia("v1.5.safetensors"), None);
    }
}
