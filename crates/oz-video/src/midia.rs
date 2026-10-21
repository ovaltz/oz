//! Pastas da aba Mídia: as "bins" do projeto do FilmCraft. Criar, renomear, apagar (os arquivos
//! de dentro voltam para fora; nada é apagado do projeto) e mover arquivos entre pastas. Tudo
//! entra no Ctrl+Z.

use filmcraft_engine::Session;
use filmcraft_project::{Bin, BinEntry, BinId, ItemId};
use serde_json::json;

/// Uma linha da árvore de mídia.
#[derive(Clone, Debug, PartialEq)]
pub enum No {
    Pasta { id: BinId, nome: String, filhos: Vec<No> },
    Item(ItemId),
}

/// A árvore a partir da raiz do projeto (pastas primeiro, por nome; depois os arquivos).
pub fn arvore(s: &Session) -> Vec<No> {
    fn de(b: &Bin) -> Vec<No> {
        let mut pastas: Vec<No> = Vec::new();
        let mut itens: Vec<No> = Vec::new();
        for c in &b.children {
            match c {
                BinEntry::Bin(x) => pastas.push(No::Pasta { id: x.id, nome: x.name.clone(), filhos: de(x) }),
                BinEntry::Item(i) => itens.push(No::Item(*i)),
            }
        }
        pastas.sort_by_key(|n| if let No::Pasta { nome, .. } = n { nome.to_lowercase() } else { String::new() });
        pastas.extend(itens);
        pastas
    }
    de(&s.project.root)
}

/// Todas as pastas (id, nome, profundidade) para o menu "Mover para".
pub fn pastas(s: &Session) -> Vec<(BinId, String, usize)> {
    fn de(b: &Bin, nivel: usize, out: &mut Vec<(BinId, String, usize)>) {
        for c in &b.children {
            if let BinEntry::Bin(x) = c {
                out.push((x.id, x.name.clone(), nivel));
                de(x, nivel + 1, out);
            }
        }
    }
    let mut v = Vec::new();
    de(&s.project.root, 0, &mut v);
    v
}

pub fn criar_pasta(s: &mut Session, nome: &str, dentro: Option<BinId>) -> Result<BinId, String> {
    let mut p = json!({ "name": nome });
    if let Some(d) = dentro {
        p["parent"] = json!(d.0);
    }
    let r = s.execute("file.newBin", p).map_err(|e| e.to_string())?;
    r["bin"].as_u64().map(BinId).ok_or_else(|| "o FilmCraft não devolveu a pasta".into())
}

/// Leva o arquivo para a pasta (`None` = fora das pastas).
pub fn mover(s: &mut Session, item: ItemId, pasta: Option<BinId>) -> Result<(), String> {
    s.execute("project.moveToBin", json!({ "items": [item.0], "bin": pasta.map(|b| b.0) })).map(|_| ()).map_err(|e| e.to_string())
}

pub fn renomear_pasta(s: &mut Session, id: BinId, nome: &str) -> Result<(), String> {
    let nome = nome.trim().to_string();
    if nome.is_empty() {
        return Ok(());
    }
    s.edit("Renomear pasta", |pr, _| {
        if let Some(b) = pr.root.find_bin_mut(id) {
            b.name = nome;
        }
        Ok(())
    })
    .map_err(|e| e.to_string())
}

/// Apaga a pasta; o que estava dentro (arquivos e pastas) vai para onde ela estava.
pub fn apagar_pasta(s: &mut Session, id: BinId) -> Result<(), String> {
    s.edit("Apagar pasta", |pr, _| {
        fn tirar(b: &mut Bin, id: BinId) -> bool {
            if let Some(k) = b.children.iter().position(|c| matches!(c, BinEntry::Bin(x) if x.id == id)) {
                let BinEntry::Bin(x) = b.children.remove(k) else { return false };
                for (n, filho) in x.children.into_iter().enumerate() {
                    b.children.insert(k + n, filho);
                }
                return true;
            }
            b.children.iter_mut().any(|c| if let BinEntry::Bin(x) = c { tirar(x, id) } else { false })
        }
        tirar(&mut pr.root, id);
        Ok(())
    })
    .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn itens(n: &[No]) -> Vec<ItemId> {
        n.iter().filter_map(|x| if let No::Item(i) = x { Some(*i) } else { None }).collect()
    }

    #[test]
    fn criar_mover_renomear_e_apagar_pasta() {
        let mut s = oz_motor::nova_sessao();
        s.execute("file.openDemoProject", json!({})).unwrap();
        fn todos(n: &[No], out: &mut Vec<ItemId>) {
            for x in n {
                match x {
                    No::Item(i) => out.push(*i),
                    No::Pasta { filhos, .. } => todos(filhos, out),
                }
            }
        }
        let mut lista = Vec::new();
        todos(&arvore(&s), &mut lista);
        let qualquer = *lista.first().expect("o exemplo tem mídia");
        let p = criar_pasta(&mut s, "Gameplay", None).unwrap();
        mover(&mut s, qualquer, Some(p)).unwrap();
        let a = arvore(&s);
        let No::Pasta { nome, filhos, .. } = a.iter().find(|n| matches!(n, No::Pasta { id, .. } if *id == p)).unwrap().clone() else { panic!() };
        assert_eq!(nome, "Gameplay");
        assert_eq!(itens(&filhos), vec![qualquer], "o arquivo foi para dentro");
        renomear_pasta(&mut s, p, "  Clipes  ").unwrap();
        assert!(pastas(&s).iter().any(|(id, n, _)| *id == p && n == "Clipes"));
        apagar_pasta(&mut s, p).unwrap();
        assert!(pastas(&s).iter().all(|(id, ..)| *id != p));
        assert!(itens(&arvore(&s)).contains(&qualquer), "o arquivo ficou onde a pasta estava (na raiz), não foi apagado");
        s.execute("edit.undo", json!({})).unwrap();
        assert!(pastas(&s).iter().any(|(id, ..)| *id == p), "Ctrl+Z traz a pasta de volta");
    }
}
