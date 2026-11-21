//! Roteiro em cenas, escrito pelo chat (ferramenta `escrever_roteiro`).
//!
//! O roteiro vira um bloco na tela e cada cena vira um bloco ligado a ele; também é salvo como
//! `roteiro.md` na pasta do projeto, para qualquer IA continuar dali.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::Path;

/// Uma cena do roteiro.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Cena {
    pub titulo: String,
    /// O que se fala ou acontece (narração, falas, ação).
    pub texto: String,
    /// Como a cena deve parecer, em português (vira o pedido da imagem ou do vídeo depois).
    pub visual: String,
}

/// Roteiro completo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Roteiro {
    pub titulo: String,
    /// A ideia em uma ou duas frases.
    pub ideia: String,
    pub cenas: Vec<Cena>,
}

/// Máximo de cenas num roteiro (mais que isso polui a tela).
pub const MAX_CENAS: usize = 30;

fn limpar(s: &str, max: usize) -> String {
    s.trim().chars().take(max).collect()
}

/// Confere o pedido vindo do chat. Cenas vazias são descartadas.
pub fn validar_pedido(entrada: Option<&Value>) -> Result<Roteiro, String> {
    let entrada = crate::cerebro::desembrulhar(entrada).ok_or("o pedido veio quebrado")?;
    let r: Roteiro =
        serde_json::from_value(entrada).map_err(|e| format!("pedido inválido: {e}"))?;
    let cenas: Vec<Cena> = r
        .cenas
        .into_iter()
        .filter(|c| !c.texto.trim().is_empty() || !c.visual.trim().is_empty())
        .take(MAX_CENAS)
        .enumerate()
        .map(|(i, c)| {
            let t = limpar(&c.titulo, 80);
            Cena {
                titulo: if t.is_empty() {
                    format!("Cena {}", i + 1)
                } else {
                    t
                },
                texto: limpar(&c.texto, 4000),
                visual: limpar(&c.visual, 2000),
            }
        })
        .collect();
    if cenas.is_empty() {
        return Err("o roteiro veio sem cenas".into());
    }
    let titulo = limpar(&r.titulo, 80);
    Ok(Roteiro {
        titulo: if titulo.is_empty() {
            "Roteiro".into()
        } else {
            titulo
        },
        ideia: limpar(&r.ideia, 1000),
        cenas,
    })
}

impl Roteiro {
    /// Texto do roteiro em Markdown (para o `roteiro.md` e para o bloco principal).
    pub fn markdown(&self) -> String {
        let mut s = format!("# {}\n\n", self.titulo);
        if !self.ideia.is_empty() {
            s.push_str(&format!("{}\n\n", self.ideia));
        }
        for (i, c) in self.cenas.iter().enumerate() {
            s.push_str(&format!(
                "## Cena {} · {}\n\n{}\n\n",
                i + 1,
                c.titulo,
                c.texto
            ));
            if !c.visual.is_empty() {
                s.push_str(&format!("**Visual:** {}\n\n", c.visual));
            }
        }
        s
    }

    /// Linha curta para o histórico da conversa.
    pub fn anotacao(&self) -> String {
        format!(
            "[escreveu roteiro: {} — {} cenas: {}]",
            self.titulo,
            self.cenas.len(),
            self.cenas
                .iter()
                .map(|c| c.titulo.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        )
    }
}

/// Grava o roteiro em `roteiro.md` na pasta do projeto (substitui o anterior).
pub fn salvar(pasta_projeto: &Path, r: &Roteiro) -> std::io::Result<()> {
    std::fs::create_dir_all(pasta_projeto)?;
    std::fs::write(pasta_projeto.join("roteiro.md"), r.markdown())
}

#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::json;

    fn exemplo() -> Value {
        json!({
            "titulo": "O urso que divide",
            "ideia": "Um urso aprende a dividir.",
            "cenas": [
                {"titulo": "O biscoito", "texto": "O urso acha um biscoito.", "visual": "Quarto aconchegante"},
                {"titulo": "", "texto": "O sapo chega com fome.", "visual": ""},
                {"titulo": "vazia", "texto": "  ", "visual": ""}
            ]
        })
    }

    #[test]
    fn valida_e_limpa() {
        let r = validar_pedido(Some(&exemplo())).unwrap();
        assert_eq!(r.cenas.len(), 2, "cena vazia sai");
        assert_eq!(r.cenas[1].titulo, "Cena 2");
    }

    #[test]
    fn recusa_quebrado_ou_sem_cenas() {
        assert!(validar_pedido(None).is_err());
        assert!(validar_pedido(Some(&json!({"titulo":"x","ideia":"","cenas":[]}))).is_err());
        assert!(validar_pedido(Some(&json!({"titulo":"x"}))).is_err());
    }

    #[test]
    fn aceita_cenas_mandadas_como_texto() {
        let r = validar_pedido(Some(&json!({
            "titulo": "x", "ideia": "",
            "cenas": "[{\"titulo\":\"a\",\"texto\":\"t\",\"visual\":\"v\"}]"
        })))
        .unwrap();
        assert_eq!(r.cenas.len(), 1);
    }

    #[test]
    fn limita_cenas() {
        let cenas: Vec<Value> = (0..50)
            .map(|i| json!({"titulo": format!("c{i}"), "texto": "t", "visual": "v"}))
            .collect();
        let r = validar_pedido(Some(&json!({"titulo":"x","ideia":"","cenas":cenas}))).unwrap();
        assert_eq!(r.cenas.len(), MAX_CENAS);
    }

    #[test]
    fn markdown_e_arquivo() {
        let r = validar_pedido(Some(&exemplo())).unwrap();
        let md = r.markdown();
        assert!(md.starts_with("# O urso que divide"));
        assert!(md.contains("## Cena 1 · O biscoito"));
        assert!(md.contains("**Visual:** Quarto aconchegante"));
        assert!(r.anotacao().contains("2 cenas"));
        let dir = std::env::temp_dir().join(format!("oz-roteiro-{}", std::process::id()));
        salvar(&dir, &r).unwrap();
        assert_eq!(std::fs::read_to_string(dir.join("roteiro.md")).unwrap(), md);
        let _ = std::fs::remove_dir_all(dir);
    }
}
