//! Copiar a cor de um clipe e colar em outros (ou em todos os vídeos), num passo só do Ctrl+Z.

use super::*;
use std::sync::Mutex;

static COPIADA: Mutex<Option<crate::cor::Grade>> = Mutex::new(None);

impl OzVideo {
    pub(super) fn cor_copiada(&self) -> bool {
        COPIADA.lock().is_ok_and(|c| c.is_some())
    }

    pub(super) fn copiar_cor(&mut self, de: ClipId) {
        let g = crate::cor::ler(&self.sessao, de);
        if let Ok(mut c) = COPIADA.lock() {
            *c = Some(g);
        }
        self.aviso = None;
    }

    /// Cola a cor copiada nos clipes de vídeo da lista.
    pub(super) fn colar_cor(&mut self, em: &[ClipId]) {
        let Some(g) = COPIADA.lock().ok().and_then(|c| c.clone()) else {
            self.aviso = Some("Copie a cor de um clipe primeiro (botão direito → Copiar a cor).".into());
            return;
        };
        self.aplicar_grade(&g, em);
    }

    /// A cor deste clipe em todos os vídeos da timeline.
    pub(super) fn cor_em_todos(&mut self, de: ClipId) {
        let g = crate::cor::ler(&self.sessao, de);
        let todos: Vec<ClipId> = self.trilhas.iter().flat_map(|t| &t.clipes).filter(|c| c.tipo == Tipo::Video && c.id != de).map(|c| c.id).collect();
        self.aplicar_grade(&g, &todos);
    }

    fn aplicar_grade(&mut self, g: &crate::cor::Grade, em: &[ClipId]) {
        let videos: Vec<ClipId> = em.iter().copied().filter(|id| self.clipe(*id).is_some_and(|c| c.tipo == Tipo::Video)).collect();
        if videos.is_empty() {
            return;
        }
        let g = g.clone();
        let r = self
            .sessao
            .edit_group("Colar cor", |s| {
                for id in &videos {
                    crate::cor::escrever(s, *id, &g, true).map_err(filmcraft_engine::EngineError::Other)?;
                }
                Ok(())
            })
            .map_err(|e| e.to_string());
        self.depois_de_editar(r);
    }
}
