//! Configuração do OZ AI Studio, salva num arquivo JSON na pasta de dados do app.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// Pasta do ComfyUI que a pessoa já tem instalado (portátil ou não).
    pub pasta_comfy: Option<PathBuf>,
    /// Pasta de modelos. Vazia = a pasta `models` do próprio ComfyUI.
    pub pasta_modelos: Option<PathBuf>,
    /// Programa aria2c (o mesmo do OZ Downloader). Vazio = o que vem com o app ou o do sistema.
    pub aria2c: Option<PathBuf>,
    /// Nome do projeto aberto (pasta dentro de Documentos\OZ AI Studio\Projetos).
    pub projeto_atual: Option<String>,
}

impl Config {
    pub fn ler(arquivo: &Path) -> Config {
        std::fs::read_to_string(arquivo)
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default()
    }

    pub fn salvar(&self, arquivo: &Path) -> std::io::Result<()> {
        if let Some(pai) = arquivo.parent() {
            std::fs::create_dir_all(pai)?;
        }
        // Grava num arquivo ao lado e troca: se o app fechar no meio, o arquivo antigo fica inteiro.
        let temp = arquivo.with_extension("json.tmp");
        std::fs::write(
            &temp,
            serde_json::to_string_pretty(self).expect("config sempre vira JSON"),
        )?;
        std::fs::rename(temp, arquivo)
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn salva_e_le_de_volta() {
        let dir = tempfile::tempdir().unwrap();
        let arq = dir.path().join("sub/config.json");
        let c = Config {
            pasta_comfy: Some("C:/ComfyUI".into()),
            pasta_modelos: None,
            aria2c: Some("C:/OZ Downloader/aria2c.exe".into()),
            projeto_atual: Some("Curta".into()),
        };
        c.salvar(&arq).unwrap();
        assert_eq!(Config::ler(&arq), c);
    }

    #[test]
    fn arquivo_ausente_ou_estragado_vira_padrao() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(
            Config::ler(&dir.path().join("nao-existe.json")),
            Config::default()
        );
        let arq = dir.path().join("ruim.json");
        std::fs::write(&arq, "{ isso não é json").unwrap();
        assert_eq!(Config::ler(&arq), Config::default());
    }
}
