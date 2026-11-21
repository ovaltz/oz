//! Painel da direita do modo normal em abas (protótipo v3, estilo CapCut): abas em cima
//! (Vídeo, Áudio, Velocidade, Animação, Cor), sub-abas logo abaixo e blocos separados.

use super::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Aba {
    Motion,
    Video,
    Audio,
    Velocidade,
    Animacao,
    Cor,
}

impl Aba {
    fn nome(self) -> &'static str {
        match self {
            Aba::Motion => "Motion",
            Aba::Video => "Vídeo",
            Aba::Audio => "Áudio",
            Aba::Velocidade => "Velocidade",
            Aba::Animacao => "Animação",
            Aba::Cor => "Cor",
        }
    }
}

/// Abas que fazem sentido para o tipo de clipe.
fn abas_do(tipo: Tipo) -> Vec<Aba> {
    match tipo {
        Tipo::Audio => vec![Aba::Audio, Aba::Velocidade],
        Tipo::Video => vec![Aba::Video, Aba::Velocidade, Aba::Animacao, Aba::Cor],
        Tipo::Motion => vec![Aba::Motion, Aba::Video],
    }
}

/// Linha de abas com sublinhado na escolhida. Devolve a nova escolha.
fn linha_de_abas(ui: &mut Ui, abas: &[Aba], atual: Aba) -> Aba {
    let mut nova = atual;
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 34.0), Sense::hover());
    let mut x = r.left();
    for a in abas {
        let g = ui.painter().layout_no_wrap(a.nome().to_string(), tema::forte(13.0), TEXTO);
        let br = Rect::from_min_size(Pos2::new(x, r.top()), vec2(g.size().x + 18.0, r.height()));
        let resp = ui.interact(br, ui.id().with(("aba-insp", a.nome())), Sense::click());
        let ativa = *a == atual;
        let cor = if ativa { TEXTO } else if resp.hovered() { TEXTO_2 } else { TEXTO_FRACO };
        ui.painter().text(Pos2::new(br.left() + 9.0, br.center().y - 2.0), Align2::LEFT_CENTER, a.nome(), tema::forte(13.0), cor);
        if ativa {
            ui.painter().hline((br.left() + 9.0)..=(br.right() - 9.0), r.bottom() - 2.0, Stroke::new(2.0, TEXTO));
        }
        resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, ativa, a.nome()));
        if resp.clicked() {
            nova = *a;
        }
        if resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        x = br.right() + 2.0;
    }
    ui.painter().hline(r.x_range(), r.bottom(), Stroke::new(1.0, DIVISOR));
    nova
}

impl OzVideo {
    /// Conteúdo do clipe escolhido em abas. Devolve `true` se o motion foi aberto (o painel muda).
    pub(super) fn inspetor_em_abas(&mut self, ui: &mut Ui, c: &Clipe) -> bool {
        let musica = self.cor_do_clipe(c) == COR_MUSICA;
        let abas = abas_do(c.tipo);
        let id = egui::Id::new("aba-inspetor");
        let guardada: Aba = ui.data(|d| d.get_temp(id)).unwrap_or(abas[0]);
        let atual = if abas.contains(&guardada) { guardada } else { abas[0] };
        let nova = linha_de_abas(ui, &abas, atual);
        ui.data_mut(|d| d.insert_temp(id, nova));
        ui.add_space(12.0);
        match nova {
            Aba::Motion => {
                let usos = edicao::usos_do_item(&self.sessao, c.item);
                if usos > 1 {
                    ui.label(egui::RichText::new(format!("USADO {usos}× · ATUALIZA JUNTO")).font(tema::mono(10.5)).color(ROTULO)).on_hover_text("O mesmo motion em vários lugares: mudar um muda todos");
                    ui.add_space(8.0);
                }
                let mut nivel = 0;
                if segmentado(ui, &mut nivel, &[(0, "Nível rápido"), (1, "Nível motion")]) && nivel == 1 {
                    self.abrir_motion(c.id);
                    return true;
                }
                ui.add_space(12.0);
                cartao(ui, |ui| self.nivel_rapido(ui, c));
                ui.add_space(14.0);
                if botao_abrir_motion(ui).on_hover_text("Editor completo: camadas, keyframes e curvas (ou dois cliques no clipe)").clicked() {
                    self.abrir_motion(c.id);
                    return true;
                }
                ui.add_space(10.0);
                ui.horizontal_wrapped(|ui| {
                    if ui.button("Pacote para o After").on_hover_text("Script .jsx que recria este motion no After Effects, mais um relatório").clicked() {
                        self.pacote_after(c);
                    }
                    if let Some(arq) = c.arquivo_motion.clone()
                        && ui.button("Salvar como preset").on_hover_text("Guarda este motion num pack, para usar em outros projetos").clicked()
                    {
                        self.abrir_salvar_preset(arq, c.nome.trim_end_matches(".ozmotion").to_string());
                    }
                });
            }
            Aba::Video => {
                cartao(ui, |ui| self.painel_transformacao_clipe(ui, c));
                if c.tipo == Tipo::Video {
                    ui.add_space(10.0);
                    cartao(ui, |ui| self.painel_recorte(ui, c));
                }
                ui.add_space(10.0);
                cartao(ui, |ui| self.painel_transicao(ui, c));
                if c.tipo == Tipo::Video {
                    ui.add_space(10.0);
                    cartao(ui, |ui| self.painel_receitas(ui, c, &crate::receitas_clipe::Receita::VIDEO));
                }
            }
            Aba::Audio => {
                let sub_id = egui::Id::new("sub-aba-audio");
                let mut sub: u8 = ui.data(|d| d.get_temp(sub_id)).unwrap_or(0);
                let mut opcoes = vec![(0u8, "Básico")];
                if !musica {
                    opcoes.push((1, "Voz"));
                } else {
                    opcoes.push((2, "Música"));
                }
                if !opcoes.iter().any(|(v, _)| *v == sub) {
                    sub = 0;
                }
                segmentado_largo(ui, &mut sub, &opcoes);
                ui.data_mut(|d| d.insert_temp(sub_id, sub));
                ui.add_space(12.0);
                match sub {
                    1 => {
                        cartao(ui, |ui| self.painel_voz(ui, c));
                        ui.add_space(10.0);
                        cartao(ui, |ui| self.painel_receitas(ui, c, &crate::receitas_clipe::Receita::AUDIO));
                    }
                    2 => {
                        cartao(ui, |ui| self.painel_musica(ui, c));
                        ui.add_space(10.0);
                        cartao(ui, |ui| self.painel_batidas(ui, c));
                    }
                    _ => cartao(ui, |ui| self.painel_volume(ui, c)),
                }
            }
            Aba::Velocidade => cartao(ui, |ui| self.painel_velocidade(ui, c)),
            Aba::Animacao => cartao(ui, |ui| self.painel_movimento(ui, c)),
            Aba::Cor => self.painel_cor(ui, c),
        }
        false
    }
}
