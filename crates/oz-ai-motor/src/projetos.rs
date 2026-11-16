//! Os projetos da pessoa. Cada projeto é uma pasta em `Documentos\OZ AI Studio\Projetos`, com a
//! tela (`tela.json`), a memória (`projeto.md`), o histórico (`conversa.md`) e os `arquivos/`.

use serde::Serialize;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

pub const PADRAO: &str = "Novo projeto";

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Resumo {
    pub nome: String,
    /// Última mudança (segundos desde 1970), para ordenar e mostrar "há 2 h".
    pub modificado: u64,
    /// Primeira imagem do projeto, para a capa do cartão (caminho relativo ao projeto).
    pub capa: Option<String>,
    /// Quantos blocos há na tela.
    pub blocos: usize,
}

/// Nome de pasta válido no Windows a partir do que a pessoa digitou.
pub fn nome_seguro(nome: &str) -> String {
    if nome.trim().is_empty() {
        return PADRAO.into();
    }
    let n: String = crate::tela::nome_seguro(nome).chars().take(80).collect();
    let n = n.trim().trim_end_matches('.').to_string();
    if n.is_empty() { PADRAO.into() } else { n }
}

fn segundos(p: &Path) -> u64 {
    std::fs::metadata(p)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn resumir(pasta: &Path) -> Resumo {
    let nome = pasta
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let tela =
        crate::tela::ler(pasta).and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok());
    let blocos = tela
        .as_ref()
        .and_then(|t| t["blocos"].as_array())
        .map(Vec::len)
        .unwrap_or(0);
    let capa = tela
        .as_ref()
        .and_then(|t| t["blocos"].as_array())
        .and_then(|bs| {
            bs.iter().find_map(|b| {
                (b["data"]["tipo"] == "imagem")
                    .then(|| b["data"]["arquivo"].as_str().map(str::to_string))
                    .flatten()
            })
        });
    let modificado = ["tela.json", "projeto.md", "conversa.md"]
        .iter()
        .map(|a| segundos(&pasta.join(a)))
        .chain(std::iter::once(segundos(pasta)))
        .max()
        .unwrap_or(0);
    Resumo {
        nome,
        modificado,
        capa,
        blocos,
    }
}

/// Projetos existentes, do mais recente para o mais antigo.
pub fn listar(raiz: &Path) -> Vec<Resumo> {
    let mut lista: Vec<Resumo> = std::fs::read_dir(raiz)
        .map(|it| {
            it.filter_map(Result::ok)
                .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
                .map(|e| resumir(&e.path()))
                .collect()
        })
        .unwrap_or_default();
    lista.sort_by(|a, b| b.modificado.cmp(&a.modificado).then(a.nome.cmp(&b.nome)));
    lista
}

/// Cria um projeto novo (nome repetido ganha " 2", " 3"…). Devolve o nome final.
pub fn criar(raiz: &Path, nome: &str) -> std::io::Result<String> {
    let base = nome_seguro(nome);
    let mut nome = base.clone();
    let mut n = 2;
    while raiz.join(&nome).exists() {
        nome = format!("{base} {n}");
        n += 1;
    }
    let pasta = raiz.join(&nome);
    std::fs::create_dir_all(pasta.join("arquivos"))?;
    crate::memoria::ler_ou_criar(&pasta)?;
    Ok(nome)
}

/// Pasta de um projeto existente pelo nome (recusa nomes que saiam da pasta de projetos).
pub fn pasta(raiz: &Path, nome: &str) -> Option<PathBuf> {
    let p = raiz.join(nome);
    (nome_seguro(nome) == nome && p.is_dir()).then_some(p)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn cria_e_lista_projetos() {
        let dir = tempfile::tempdir().unwrap();
        let r = dir.path();
        assert!(listar(r).is_empty());
        assert_eq!(criar(r, "Curta: O Guardião").unwrap(), "Curta_ O Guardião");
        assert_eq!(criar(r, "Vinheta").unwrap(), "Vinheta");
        assert_eq!(criar(r, "Vinheta").unwrap(), "Vinheta 2");
        assert_eq!(criar(r, "   ").unwrap(), "Novo projeto");
        let nomes: Vec<String> = listar(r).into_iter().map(|p| p.nome).collect();
        assert_eq!(nomes.len(), 4);
        assert!(r.join("Vinheta/projeto.md").is_file());
        assert!(r.join("Vinheta/arquivos").is_dir());
    }

    #[test]
    fn resumo_tem_capa_e_blocos() {
        let dir = tempfile::tempdir().unwrap();
        let nome = criar(dir.path(), "Curta").unwrap();
        let p = dir.path().join(&nome);
        crate::tela::salvar(
            &p,
            r#"{"versao":1,"blocos":[{"id":"a","position":{"x":0,"y":0},"data":{"tipo":"nota","titulo":"n"}},{"id":"b","position":{"x":0,"y":0},"data":{"tipo":"imagem","titulo":"k","arquivo":"arquivos/k.png"}}],"ligacoes":[]}"#,
        )
        .unwrap();
        let r = &listar(dir.path())[0];
        assert_eq!((r.blocos, r.capa.as_deref()), (2, Some("arquivos/k.png")));
        assert!(r.modificado > 0);
    }

    #[test]
    fn pasta_so_aceita_projeto_existente_e_seguro() {
        let dir = tempfile::tempdir().unwrap();
        criar(dir.path(), "Curta").unwrap();
        assert!(pasta(dir.path(), "Curta").is_some());
        assert!(pasta(dir.path(), "Nada").is_none());
        assert!(pasta(dir.path(), "../fora").is_none());
    }
}
