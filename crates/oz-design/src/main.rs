//! OZ Design: design do OZ Suite Studio (Windows).
#![cfg_attr(not(test), windows_subsystem = "windows")]

mod app;
mod arquivo;
mod documento;
mod efeitos;
mod exemplo;
mod layout;
mod preferencias;
mod visor;

/// Marca a reabertura com outro caminho gráfico (evita tentar para sempre).
const TENTATIVA: &str = "OZ_DESIGN_CAMINHO_GRAFICO";

fn abrir() -> eframe::Result {
    let opcoes = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_title("oz design").with_inner_size([1440.0, 900.0]).with_min_inner_size([1100.0, 680.0]).with_drag_and_drop(true),
        ..Default::default()
    };
    eframe::run_native("oz design", opcoes, Box::new(|cc| Ok(Box::new(app::OzDesign::new(cc)))))
}

fn main() -> eframe::Result {
    let resultado = abrir();
    // A placa de vídeo não iniciou pelo caminho padrão (no Windows, DirectX 12: driver antigo ou
    // com defeito): reabre o app pelo Vulkan e, se ainda falhar, pelo OpenGL, em vez de fechar.
    if let Err(eframe::Error::Wgpu(_)) = &resultado
        && std::env::var_os(TENTATIVA).is_none()
        && let Ok(exe) = std::env::current_exe()
    {
        for caminho in ["vulkan", "gl"] {
            let pronto = std::process::Command::new(&exe).args(std::env::args_os().skip(1)).env("WGPU_BACKEND", caminho).env(TENTATIVA, caminho).status();
            if pronto.is_ok_and(|s| s.success()) {
                return Ok(());
            }
        }
    }
    resultado
}
