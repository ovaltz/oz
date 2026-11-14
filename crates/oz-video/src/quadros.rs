//! Quadros prontos fora da tela: o servidor de quadros do FilmCraft decodifica e monta em threads
//! próprias (à frente do cursor no play) e guarda num cache com a memória escolhida em
//! Configurações. Visor (placa de vídeo ou processador) e miniaturas da timeline pedem daqui, e a
//! tela nunca espera um quadro ficar pronto: mostra o que já tem e redesenha quando chega.

use std::sync::Arc;

use filmcraft_engine::Session;
use filmcraft_project::ItemId;
use filmcraft_time::Tick;
use filmcraft_ui_egui::frames::{FrameKey, FrameServer, Rgba, Target};

/// Prioridade das miniaturas (trabalho de fundo, depois do visor).
const PRIORIDADE_MINIATURA: u32 = 50;

pub struct Quadros {
    pub servidor: Arc<FrameServer>,
    orcamento: usize,
}

impl Quadros {
    pub fn novo(s: &Session, orcamento: usize) -> Self {
        Self { servidor: servidor(s, orcamento), orcamento }
    }

    /// Abrir/criar projeto troca a lista de mídias da sessão: o servidor acompanha (o antigo larga
    /// o cache e a fila antes de sair). Devolve `true` quando trocou.
    pub fn acompanhar(&mut self, s: &Session, ctx: &egui::Context) -> bool {
        let trocou = !Arc::ptr_eq(&self.servidor.pool, &s.media) || !Arc::ptr_eq(&self.servidor.previews, &s.previews);
        if trocou {
            self.servidor.stop_prefetch();
            self.servidor.retain_queue(|_| false);
            self.servidor.set_cache_budget(0);
            self.servidor = servidor(s, self.orcamento);
        }
        self.servidor.set_context(ctx);
        trocou
    }

    /// Muda a memória do cache (vale na hora).
    pub fn mudar_orcamento(&mut self, bytes: usize) {
        self.orcamento = bytes;
        self.servidor.set_cache_budget(bytes);
    }

    /// Quadro da sequência montado no processador. Pede o de `t` (e, tocando, os próximos) e
    /// devolve o pronto mais perto antes dele, sem esperar.
    pub fn imagem(&self, s: &Session, seq: ItemId, t: Tick, escala: f32, revisao: u64, tocando: bool) -> Option<(FrameKey, Arc<Rgba>)> {
        let q = s.project.sequence(seq)?;
        let taxa = q.settings.frame_rate;
        let chave = FrameKey { target: Target::Sequence(seq), frame: taxa.frame_at(t), size: (escala * 1000.0) as u32, revision: revisao, draft: false };
        if tocando {
            self.servidor.schedule_playback(chave, taxa, escala, &s.project, 1.0, false);
        } else {
            self.servidor.request(chave, taxa.tick_of(chave.frame), escala, &s.project, 0);
        }
        if let Some(img) = self.servidor.get(&chave) {
            return Some((chave, img));
        }
        // o mais perto antes, da mesma versão do projeto (sem piscar no play e no arraste)
        let img = self.servidor.nearest(chave.target, chave.frame, chave.size, revisao, 30)?;
        Some((FrameKey { frame: -1, ..chave }, img))
    }

    /// Miniatura de um arquivo da Mídia no tempo `t` da própria mídia, com `largura` px. Montada
    /// nas threads do servidor de quadros (`None` enquanto não fica pronta; já fica pedida).
    pub fn miniatura_item(&self, s: &Session, item: ItemId, t: Tick, largura: f32) -> Option<Arc<Rgba>> {
        let w = s.project.item(item).and_then(|i| match &i.kind {
            filmcraft_project::ItemKind::Media(m) => m.info.video.as_ref().map(|v| v.width),
            _ => None,
        })?;
        let escala = (largura / w.max(1) as f32).clamp(0.02, 1.0);
        // a chave não precisa do quadro de verdade: um por arquivo
        let chave = FrameKey { target: Target::Item(item), frame: t.0 / 1000, size: (escala * 1000.0) as u32, revision: 0, draft: false };
        let img = self.servidor.get(&chave);
        if img.is_none() {
            self.servidor.request(chave, t, escala, &s.project, PRIORIDADE_MINIATURA);
        }
        img
    }

    /// Miniatura da sequência em `t` (`None` enquanto não fica pronta; já fica pedida).
    pub fn miniatura(&self, s: &Session, seq: ItemId, t: Tick, escala: f32, revisao: u64) -> Option<Arc<Rgba>> {
        let q = s.project.sequence(seq)?;
        let taxa = q.settings.frame_rate;
        let chave = FrameKey { target: Target::Sequence(seq), frame: taxa.frame_at(t), size: (escala * 1000.0) as u32, revision: revisao, draft: false };
        let img = self.servidor.get(&chave);
        if img.is_none() {
            self.servidor.request(chave, taxa.tick_of(chave.frame), escala, &s.project, PRIORIDADE_MINIATURA);
        }
        img
    }
}

fn servidor(s: &Session, orcamento: usize) -> Arc<FrameServer> {
    let f = FrameServer::new(s.media.clone(), s.services.clone(), s.previews.clone(), FrameServer::default_workers());
    f.set_cache_budget(orcamento);
    Arc::new(f)
}

/// Quadro pronto → imagem da tela.
pub fn para_tela(img: &Rgba) -> egui::ColorImage {
    egui::ColorImage::from_rgba_unmultiplied([img.w, img.h], &img.px)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// O quadro sai pelas threads do servidor, sem a tela renderizar nada.
    #[test]
    fn quadro_e_miniatura_chegam_sem_travar_quem_pede() {
        let mut s = oz_motor::nova_sessao();
        s.execute("file.openDemoProject", serde_json::json!({})).unwrap();
        let q = Quadros::novo(&s, 256 << 20);
        let seq = s.state.active_sequence.unwrap();
        let t = Tick(filmcraft_time::TICKS_PER_SECOND * 2);
        let inicio = std::time::Instant::now();
        let primeiro = q.imagem(&s, seq, t, 0.25, s.revision, false);
        assert!(inicio.elapsed().as_millis() < 50, "pedir não espera o render");
        assert!(primeiro.is_none(), "ainda não estava pronto");
        let mut pronto = None;
        while pronto.is_none() && inicio.elapsed().as_secs() < 20 {
            std::thread::sleep(std::time::Duration::from_millis(20));
            pronto = q.imagem(&s, seq, t, 0.25, s.revision, false);
        }
        let (k, img) = pronto.expect("o quadro ficou pronto");
        assert!(k.frame >= 0 && img.w == 480 && img.h == 270, "{}x{}", img.w, img.h);
        let mut mini = None;
        while mini.is_none() && inicio.elapsed().as_secs() < 20 {
            mini = q.miniatura(&s, seq, Tick::ZERO, 0.0625, s.revision);
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        assert_eq!(mini.map(|m| m.w), Some(120));
    }
}
