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
    Some(Arquivo {
        caminho: partes.join("/"),
        tipo,
        tamanho_mb: bytes / (1024 * 1024),
        situacao,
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
