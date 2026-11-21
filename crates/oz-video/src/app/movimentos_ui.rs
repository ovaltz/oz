//! Cartão MOVIMENTO no painel de clipes de vídeo e imagem: escolhe um movimento de câmera pronto,
//! a intensidade (0–200%) e, nos que seguem o ritmo, "Sincronizar com batidas". Aplicar grava
//! keyframes no clipe (um passo só no Ctrl+Z). O trabalho fica em `crate::movimentos`.

use super::*;
use crate::movimentos::{self, Movimento};

impl OzVideo {
    pub(super) fn painel_movimento(&mut self, ui: &mut Ui, c: &Clipe) {
        rotulo(ui, "MOVIMENTO");
        ui.add_space(8.0);
        let atual = self.ritmo.movimento;
        egui::ComboBox::from_id_salt(("movimento", c.id.0)).selected_text(atual.nome()).width(200.0).show_ui(ui, |ui| {
            for m in Movimento::TODOS {
                ui.selectable_value(&mut self.ritmo.movimento, m, m.nome()).on_hover_text(m.dica());
            }
        });
        ui.label(egui::RichText::new(self.ritmo.movimento.dica()).small().color(TEXTO_FRACO));
        ui.add_space(6.0);
        campo_caixa(ui, "Intensidade", 130.0, |ui| {
            ui.add(egui::DragValue::new(&mut self.ritmo.intensidade).speed(1.0).range(0.0..=200.0).fixed_decimals(0).suffix("%"));
        });
        let batidas = self.batidas_na_timeline();
        if self.ritmo.movimento.segue_batida() {
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                chave(ui, &mut self.ritmo.sincronizar).on_hover_text("Usa as batidas da música (cartão BATIDA no clipe de música)");
                ui.label(egui::RichText::new("Sincronizar com batidas").size(12.5));
            });
            if self.ritmo.sincronizar && batidas.is_empty() {
                ui.label(egui::RichText::new("Ache as batidas no clipe de música primeiro.").small().color(TEXTO_FRACO));
            }
        }
        ui.add_space(8.0);
        let tem = movimentos::tem_movimento(&self.sessao, c.id);
        ui.horizontal(|ui| {
            if ui.button("Aplicar").on_hover_text("Grava o movimento no clipe; troca a animação de posição, escala e rotação").clicked() {
                let sinc = self.ritmo.movimento.segue_batida() && self.ritmo.sincronizar && !batidas.is_empty();
                let rel = sinc.then(|| batidas.iter().filter(|t| t.0 >= c.inicio.0 && t.0 < c.fim.0).map(|t| (t.0 - c.inicio.0) as f64 / filmcraft_time::TICKS_PER_SECOND as f64).collect::<Vec<f64>>());
                let r = movimentos::aplicar(&mut self.sessao, c.id, self.ritmo.movimento, self.ritmo.intensidade / 100.0, rel);
                self.depois_de_editar(r);
            }
            if ui.add_enabled(tem, egui::Button::new("Tirar")).on_hover_text("Tira a animação de posição, escala e rotação").clicked() {
                let r = movimentos::tirar(&mut self.sessao, c.id);
                self.depois_de_editar(r);
            }
        });
    }
}

impl OzVideo {
    /// Cartão PRONTOS: receitas de um clique (stop motion, bordas, P&B, vozes…), ver
    /// `crate::receitas_clipe`. Cada uma liga/desliga com um clique.
    pub(super) fn painel_receitas(&mut self, ui: &mut Ui, c: &Clipe, lista: &[crate::receitas_clipe::Receita]) {
        use crate::receitas_clipe as rc;
        rotulo(ui, "PRONTOS");
        ui.add_space(8.0);
        for r in lista {
            let ligada = rc::tem(&self.sessao, c.id, *r);
            ui.horizontal(|ui| {
                let mut v = ligada;
                if chave(ui, &mut v).on_hover_text(r.dica()).changed() {
                    let res = if v { rc::aplicar(&mut self.sessao, c.id, *r) } else { rc::tirar(&mut self.sessao, c.id, *r) };
                    self.depois_de_editar(res);
                }
                ui.label(egui::RichText::new(r.nome()).size(12.5)).on_hover_text(r.dica());
            });
            ui.add_space(2.0);
        }
    }
}
