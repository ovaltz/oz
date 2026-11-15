//! OZ Vídeo: editor de vídeo do OZ Suite Studio (Windows).
#![cfg_attr(not(test), windows_subsystem = "windows")]

mod alcas;
mod analise;
mod app;
mod configuracoes;
mod cor;
mod lut;
mod cortes;
mod cortes_fluxo;
mod edicao;
mod encoder;
mod estilos_ia;
mod script_oz;
mod exportar;
mod formatos;
mod ia;
mod previa_gpu;
mod ondas;
mod packs;
mod presets_motion;
mod presets_texto;
mod projeto;
mod quadros;
mod propriedades_clipe;
mod icones;
mod layout;
mod midia;
mod modelo;
mod regua;
mod roda;
mod rosto;
mod som;
mod batidas;
mod batidas_salvas;
mod movimentos;
mod tema;
mod transcricao;
mod visor;

fn main() -> eframe::Result {
    let opcoes = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_title("oz vídeo").with_inner_size([1440.0, 900.0]).with_min_inner_size([1100.0, 680.0]).with_drag_and_drop(true),
        ..Default::default()
    };
    eframe::run_native("oz vídeo", opcoes, Box::new(|cc| Ok(Box::new(app::OzVideo::new(cc)))))
}
