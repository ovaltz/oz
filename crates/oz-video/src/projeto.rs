//! Projeto do OZ Vídeo: criar, abrir e salvar.
//!
//! O arquivo `.ozvideo` é o projeto do FilmCraft (timeline, mídias, efeitos). Os motions são
//! arquivos `.ozmotion` à parte; ao salvar, os que estiverem fora da pasta do projeto são
//! copiados para a pasta "<nome> motions" ao lado dele, e a timeline passa a apontar para as
//! cópias. Assim, levar a pasta do projeto para outro lugar leva os motions junto.

use std::path::{Path, PathBuf};

use filmcraft_engine::Session;
use filmcraft_project::{ItemKind, MediaRef};
use serde_json::json;

pub const EXTENSAO: &str = "ozvideo";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Formato {
    Horizontal,
    Vertical,
    Quadrado,
    /// Largura × altura escolhidas pela pessoa (sempre pares, de 16 a 8192).
    Personalizado(u32, u32),
}

impl Formato {
    pub const TODOS: [Formato; 3] = [Formato::Horizontal, Formato::Vertical, Formato::Quadrado];

    /// Tamanho livre, ajustado ao que os codificadores aceitam (pares, de 16 a 8192).
    pub fn personalizado(largura: u32, altura: u32) -> Self {
        let ajusta = |v: u32| (v.clamp(16, 8192) / 2) * 2;
        Formato::Personalizado(ajusta(largura), ajusta(altura))
    }

    pub fn tamanho(self) -> (u32, u32) {
        match self {
            Formato::Horizontal => (1920, 1080),
            Formato::Vertical => (1080, 1920),
            Formato::Quadrado => (1080, 1080),
            Formato::Personalizado(w, h) => (w, h),
        }
    }

    #[allow(dead_code)]
    pub fn nome(self) -> &'static str {
        match self {
            Formato::Horizontal => "Horizontal 16:9",
            Formato::Vertical => "Vertical 9:16",
            Formato::Quadrado => "Quadrado 1:1",
            Formato::Personalizado(..) => "Personalizado",
        }
    }

    pub fn uso(self) -> &'static str {
        match self {
            Formato::Horizontal => "YouTube, vídeo longo",
            Formato::Vertical => "Shorts, Reels, TikTok",
            Formato::Quadrado => "Feed",
            Formato::Personalizado(..) => "Você escolhe",
        }
    }
}

fn exec(s: &mut Session, cmd: &str, p: serde_json::Value) -> Result<serde_json::Value, String> {
    s.execute(cmd, p).map_err(|e| e.to_string())
}

/// Projeto novo, vazio, com uma sequência no formato pedido (3 trilhas de vídeo e 3 de áudio).
pub fn novo(nome: &str, formato: Formato, fps: f64) -> Result<Session, String> {
    let mut s = oz_motor::nova_sessao();
    exec(&mut s, "file.newProject", json!({"name": nome}))?;
    oz_motor::religar_motions(&s);
    let (w, h) = formato.tamanho();
    exec(&mut s, "file.newSequence", json!({"name": nome, "width": w, "height": h, "fps": fps, "video": 3, "audio": 3}))?;
    Ok(s)
}

/// Muda o tamanho do quadro e os quadros por segundo da sequência ativa (um passo do Ctrl+Z).
/// `ajustar`: o conteúdo acompanha o novo quadro (posição e escala dos clipes na mesma proporção).
pub fn configurar(s: &mut Session, largura: u32, altura: u32, fps: f64, ajustar: bool) -> Result<(), String> {
    // codificadores de vídeo pedem lados pares
    let par = |v: u32| (v.clamp(16, 8192) / 2) * 2;
    exec(s, "sequence.settings", json!({"width": par(largura), "height": par(altura), "fps": fps, "scaleMotion": ajustar})).map(|_| ())
}

pub fn abrir(caminho: &Path) -> Result<Session, String> {
    let mut s = oz_motor::nova_sessao();
    exec(&mut s, "file.open", json!({"path": caminho.to_string_lossy()}))?;
    oz_motor::religar_motions(&s);
    if s.active_sequence().is_none() {
        // projeto sem sequência aberta: abre a primeira
        let primeira = s.project.items.values().find(|i| matches!(i.kind, ItemKind::Sequence(_))).map(|i| i.id);
        if let Some(id) = primeira {
            exec(&mut s, "sequence.open", json!({"item": id.0}))?;
        }
    }
    Ok(s)
}

/// Pasta onde ficam os motions de um projeto salvo em `caminho` (dentro da pasta do projeto).
pub fn pasta_motions(caminho: &Path) -> PathBuf {
    caminho.with_file_name("Motions")
}

/// Todo projeto mora numa pasta com o nome dele: `X.ozvideo` salvo fora de uma pasta `X` vai para
/// `<onde>\X\X.ozvideo` (com Mídia e Motions ao lado).
pub fn caminho_organizado(caminho: &Path) -> PathBuf {
    let caminho = caminho.with_extension(EXTENSAO);
    let nome = caminho.file_stem().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| "projeto".into());
    let pai = caminho.parent().map(Path::to_path_buf).unwrap_or_default();
    if pai.file_name().is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case(&nome)) {
        caminho
    } else {
        pai.join(&nome).join(format!("{nome}.{EXTENSAO}"))
    }
}

/// Salva o projeto (na pasta própria dele, ver [`caminho_organizado`]), levando os motions para
/// a pasta Motions. Devolve o caminho final.
pub fn salvar(s: &mut Session, caminho: &Path) -> Result<PathBuf, String> {
    let caminho = caminho_organizado(caminho);
    if let Some(d) = caminho.parent() {
        std::fs::create_dir_all(d).map_err(|e| format!("não consegui criar a pasta do projeto: {e}"))?;
    }
    guardar_motions(s, &pasta_motions(&caminho))?;
    exec(s, "file.save", json!({"path": caminho.to_string_lossy()}))?;
    Ok(caminho)
}

/// Copia para `pasta` os motions usados que estão fora dela e aponta a timeline para as cópias.
pub(crate) fn guardar_motions(s: &mut Session, pasta: &Path) -> Result<(), String> {
    let fora: Vec<(filmcraft_project::ItemId, PathBuf)> = s
        .project
        .items
        .values()
        .filter_map(|i| match &i.kind {
            ItemKind::Media(m) => match &m.media {
                MediaRef::File { path } if path.to_ascii_lowercase().ends_with(".ozmotion") => Some((i.id, PathBuf::from(path))),
                _ => None,
            },
            _ => None,
        })
        .filter(|(_, p)| p.parent() != Some(pasta))
        .collect();
    if fora.is_empty() {
        return Ok(());
    }
    std::fs::create_dir_all(pasta).map_err(|e| format!("não consegui criar a pasta dos motions: {e}"))?;
    for (item, origem) in fora {
        let nome = origem.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| "motion.ozmotion".into());
        let destino = livre(&pasta.join(nome));
        std::fs::copy(&origem, &destino).map_err(|e| format!("não consegui copiar o motion {}: {e}", origem.display()))?;
        exec(s, "media.replaceFootage", json!({"item": item.0, "path": destino.to_string_lossy()}))?;
    }
    Ok(())
}

/// Se o arquivo já existe, "nome 2.ext", "nome 3.ext"…
pub fn livre(p: &Path) -> PathBuf {
    if !p.exists() {
        return p.to_path_buf();
    }
    let (base, ext) = (p.file_stem().unwrap_or_default().to_string_lossy().to_string(), p.extension().unwrap_or_default().to_string_lossy().to_string());
    (2..).map(|n| p.with_file_name(format!("{base} {n}.{ext}"))).find(|c| !c.exists()).unwrap_or_else(|| p.to_path_buf())
}

/// Há mudanças na timeline ainda não salvas.
pub fn tem_mudancas(s: &Session) -> bool {
    s.revision != s.saved_revision
}

// ---------------------------------------------------------------------------------------------
// Recentes
// ---------------------------------------------------------------------------------------------

fn arquivo_recentes() -> Option<PathBuf> {
    // os testes nunca mexem na lista do usuário
    if cfg!(test) {
        return None;
    }
    std::env::var("APPDATA").ok().map(|a| PathBuf::from(a).join("oz-video").join("recentes.json"))
}

pub fn recentes() -> Vec<PathBuf> {
    let Some(a) = arquivo_recentes() else { return Vec::new() };
    let lista: Vec<String> = std::fs::read_to_string(a).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    lista.into_iter().map(PathBuf::from).filter(|p| p.exists()).collect()
}

pub fn lembrar(caminho: &Path) {
    let Some(a) = arquivo_recentes() else { return };
    let mut lista: Vec<String> = recentes().into_iter().map(|p| p.to_string_lossy().to_string()).collect();
    let novo = caminho.to_string_lossy().to_string();
    lista.retain(|p| !p.eq_ignore_ascii_case(&novo));
    lista.insert(0, novo);
    lista.truncate(8);
    if let Some(d) = a.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    let _ = std::fs::write(a, serde_json::to_string_pretty(&lista).unwrap_or_default());
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modelo::{self, Tipo};

    fn pasta_teste(nome: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("oz-video-projeto-{nome}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).unwrap();
        p
    }

    #[test]
    fn projeto_novo_tem_a_sequencia_no_formato() {
        for f in Formato::TODOS {
            let s = novo("Teste", f, 30.0).unwrap();
            let seq = s.active_sequence().expect("sequência aberta");
            assert_eq!((seq.settings.width, seq.settings.height), f.tamanho());
            assert_eq!(seq.video_tracks.len(), 3);
            assert!(!tem_mudancas(&s) || s.revision > 0);
        }
    }

    #[test]
    fn salvar_e_abrir_de_novo_mantem_a_timeline_e_leva_os_motions() {
        let pasta = pasta_teste("salvar");
        // projeto com vídeo + motion fora da pasta do projeto
        let mut s = oz_motor::nova_sessao();
        s.execute("file.openDemoProject", json!({})).unwrap();
        let p = effectcraft_engine::demo::demo_project();
        let comp = p.comps().next().map(|(id, _)| *id).unwrap();
        let fora = std::env::temp_dir().join(format!("oz-video-motion-solto-{}.ozmotion", std::process::id()));
        std::fs::write(&fora, oz_ponte::escrever_arquivo(&p, comp)).unwrap();
        s.execute("graphics.newFromFile", json!({"path": fora.to_string_lossy(), "time": 0})).unwrap();
        let antes = modelo::trilhas(&s.project, s.active_sequence().unwrap());

        let salvo = salvar(&mut s, &pasta.join("Meu vídeo")).unwrap();
        assert_eq!(salvo.extension().unwrap(), EXTENSAO);
        assert!(salvo.exists());
        assert!(!tem_mudancas(&s));
        assert_eq!(salvo, pasta.join("Meu vídeo").join("Meu vídeo.ozvideo"), "o projeto mora numa pasta com o nome dele");
        let copia = pasta.join("Meu vídeo").join("Motions").join(fora.file_name().unwrap());
        assert!(copia.exists(), "o motion foi copiado para a pasta do projeto");

        let s2 = abrir(&salvo).unwrap();
        let depois = modelo::trilhas(&s2.project, s2.active_sequence().unwrap());
        let n = |t: &[modelo::Trilha]| t.iter().map(|t| t.clipes.len()).sum::<usize>();
        assert_eq!(n(&depois), n(&antes), "mesmos clipes");
        let motion = depois.iter().flat_map(|t| &t.clipes).find(|c| c.tipo == Tipo::Motion).expect("o motion continua lá");
        assert_eq!(PathBuf::from(motion.arquivo_motion.as_ref().unwrap()), copia, "aponta para a cópia");
        // e continua aparecendo no quadro
        let offline = s2.try_render_program_with_offline_at(0.1, filmcraft_time::Tick(1)).unwrap().1;
        assert!(offline.is_empty(), "nada offline: {offline:?}");

        let _ = std::fs::remove_file(fora);
        let _ = std::fs::remove_dir_all(pasta);
    }

    #[test]
    fn salvar_de_novo_nao_duplica_os_motions() {
        let pasta = pasta_teste("resalvar");
        let mut s = novo("X", Formato::Horizontal, 30.0).unwrap();
        let p = effectcraft_engine::demo::demo_project();
        let comp = p.comps().next().map(|(id, _)| *id).unwrap();
        let fora = std::env::temp_dir().join(format!("oz-video-motion-resalvar-{}.ozmotion", std::process::id()));
        std::fs::write(&fora, oz_ponte::escrever_arquivo(&p, comp)).unwrap();
        s.execute("graphics.newFromFile", json!({"path": fora.to_string_lossy(), "time": 0})).unwrap();
        let caminho = salvar(&mut s, &pasta.join("a")).unwrap();
        salvar(&mut s, &caminho).unwrap();
        let n = std::fs::read_dir(pasta_motions(&caminho)).unwrap().count();
        assert_eq!(n, 1, "uma cópia só");
        let _ = std::fs::remove_file(fora);
        let _ = std::fs::remove_dir_all(pasta);
    }

    #[test]
    fn nome_livre_numera() {
        let pasta = pasta_teste("livre");
        std::fs::write(pasta.join("t.ozmotion"), b"x").unwrap();
        assert_eq!(livre(&pasta.join("t.ozmotion")), pasta.join("t 2.ozmotion"));
        let _ = std::fs::remove_dir_all(pasta);
    }
}

#[cfg(test)]
mod tests_personalizado {
    use super::*;

    #[test]
    fn personalizado_fica_par_e_dentro_do_limite_e_o_projeto_tem_esse_tamanho() {
        assert_eq!(Formato::personalizado(1081, 1351).tamanho(), (1080, 1350));
        assert_eq!(Formato::personalizado(3, 99_999).tamanho(), (16, 8192));
        let s = novo("Livre", Formato::personalizado(2560, 1080), 30.0).unwrap();
        let q = s.active_sequence().unwrap();
        assert_eq!((q.settings.width, q.settings.height), (2560, 1080));
    }
}

#[cfg(test)]
mod tests_configurar {
    use super::*;

    #[test]
    fn configurar_muda_tamanho_e_fps_e_ctrl_z_volta() {
        let mut s = novo("Teste", Formato::Horizontal, 24.0).unwrap();
        configurar(&mut s, 1080, 1921, 30.0, true).unwrap();
        let q = &s.active_sequence().unwrap().settings;
        assert_eq!((q.width, q.height), (1080, 1920), "lado ímpar vira par");
        assert_eq!(q.frame_rate.num as f64 / q.frame_rate.den as f64, 30.0);
        configurar(&mut s, 1920, 1080, 23.976, false).unwrap();
        let f = s.active_sequence().unwrap().settings.frame_rate;
        assert!((f.num as f64 / f.den as f64 - 23.976).abs() < 0.001, "23,976 vira 24000/1001: {f:?}");
        s.execute("edit.undo", json!({})).unwrap();
        let q = &s.active_sequence().unwrap().settings;
        assert_eq!((q.width, q.height), (1080, 1920), "Ctrl+Z volta o tamanho anterior");
    }
}
