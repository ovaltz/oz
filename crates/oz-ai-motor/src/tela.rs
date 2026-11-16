//! A tela infinita do projeto, guardada na pasta do projeto:
//! - `tela.json`: blocos, posições e ligações (o app grava sozinho, pouco depois de cada mudança);
//! - `arquivos/`: cópia de cada imagem, vídeo, áudio ou texto solto na tela, para o projeto
//!   continuar inteiro mesmo se o original for apagado ou movido.

use std::path::{Path, PathBuf};

pub fn arquivo_tela(pasta: &Path) -> PathBuf {
    pasta.join("tela.json")
}

/// Lê a tela salva (texto JSON), se houver.
pub fn ler(pasta: &Path) -> Option<String> {
    std::fs::read_to_string(arquivo_tela(pasta)).ok()
}

/// Grava a tela trocando o arquivo de uma vez. Só aceita JSON válido (nunca estraga o salvo).
pub fn salvar(pasta: &Path, json: &str) -> Result<(), String> {
    serde_json::from_str::<serde_json::Value>(json).map_err(|e| format!("tela inválida: {e}"))?;
    std::fs::create_dir_all(pasta).map_err(|e| e.to_string())?;
    let temp = pasta.join("tela.json.tmp");
    std::fs::write(&temp, json).map_err(|e| e.to_string())?;
    std::fs::rename(temp, arquivo_tela(pasta)).map_err(|e| e.to_string())
}

/// Nome seguro para o Windows: tira caminho e caracteres proibidos.
pub fn nome_seguro(nome: &str) -> String {
    let base = nome.rsplit(['/', '\\']).next().unwrap_or("");
    let limpo: String = base
        .chars()
        .map(|c| {
            if matches!(c, '<' | '>' | ':' | '"' | '|' | '?' | '*') || c.is_control() {
                '_'
            } else {
                c
            }
        })
        .collect();
    let limpo = limpo.trim().trim_matches('.').to_string();
    if limpo.is_empty() {
        "arquivo".into()
    } else {
        limpo
    }
}

/// Guarda uma cópia do arquivo em `arquivos/`, sem sobrescrever (acrescenta " (2)", " (3)"…).
/// Devolve o caminho relativo à pasta do projeto, com `/`.
pub fn guardar_arquivo(pasta: &Path, nome: &str, conteudo: &[u8]) -> Result<String, String> {
    let dir = pasta.join("arquivos");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let nome = nome_seguro(nome);
    let (base, ext) = match nome.rsplit_once('.') {
        Some((b, e)) if !b.is_empty() => (b.to_string(), format!(".{e}")),
        _ => (nome.clone(), String::new()),
    };
    let mut candidato = nome.clone();
    let mut n = 2;
    while dir.join(&candidato).exists() {
        candidato = format!("{base} ({n}){ext}");
        n += 1;
    }
    std::fs::write(dir.join(&candidato), conteudo).map_err(|e| e.to_string())?;
    Ok(format!("arquivos/{candidato}"))
}

/// Desfaz o `encodeURIComponent` do nome (cabeçalhos HTTP não aceitam acentos).
/// Sequências inválidas ficam como estão.
pub fn decodificar_nome(s: &str) -> String {
    let b = s.as_bytes();
    let mut saida = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        let hex = |c: u8| (c as char).to_digit(16);
        if b[i] == b'%'
            && i + 2 < b.len()
            && let (Some(a), Some(c)) = (hex(b[i + 1]), hex(b[i + 2]))
        {
            saida.push((a * 16 + c) as u8);
            i += 3;
        } else {
            saida.push(b[i]);
            i += 1;
        }
    }
    String::from_utf8_lossy(&saida).into_owned()
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn salva_e_le_a_tela() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(ler(dir.path()), None);
        salvar(dir.path(), r#"{"blocos":[]}"#).unwrap();
        assert_eq!(ler(dir.path()).as_deref(), Some(r#"{"blocos":[]}"#));
        assert!(salvar(dir.path(), "{ quebrado").is_err());
        assert_eq!(
            ler(dir.path()).as_deref(),
            Some(r#"{"blocos":[]}"#),
            "o salvo continua inteiro"
        );
    }

    #[test]
    fn nomes_seguros() {
        assert_eq!(nome_seguro("C:\\fotos\\kael.png"), "kael.png");
        assert_eq!(nome_seguro("../../ruim.exe"), "ruim.exe");
        assert_eq!(nome_seguro("a:b*c?.png"), "a_b_c_.png");
        assert_eq!(nome_seguro(".."), "arquivo");
        assert_eq!(nome_seguro(""), "arquivo");
    }

    #[test]
    fn decodifica_o_nome() {
        assert_eq!(
            decodificar_nome("refer%C3%AAncia%20%231.png"),
            "referência #1.png"
        );
        assert_eq!(decodificar_nome("100%"), "100%");
        assert_eq!(decodificar_nome("a%zzb"), "a%zzb");
        assert_eq!(decodificar_nome("%41"), "A");
    }

    #[test]
    fn guarda_sem_sobrescrever() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(
            guardar_arquivo(dir.path(), "kael.png", b"1").unwrap(),
            "arquivos/kael.png"
        );
        assert_eq!(
            guardar_arquivo(dir.path(), "kael.png", b"2").unwrap(),
            "arquivos/kael (2).png"
        );
        assert_eq!(
            guardar_arquivo(dir.path(), "kael.png", b"3").unwrap(),
            "arquivos/kael (3).png"
        );
        assert_eq!(
            guardar_arquivo(dir.path(), "LEIAME", b"4").unwrap(),
            "arquivos/LEIAME"
        );
        assert_eq!(
            std::fs::read(dir.path().join("arquivos/kael.png")).unwrap(),
            b"1"
        );
    }
}
