//! Configurações do projeto (pílula do topo ou Arquivo › Configurações do projeto): proporção
//! (16:9, 9:16, 1:1, 4:5, 21:9) com resolução (720p, 1080p, 4K), largura e altura livres e
//! quadros por segundo. Aplicar muda a sequência ativa num passo do Ctrl+Z; ao mudar a proporção
//! dá para ajustar o conteúdo ao novo quadro ou manter como está.
//! (Cor de fundo: o FilmCraft não tem cor de fundo da sequência; o fundo é sempre preto.)

use super::*;

pub(super) const PROPORCOES: [(&str, u32, u32); 5] = [("16:9", 16, 9), ("9:16", 9, 16), ("1:1", 1, 1), ("4:5", 4, 5), ("21:9", 21, 9)];
pub(super) const RESOLUCOES: [(&str, u32); 3] = [("720p", 720), ("1080p", 1080), ("4K", 2160)];
pub(super) const FPS: [f64; 6] = [23.976, 24.0, 25.0, 30.0, 50.0, 60.0];

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Rascunho {
    pub largura: u32,
    pub altura: u32,
    pub fps: f64,
    /// Encaixar o conteúdo no novo quadro (senão fica como está).
    pub ajustar: bool,
    /// Cadeado: mudar um lado do quadro muda o outro na mesma proporção.
    pub travar: bool,
    original: (u32, u32),
}

/// "24", "23,976".
pub(super) fn fps_texto(f: f64) -> String {
    if (f - f.round()).abs() < 0.001 { format!("{:.0}", f) } else { format!("{:.3}", f).replace('.', ",") }
}

/// Tamanho de uma proporção numa resolução: o lado menor tem `base` px (lados pares).
pub(super) fn tamanho(prop: (u32, u32), base: u32) -> (u32, u32) {
    let (a, b) = prop;
    let par = |v: f64| ((v / 2.0).round() as u32) * 2;
    if a >= b { (par(base as f64 * a as f64 / b as f64), base) } else { (base, par(base as f64 * b as f64 / a as f64)) }
}

impl OzVideo {
    pub(super) fn abrir_config_projeto(&mut self) {
        let Some(q) = self.sessao.active_sequence() else { return };
        let (w, h) = (q.settings.width, q.settings.height);
        self.config_proj = Some(Rascunho { largura: w, altura: h, fps: self.fps, ajustar: true, travar: true, original: (w, h) });
    }

    /// Aplica o rascunho na sequência ativa.
    pub(super) fn aplicar_config_projeto(&mut self, r: &Rascunho) {
        let mudou_proporcao = (r.largura as u64 * r.original.1 as u64) != (r.altura as u64 * r.original.0 as u64);
        let res = projeto::configurar(&mut self.sessao, r.largura, r.altura, r.fps, r.ajustar && (mudou_proporcao || (r.largura, r.altura) != r.original));
        self.visor_chave = None;
        self.regua_ajustada = false;
        self.depois_de_editar(res);
    }

    pub(super) fn janela_config_projeto(&mut self, ctx: &egui::Context) {
        let Some(mut r) = self.config_proj.take() else { return };
        let (mut fechar, mut aplicar) = (false, false);
        let quadro = egui::Frame::new().fill(PAINEL).stroke(Stroke::new(1.0, BORDA)).corner_radius(RAIO_PAINEL).inner_margin(egui::Margin::same(22));
        egui::Modal::new(egui::Id::new("config_projeto")).frame(quadro).backdrop_color(Color32::from_black_alpha(170)).show(ctx, |ui| {
            ui.set_width(500.0);
            ui.spacing_mut().item_spacing.y = 0.0;
            // título e subtítulo
            ui.label(egui::RichText::new("Configurações do projeto").font(tema::forte(17.0)).color(TEXTO));
            ui.add_space(4.0);
            ui.label(egui::RichText::new("Formato, tamanho e ritmo do vídeo. Vale para a sequência aberta.").size(12.0).color(TEXTO_FRACO));
            ui.add_space(16.0);

            // proporção: cartões com o desenho do formato
            cartao_secao(ui, "PROPORÇÃO", |ui| {
                let base = r.largura.min(r.altura);
                let n = PROPORCOES.len() as f32;
                let gap = 8.0;
                let largura = ((ui.available_width() - gap * (n - 1.0)) / n).floor();
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = gap;
                    for (nome, a, b) in PROPORCOES {
                        let ativo = r.largura as u64 * b as u64 == r.altura as u64 * a as u64;
                        if cartao_proporcao(ui, nome, (a, b), ativo, largura).clicked() {
                            (r.largura, r.altura) = tamanho((a, b), base);
                        }
                    }
                });
            });
            ui.add_space(10.0);

            // resolução e FPS: controles segmentados
            cartao_secao(ui, "RESOLUÇÃO", |ui| {
                let base = r.largura.min(r.altura);
                let nomes: Vec<String> = RESOLUCOES.iter().map(|(n, _)| n.to_string()).collect();
                let ativo = RESOLUCOES.iter().position(|(_, l)| *l == base);
                if let Some(k) = segmentado(ui, "resolucao", &nomes, ativo) {
                    let g = mdc(r.largura, r.altura).max(1);
                    (r.largura, r.altura) = tamanho((r.largura / g, r.altura / g), RESOLUCOES[k].1);
                }
                ui.add_space(12.0);
                ui.label(egui::RichText::new("Tamanho do quadro").size(12.0).color(TEXTO_FRACO));
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    let (w0, h0) = (r.largura, r.altura);
                    let lw = ui.add_sized(vec2(110.0, 26.0), egui::DragValue::new(&mut r.largura).range(16..=8192).suffix(" px"));
                    let (cr, cadeado) = ui.allocate_exact_size(vec2(26.0, 26.0), Sense::click());
                    desenhar_cadeado(ui.painter(), cr, r.travar, cadeado.hovered());
                    let travar = r.travar;
                    cadeado.widget_info(move || egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, travar, "Travar proporção"));
                    if cadeado.on_hover_text(if r.travar { "Proporção travada: mudar um lado muda o outro" } else { "Proporção livre" }).clicked() {
                        r.travar = !r.travar;
                    }
                    let lh = ui.add_sized(vec2(110.0, 26.0), egui::DragValue::new(&mut r.altura).range(16..=8192).suffix(" px"));
                    if r.travar {
                        (r.largura, r.altura) = travado((w0, h0), (r.largura, r.altura), lw.changed(), lh.changed());
                    }
                    ui.label(egui::RichText::new("largura × altura").size(11.0).color(ROTULO));
                });
            });
            ui.add_space(10.0);
            cartao_secao(ui, "QUADROS POR SEGUNDO", |ui| {
                let nomes: Vec<String> = FPS.iter().map(|f| fps_texto(*f)).collect();
                let ativo = FPS.iter().position(|f| (r.fps - f).abs() < 0.01);
                if let Some(k) = segmentado(ui, "fps", &nomes, ativo) {
                    r.fps = FPS[k];
                }
            });
            ui.add_space(12.0);

            if (r.largura, r.altura) != r.original {
                ui.checkbox(&mut r.ajustar, "Ajustar o conteúdo ao novo quadro").on_hover_text("Ligado: posição e tamanho dos clipes acompanham o novo quadro. Desligado: tudo fica como está (pode sobrar ou faltar imagem).");
                ui.add_space(10.0);
            }
            // resumo e botões (Aplicar claro, Cancelar discreto)
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new(resumo(&r)).font(tema::mono(12.0)).color(TEXTO));
                    ui.add_space(3.0);
                    ui.label(egui::RichText::new("Formatos derivados continuam como estão · Ctrl+Z desfaz").size(11.0).color(ROTULO));
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    if ui.add(egui::Button::new(egui::RichText::new("Aplicar").strong().color(FUNDO)).fill(DESTAQUE).corner_radius(RAIO).min_size(vec2(96.0, 32.0))).clicked() {
                        aplicar = true;
                    }
                    if ui.add(egui::Button::new(egui::RichText::new("Cancelar").color(TEXTO_2)).fill(SUPERFICIE).stroke(Stroke::new(1.0, BORDA)).corner_radius(RAIO).min_size(vec2(96.0, 32.0))).clicked() {
                        fechar = true;
                    }
                });
            });
            if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                fechar = true;
            }
        });
        if aplicar {
            self.aplicar_config_projeto(&r);
        } else if !fechar {
            self.config_proj = Some(r);
        }
    }
}

/// "1080×1920 · 30 FPS · 9:16"
pub(super) fn resumo(r: &Rascunho) -> String {
    let g = mdc(r.largura, r.altura).max(1);
    let prop = PROPORCOES
        .iter()
        .find(|(_, a, b)| r.largura as u64 * *b as u64 == r.altura as u64 * *a as u64)
        .map_or_else(|| format!("{}:{}", r.largura / g, r.altura / g), |(n, _, _)| n.to_string());
    format!("{}×{} · {} FPS · {}", r.largura, r.altura, fps_texto(r.fps), prop)
}

/// Com a proporção travada, o lado que a pessoa mexeu manda e o outro acompanha (lados pares).
pub(super) fn travado(antes: (u32, u32), agora: (u32, u32), mudou_largura: bool, mudou_altura: bool) -> (u32, u32) {
    let (w0, h0) = (antes.0.max(1) as f64, antes.1.max(1) as f64);
    let par = |v: f64| (((v / 2.0).round() as u32) * 2).clamp(16, 8192);
    if mudou_largura && agora.0 != antes.0 {
        (agora.0, par(agora.0 as f64 * h0 / w0))
    } else if mudou_altura && agora.1 != antes.1 {
        (par(agora.1 as f64 * w0 / h0), agora.1)
    } else {
        agora
    }
}

/// Seção em cartão: rótulo pequeno em cima e o conteúdo.
fn cartao_secao(ui: &mut Ui, titulo: &str, conteudo: impl FnOnce(&mut Ui)) {
    egui::Frame::new().fill(SUPERFICIE).stroke(Stroke::new(1.0, BORDA)).corner_radius(RAIO + 2).inner_margin(14.0).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(egui::RichText::new(titulo).font(tema::mono(10.5)).color(ROTULO));
        ui.add_space(10.0);
        conteudo(ui);
    });
}

/// Cartão de proporção com o desenho do formato (como na tela inicial).
fn cartao_proporcao(ui: &mut Ui, nome: &str, (a, b): (u32, u32), escolhido: bool, largura: f32) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(vec2(largura, 78.0), Sense::click());
    let p = ui.painter();
    let (fundo, borda) = if escolhido {
        (SELECIONADO, Stroke::new(1.5, DESTAQUE))
    } else if resp.hovered() {
        (SUPERFICIE_2, Stroke::new(1.0, BORDA_FORTE))
    } else {
        (SUPERFICIE_2, Stroke::new(1.0, BORDA))
    };
    p.rect(r, RAIO, fundo, borda, StrokeKind::Inside);
    let escala = 30.0 / a.max(b) as f32;
    let forma = Rect::from_center_size(Pos2::new(r.center().x, r.top() + 28.0), vec2((a as f32 * escala).max(8.0), (b as f32 * escala).max(8.0)));
    p.rect_stroke(forma, 2.5, Stroke::new(1.5, if escolhido { DESTAQUE } else { TEXTO_FRACO }), StrokeKind::Inside);
    p.text(Pos2::new(r.center().x, r.bottom() - 15.0), Align2::CENTER_CENTER, nome, tema::forte(12.5), if escolhido { TEXTO } else { TEXTO_2 });
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let nome = nome.to_string();
    resp.widget_info(move || egui::WidgetInfo::selected(egui::WidgetType::Button, true, escolhido, nome.clone()));
    resp
}

/// Controle segmentado: uma faixa com as opções lado a lado; devolve a clicada.
fn segmentado(ui: &mut Ui, id: &str, nomes: &[String], ativo: Option<usize>) -> Option<usize> {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::hover());
    ui.painter().rect(r, RAIO, SUPERFICIE_2, Stroke::new(1.0, BORDA), StrokeKind::Inside);
    let w = (r.width() - 6.0) / nomes.len().max(1) as f32;
    let mut clicado = None;
    for (k, nome) in nomes.iter().enumerate() {
        let br = Rect::from_min_size(r.min + vec2(3.0 + w * k as f32, 3.0), vec2(w, 26.0));
        let resp = ui.interact(br, ui.id().with((id, k)), Sense::click());
        let sel = ativo == Some(k);
        let p = ui.painter();
        if sel {
            p.rect(br.shrink(0.5), f32::from(RAIO) - 1.0, SELECIONADO, Stroke::new(1.0, BORDA_FORTE), StrokeKind::Inside);
        } else if resp.hovered() {
            p.rect_filled(br.shrink(0.5), f32::from(RAIO) - 1.0, SUPERFICIE);
        }
        p.text(br.center(), Align2::CENTER_CENTER, nome, if sel { tema::forte(12.5) } else { egui::FontId::proportional(12.5) }, if sel { TEXTO } else { TEXTO_FRACO });
        if resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        let n = nome.clone();
        resp.widget_info(move || egui::WidgetInfo::selected(egui::WidgetType::Button, true, sel, n.clone()));
        if resp.clicked() {
            clicado = Some(k);
        }
    }
    clicado
}

fn desenhar_cadeado(p: &egui::Painter, r: Rect, fechado: bool, forte: bool) {
    let cor = if fechado || forte { TEXTO } else { ROTULO };
    if forte {
        p.rect_filled(r, RAIO, SUPERFICIE_2);
    }
    let c = r.center();
    let corpo = Rect::from_center_size(c + vec2(0.0, 3.0), vec2(11.0, 8.0));
    p.rect(corpo, 2.0, if fechado { cor } else { Color32::TRANSPARENT }, Stroke::new(1.3, cor), StrokeKind::Middle);
    // a alça: fechada encaixa nos dois lados; aberta sobe e fica solta de um lado
    let dx = if fechado { 0.0 } else { 3.5 };
    let cy = c.y - 3.0;
    let pts: Vec<Pos2> = (0..=12)
        .map(|i| {
            let a = std::f32::consts::PI * (1.0 + i as f32 / 12.0);
            Pos2::new(c.x + dx + 3.5 * a.cos(), cy + 3.5 * a.sin())
        })
        .collect();
    p.add(egui::Shape::line(pts, Stroke::new(1.3, cor)));
    p.line_segment([Pos2::new(c.x + dx + 3.5, cy), Pos2::new(c.x + dx + 3.5, corpo.top())], Stroke::new(1.3, cor));
    let fim_esq = if fechado { corpo.top() } else { corpo.top() - 2.5 };
    p.line_segment([Pos2::new(c.x + dx - 3.5, cy), Pos2::new(c.x + dx - 3.5, fim_esq)], Stroke::new(1.3, cor));
}

fn mdc(a: u32, b: u32) -> u32 {
    if b == 0 { a } else { mdc(b, a % b) }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn tamanhos_das_proporcoes() {
        assert_eq!(tamanho((16, 9), 1080), (1920, 1080));
        assert_eq!(tamanho((9, 16), 1080), (1080, 1920));
        assert_eq!(tamanho((4, 5), 1080), (1080, 1350));
        assert_eq!(tamanho((21, 9), 1080), (2520, 1080));
        assert_eq!(tamanho((16, 9), 2160), (3840, 2160));
        assert_eq!(fps_texto(23.976), "23,976");
        assert_eq!(fps_texto(30.0), "30");
    }

    #[test]
    fn resumo_e_cadeado() {
        let r = Rascunho { largura: 1080, altura: 1920, fps: 30.0, ajustar: true, travar: true, original: (1080, 1920) };
        assert_eq!(resumo(&r), "1080×1920 · 30 FPS · 9:16");
        let r2 = Rascunho { largura: 1000, altura: 700, fps: 23.976, ..r.clone() };
        assert_eq!(resumo(&r2), "1000×700 · 23,976 FPS · 10:7");
        assert_eq!(travado((1920, 1080), (1280, 1080), true, false), (1280, 720));
        assert_eq!(travado((1080, 1920), (1080, 1000), false, true), (562, 1000));
        assert_eq!(travado((1920, 1080), (1920, 1080), false, false), (1920, 1080));
    }
}
