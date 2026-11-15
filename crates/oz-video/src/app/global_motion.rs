//! Aba "Global" do painel ao lado no motion: o que vale para o motion inteiro (camada de ajuste
//! com cor, LUT ou look por cima de tudo) e as configurações gerais. O que é de um elemento só
//! fica na timeline (Mesclagem, Pai, Recorte) e nas abas Aparência e Efeitos.

use super::*;
use oz_ponte::{camadas, efeitos};
use super::painel_motion::AbaDireita;

impl OzVideo {
    pub(super) fn painel_global_motion(&mut self, ui: &mut Ui) {
        rotulo(ui, "POR CIMA DE TUDO");
        ui.add_space(4.0);
        ui.label(egui::RichText::new("Cria uma camada de ajuste no topo: o efeito vale para todos os elementos embaixo.").small().color(TEXTO_FRACO));
        ui.add_space(8.0);
        let cat = efeitos::catalogo();
        let achar = |after: &str| cat.iter().find(|i| i.nome_after == after).map(|i| i.id.to_string());
        let opcoes: [(&str, &str, Option<String>); 5] = [
            ("Cor (Lumetri)", "Luz, cor, curvas e look para o motion inteiro", achar("Lumetri Color")),
            ("LUT (.cube)", "Aplica um arquivo de cor .cube no motion inteiro", achar("Apply Color LUT")),
            ("Brilho", "Brilho suave em tudo o que é claro", achar("Glow")),
            ("Granulado", "Grão de filme no motion inteiro", achar("Add Grain")),
            ("Camada de ajuste vazia", "Para montar a sua própria combinação de efeitos", None),
        ];
        let mut escolha: Option<Option<String>> = None;
        let largura = ui.available_width();
        for (nome, dica, id) in opcoes {
            let (r, resp) = ui.allocate_exact_size(vec2(largura, 32.0), Sense::click());
            ui.painter().rect(r, f32::from(RAIO), if resp.hovered() { SUPERFICIE_2 } else { SUPERFICIE }, Stroke::new(1.0, DIVISOR), StrokeKind::Inside);
            ui.painter().text(r.left_center() + vec2(12.0, 0.0), Align2::LEFT_CENTER, nome, egui::FontId::proportional(12.5), TEXTO);
            ui.painter().text(r.right_center() - vec2(12.0, 0.0), Align2::RIGHT_CENTER, "+", tema::forte(14.0), TEXTO_FRACO);
            if resp.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, nome));
            if resp.on_hover_text(dica).clicked() {
                escolha = Some(id);
            }
            ui.add_space(6.0);
        }
        if let Some(id) = escolha {
            let nome = id.as_deref().and_then(|i| cat.iter().find(|x| x.id == i)).map(|x| x.nome.to_string());
            self.editar_motion(true, move |p, c, _| {
                let Some(i) = camadas::adicionar_ajuste(p, c) else { return false };
                if let Some(n) = &nome {
                    oz_ponte::criar::renomear_camada(p, c, i, &format!("Ajuste · {n}"));
                }
                match &id {
                    Some(id) => efeitos::adicionar(p, c, i, id).is_some(),
                    None => true,
                }
            });
            // a nova camada fica no topo: escolhe ela e mostra os controles do efeito
            self.selecionar_camada(0, selecao_motion::ModoSel::Unico);
            self.pm.direita = AbaDireita::Efeitos;
        }
        ui.add_space(14.0);
        let r = ui.available_rect_before_wrap();
        ui.painter().hline(r.x_range(), r.top(), Stroke::new(1.0, DIVISOR));
        ui.add_space(14.0);
        self.painel_motion_inteiro(ui);
    }
}
