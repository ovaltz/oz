//! Copiar, recortar e colar (BUG-0011). No Windows o egui-winit não entrega Ctrl+C / Ctrl+X /
//! Ctrl+V como teclas: vira `Event::Copy`, `Event::Cut` e `Event::Paste(texto)`, e o colar só
//! chega se a área de transferência do sistema tiver texto. Por isso os pedidos são lidos dos
//! dois jeitos, e copiar também põe um texto (os nomes) na área de transferência.
//!
//! No motion aberto: camadas copiadas ficam numa área interna (`oz_ponte::camadas::Copia`) e
//! podem ser coladas no mesmo motion ou em outro.

use super::*;

/// (copiar, recortar, colar) pedidos neste quadro.
pub(super) fn pedidos(ctx: &egui::Context) -> (bool, bool, bool) {
    ctx.input(|i| {
        let mut r = (false, false, false);
        for e in &i.events {
            match e {
                egui::Event::Copy => r.0 = true,
                egui::Event::Cut => r.1 = true,
                egui::Event::Paste(_) => r.2 = true,
                egui::Event::Key { key, pressed: true, modifiers, .. } if modifiers.command => match key {
                    egui::Key::C => r.0 = true,
                    egui::Key::X => r.1 = true,
                    egui::Key::V => r.2 = true,
                    _ => {}
                },
                _ => {}
            }
        }
        r
    })
}

impl OzVideo {
    /// Põe um texto na área de transferência do sistema: sem ele o Windows não manda o Ctrl+V.
    pub(super) fn marcar_area_de_transferencia(&self, texto: String) {
        self.ctx_ultimo.copy_text(texto);
    }

    pub(super) fn copiar_motion(&mut self) -> bool {
        let sel = self.selecao();
        let Some(m) = &self.motion else { return false };
        let Some(c) = oz_ponte::camadas::copiar(m.fonte.projeto(), m.fonte.comp(), &sel) else { return false };
        let nomes: Vec<String> = c.camadas.iter().map(|l| l.name.clone()).collect();
        self.copia_motion = Some(c);
        self.marcar_area_de_transferencia(nomes.join("\n"));
        true
    }

    pub(super) fn recortar_motion(&mut self) {
        if self.copiar_motion() {
            self.apagar_selecao();
        }
    }

    /// Cola por cima de tudo e escolhe o que colou.
    pub(super) fn colar_motion(&mut self) {
        let Some(c) = self.copia_motion.clone() else { return };
        let mut coladas = Vec::new();
        self.editar_motion(true, |p, comp, _| {
            coladas = oz_ponte::camadas::colar(p, comp, &c);
            !coladas.is_empty()
        });
        if !coladas.is_empty() {
            self.sel_motion = coladas.clone();
            self.camada_sel = coladas.first().copied();
        }
    }

    pub(super) fn copiar_timeline(&mut self, todos: &[ClipId]) {
        let r = edicao::copiar(&mut self.sessao, todos);
        if r.is_ok() {
            let nomes: Vec<String> = todos.iter().filter_map(|id| self.clipe(*id).map(|c| c.nome.clone())).collect();
            self.marcar_area_de_transferencia(nomes.join("\n"));
        }
        self.depois_de_editar(r);
    }
}
