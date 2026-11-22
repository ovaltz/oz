//! Guarda as chaves de API (Anthropic e DeepSeek), uma por conta.
//!
//! No Windows ficam no Gerenciador de Credenciais do próprio sistema (criptografado pelo Windows,
//! nunca em arquivo de texto do app). Fora do Windows (só testes e desenvolvimento) ficam num
//! arquivo na pasta de dados do app.

use crate::cerebro::Provedor;
use std::path::Path;

const SERVICO: &str = "OZ AI Studio";

fn usuario(p: Provedor) -> &'static str {
    match p {
        Provedor::Anthropic => "anthropic-api-key",
        Provedor::Deepseek => "deepseek-api-key",
    }
}

/// Confere se o texto parece uma chave de API da Anthropic (sem chamar a internet).
pub fn parece_chave(chave: &str) -> bool {
    let c = chave.trim();
    c.starts_with("sk-ant-") && c.len() > 20 && !c.chars().any(char::is_whitespace)
}

/// Confere o formato da chave de cada conta (sem chamar a internet).
pub fn parece_chave_de(p: Provedor, chave: &str) -> bool {
    let c = chave.trim();
    match p {
        Provedor::Anthropic => parece_chave(c),
        Provedor::Deepseek => {
            c.starts_with("sk-")
                && !c.starts_with("sk-ant-")
                && c.len() > 20
                && !c.chars().any(char::is_whitespace)
        }
    }
}

fn ultimos4(chave: &str) -> String {
    chave
        .trim()
        .chars()
        .rev()
        .take(4)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect()
}

/// Mostra só o começo e o fim da chave ("sk-ant-…a1b2"), para a tela.
pub fn mascarar(chave: &str) -> String {
    format!("sk-ant-…{}", ultimos4(chave))
}

/// O mesmo, para qualquer conta.
pub fn mascarar_de(p: Provedor, chave: &str) -> String {
    match p {
        Provedor::Anthropic => mascarar(chave),
        Provedor::Deepseek => format!("sk-…{}", ultimos4(chave)),
    }
}

pub fn salvar(dados: &Path, chave: &str) -> Result<(), String> {
    salvar_de(Provedor::Anthropic, dados, chave)
}

pub fn ler(dados: &Path) -> Option<String> {
    ler_de(Provedor::Anthropic, dados)
}

pub fn apagar(dados: &Path) -> Result<(), String> {
    apagar_de(Provedor::Anthropic, dados)
}

#[cfg(windows)]
fn entrada(p: Provedor) -> Result<keyring::Entry, String> {
    keyring::Entry::new(SERVICO, usuario(p)).map_err(|e| e.to_string())
}

#[cfg(windows)]
pub fn salvar_de(p: Provedor, _dados: &Path, chave: &str) -> Result<(), String> {
    entrada(p)?
        .set_password(chave.trim())
        .map_err(|e| e.to_string())
}

#[cfg(windows)]
pub fn ler_de(p: Provedor, _dados: &Path) -> Option<String> {
    entrada(p).ok()?.get_password().ok()
}

#[cfg(windows)]
pub fn apagar_de(p: Provedor, _dados: &Path) -> Result<(), String> {
    match entrada(p)?.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(e) => Err(e.to_string()),
    }
}

#[cfg(not(windows))]
fn arquivo(p: Provedor, dados: &Path) -> std::path::PathBuf {
    dados.join(format!("{SERVICO}-{}.txt", usuario(p)))
}

#[cfg(not(windows))]
pub fn salvar_de(prov: Provedor, dados: &Path, chave: &str) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    std::fs::create_dir_all(dados).map_err(|e| e.to_string())?;
    let p = arquivo(prov, dados);
    std::fs::write(&p, chave.trim()).map_err(|e| e.to_string())?;
    std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o600)).map_err(|e| e.to_string())
}

#[cfg(not(windows))]
pub fn ler_de(p: Provedor, dados: &Path) -> Option<String> {
    std::fs::read_to_string(arquivo(p, dados))
        .ok()
        .filter(|c| !c.is_empty())
}

#[cfg(not(windows))]
pub fn apagar_de(p: Provedor, dados: &Path) -> Result<(), String> {
    match std::fs::remove_file(arquivo(p, dados)) {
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
    fn chave_da_deepseek() {
        assert!(parece_chave_de(
            Provedor::Deepseek,
            "sk-0123456789abcdef0123456789"
        ));
        assert!(!parece_chave_de(Provedor::Deepseek, "sk-curta"));
        assert!(
            !parece_chave_de(
                Provedor::Deepseek,
                "sk-ant-api03-abcdefghijklmnopqrstuvwxyz"
            ),
            "chave da Anthropic não vale para a DeepSeek"
        );
        assert!(!parece_chave_de(
            Provedor::Anthropic,
            "sk-0123456789abcdef0123456789"
        ));
        assert_eq!(
            mascarar_de(Provedor::Deepseek, "sk-0123456789abcdef0123456789"),
            "sk-…6789"
        );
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
        assert_eq!(
            ler_de(Provedor::Deepseek, dir.path()),
            None,
            "contas separadas"
        );
        apagar(dir.path()).unwrap();
        assert_eq!(ler(dir.path()), None);
        apagar(dir.path()).unwrap();
    }
}
