//! Prévia pela placa de vídeo: o servidor de quadros do FilmCraft decodifica e monta o plano de
//! cada quadro em threads (à frente do cursor durante o play) e o compositor de GPU do FilmCraft
//! monta a imagem direto numa textura que a tela mostra, sem voltar para o processador.
//!
//! Qualquer erro de GPU desliga esta prévia e o visor volta para a montagem no processador.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use eframe::egui_wgpu::RenderState;
use filmcraft_engine::Session;
use filmcraft_project::ItemId;
use filmcraft_time::Tick;
use filmcraft_ui_egui::frames::{FrameKey, FrameServer, Target};

pub struct PreviaGpu {
    rs: RenderState,
    compositor: filmcraft_gpu::GpuCompositor,
    textura: Option<egui::TextureId>,
    ultima: Option<FrameKey>,
    tamanho: (u32, u32),
    quebrada: Arc<AtomicBool>,
    max_textura: u32,
    pub quadros: Arc<FrameServer>,
    /// Memória do cache de quadros prontos (escolhida em Configurações).
    orcamento: usize,
}

impl PreviaGpu {
    /// `None` quando não há placa de vídeo utilizável (o visor usa o processador).
    pub fn nova(rs: &RenderState, s: &Session, orcamento: usize) -> Option<Self> {
        let quebrada = Arc::new(AtomicBool::new(false));
        let flag = quebrada.clone();
        rs.device.on_uncaptured_error(Arc::new(move |e: eframe::wgpu::Error| {
            eprintln!("erro de GPU, a prévia volta para o processador: {e}");
            flag.store(true, Ordering::Relaxed);
        }));
        let compositor = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| filmcraft_gpu::GpuCompositor::new(&rs.device, &rs.queue))).ok()?;
        if quebrada.load(Ordering::Relaxed) {
            return None;
        }
        Some(Self {
            rs: rs.clone(),
            compositor,
            textura: None,
            ultima: None,
            tamanho: (0, 0),
            quebrada,
            max_textura: rs.device.limits().max_texture_dimension_2d,
            quadros: Self::servidor(s, orcamento),
            orcamento,
        })
    }

    fn servidor(s: &Session, orcamento: usize) -> Arc<FrameServer> {
        let f = FrameServer::new(s.media.clone(), s.services.clone(), s.previews.clone(), FrameServer::default_workers());
        f.set_cache_budget(orcamento);
        Arc::new(f)
    }

    /// Abrir/criar projeto troca a lista de mídias da sessão: o servidor de quadros acompanha.
    /// O antigo larga o cache antes de sair (as threads dele ficam paradas, sem memória).
    pub fn acompanhar(&mut self, s: &Session, ctx: &egui::Context) {
        if !Arc::ptr_eq(&self.quadros.pool, &s.media) || !Arc::ptr_eq(&self.quadros.previews, &s.previews) {
            self.quadros.stop_prefetch();
            self.quadros.retain_queue(|_| false);
            self.quadros.set_cache_budget(0);
            self.quadros = Self::servidor(s, self.orcamento);
            self.ultima = None;
        }
        self.quadros.set_context(ctx);
    }

    /// Muda a memória do cache de quadros (vale na hora).
    pub fn mudar_orcamento(&mut self, bytes: usize) {
        self.orcamento = bytes;
        self.quadros.set_cache_budget(bytes);
    }

    /// Número do quadro que está na tela agora.
    pub fn quadro_na_tela(&self) -> Option<i64> {
        self.ultima.map(|k| k.frame)
    }

    pub fn quebrada(&self) -> bool {
        self.quebrada.load(Ordering::Relaxed)
    }

    /// Pede o quadro de `t` (e, no play, os próximos) e devolve a textura mais recente pronta.
    pub fn quadro(&mut self, s: &Session, seq: ItemId, t: Tick, escala: f32, revisao: u64, tocando: bool) -> Option<(egui::TextureId, (u32, u32))> {
        if self.quebrada() {
            return None;
        }
        let q = s.project.sequence(seq)?;
        let taxa = q.settings.frame_rate;
        let chave = FrameKey { target: Target::SequencePlan(seq), frame: taxa.frame_at(t), size: (escala * 1000.0) as u32, revision: revisao, draft: false };
        let projeto = s.project.clone();
        if tocando {
            self.quadros.schedule_playback(chave, taxa, escala, &projeto, 1.0, false);
        } else {
            self.quadros.request(chave, taxa.tick_of(chave.frame), escala, &projeto, 0);
        }
        // o quadro pedido; se ainda não ficou pronto, o mais perto antes dele (sem piscar)
        let (k, plano) = match self.quadros.get_plan(&chave) {
            Some(p) => (chave, p),
            None => self.quadros.nearest_plan(chave, 30)?,
        };
        if self.ultima == Some(k)
            && let Some(id) = self.textura
        {
            return Some((id, self.tamanho));
        }
        if plano.plan.max_side() > self.max_textura as usize {
            return None;
        }
        let feito = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let (view, tamanho) = self.compositor.composite_prepared(&plano.plan, Some(&plano.prepared));
            (view.clone(), tamanho)
        }));
        let Ok((view, tamanho)) = feito else {
            self.quebrada.store(true, Ordering::Relaxed);
            return None;
        };
        let mut r = self.rs.renderer.write();
        let id = match self.textura {
            Some(id) => {
                r.update_egui_texture_from_wgpu_texture(&self.rs.device, &view, eframe::wgpu::FilterMode::Linear, id);
                id
            }
            None => r.register_native_texture(&self.rs.device, &view, eframe::wgpu::FilterMode::Linear),
        };
        self.textura = Some(id);
        self.ultima = Some(k);
        self.tamanho = tamanho;
        Some((id, tamanho))
    }
}
