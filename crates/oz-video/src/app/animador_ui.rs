//! Cartão "ANIMAR POR PARTE" no painel do texto: letra, palavra ou linha entram uma depois da
//! outra (animador de texto do After, montado por `oz_ponte::animador_texto`). As escolhas ficam
//! guardadas na memória da tela (por camada) até a pessoa aplicar.

use oz_ponte::animador_texto::{self as anim, Config, Efeito, Ordem, Unidade};

use super::*;

impl OzVideo {
    pub(super) fn painel_animar_por_parte(&mut self, ui: &mut Ui, i: usize) {
        let Some(m) = &self.motion else { return };
        let (projeto, comp) = (m.fonte.projeto(), m.fonte.comp());
        if oz_ponte::criar::ler_texto(projeto, comp, i).is_none() {
            return;
        }
        let ja_tem = anim::tem(projeto, comp, i);
        let id = egui::Id::new(("animar-por-parte", i));
        let mut cfg: Config = ui.data_mut(|d| d.get_temp(id)).unwrap_or_else(|| Config::novo(Unidade::Letra, Efeito::Subir));

        // fechado por padrão (o painel do texto já é alto); abre sozinho se a camada já tem
        let id_aberto = egui::Id::new(("animar-por-parte-aberto", i));
        let mut aberto: bool = ui.data_mut(|d| d.get_temp(id_aberto)).unwrap_or(ja_tem);
        ui.horizontal(|ui| {
            rotulo(ui, "ANIMAR POR PARTE");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let r = ui.add(egui::Button::new(if aberto { "Fechar" } else { "Abrir" }).small()).on_hover_text("Letras, palavras ou linhas entrando uma depois da outra");
                if r.clicked() {
                    aberto = !aberto;
                }
                if ja_tem {
                    ui.label(egui::RichText::new("aplicado").font(tema::mono(10.0)).color(ROTULO));
                }
            });
        });
        ui.data_mut(|d| d.insert_temp(id_aberto, aberto));
        if !aberto {
            return;
        }
        ui.add_space(6.0);
        let largura = ui.available_width();
        let mut mudou_base = false;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            let w = (largura - 8.0) / 3.0;
            for u in Unidade::TODAS {
                if ui.add_sized([w, 26.0], egui::Button::selectable(cfg.unidade == u, u.nome())).clicked() && cfg.unidade != u {
                    cfg.unidade = u;
                    mudou_base = true;
                }
            }
        });
        ui.add_space(4.0);
        egui::ComboBox::from_id_salt(("efeito-parte", i)).width(largura).selected_text(cfg.efeito.nome()).show_ui(ui, |ui| {
            for e in Efeito::TODOS {
                if ui.selectable_label(cfg.efeito == e, e.nome()).clicked() && cfg.efeito != e {
                    cfg.efeito = e;
                    mudou_base = true;
                }
            }
        });
        if mudou_base {
            let ordem = cfg.ordem;
            cfg = Config::novo(cfg.unidade, cfg.efeito);
            cfg.ordem = ordem;
        }
        ui.add_space(4.0);
        egui::ComboBox::from_id_salt(("ordem-parte", i)).width(largura).selected_text(cfg.ordem.nome()).show_ui(ui, |ui| {
            for o in Ordem::TODAS {
                ui.selectable_value(&mut cfg.ordem, o, o.nome());
            }
        });
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Atraso").size(11.5).color(ROTULO));
            ui.add(egui::DragValue::new(&mut cfg.atraso).range(0.0..=30.0).speed(0.1).suffix(" q"));
            ui.add_space(8.0);
            ui.label(egui::RichText::new("Cada parte").size(11.5).color(ROTULO));
            ui.add(egui::DragValue::new(&mut cfg.duracao).range(0.5..=60.0).speed(0.1).suffix(" q"));
        });
        ui.data_mut(|d| d.insert_temp(id, cfg));
        ui.add_space(6.0);
        let t = self.cursor;
        ui.horizontal(|ui| {
            let aplicar = ui.add(egui::Button::new("Aplicar no cursor")).on_hover_text("A primeira parte começa no cursor; aplicar de novo troca a animação.");
            if aplicar.clicked() {
                self.editar_motion(true, move |pj, co, mp| anim::aplicar(pj, co, i, effectcraft_time::Tick(mp.video_para_motion(t).0), &cfg).is_some());
            }
            if ja_tem && ui.add(egui::Button::new("Tirar")).clicked() {
                self.editar_motion(true, move |pj, co, _| anim::remover(pj, co, i));
            }
        });
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable;

    #[test]
    fn aplicar_por_parte_e_ctrl_z_volta() {
        let mut h = Harness::builder().with_size(egui::vec2(1920.0, 2600.0)).build_eframe(|cc| OzVideo::new(cc));
        h.run_steps(4);
        let motion = h.state().trilhas.iter().flat_map(|t| &t.clipes).find(|c| c.tipo == Tipo::Motion).expect("o exemplo tem um motion").clone();
        h.state_mut().cursor = Tick((motion.inicio.0 + motion.fim.0) / 2);
        h.state_mut().abrir_motion(motion.id);
        h.run_steps(3);
        let i = {
            let m = h.state().motion.as_ref().unwrap();
            (0..m.faixas.len()).find(|i| oz_ponte::criar::ler_texto(m.fonte.projeto(), m.fonte.comp(), *i).is_some()).expect("tem texto")
        };
        h.state_mut().selecionar_camada(i, selecao_motion::ModoSel::Unico);
        h.run_steps(3);
        let tem = |h: &Harness<'_, OzVideo>| {
            let m = h.state().motion.as_ref().unwrap();
            anim::tem(m.fonte.projeto(), m.fonte.comp(), i)
        };
        assert!(!tem(&h));
        h.get_by_label("Abrir").scroll_to_me();
        h.run_steps(2);
        h.get_by_label("Abrir").click();
        h.run_steps(3);
        h.get_by_label("Aplicar no cursor").click();
        h.run_steps(3);
        assert!(tem(&h), "o animador entrou");
        h.key_press_modifiers(egui::Modifiers::COMMAND, egui::Key::Z);
        h.run_steps(2);
        assert!(!tem(&h), "Ctrl+Z tirou");
    }
}
