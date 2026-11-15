//! Trilho de ferramentas (protótipo v2, 14/11): coluna à esquerda, num painel próprio, com o
//! ícone e o nome de cada ferramenta (como no CapCut), na ordem do Illustrator. Embaixo das
//! ferramentas de desenho ficam os atalhos para as funções grandes (legendas, efeitos, presets,
//! IA, análise) e, no pé, as configurações.

use super::*;

pub(super) const LARGURA_TRILHO: f32 = 54.0;
/// Altura da barra de ferramentas deitada (em cima ou embaixo), com a barra da aba.
pub(super) const ALTURA_TRILHO_DEITADO: f32 = 72.0;

#[derive(Clone, Copy)]
enum Desenho {
    Ferr(icones::Ferramenta),
    Legendas,
    Efeitos,
    Presets,
    Transicoes,
    Ia,
    Analisar,
    Batida,
    Ajustes,
}

/// Uma ferramenta: quadrado com o ícone e o nome embaixo. `dica` também é o nome para leitores
/// de tela. Devolve a resposta (clique, botão direito).
fn botao(ui: &mut Ui, d: Desenho, nome: &str, ativo: bool, habilitado: bool, dica: &str) -> egui::Response {
    // só o ícone: o nome aparece ao parar o mouse em cima
    let (r, resp) = ui.allocate_exact_size(vec2(LARGURA_TRILHO - 14.0, 38.0), if habilitado { Sense::click() } else { Sense::hover() });
    let p = ui.painter();
    let apertado = habilitado && resp.is_pointer_button_down_on();
    // apertar afunda o botão um pouco (retorno do clique)
    let quadro = Rect::from_center_size(r.center(), vec2(32.0, 32.0)).shrink(if apertado { 1.5 } else { 0.0 });
    let quente = resp.hovered() && habilitado;
    if ativo {
        p.rect_filled(quadro, 8.0, DESTAQUE);
    } else {
        p.rect(quadro, 8.0, if quente { SELECIONADO } else { SUPERFICIE }, Stroke::new(1.0, if quente { BORDA_FORTE } else { BORDA }), StrokeKind::Inside);
    }
    let cor = if ativo {
        FUNDO
    } else if !habilitado {
        Color32::from_gray(0x4A)
    } else if quente {
        TEXTO
    } else {
        TEXTO_FRACO
    };
    let c = quadro.center();
    let traco = Stroke::new(1.3, cor);
    match d {
        Desenho::Ferr(f) => icones::ferramenta(p, Rect::from_center_size(c, vec2(15.0, 15.0)), f, cor),
        Desenho::Legendas => {
            p.rect_stroke(Rect::from_center_size(c, vec2(16.0, 12.0)), 2.5, traco, StrokeKind::Middle);
            p.line_segment([c + vec2(-5.0, 2.0), c + vec2(-1.0, 2.0)], traco);
            p.line_segment([c + vec2(1.0, 2.0), c + vec2(5.0, 2.0)], traco);
            p.line_segment([c + vec2(-5.0, -1.5), c + vec2(5.0, -1.5)], traco);
        }
        Desenho::Efeitos => {
            let pts: Vec<Pos2> = (0..10).map(|k| {
                let a = std::f32::consts::PI * 2.0 * k as f32 / 10.0 - std::f32::consts::FRAC_PI_2;
                let raio = if k % 2 == 0 { 7.5 } else { 3.2 };
                c + vec2(a.cos() * raio, a.sin() * raio)
            }).collect();
            p.add(egui::Shape::closed_line(pts, traco));
        }
        Desenho::Presets => {
            for (dx, dy) in [(-3.8, -3.8), (3.8, -3.8), (-3.8, 3.8), (3.8, 3.8)] {
                p.rect_stroke(Rect::from_center_size(c + vec2(dx, dy), vec2(5.6, 5.6)), 1.5, traco, StrokeKind::Middle);
            }
        }
        Desenho::Transicoes => super::transicoes_ui::icone_transicao(p, c, cor),
        Desenho::Ia => {
            let estrela = |centro: Pos2, t: f32| vec![centro + vec2(0.0, -t), centro + vec2(t * 0.28, -t * 0.28), centro + vec2(t, 0.0), centro + vec2(t * 0.28, t * 0.28), centro + vec2(0.0, t), centro + vec2(-t * 0.28, t * 0.28), centro + vec2(-t, 0.0), centro + vec2(-t * 0.28, -t * 0.28)];
            p.add(egui::Shape::closed_line(estrela(c + vec2(-1.5, 1.0), 6.5), traco));
            p.add(egui::Shape::closed_line(estrela(c + vec2(5.0, -5.0), 2.8), traco));
        }
        Desenho::Analisar => icones::analisar(p, Rect::from_center_size(c, vec2(15.0, 15.0)), cor),
        Desenho::Batida => {
            // pulso: linha reta com dois picos
            p.add(egui::Shape::line(vec![c + vec2(-8.0, 1.0), c + vec2(-4.0, 1.0), c + vec2(-2.0, -6.0), c + vec2(1.0, 6.0), c + vec2(3.0, -2.0), c + vec2(4.5, 1.0), c + vec2(8.0, 1.0)], traco));
        }
        Desenho::Ajustes => {
            p.circle_stroke(c, 5.5, traco);
            p.circle_stroke(c, 2.0, traco);
            for k in 0..6 {
                let a = std::f32::consts::PI * k as f32 / 3.0;
                p.line_segment([c + vec2(a.cos(), a.sin()) * 5.5, c + vec2(a.cos(), a.sin()) * 8.0], traco);
            }
        }
    }
    let _ = nome;
    if quente {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, habilitado, dica));
    resp.on_hover_text(dica)
}

fn separador(ui: &mut Ui) {
    ui.add_space(2.0);
    let tam = if ui.layout().is_horizontal() { vec2(9.0, 38.0) } else { vec2(LARGURA_TRILHO - 14.0, 9.0) };
    let (r, _) = ui.allocate_exact_size(tam, Sense::hover());
    if ui.layout().is_horizontal() {
        ui.painter().vline(r.center().x, (r.center().y - 14.0)..=(r.center().y + 14.0), Stroke::new(1.0, BORDA));
    } else {
        ui.painter().hline((r.center().x - 14.0)..=(r.center().x + 14.0), r.center().y, Stroke::new(1.0, BORDA));
    }
    ui.add_space(2.0);
}

impl OzVideo {
    pub(super) fn trilho_ferramentas(&mut self, ui: &mut Ui) {
        use icones::Ferramenta as F;
        let timeline = self.motion.is_none();
        self.atualizar_batidas();
        ui.spacing_mut().item_spacing = vec2(2.0, 2.0);
        // painel largo e baixo (em cima ou embaixo): os botões vão na horizontal
        let horizontal = ui.available_width() > ui.available_height() * 1.5;
        ui.add_space(if horizontal { 4.0 } else { 8.0 });
        let layout = if horizontal { egui::Layout::left_to_right(egui::Align::Center) } else { egui::Layout::top_down(egui::Align::Center) };
        // quando não cabe, rola pela roda do mouse (sem barra à mostra)
        let rolagem = if horizontal { egui::ScrollArea::horizontal() } else { egui::ScrollArea::vertical() };
        rolagem.id_salt("trilho-rolagem").auto_shrink([false, false]).scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden).show(ui, |ui| ui.with_layout(layout, |ui| {
            if horizontal {
                ui.add_space(8.0);
            }
            if botao(ui, Desenho::Ferr(F::Selecao), "Seleção", self.ferramenta == Ferramenta::Selecao, true, "Seleção (V)").clicked() {
                self.ferramenta = Ferramenta::Selecao;
            }
            if botao(ui, Desenho::Ferr(F::SelecaoDireta), "Direta", self.ferramenta == Ferramenta::SelecaoDireta, true, "Seleção direta (A): clique num elemento de um motion no visor para editá-lo").clicked() {
                self.ferramenta = Ferramenta::SelecaoDireta;
            }
            if botao(ui, Desenho::Ferr(F::Texto), "Texto", false, true, "Texto (T): novo texto no cursor").clicked() {
                self.criar_texto();
            }
            let forma = botao(ui, Desenho::Ferr(F::Forma), "Forma", false, true, "Forma: retângulo no cursor (botão direito: elipse)");
            if forma.clicked() {
                self.criar_forma(oz_ponte::formas::TipoForma::Retangulo);
            }
            forma.context_menu(|ui| {
                for t in [oz_ponte::formas::TipoForma::Retangulo, oz_ponte::formas::TipoForma::Elipse] {
                    if ui.button(t.nome()).clicked() {
                        self.criar_forma(t);
                        ui.close();
                    }
                }
            });
            let dica_caneta = if timeline { "Caneta (P): abra um motion e clique ponto a ponto" } else { "Caneta (P): clique ponto a ponto; clique no primeiro para fechar, Enter termina aberto, Esc cancela" };
            if botao(ui, Desenho::Ferr(F::Caneta), "Caneta", self.ferramenta == Ferramenta::Caneta, !timeline, dica_caneta).clicked() {
                self.ferramenta = Ferramenta::Caneta;
                self.caneta.clear();
            }
            if botao(ui, Desenho::Ferr(F::Navalha), "Navalha", self.ferramenta == Ferramenta::Navalha, timeline, "Navalha (C): clique no clipe para cortar").clicked() {
                self.ferramenta = Ferramenta::Navalha;
            }
            if botao(ui, Desenho::Ferr(F::Recorte), "Recorte", self.ferramenta == Ferramenta::Recorte, timeline, "Recorte: arraste as bordas do clipe escolhido no visor").clicked() {
                self.ferramenta = Ferramenta::Recorte;
            }
            if botao(ui, Desenho::Ferr(F::Mao), "Mão", self.ferramenta == Ferramenta::Mao, true, "Mão (H): arrasta a imagem do visor").clicked() {
                self.ferramenta = Ferramenta::Mao;
            }
            separador(ui);
            if botao(ui, Desenho::Legendas, "Legendas", false, timeline, "Legendas automáticas da fala").clicked() {
                self.abrir_legendas();
            }
            let dica_fx = if timeline { "Efeitos: abra um motion (dois cliques no clipe roxo) para aplicar efeitos" } else { "Efeitos: o catálogo inteiro, à esquerda" };
            if botao(ui, Desenho::Efeitos, "Efeitos", !timeline && self.pm.esquerda == painel_motion::AbaElementos::Efeitos, !timeline, dica_fx).clicked() {
                self.pm.esquerda = painel_motion::AbaElementos::Efeitos;
            }
            if botao(ui, Desenho::Presets, "Presets", timeline && self.aba_esquerda == AbaEsquerda::Presets, timeline, "Presets: legendas, títulos, tarjas e vinhetas prontos").clicked() {
                self.mostrar_aba(AbaEsquerda::Presets);
            }
            if botao(ui, Desenho::Transicoes, "Transições", timeline && self.aba_esquerda == AbaEsquerda::Transicoes, timeline, "Transições: arraste para o corte entre dois clipes").clicked() {
                self.mostrar_aba(AbaEsquerda::Transicoes);
            }
            if botao(ui, Desenho::Ia, "IA", false, true, if timeline { "Montar o vídeo com IA a partir de um roteiro" } else { "Criar com IA: descreva a animação" }).clicked() {
                if timeline {
                    self.abrir_ia();
                } else {
                    self.abrir_ia_motion();
                }
            }
            if botao(ui, Desenho::Analisar, "Análise", false, true, "Análise de qualidade: áudio, ritmo, falas e legendas").clicked() {
                self.abrir_analise();
            }
            if botao(ui, Desenho::Batida, "Batida", false, timeline, "Batida: acha o BPM e as batidas da música (marcar, cortar e ímã no painel da música)").clicked() {
                self.acao_batida();
            }
            separador(ui);
            if botao(ui, Desenho::Ajustes, "Ajustes", false, true, "Configurações: cache, memória e placa de vídeo").clicked() {
                self.abrir_configuracoes();
            }
            ui.add_space(6.0);
        }));
    }
}
