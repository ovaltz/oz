//! Pasta do projeto: toda mídia importada é copiada (em segundo plano) para
//! `<pasta do projeto>\<nome> mídia\Vídeos|Áudios|Imagens` e a timeline passa a usar a cópia.
//! Assim apagar o original (de Downloads, por exemplo) não quebra o projeto. É separada do
//! cache: limpar o cache não apaga a mídia.

use super::*;
use std::path::{Path, PathBuf};
use std::sync::mpsc;

/// Pasta da mídia de um projeto salvo em `caminho`.
pub(super) fn pasta_midia(caminho: &Path) -> PathBuf {
    let nome = caminho.file_stem().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| "projeto".into());
    caminho.with_file_name(format!("{nome} mídia"))
}

/// Pasta padrão dos projetos: Documentos\OZ Vídeo.
pub(super) fn raiz_padrao() -> Option<PathBuf> {
    std::env::var("USERPROFILE").ok().map(|u| PathBuf::from(u).join("Documents").join("OZ Vídeo"))
}

fn arquivo_raiz() -> Option<PathBuf> {
    if cfg!(test) {
        return None;
    }
    std::env::var("APPDATA").ok().map(|a| PathBuf::from(a).join("oz-video").join("pasta_projetos.txt"))
}

/// A pasta onde os projetos novos nascem (a última escolhida, ou a padrão).
pub(super) fn raiz_escolhida() -> Option<PathBuf> {
    arquivo_raiz().and_then(|a| std::fs::read_to_string(a).ok()).map(|t| PathBuf::from(t.trim())).filter(|p| !p.as_os_str().is_empty()).or_else(raiz_padrao)
}

pub(super) fn lembrar_raiz(p: &Path) {
    if let Some(a) = arquivo_raiz() {
        if let Some(d) = a.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let _ = std::fs::write(a, p.to_string_lossy().as_bytes());
    }
}

/// Onde um projeto novo nasce: <raiz>\<nome>\<nome>.ozvideo (nome livre).
pub(super) fn caminho_novo(nome: &str) -> Option<PathBuf> {
    caminho_novo_em(&raiz_escolhida()?, nome)
}

pub(super) fn caminho_novo_em(raiz: &Path, nome: &str) -> Option<PathBuf> {
    let limpo: String = nome.chars().map(|c| if r#"<>:"/\|?*"#.contains(c) { '-' } else { c }).collect();
    let limpo = if limpo.trim().is_empty() { "Meu vídeo".to_string() } else { limpo.trim().to_string() };
    let mut pasta = raiz.join(&limpo);
    let mut n = 2;
    while pasta.exists() {
        pasta = raiz.join(format!("{limpo} {n}"));
        n += 1;
    }
    let nome_final = pasta.file_name()?.to_string_lossy().to_string();
    Some(pasta.join(format!("{nome_final}.{}", projeto::EXTENSAO)))
}

fn subpasta(p: &Path) -> &'static str {
    match crate::encoder::tipo_de(p) {
        Some(crate::encoder::Tipo::Audio) => "Áudios",
        Some(crate::encoder::Tipo::Imagem) => "Imagens",
        _ => "Vídeos",
    }
}

/// Copia um arquivo para a pasta; se já houver um igual (mesmo nome e tamanho), usa ele.
fn copiar_para(origem: &Path, pasta: &Path) -> Result<PathBuf, String> {
    let dir = pasta.join(subpasta(origem));
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let nome = origem.file_name().ok_or("arquivo sem nome")?;
    let alvo = dir.join(nome);
    // mesmo arquivo = mesmo tamanho e mesma data de modificação (a cópia do Windows mantém a data)
    let meta = std::fs::metadata(origem).map_err(|e| e.to_string())?;
    let igual = |m: &std::fs::Metadata| m.len() == meta.len() && m.modified().ok() == meta.modified().ok();
    if std::fs::metadata(&alvo).is_ok_and(|m| igual(&m)) {
        return Ok(alvo);
    }
    let alvo = projeto::livre(&alvo);
    // copia para um temporário e renomeia no fim: nunca fica um arquivo pela metade com o nome certo
    let tmp = alvo.with_extension("copiando");
    std::fs::copy(origem, &tmp).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, &alvo).map_err(|e| e.to_string())?;
    Ok(alvo)
}

#[derive(Default)]
pub(super) struct Organizador {
    /// Cópias em andamento: (item, destino ou erro).
    chegando: Option<mpsc::Receiver<(filmcraft_project::ItemId, Result<PathBuf, String>)>>,
    pub faltam: usize,
}

impl OzVideo {
    #[cfg(test)]
    pub(super) fn salvar_em_teste(&mut self, p: &Path) -> bool {
        self.salvar_em(p)
    }

    /// Arquivos de mídia do projeto que estão fora da pasta dele (motions têm a pasta própria).
    fn midia_fora(&self, pasta: &Path) -> Vec<(filmcraft_project::ItemId, PathBuf)> {
        use filmcraft_project::{ItemKind, MediaRef};
        self.sessao
            .project
            .items
            .values()
            .filter_map(|i| match &i.kind {
                ItemKind::Media(m) => match &m.media {
                    MediaRef::File { path } if !path.to_ascii_lowercase().ends_with(".ozmotion") => Some((i.id, PathBuf::from(path))),
                    _ => None,
                },
                _ => None,
            })
            .filter(|(_, p)| !p.starts_with(pasta) && p.is_file())
            .collect()
    }

    /// Começa a copiar para a pasta do projeto a mídia que ainda está fora dela.
    pub(super) fn organizar_midia(&mut self) {
        let Some(caminho) = self.caminho.clone() else { return };
        if self.organizador.chegando.is_some() {
            return;
        }
        let pasta = pasta_midia(&caminho);
        let fora = self.midia_fora(&pasta);
        if fora.is_empty() {
            return;
        }
        self.organizador.faltam = fora.len();
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            for (item, origem) in fora {
                let _ = tx.send((item, copiar_para(&origem, &pasta)));
            }
        });
        self.organizador.chegando = Some(rx);
    }

    /// Cada cópia pronta: a timeline passa a usar a cópia (sem entrar no Ctrl+Z).
    pub(super) fn acompanhar_organizador(&mut self, ctx: &egui::Context) {
        let Some(rx) = &self.organizador.chegando else { return };
        let mut prontos = Vec::new();
        let mut acabou = false;
        loop {
            match rx.try_recv() {
                Ok(x) => prontos.push(x),
                Err(mpsc::TryRecvError::Empty) => break,
                Err(mpsc::TryRecvError::Disconnected) => {
                    acabou = true;
                    break;
                }
            }
        }
        for (item, r) in prontos {
            self.organizador.faltam = self.organizador.faltam.saturating_sub(1);
            match r {
                Ok(novo) => {
                    // trocar o arquivo pela cópia não é um passo do Ctrl+Z nem apaga o Ctrl+Y
                    let (desfazer, refazer) = (self.sessao.history.undo.clone(), self.sessao.history.redo.clone());
                    if self.sessao.execute("media.replaceFootage", json!({"item": item.0, "path": novo.to_string_lossy()})).is_ok() {
                        self.sessao.history.undo = desfazer;
                        self.sessao.history.redo = refazer;
                    }
                }
                Err(e) => self.aviso = Some(format!("Não consegui copiar um arquivo para a pasta do projeto: {e}")),
            }
        }
        if acabou {
            self.organizador.chegando = None;
            self.recarregar();
        } else {
            ctx.request_repaint_after(std::time::Duration::from_millis(150));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copia_para_a_subpasta_e_reaproveita_igual() {
        let dir = std::env::temp_dir().join(format!("oz-pasta-proj-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let orig = dir.join("som.wav");
        std::fs::write(&orig, b"abc").unwrap();
        let pasta = pasta_midia(&dir.join("Proj.ozvideo"));
        assert!(pasta.ends_with("Proj mídia"));
        let a = copiar_para(&orig, &pasta).unwrap();
        assert_eq!(a, pasta.join("Áudios").join("som.wav"));
        assert_eq!(copiar_para(&orig, &pasta).unwrap(), a, "mesmo arquivo: não duplica");
        std::fs::write(&orig, b"abcd").unwrap();
        assert_ne!(copiar_para(&orig, &pasta).unwrap(), a, "outro conteúdo com o mesmo nome: nome novo");
        assert!(caminho_novo("Meu: vídeo").unwrap().to_string_lossy().contains("Meu- vídeo"));
    }
}
