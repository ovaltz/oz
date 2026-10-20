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

/// Abrir ou criar projeto no FilmCraft troca a lista de mídias inteira (e o abridor de motion
/// some com ela). Chamar depois de `file.open`, `file.newProject` e parecidos.
pub fn religar_motions(s: &Session) {
    s.media.register_opener(oz_ponte::abridor);
}

/// O que precisa para calcular a onda do som da sequência ativa fora da tela (numa thread
/// separada): uma cópia do projeto e o acesso às mídias.
pub struct CalculoOnda {
    projeto: std::sync::Arc<filmcraft_project::Project>,
    seq: filmcraft_project::ItemId,
    provedor: filmcraft_engine::media_pool::PoolProvider,
    pontos_por_seg: u32,
}

impl CalculoOnda {
    /// `None` quando não há sequência aberta.
    pub fn da_sessao(s: &Session, pontos_por_seg: u32) -> Option<Self> {
        let seq = s.state.active_sequence?;
        s.project.sequence(seq)?;
        Some(Self { projeto: s.project.clone(), seq, provedor: s.media.provider(s.project.clone(), s.services.clone()), pontos_por_seg: pontos_por_seg.max(1) })
    }

    /// O som já mixado da sequência inteira (todas as trilhas, volumes e efeitos), resumido em
    /// um valor de 0 a 1 por ponto: o pico de cada pedacinho, para desenhar a onda.
    pub fn calcular(self) -> Vec<f32> {
        let Some(seq) = self.projeto.sequence(self.seq) else { return Vec::new() };
        let sr = seq.settings.sample_rate.max(1) as i64;
        let fim = seq.video_tracks.iter().chain(&seq.audio_tracks).flat_map(|t| &t.items).map(|c| c.start.0 + c.duration.0).max().unwrap_or(0);
        let total_amostras = (fim as i128 * sr as i128 / filmcraft_time::TICKS_PER_SECOND as i128) as i64;
        let balde = (sr / i64::from(self.pontos_por_seg)).max(1) as usize;
        let mut pontos = Vec::new();
        let mut inicio = 0i64;
        while inicio < total_amostras {
            let n = (sr as usize).min((total_amostras - inicio) as usize);
            let buf = filmcraft_render::audio::mix_sequence(&self.projeto, seq, inicio, n, &self.provedor);
            for i in (0..n).step_by(balde) {
                let pico = buf.channels.iter().flat_map(|c| c.get(i..(i + balde).min(c.len())).unwrap_or(&[]).iter()).fold(0f32, |m, v| m.max(v.abs()));
                pontos.push(pico.min(1.0));
            }
            inicio += n as i64;
        }
        pontos
    }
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
    fn onda_do_som_da_demo_tem_um_ponto_por_pedaco_e_tem_som() {
        let mut s = super::nova_sessao();
        s.execute("file.openDemoProject", serde_json::json!({})).unwrap();
        let calc = super::CalculoOnda::da_sessao(&s, 20).expect("sequência aberta");
        // roda numa thread separada, como no app
        let onda = std::thread::spawn(move || calc.calcular()).join().unwrap();
        let seq = s.active_sequence().unwrap();
        let fim = seq.video_tracks.iter().chain(&seq.audio_tracks).flat_map(|t| &t.items).map(|c| c.start.0 + c.duration.0).max().unwrap();
        let esperado = (fim as f64 / filmcraft_time::TICKS_PER_SECOND as f64 * 20.0).ceil() as usize;
        assert!(onda.len().abs_diff(esperado) <= 20, "{} pontos, esperado ~{esperado}", onda.len());
        assert!(onda.iter().all(|v| (0.0..=1.0).contains(v)));
        assert!(onda.iter().cloned().fold(0.0, f32::max) > 0.01, "a demo tem trilha sonora");
    }

    #[test]
    fn sessao_nova_abre_motion() {
        let s = super::nova_sessao();
        let p = effectcraft_engine::demo::demo_project();
        let comp = p.comps().next().map(|(id, _)| *id).unwrap();
        let bytes: std::sync::Arc<[u8]> = oz_ponte::escrever_arquivo(&p, comp).into_bytes().into();
        assert!(s.media.open_bytes("x.ozmotion", bytes).is_ok());
    }
}
