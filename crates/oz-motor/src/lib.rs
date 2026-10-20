//! Liga os motores do jeito que o OZ Vídeo usa.
//!
//! O FilmCraft só usa a placa de vídeo e os encoders do sistema se o app registrar isso
//! ao abrir; sem esse passo tudo roda no processador. Também é aqui que o abridor de
//! `.ozmotion` entra, para os motions virarem clipes.

use std::sync::Once;

use filmcraft_engine::Session;

pub use filmcraft_engine;

/// Registra uma vez por execução: decodificação e codificação pela placa de vídeo / Windows
/// (NVENC, Media Foundation) e a montagem das imagens na exportação pela placa (wgpu).
/// Devolve o que o sistema ofereceu, para mostrar ao usuário ou registrar em log.
pub fn ligar_hardware() -> filmcraft_platform::Availability {
    static GPU: Once = Once::new();
    GPU.call_once(|| {
        filmcraft_export::register_frame_renderer(|| filmcraft_gpu::ExportRenderer::new().map(|r| Box::new(MontagemPelaPlaca(r)) as Box<dyn filmcraft_export::FrameRenderer>));
    });
    filmcraft_platform::register()
}

/// Uma sessão do FilmCraft que já abre motions (`.ozmotion`).
pub fn nova_sessao() -> Session {
    let s = Session::default();
    s.media.register_opener(oz_ponte::abridor);
    s
}

/// O compositor da placa de vídeo do FilmCraft, ligado no gancho de exportação.
struct MontagemPelaPlaca(filmcraft_gpu::ExportRenderer);

impl filmcraft_export::FrameRenderer for MontagemPelaPlaca {
    fn render(
        &mut self,
        project: &filmcraft_project::Project,
        seq: filmcraft_project::ItemId,
        t: filmcraft_time::Tick,
        opts: filmcraft_render::RenderOptions,
        sources: &dyn filmcraft_render::SourceProvider,
    ) -> Option<filmcraft_render::Image> {
        self.0.render(project, seq, t, opts, sources)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn sessao_nova_abre_motion() {
        let s = super::nova_sessao();
        let p = effectcraft_engine::demo::demo_project();
        let comp = p.comps().next().map(|(id, _)| *id).unwrap();
        let bytes: std::sync::Arc<[u8]> = oz_ponte::escrever_arquivo(&p, comp).into_bytes().into();
        assert!(s.media.open_bytes("x.ozmotion", bytes).is_ok());
    }
}
