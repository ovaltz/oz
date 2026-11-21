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
mod receitas_clipe;
mod guias_redes;
mod sons;
mod fontes_embutidas;
mod fila_export;
mod tema;
mod transcricao;
mod visor;

fn main() -> eframe::Result {
    fontes_embutidas::preparar();
    // `--fila`: o trabalhador da fila de exportação (sem janela), ver fila_export
    if std::env::args().any(|a| a == "--fila") {
        fila_export::executar_trabalhador();
        return Ok(());
    }
    // ficou trabalho na fila (o trabalhador foi fechado no meio): retoma
    fila_export::retomar();
    let opcoes = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_title("oz vídeo").with_inner_size([1440.0, 900.0]).with_min_inner_size([1100.0, 680.0]).with_drag_and_drop(true),
        ..Default::default()
    };
    eframe::run_native("oz vídeo", opcoes, Box::new(|cc| Ok(Box::new(app::OzVideo::new(cc)))))
}
