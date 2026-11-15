//! Miniatura do projeto nos recentes da tela inicial: ao salvar, o quadro do visor vira uma
//! imagem pequena em %APPDATA%\oz-video\miniaturas (RGBA cru, sem biblioteca de imagem).

use super::*;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

static PEDIDO: Mutex<Option<PathBuf>> = Mutex::new(None);
const LARGURA: usize = 320;

fn arquivo(projeto: &Path) -> Option<PathBuf> {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    projeto.to_string_lossy().to_lowercase().hash(&mut h);
    if cfg!(test) {
        return None;
    }
    let a = std::env::var("APPDATA").ok()?;
    Some(PathBuf::from(a).join("oz-video").join("miniaturas").join(format!("{:016x}.rgba", h.finish())))
}

/// Pede a miniatura (gravada no próximo quadro, quando há contexto).
pub(super) fn pedir(projeto: &Path) {
    if let Ok(mut p) = PEDIDO.lock() {
        *p = Some(projeto.to_path_buf());
    }
}

/// Com o projeto aberto e sem miniatura ainda: pede uma (uma vez por projeto nesta sessão).
pub(super) fn garantir(projeto: &Path) {
    static FEITOS: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());
    let Ok(mut f) = FEITOS.lock() else { return };
    if f.iter().any(|p| p == projeto) {
        return;
    }
    if arquivo(projeto).is_some_and(|a| !a.is_file()) {
        pedir(projeto);
    }
    f.push(projeto.to_path_buf());
}

/// Grava a miniatura pedida a partir da última imagem do visor.
pub(super) fn cuidar(ctx: &egui::Context) {
    let Some(projeto) = PEDIDO.lock().ok().and_then(|mut p| p.take()) else { return };
    let Some(img) = seletor_cor::imagem_atual(ctx) else { return };
    let (w, h) = img.tamanho();
    if w == 0 || h == 0 {
        return;
    }
    let nw = LARGURA.min(w);
    let nh = (h * nw / w).max(1);
    let mut bytes = Vec::with_capacity(8 + nw * nh * 4);
    bytes.extend_from_slice(&(nw as u32).to_le_bytes());
    bytes.extend_from_slice(&(nh as u32).to_le_bytes());
    for y in 0..nh {
        for x in 0..nw {
            let px = img.pixel(x * w / nw, y * h / nh).unwrap_or([0, 0, 0, 255]);
            bytes.extend_from_slice(&[px[0], px[1], px[2], 255]);
        }
    }
    if let Some(a) = arquivo(&projeto) {
        if let Some(d) = a.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let _ = std::fs::write(&a, bytes);
        ctx.data_mut(|d| d.remove::<Option<egui::TextureHandle>>(egui::Id::new(("mini-projeto", a))));
    }
}

/// A miniatura do projeto, se houver (carregada uma vez e guardada na memória do egui).
pub(super) fn textura(ctx: &egui::Context, projeto: &Path) -> Option<egui::TextureHandle> {
    let a = arquivo(projeto)?;
    let id = egui::Id::new(("mini-projeto", a.clone()));
    if let Some(t) = ctx.data(|d| d.get_temp::<Option<egui::TextureHandle>>(id)) {
        return t;
    }
    let t = std::fs::read(&a).ok().and_then(|b| {
        let w = u32::from_le_bytes(b.get(0..4)?.try_into().ok()?) as usize;
        let h = u32::from_le_bytes(b.get(4..8)?.try_into().ok()?) as usize;
        let px = b.get(8..8 + w * h * 4)?;
        let img = egui::ColorImage::from_rgba_unmultiplied([w, h], px);
        Some(ctx.load_texture(format!("mini-{}", a.display()), img, TextureOptions::LINEAR))
    });
    ctx.data_mut(|d| d.insert_temp(id, t.clone()));
    t
}
