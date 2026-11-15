//! Linha de ações no topo do painel COR: Automático, Copiar, Colar e Em todos os vídeos.

use super::*;

fn id_pendente() -> egui::Id {
    egui::Id::new("cor-auto-pendente")
}

impl OzVideo {
    pub(super) fn acoes_de_cor(&mut self, ui: &mut Ui, c: &Clipe) {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
            if ui.button("Automático").on_hover_text("Mede o quadro e acerta luz, contraste e balanço de branco").clicked() {
                // o quadro medido precisa ser deste clipe: leva o cursor para dentro dele
                if self.cursor < c.inicio || self.cursor >= c.fim {
                    self.cursor = Tick((c.inicio.0 + c.fim.0) / 2);
                }
                ui.data_mut(|d| d.insert_temp(id_pendente(), (c.id, 0u32)));
            }
            if ui.button("Copiar cor").on_hover_text("Guarda a cor deste clipe para colar em outros").clicked() {
                self.copiar_cor(c.id);
            }
            if ui.add_enabled(self.cor_copiada(), egui::Button::new("Colar cor")).on_hover_text("Põe a cor copiada neste clipe (ou nos escolhidos)").clicked() {
                let alvo = if self.esta_selecionado(c.id) { self.escolhidos() } else { vec![c.id] };
                self.colar_cor(&alvo);
            }
            if ui.button("Em todos os vídeos").on_hover_text("Usa a cor deste clipe em todos os vídeos da timeline").clicked() {
                self.cor_em_todos(c.id);
            }
        });
        // o automático espera alguns quadros para o visor mostrar o clipe e então mede
        if let Some((id, n)) = ui.data(|d| d.get_temp::<(ClipId, u32)>(id_pendente())) {
            if id != c.id {
                ui.data_mut(|d| d.remove::<(ClipId, u32)>(id_pendente()));
            } else if n < 8 {
                ui.data_mut(|d| d.insert_temp(id_pendente(), (id, n + 1)));
                ui.ctx().request_repaint();
            } else {
                ui.data_mut(|d| d.remove::<(ClipId, u32)>(id_pendente()));
                if let Some(img) = seletor_cor::imagem_atual(ui.ctx()) {
                    let (w, h) = img.tamanho();
                    let passo = ((w * h) / 20_000).max(1);
                    let px: Vec<[u8; 3]> = (0..w * h).step_by(passo).filter_map(|k| img.pixel(k % w, k / w)).map(|p| [p[0], p[1], p[2]]).collect();
                    let d = crate::cor::ajuste_automatico(&px);
                    let mut g = crate::cor::ler(&self.sessao, c.id);
                    for (k, (_, _, min, max, _, _)) in crate::cor::BASICO.iter().enumerate() {
                        g.basico[k] = (g.basico[k] + d[k]).clamp(*min, *max);
                    }
                    let r = crate::cor::escrever(&mut self.sessao, c.id, &g, true);
                    self.depois_de_editar(r);
                }
            }
        }
        ui.add_space(8.0);
    }
}
