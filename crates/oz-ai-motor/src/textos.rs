//! Textos prontos escritos pelo chat (ferramenta `escrever_textos`): descrição de YouTube, post,
//! títulos, anúncio, legenda, e-mail. Cada pedido vira uma nota na tela (com as variações) e fica
//! guardado em `textos.md` na pasta do projeto.
//!
//! As regras de cada tipo (tamanho, formato, o que não pode faltar) vão na descrição da ferramenta:
//! são as "instruções prontas" que deixam a IA local e o Claude no mesmo padrão.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::Path;

/// Tipos de texto, com o nome que aparece na tela e as regras para a IA.
pub const TIPOS: [(&str, &str, &str); 8] = [
    (
        "descricao_youtube",
        "Descrição do YouTube",
        "1ª linha forte (aparece antes do 'mais'); 2–4 parágrafos curtos; capítulos com tempo se houver roteiro (00:00 Abertura…); chamada para inscrever; 3–5 hashtags no fim.",
    ),
    (
        "post_instagram",
        "Post do Instagram",
        "Gancho na 1ª linha; frases curtas com quebra de linha; 1 chamada para ação (salvar, comentar, compartilhar); até 2.200 caracteres; 5–10 hashtags no fim.",
    ),
    (
        "post_tiktok",
        "Legenda do TikTok/Reels",
        "Até 150 caracteres; gancho direto; 3–5 hashtags; pode ter 1 emoji.",
    ),
    (
        "titulos",
        "Títulos",
        "Cada variação é UM título de até 60 caracteres; curiosidade ou benefício claro; sem caixa alta inteira; sem clickbait mentiroso.",
    ),
    (
        "anuncio",
        "Texto de anúncio",
        "Estrutura: dor ou desejo → solução → prova → chamada para ação. Título até 40 caracteres na 1ª linha, texto principal até 125 caracteres, depois a chamada.",
    ),
    (
        "legenda",
        "Legenda de imagem/vídeo",
        "1–3 frases que complementam a imagem sem descrevê-la; tom do projeto.",
    ),
    (
        "email",
        "E-mail",
        "Linha 1: 'Assunto: …' (até 50 caracteres); saudação; 3 parágrafos curtos no máximo; uma chamada para ação; assinatura.",
    ),
    ("outro", "Texto", "Siga exatamente o que a pessoa pediu."),
];

/// Máximo de variações por pedido.
pub const MAX_VARIACOES: usize = 10;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Textos {
    pub tipo: String,
    /// Assunto curto (vira o título do bloco).
    pub titulo: String,
    /// As versões do texto (1 a 10).
    pub variacoes: Vec<String>,
}

/// Nome do tipo para a tela.
pub fn nome_do_tipo(tipo: &str) -> &'static str {
    TIPOS
        .iter()
        .find(|t| t.0 == tipo)
        .map(|t| t.1)
        .unwrap_or("Texto")
}

/// As regras de todos os tipos, para a descrição da ferramenta.
pub fn regras() -> String {
    TIPOS
        .iter()
        .map(|(id, nome, regra)| format!("- {id} ({nome}): {regra}"))
        .collect::<Vec<_>>()
        .join("\n")
}

fn limpar(s: &str, max: usize) -> String {
    s.trim().chars().take(max).collect()
}

/// Confere o pedido do chat. Tipo desconhecido vira "outro"; variações vazias saem.
pub fn validar_pedido(entrada: Option<&Value>) -> Result<Textos, String> {
    let mut entrada = crate::cerebro::desembrulhar(entrada).ok_or("o pedido veio quebrado")?;
    // Um texto só, sem lista: vira uma variação.
    if let Some(s) = entrada
        .get("variacoes")
        .and_then(|v| v.as_str())
        .map(str::to_string)
    {
        entrada["variacoes"] = serde_json::json!([s]);
    }
    let t: Textos = serde_json::from_value(entrada).map_err(|e| format!("pedido inválido: {e}"))?;
    let variacoes: Vec<String> = t
        .variacoes
        .iter()
        .map(|v| limpar(v, 6000))
        .filter(|v| !v.is_empty())
        .take(MAX_VARIACOES)
        .collect();
    if variacoes.is_empty() {
        return Err("veio sem texto".into());
    }
    let tipo = if TIPOS.iter().any(|x| x.0 == t.tipo) {
        t.tipo
    } else {
        "outro".into()
    };
    let titulo = limpar(&t.titulo, 80);
    Ok(Textos {
        titulo: if titulo.is_empty() {
            nome_do_tipo(&tipo).into()
        } else {
            titulo
        },
        tipo,
        variacoes,
    })
}

impl Textos {
    /// Título do bloco na tela: "Post do Instagram · Lançamento".
    pub fn titulo_do_bloco(&self) -> String {
        format!("{} · {}", nome_do_tipo(&self.tipo), self.titulo)
    }

    /// Conteúdo da nota: as variações numeradas, separadas por uma linha.
    pub fn texto_do_bloco(&self) -> String {
        if self.variacoes.len() == 1 {
            return self.variacoes[0].clone();
        }
        self.variacoes
            .iter()
            .enumerate()
            .map(|(i, v)| format!("{}. {v}", i + 1))
            .collect::<Vec<_>>()
            .join("\n\n———\n\n")
    }

    pub fn markdown(&self) -> String {
        format!(
            "## {}\n\n{}\n\n",
            self.titulo_do_bloco(),
            self.texto_do_bloco()
        )
    }

    /// Linha curta para o histórico da conversa.
    pub fn anotacao(&self) -> String {
        format!(
            "[escreveu {}: {} — {} versão(ões)]",
            nome_do_tipo(&self.tipo).to_lowercase(),
            self.titulo,
            self.variacoes.len()
        )
    }
}

/// Acrescenta os textos ao `textos.md` do projeto (guarda o histórico de tudo que foi escrito).
pub fn salvar(pasta_projeto: &Path, t: &Textos) -> std::io::Result<()> {
    use std::io::Write;
    std::fs::create_dir_all(pasta_projeto)?;
    let caminho = pasta_projeto.join("textos.md");
    let novo = !caminho.exists();
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(caminho)?;
    if novo {
        f.write_all("# Textos do projeto\n\n".as_bytes())?;
    }
    f.write_all(t.markdown().as_bytes())
}

#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::json;

    #[test]
    fn valida_limpa_e_corrige_o_tipo() {
        let t = validar_pedido(Some(&json!({
            "tipo": "inventado", "titulo": "  ",
            "variacoes": ["  ", "Primeiro", "Segundo"]
        })))
        .unwrap();
        assert_eq!(t.tipo, "outro");
        assert_eq!(t.titulo, "Texto");
        assert_eq!(t.variacoes, vec!["Primeiro", "Segundo"]);
        assert!(
            validar_pedido(Some(
                &json!({"tipo":"titulos","titulo":"x","variacoes":[" "]})
            ))
            .is_err()
        );
        assert!(validar_pedido(None).is_err());
    }

    /// Visto no PC com o qwen3.5:9b: a lista veio como texto com JSON dentro.
    #[test]
    fn aceita_lista_mandada_como_texto() {
        let t = validar_pedido(Some(&json!({
            "tipo": "post_instagram", "titulo": "Curso",
            "variacoes": "[\"🎨 Um\", \"Dois\"]"
        })))
        .unwrap();
        assert_eq!(t.variacoes, vec!["🎨 Um", "Dois"]);
        let so_um = validar_pedido(Some(
            &json!({"tipo":"email","titulo":"x","variacoes":"Olá, tudo bem?"}),
        ))
        .unwrap();
        assert_eq!(so_um.variacoes, vec!["Olá, tudo bem?"]);
    }

    #[test]
    fn limita_as_variacoes() {
        let v: Vec<String> = (0..20).map(|i| format!("t{i}")).collect();
        let t =
            validar_pedido(Some(&json!({"tipo":"titulos","titulo":"x","variacoes":v}))).unwrap();
        assert_eq!(t.variacoes.len(), MAX_VARIACOES);
    }

    #[test]
    fn bloco_e_arquivo() {
        let t = validar_pedido(Some(&json!({
            "tipo": "post_instagram", "titulo": "Lançamento",
            "variacoes": ["A", "B"]
        })))
        .unwrap();
        assert_eq!(t.titulo_do_bloco(), "Post do Instagram · Lançamento");
        assert_eq!(t.texto_do_bloco(), "1. A\n\n———\n\n2. B");
        assert!(t.anotacao().contains("2 versão"));
        let um = validar_pedido(Some(
            &json!({"tipo":"email","titulo":"x","variacoes":["Só um"]}),
        ))
        .unwrap();
        assert_eq!(um.texto_do_bloco(), "Só um");
        let dir = tempfile::tempdir().unwrap();
        salvar(dir.path(), &t).unwrap();
        salvar(dir.path(), &um).unwrap();
        let md = std::fs::read_to_string(dir.path().join("textos.md")).unwrap();
        assert!(md.starts_with("# Textos do projeto"));
        assert!(md.contains("## Post do Instagram · Lançamento") && md.contains("## E-mail · x"));
    }

    #[test]
    fn regras_cobrem_todos_os_tipos() {
        let r = regras();
        for (id, _, _) in TIPOS {
            assert!(r.contains(id));
        }
    }
}
