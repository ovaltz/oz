//! Preferências do OZ Design que valem para todos os documentos, em
//! `%APPDATA%/oz-design/preferencias.json`. Hoje: a cor do fundo em volta das pranchetas.

use std::path::{Path, PathBuf};

use egui::Color32;
use serde_json::json;

/// Cores prontas do fundo (menu Exibir › Cor do fundo). Branco é o padrão, como no Illustrator.
pub const FUNDOS: [(&str, Color32); 5] = [
    ("Branco", Color32::WHITE),
    ("Cinza claro", Color32::from_rgb(0xE6, 0xE6, 0xE6)),
    ("Cinza médio", Color32::from_rgb(0x9A, 0x9A, 0x9A)),
    ("Cinza escuro", Color32::from_rgb(0x53, 0x53, 0x53)),
    ("Preto (OZ)", oz_nucleo::tema::FUNDO_VISOR),
];

#[derive(Clone, Debug, PartialEq)]
pub struct Preferencias {
    pub fundo: Color32,
}

impl Default for Preferencias {
    fn default() -> Self {
        Preferencias { fundo: Color32::WHITE }
    }
}

/// Onde as preferências ficam neste PC.
pub fn caminho() -> Option<PathBuf> {
    let base = std::env::var_os("APPDATA").map(PathBuf::from).or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))?;
    Some(base.join("oz-design").join("preferencias.json"))
}

impl Preferencias {
    /// Lê as preferências; arquivo faltando ou estragado volta ao padrão.
    pub fn ler(arquivo: Option<&Path>) -> Self {
        let Some(v) = arquivo.and_then(|a| std::fs::read(a).ok()).and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok()) else {
            return Self::default();
        };
        let fundo = v["fundo"].as_str().and_then(cor_de_hex).unwrap_or(Color32::WHITE);
        Preferencias { fundo }
    }

    pub fn gravar(&self, arquivo: Option<&Path>) {
        let Some(a) = arquivo else { return };
        if let Some(pasta) = a.parent() {
            let _ = std::fs::create_dir_all(pasta);
        }
        let [r, g, b, _] = self.fundo.to_array();
        let _ = std::fs::write(a, json!({"fundo": format!("#{r:02x}{g:02x}{b:02x}")}).to_string());
    }

    /// Fundo claro: guias e nomes das pranchetas em cores que aparecem nele.
    pub fn fundo_claro(&self) -> bool {
        let [r, g, b, _] = self.fundo.to_array();
        (r as u32 * 299 + g as u32 * 587 + b as u32 * 114) / 1000 > 140
    }
}

fn cor_de_hex(s: &str) -> Option<Color32> {
    let n = u32::from_str_radix(s.strip_prefix('#')?, 16).ok().filter(|_| s.len() == 7)?;
    Some(Color32::from_rgb((n >> 16) as u8, (n >> 8) as u8, n as u8))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn padrao_e_branco_e_a_escolha_fica_salva() {
        let arquivo = std::env::temp_dir().join("oz-design-prefs").join("preferencias.json");
        let _ = std::fs::remove_file(&arquivo);
        let p = Preferencias::ler(Some(&arquivo));
        assert_eq!(p.fundo, Color32::WHITE);
        assert!(p.fundo_claro());
        let escuro = Preferencias { fundo: Color32::from_rgb(0x53, 0x53, 0x53) };
        escuro.gravar(Some(&arquivo));
        let lido = Preferencias::ler(Some(&arquivo));
        assert_eq!(lido, escuro);
        assert!(!lido.fundo_claro());
        std::fs::write(&arquivo, "estragado").unwrap();
        assert_eq!(Preferencias::ler(Some(&arquivo)), Preferencias::default());
    }
}
