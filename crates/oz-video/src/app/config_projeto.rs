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
        self.config_proj = Some(Rascunho { largura: w, altura: h, fps: self.fps, ajustar: true, original: (w, h) });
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
        let quadro = egui::Frame::new().fill(SUPERFICIE).stroke(Stroke::new(1.0, BORDA)).corner_radius(10).inner_margin(egui::Margin::same(18));
        egui::Modal::new(egui::Id::new("config_projeto")).frame(quadro).backdrop_color(Color32::from_black_alpha(170)).show(ctx, |ui| {
            ui.set_width(460.0);
            rotulo(ui, "CONFIGURAÇÕES DO PROJETO");
            ui.add_space(14.0);
            rotulo(ui, "PROPORÇÃO");
            ui.add_space(4.0);
            // a resolução atual é o lado menor
            let base = r.largura.min(r.altura);
            ui.horizontal_wrapped(|ui| {
                for (nome, a, b) in PROPORCOES {
                    let ativo = r.largura as u64 * b as u64 == r.altura as u64 * a as u64;
                    if ui.selectable_label(ativo, nome).clicked() {
                        (r.largura, r.altura) = tamanho((a, b), base);
                    }
                }
            });
            ui.add_space(10.0);
            rotulo(ui, "RESOLUÇÃO");
            ui.add_space(4.0);
            let prop = (r.largura, r.altura);
            ui.horizontal(|ui| {
                for (nome, lado) in RESOLUCOES {
                    if ui.selectable_label(base == lado, nome).clicked() {
                        let g = mdc(prop.0, prop.1).max(1);
                        (r.largura, r.altura) = tamanho((prop.0 / g, prop.1 / g), lado);
                    }
                }
            });
            ui.add_space(10.0);
            rotulo(ui, "TAMANHO DO QUADRO");
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(&mut r.largura).range(16..=8192).suffix(" px"));
                ui.label("×");
                ui.add(egui::DragValue::new(&mut r.altura).range(16..=8192).suffix(" px"));
            });
            ui.add_space(10.0);
            rotulo(ui, "QUADROS POR SEGUNDO");
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                for f in FPS {
                    if ui.selectable_label((r.fps - f).abs() < 0.01, fps_texto(f)).clicked() {
                        r.fps = f;
                    }
                }
            });
            ui.add_space(12.0);
            if (r.largura, r.altura) != r.original {
                ui.checkbox(&mut r.ajustar, "Ajustar o conteúdo ao novo quadro").on_hover_text("Ligado: posição e tamanho dos clipes acompanham o novo quadro. Desligado: tudo fica como está (pode sobrar ou faltar imagem).");
                ui.add_space(8.0);
            }
            ui.label(egui::RichText::new("Os formatos derivados (9:16, 1:1…) continuam como estão. Ctrl+Z desfaz.").small().color(TEXTO_FRACO));
            ui.add_space(14.0);
            ui.horizontal(|ui| {
                if ui.button("Cancelar").clicked() {
                    fechar = true;
                }
                if ui.add(egui::Button::new(egui::RichText::new("Aplicar").color(Color32::BLACK)).fill(DESTAQUE)).clicked() {
                    aplicar = true;
                }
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
}
