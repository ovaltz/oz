//! Como ligar o ComfyUI escondido.
//!
//! O ComfyUI roda como programa separado (licença GPL-3.0: só chamamos, não misturamos código),
//! ouvindo só no próprio computador. Ele lê os modelos da nossa pasta fácil através do arquivo
//! `extra_model_paths.yaml` que geramos aqui.

use crate::pasta_modelos::SUBPASTAS;
use std::path::{Path, PathBuf};

pub const PORTA_PADRAO: u16 = 8188;

#[derive(Debug, Clone)]
pub struct Config {
    /// Python que roda o ComfyUI (o do pacote embutido).
    pub python: PathBuf,
    /// Pasta do ComfyUI (onde está o `main.py`).
    pub pasta_comfy: PathBuf,
    /// Nossa pasta de modelos.
    pub pasta_modelos: PathBuf,
    pub porta: u16,
}

impl Config {
    /// Caminho do `extra_model_paths.yaml` que o ComfyUI vai ler.
    pub fn arquivo_caminhos(&self) -> PathBuf {
        self.pasta_comfy.join("extra_model_paths.oz.yaml")
    }

    /// Programa e argumentos para ligar o ComfyUI.
    pub fn comando(&self) -> (PathBuf, Vec<String>) {
        let args = vec![
            self.pasta_comfy.join("main.py").display().to_string(),
            "--listen".into(),
            "127.0.0.1".into(),
            "--port".into(),
            self.porta.to_string(),
            "--extra-model-paths-config".into(),
            self.arquivo_caminhos().display().to_string(),
            "--disable-auto-launch".into(),
        ];
        (self.python.clone(), args)
    }

    /// Endereço do ComfyUI ligado.
    pub fn endereco(&self) -> String {
        format!("http://127.0.0.1:{}", self.porta)
    }
}

/// Conteúdo do `extra_model_paths.yaml` apontando para a nossa pasta de modelos.
pub fn yaml_caminhos(pasta_modelos: &Path) -> String {
    let base = pasta_modelos.display().to_string().replace('\\', "/");
    let mut s = format!("oz_ai_studio:\n    base_path: \"{base}\"\n");
    for sub in SUBPASTAS {
        s.push_str(&format!("    {sub}: {sub}/\n"));
    }
    s
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn yaml_aponta_para_a_pasta_de_modelos() {
        let y = yaml_caminhos(Path::new(r"C:\Users\Dono\OZ AI Studio\Modelos"));
        assert!(
            y.starts_with("oz_ai_studio:\n    base_path: \"C:/Users/Dono/OZ AI Studio/Modelos\"\n")
        );
        assert!(y.contains("    vae: vae/\n"));
        assert!(y.contains("    diffusion_models: diffusion_models/\n"));
    }

    #[test]
    fn comando_ouve_so_no_proprio_computador() {
        let c = Config {
            python: "py/python.exe".into(),
            pasta_comfy: "comfy".into(),
            pasta_modelos: "modelos".into(),
            porta: PORTA_PADRAO,
        };
        let (prog, args) = c.comando();
        assert_eq!(prog, PathBuf::from("py/python.exe"));
        assert_eq!(args[1..5], ["--listen", "127.0.0.1", "--port", "8188"]);
        assert!(
            args.iter()
                .any(|a| a.ends_with("extra_model_paths.oz.yaml"))
        );
        assert_eq!(c.endereco(), "http://127.0.0.1:8188");
    }
}
