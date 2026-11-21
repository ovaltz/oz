//! Fontes livres que vêm com o OZ Vídeo (Roboto, Apache 2.0; TikTok Sans, OFL 1.1). Ficam dentro
//! do .exe; na abertura são gravadas em `%APPDATA%\oz-video\fontes` (com as licenças) e essa pasta
//! entra na busca de fontes do motor de texto (EFFECTCRAFT_FONT_DIRS), sem instalar no Windows.

const FONTES: [(&str, &[u8]); 6] = [
    ("Roboto-Regular.ttf", include_bytes!("../assets/fontes/Roboto-Regular.ttf")),
    ("Roboto-Bold.ttf", include_bytes!("../assets/fontes/Roboto-Bold.ttf")),
    ("Roboto-Black.ttf", include_bytes!("../assets/fontes/Roboto-Black.ttf")),
    ("TikTokSans.ttf", include_bytes!("../assets/fontes/TikTokSans.ttf")),
    ("LICENSE-Roboto.txt", include_bytes!("../assets/fontes/LICENSE-Roboto.txt")),
    ("OFL-TikTokSans.txt", include_bytes!("../assets/fontes/OFL-TikTokSans.txt")),
];

/// Grava as fontes (se faltarem ou mudaram) e põe a pasta na busca do motor. Chamar antes de
/// qualquer texto ser desenhado.
pub fn preparar() {
    let Some(pasta) = std::env::var_os("APPDATA").map(|a| std::path::PathBuf::from(a).join("oz-video").join("fontes")) else { return };
    if std::fs::create_dir_all(&pasta).is_err() {
        return;
    }
    for (nome, bytes) in FONTES {
        let arq = pasta.join(nome);
        if std::fs::metadata(&arq).map(|m| m.len() as usize).ok() != Some(bytes.len()) {
            let tmp = arq.with_extension("tmp");
            if std::fs::write(&tmp, bytes).is_ok() {
                let _ = std::fs::rename(&tmp, &arq);
            }
        }
    }
    let mut dirs: Vec<std::path::PathBuf> = std::env::var_os("EFFECTCRAFT_FONT_DIRS").map(|v| std::env::split_paths(&v).collect()).unwrap_or_default();
    if !dirs.contains(&pasta) {
        dirs.push(pasta);
        if let Ok(v) = std::env::join_paths(dirs) {
            // SAFETY: chamado no começo do main, antes de criar qualquer thread
            unsafe { std::env::set_var("EFFECTCRAFT_FONT_DIRS", v) };
        }
    }
}
