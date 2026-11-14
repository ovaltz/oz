//! Nível rápido (sem abrir o motion): além do primeiro texto, os outros textos visíveis do motion
//! (ex.: Nome e Cargo da Fita) e a cor de cada forma, para um preset ser ajustado sem abrir o
//! editor. Cópias escondidas que servem de recorte não aparecem: acompanham sozinhas.

use super::*;

impl OzVideo {
    pub(super) fn controles_rapidos_extras(&mut self, ui: &mut Ui, c: &Clipe) {
        let Some(m) = &self.motion_rapido else { return };
        let (projeto, comp, primeiro) = (&m.projeto, m.comp, m.texto);
        let Some(k) = projeto.comp(comp) else { return };
        let textos: Vec<(usize, String, String)> = (0..k.layers.len())
            .filter(|i| Some(*i) != primeiro && k.layers[*i].switches.video)
            .filter_map(|i| oz_ponte::criar::ler_texto(projeto, comp, i).map(|t| (i, k.layers[i].name.clone(), t.texto)))
            .collect();
        let formas: Vec<(usize, String, [f32; 4])> = (0..k.layers.len())
            .filter(|i| k.layers[*i].switches.video)
            .filter_map(|i| oz_ponte::formas::ler_forma(projeto, comp, i).map(|f| (i, k.layers[i].name.clone(), f.cor)))
            .collect();
        let mut mudanca: Option<(usize, Option<String>, Option<[f32; 4]>, bool)> = None;
        if !textos.is_empty() {
            ui.add_space(14.0);
            rotulo(ui, "OUTROS TEXTOS");
            ui.add_space(6.0);
            for (i, nome, texto) in &textos {
                ui.label(egui::RichText::new(nome).size(11.5).color(TEXTO_FRACO));
                let mut t = texto.clone();
                let r = ui.add(egui::TextEdit::singleline(&mut t).desired_width(ui.available_width()));
                if r.gained_focus() {
                    self.gesto_texto = false;
                }
                if r.changed() {
                    let novo_passo = !self.gesto_texto;
                    self.gesto_texto = true;
                    mudanca = Some((*i, Some(t), None, novo_passo));
                }
                ui.add_space(4.0);
            }
        }
        if !formas.is_empty() {
            ui.add_space(14.0);
            rotulo(ui, "CORES DAS FORMAS");
            ui.add_space(6.0);
            for (i, nome, cor) in &formas {
                ui.horizontal(|ui| {
                    let mut c32 = egui::Rgba::from_rgba_unmultiplied(cor[0], cor[1], cor[2], cor[3]).into();
                    let r = egui::color_picker::color_edit_button_srgba(ui, &mut c32, egui::color_picker::Alpha::OnlyBlend);
                    ui.label(egui::RichText::new(nome).size(12.0).color(TEXTO_2));
                    if r.changed() {
                        let rgba = egui::Rgba::from(c32);
                        mudanca = Some((*i, None, Some([rgba.r(), rgba.g(), rgba.b(), rgba.a()]), r.drag_started() || !self.gesto_texto));
                        self.gesto_texto = true;
                    }
                });
            }
        }
        let Some((i, texto, cor, passo)) = mudanca else { return };
        let Some(m) = &self.motion_rapido else { return };
        let mut projeto = m.projeto.clone();
        let comp = m.comp;
        if let Some(novo) = texto
            && let Some(mut t) = oz_ponte::criar::ler_texto(&projeto, comp, i)
        {
            t.texto = novo;
            oz_ponte::criar::escrever_texto(&mut projeto, comp, i, &t);
        }
        if let Some(cor) = cor
            && let Some(mut f) = oz_ponte::formas::ler_forma(&projeto, comp, i)
        {
            f.cor = cor;
            oz_ponte::formas::escrever_forma(&mut projeto, comp, i, &f);
        }
        self.gravar_rapido(c, projeto, comp, None, passo);
    }
}
