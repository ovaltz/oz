//! Guarda a chave de API da Anthropic.
//!
//! No Windows fica no Gerenciador de Credenciais do próprio sistema (criptografado pelo Windows,
//! nunca em arquivo de texto do app). Fora do Windows (só testes e desenvolvimento) fica num
//! arquivo na pasta de dados do app.

use std::path::Path;

const SERVICO: &str = "OZ AI Studio";
const USUARIO: &str = "anthropic-api-key";

/// Confere se o texto parece uma chave de API da Anthropic (sem chamar a internet).
pub fn parece_chave(chave: &str) -> bool {
    let c = chave.trim();
    c.starts_with("sk-ant-") && c.len() > 20 && !c.chars().any(char::is_whitespace)
}

/// Mostra só o começo e o fim da chave ("sk-ant-…a1b2"), para a tela.
pub fn mascarar(chave: &str) -> String {
    let c = chave.trim();
    let fim: String = c
        .chars()
        .rev()
        .take(4)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    format!("sk-ant-…{fim}")
}

#[cfg(windows)]
fn entrada() -> Result<keyring::Entry, String> {
    keyring::Entry::new(SERVICO, USUARIO).map_err(|e| e.to_string())
}

#[cfg(windows)]
pub fn salvar(_dados: &Path, chave: &str) -> Result<(), String> {
    entrada()?
        .set_password(chave.trim())
        .map_err(|e| e.to_string())
}

#[cfg(windows)]
pub fn ler(_dados: &Path) -> Option<String> {
    entrada().ok()?.get_password().ok()
}

#[cfg(windows)]
pub fn apagar(_dados: &Path) -> Result<(), String> {
    match entrada()?.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(e) => Err(e.to_string()),
    }
}

#[cfg(not(windows))]
fn arquivo(dados: &Path) -> std::path::PathBuf {
    dados.join(format!("{SERVICO}-{USUARIO}.txt"))
}

#[cfg(not(windows))]
pub fn salvar(dados: &Path, chave: &str) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    std::fs::create_dir_all(dados).map_err(|e| e.to_string())?;
    let p = arquivo(dados);
    std::fs::write(&p, chave.trim()).map_err(|e| e.to_string())?;
    std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o600)).map_err(|e| e.to_string())
}

#[cfg(not(windows))]
pub fn ler(dados: &Path) -> Option<String> {
    std::fs::read_to_string(arquivo(dados))
        .ok()
        .filter(|c| !c.is_empty())
}

#[cfg(not(windows))]
pub fn apagar(dados: &Path) -> Result<(), String> {
    match std::fs::remove_file(arquivo(dados)) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn reconhece_formato_de_chave() {
        assert!(parece_chave("sk-ant-api03-abcdefghijklmnopqrstuvwxyz"));
        assert!(parece_chave("  sk-ant-api03-abcdefghijklmnopqrstuvwxyz \n"));
        assert!(!parece_chave("sk-ant-curta"));
        assert!(!parece_chave("minha senha"));
        assert!(!parece_chave("sk-ant-api03-abc defghijklmnopqrstuvwxyz"));
    }

    #[test]
    fn mascara_a_chave() {
        assert_eq!(
            mascarar("sk-ant-api03-abcdefghijklmnopqrstuvwxyz"),
            "sk-ant-…wxyz"
        );
    }

    #[cfg(not(windows))]
    #[test]
    fn salva_le_e_apaga() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(ler(dir.path()), None);
        salvar(dir.path(), " sk-ant-api03-abcdefghijklmnopqrstuvwxyz\n").unwrap();
        assert_eq!(
            ler(dir.path()).as_deref(),
            Some("sk-ant-api03-abcdefghijklmnopqrstuvwxyz")
        );
        apagar(dir.path()).unwrap();
        assert_eq!(ler(dir.path()), None);
        apagar(dir.path()).unwrap();
    }
}
