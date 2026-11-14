//! Qualidade da prévia, como no After: resolução (Cheia, Metade, Terço, Quarto, Automática) e o
//! modo Rascunho (sem desfoque de movimento e sem efeitos pesados). Tudo só no visor: a
//! exportação sai sempre na qualidade total.
//!
//! Aqui ficam o menu "PRÉVIA · …" do topo do visor, o botão compacto no transporte, o atalho
//! Ctrl+J e o aviso discreto "Prévia em 1/2" no canto da imagem.

use egui::{Align2, Color32, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, vec2};

use super::OzVideo;
use crate::configuracoes::Qualidade;
use crate::tema::{self, *};

/// Bit que separa no cache os quadros em rascunho dos completos.
const BIT_RASCUNHO: u64 = 1 << 62;

/// A revisão que vai na chave dos quadros da prévia: muda quando o rascunho liga/desliga, para o
/// cache não misturar quadros em rascunho com quadros completos.
pub(super) fn revisao_com_rascunho(revisao: u64, rascunho: bool) -> u64 {
    if rascunho { revisao ^ BIT_RASCUNHO } else { revisao }
}

/// Avisa os motions se o rascunho está ligado e devolve a revisão com o rascunho.
pub(super) fn revisao_e_rascunho(revisao: u64, rascunho: bool) -> u64 {
    oz_ponte::rascunho::definir_previa(rascunho);
    revisao_com_rascunho(revisao, rascunho)
}

/// Ícone de qualidade: uma grade 2×2 com tantos quadradinhos cheios quanto a resolução.
fn icone_qualidade(p: &egui::Painter, c: Pos2, cor: Color32, escala: f32) {
    let cheios = if escala >= 0.99 {
        4
    } else if escala >= 0.49 {
        2
    } else {
        1
    };
    let lado = 4.0;
    for k in 0..4 {
        let (x, y) = ((k % 2) as f32, (k / 2) as f32);
        let r = Rect::from_min_size(Pos2::new(c.x - lado - 0.5 + x * (lado + 1.0), c.y - lado - 0.5 + y * (lado + 1.0)), vec2(lado, lado));
        if k < cheios {
            p.rect_filled(r, 1.0, cor);
        } else {
            p.rect_stroke(r, 1.0, Stroke::new(1.0, cor.gamma_multiply(0.6)), StrokeKind::Inside);
        }
    }
}

impl OzVideo {
    /// Revisão da prévia já com o rascunho, e avisa os motions se o rascunho está ligado.
    pub(super) fn revisao_da_previa(&self) -> u64 {
        revisao_e_rascunho(self.sessao.revision.wrapping_add(self.revisao_motion << 32), self.config.rascunho)
    }

    /// Troca a qualidade (resolução) e guarda.
    pub(super) fn mudar_qualidade(&mut self, q: Qualidade) {
        if q == self.config.qualidade {
            return;
        }
        self.config.qualidade = q;
        self.salvar_qualidade();
    }

    pub(super) fn mudar_rascunho(&mut self, ligado: bool) {
        if ligado == self.config.rascunho {
            return;
        }
        self.config.rascunho = ligado;
        oz_ponte::rascunho::definir_previa(ligado);
        self.salvar_qualidade();
    }

    fn salvar_qualidade(&mut self) {
        self.visor_chave = None;
        if let Err(e) = self.config.salvar() {
            self.aviso = Some(format!("Não consegui salvar as configurações: {e}"));
        }
    }

    /// Ctrl+J: Cheia → Metade → 1/4.
    pub(super) fn alternar_qualidade_atalho(&mut self) {
        self.mudar_qualidade(self.config.qualidade.proxima_atalho());
    }

    /// Itens do menu de qualidade (usado no topo do visor e no botão do transporte).
    fn itens_qualidade(&mut self, ui: &mut Ui) {
        let mut escolhida = None;
        for q in Qualidade::TODAS {
            if ui.selectable_label(self.config.qualidade == q, q.nome()).on_hover_text(q.dica()).clicked() {
                escolhida = Some(q);
                ui.close();
            }
        }
        ui.separator();
        let mut r = self.config.rascunho;
        if ui.checkbox(&mut r, "Rascunho").on_hover_text("Prévia sem desfoque de movimento e sem efeitos pesados (desfoque de lente, partículas, brilho). A exportação sai completa.").changed() {
            self.mudar_rascunho(r);
        }
        ui.label(egui::RichText::new("Ctrl+J alterna Cheia · Metade · 1/4").size(10.5).color(ROTULO));
        if let Some(q) = escolhida {
            self.mudar_qualidade(q);
        }
    }

    /// "PRÉVIA · METADE" (e "· RASCUNHO") no topo do visor.
    pub(super) fn menu_qualidade_visor(&mut self, ui: &mut Ui) {
        let mut t = format!("PRÉVIA · {}", self.config.qualidade.nome().to_uppercase());
        if self.config.rascunho {
            t.push_str(" · RASCUNHO");
        }
        let cor = if self.config.qualidade == Qualidade::Cheia && !self.config.rascunho { ROTULO } else { TEXTO };
        ui.menu_button(egui::RichText::new(t).font(tema::mono(11.0)).color(cor), |ui| self.itens_qualidade(ui))
            .response
            .on_hover_text("Qualidade da prévia (não muda a exportação) · Ctrl+J");
    }

    /// Botão compacto no transporte, à direita da duração: ícone + "1/2". Clique abre o menu.
    pub(super) fn botao_qualidade_transporte(&mut self, ui: &mut Ui, r: Rect) {
        let tocando = self.tocando.is_some();
        let escala = self.config.qualidade.escala(tocando);
        let texto = match self.config.qualidade {
            Qualidade::Automatica => "AUTO".to_string(),
            q => q.nome().to_uppercase(),
        };
        let b = Rect::from_min_size(Pos2::new(r.center().x + 150.0, r.center().y - 11.0), vec2(if self.config.rascunho { 78.0 } else { 62.0 }, 22.0));
        if !r.intersects(b) {
            return;
        }
        let id = ui.id().with("qualidade-transporte");
        let resp = ui.interact(b, id, Sense::click());
        let fundo = if resp.hovered() { SELECIONADO } else { SUPERFICIE };
        ui.painter().rect(b, 11.0, fundo, Stroke::new(1.0, Color32::from_gray(0x22)), StrokeKind::Inside);
        let cor = if escala < 0.99 || self.config.rascunho { TEXTO } else { TEXTO_2 };
        icone_qualidade(ui.painter(), Pos2::new(b.left() + 14.0, b.center().y), cor, escala);
        let mut rotulo = texto;
        if self.config.rascunho {
            rotulo.push_str(" ✎");
        }
        ui.painter().text(Pos2::new(b.left() + 24.0, b.center().y), Align2::LEFT_CENTER, rotulo, tema::mono(10.0), cor);
        if resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, "Qualidade da prévia"));
        let resp = resp.on_hover_text("Qualidade da prévia (Ctrl+J) · não muda a exportação");
        egui::Popup::menu(&resp).show(|ui| self.itens_qualidade(ui));
    }

    /// Aviso discreto no canto da imagem quando a prévia não está na qualidade cheia.
    pub(super) fn aviso_qualidade_visor(&self, ui: &Ui, palco: Rect, imagem: Rect) {
        let mut t = match self.config.qualidade.aviso(self.tocando.is_some()) {
            Some(t) => t,
            None if self.config.rascunho => "Prévia".to_string(),
            None => return,
        };
        if self.config.rascunho {
            t.push_str(" · rascunho");
        }
        let p = ui.painter_at(palco);
        let fonte = tema::mono(10.0);
        let g = p.layout_no_wrap(t, fonte, Color32::from_white_alpha(200));
        let canto = Pos2::new(imagem.left().max(palco.left()) + 8.0, imagem.top().max(palco.top()) + 8.0);
        let caixa = Rect::from_min_size(canto, g.size() + vec2(12.0, 6.0));
        p.rect_filled(caixa, 5.0, Color32::from_black_alpha(140));
        p.galley(canto + vec2(6.0, 3.0), g, Color32::WHITE);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rascunho_muda_a_chave_do_cache() {
        assert_eq!(revisao_com_rascunho(42, false), 42);
        assert_ne!(revisao_com_rascunho(42, true), 42, "quadros em rascunho não se misturam com os completos");
        assert_eq!(revisao_com_rascunho(revisao_com_rascunho(42, true), true), 42);
    }
}
