//! COR do clipe (color grading como o Lumetri): looks prontos no topo e os cartões Básico, Rodas
//! de cor, Curvas, HSL e LUT, mais o botão Antes/depois. A conta fica em `crate::cor`; aqui é só
//! a tela (rodas e curvas desenhadas à mão).

use super::*;
use crate::cor::{self, Grade};
use crate::lut;

#[derive(Default)]
pub(super) struct EstadoCor {
    /// Cartões abertos: Básico, Rodas, Curvas, HSL, LUT.
    abertos: [bool; 5],
    iniciado: bool,
    canal_curva: usize,
    faixa: usize,
    /// Ponto da curva sendo arrastado.
    ponto: Option<usize>,
    /// Lista da pasta de LUTs (relida de tempos em tempos).
    luts: Option<(Instant, Vec<(std::path::PathBuf, Option<lut::Lut>)>)>,
    /// O visor está mostrando sem a correção (botão segurado).
    pub(super) sem_correcao: bool,
}

const NOMES_CARTOES: [&str; 5] = ["BÁSICO", "RODAS DE COR", "CURVAS", "HSL", "LUT"];

/// Cor de um ponto da roda (ângulo 0 = vermelho, como o `wheel_rgb` do FilmCraft).
fn cor_da_roda(x: f32, y: f32) -> Color32 {
    let len = (x * x + y * y).sqrt().min(1.0);
    let a = y.atan2(x);
    let t = std::f32::consts::TAU / 3.0;
    let c = |k: f32| (0.5 + 0.5 * (a - k).cos() * len).clamp(0.0, 1.0);
    // tom suave (tons de cinza na tela, a cor só como indicação)
    let mistura = |v: f32| ((0.35 + 0.45 * v) * 255.0) as u8;
    Color32::from_rgb(mistura(c(0.0)), mistura(c(t)), mistura(c(-t)))
}

impl OzVideo {
    /// Garante que a correção volta a aparecer (o Antes/depois é só enquanto o botão está
    /// apertado). Chamado todo quadro pelo painel da direita.
    pub(super) fn garantir_correcao(&mut self, ctx: &egui::Context) {
        if self.cor_ui.sem_correcao && !ctx.input(|i| i.pointer.primary_down()) {
            self.mostrar_sem_correcao(false);
        }
    }

    fn mostrar_sem_correcao(&mut self, sem: bool) {
        self.cor_ui.sem_correcao = sem;
        if cor::ver_sem_correcao(&mut self.sessao, sem) {
            // o visor guarda quadros pela revisão: muda a chave sem mexer no desfazer
            self.revisao_motion += 1;
        }
    }

    /// COR do clipe de vídeo (vários cartões).
    pub(super) fn painel_cor_completo(&mut self, ui: &mut Ui, c: &Clipe) {
        if !self.cor_ui.iniciado {
            self.cor_ui.iniciado = true;
            self.cor_ui.abertos = [true, false, false, false, false];
        }
        let atual = cor::ler(&self.sessao, c.id);
        let mut nova = atual.clone();
        let mut comeco = false;
        let mut acao: Option<edicao::Resultado> = None;

        // topo: título, Antes/depois, Zerar e os looks prontos
        cartao(ui, |ui| {
            ui.horizontal(|ui| {
                rotulo(ui, "COR");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if atual != Grade::default() && ui.small_button("Zerar").on_hover_text("Tira toda a correção de cor do clipe").clicked() {
                        acao = Some(cor::zerar(&mut self.sessao, c.id));
                    }
                    let b = ui.add(egui::Button::new(egui::RichText::new("Antes/depois").size(11.5)).sense(Sense::click_and_drag()).selected(self.cor_ui.sem_correcao)).on_hover_text("Segure para ver o vídeo sem a correção de cor");
                    let segurando = b.is_pointer_button_down_on();
                    if segurando != self.cor_ui.sem_correcao {
                        self.mostrar_sem_correcao(segurando);
                    }
                });
            });
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.add_sized(vec2(84.0, 18.0), egui::Label::new(egui::RichText::new("Look pronto").size(12.0).color(TEXTO_FRACO)));
                let n = propriedades_clipe::VISUAIS.len();
                egui::ComboBox::from_id_salt(("look-cor", c.id)).width(ui.available_width() - 4.0).selected_text(propriedades_clipe::VISUAIS[nova.visual as usize % n]).show_ui(ui, |ui| {
                    for (i, nome) in propriedades_clipe::VISUAIS.iter().enumerate() {
                        if ui.selectable_label(nova.visual == i as u32, *nome).clicked() {
                            nova.visual = i as u32;
                            comeco = true;
                        }
                    }
                });
            });
        });

        for k in 0..5 {
            ui.add_space(10.0);
            cartao(ui, |ui| {
                let aberto = self.cor_ui.abertos[k];
                let cab = ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(if aberto { "▾" } else { "▸" }).size(11.0).color(ROTULO));
                    rotulo(ui, NOMES_CARTOES[k]);
                    ui.allocate_space(vec2(ui.available_width(), 14.0));
                });
                let r = ui.interact(cab.response.rect, ui.id().with(("cab-cor", k)), Sense::click());
                if r.clicked() {
                    self.cor_ui.abertos[k] = !aberto;
                }
                if r.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                if !self.cor_ui.abertos[k] {
                    return;
                }
                ui.add_space(8.0);
                match k {
                    0 => comeco |= self.cor_basico(ui, &mut nova),
                    1 => comeco |= self.cor_rodas(ui, &mut nova),
                    2 => comeco |= self.cor_curvas(ui, &mut nova),
                    3 => comeco |= self.cor_hsl(ui, &mut nova),
                    _ => {
                        let (cm, a) = self.cor_lut(ui, c, &mut nova);
                        comeco |= cm;
                        if a.is_some() {
                            acao = a;
                        }
                    }
                }
            });
        }

        if let Some(r) = acao {
            self.depois_de_editar(r);
            return;
        }
        if nova != atual {
            if self.cor_ui.sem_correcao {
                self.mostrar_sem_correcao(false);
            }
            let r = cor::escrever(&mut self.sessao, c.id, &nova, comeco);
            self.depois_de_editar(r);
        }
    }

    fn cor_basico(&mut self, ui: &mut Ui, g: &mut Grade) -> bool {
        let mut comeco = false;
        let largura = (ui.available_width() - 96.0).max(80.0);
        for (i, (_, nome, min, max, padrao, passo)) in cor::BASICO.iter().enumerate() {
            if i == 6 {
                ui.add_space(4.0);
            }
            ui.horizontal(|ui| {
                let n = ui.add_sized(vec2(84.0, 18.0), egui::Label::new(egui::RichText::new(*nome).size(12.0).color(TEXTO_FRACO)).sense(Sense::click()));
                ui.spacing_mut().slider_width = largura - 50.0;
                let faixa = if i == 0 { -3.0..=3.0 } else { *min..=*max };
                let r = ui.add(egui::Slider::new(&mut g.basico[i], faixa).step_by(*passo));
                comeco |= comeco_de_gesto(&r);
                if n.on_hover_text("Dois cliques: volta ao normal").double_clicked() {
                    g.basico[i] = *padrao;
                    comeco = true;
                }
            });
        }
        comeco
    }

    fn cor_rodas(&mut self, ui: &mut Ui, g: &mut Grade) -> bool {
        let mut comeco = false;
        let largura = ui.available_width();
        let lado = ((largura - 16.0) / 3.0).clamp(60.0, 120.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            for (i, (_, _, nome)) in cor::RODAS.iter().enumerate() {
                ui.vertical(|ui| {
                    ui.set_width(lado);
                    let (r, resp) = ui.allocate_exact_size(vec2(lado, lado), Sense::click_and_drag());
                    let p = ui.painter_at(r.expand(2.0));
                    let c = r.center();
                    let raio = lado / 2.0 - 3.0;
                    // disco de cor: anéis de triângulos com a cor de cada ponto
                    let mut m = egui::Mesh::default();
                    let (n_ang, n_raio) = (48, 6);
                    for a in 0..n_ang {
                        for k in 0..n_raio {
                            let ang = |a: usize| a as f32 / n_ang as f32 * std::f32::consts::TAU;
                            let rr = |k: usize| k as f32 / n_raio as f32;
                            let pt = |a: usize, k: usize| {
                                let (x, y) = (ang(a).cos() * rr(k), ang(a).sin() * rr(k));
                                (c + vec2(x, -y) * raio, cor_da_roda(x, y))
                            };
                            let base = m.vertices.len() as u32;
                            for (q, cor) in [pt(a, k), pt(a + 1, k), pt(a + 1, k + 1), pt(a, k + 1)] {
                                m.colored_vertex(q, cor);
                            }
                            m.add_triangle(base, base + 1, base + 2);
                            m.add_triangle(base, base + 2, base + 3);
                        }
                    }
                    p.add(egui::Shape::mesh(m));
                    p.circle_stroke(c, raio, Stroke::new(1.0, BORDA_FORTE));
                    p.line_segment([c - vec2(5.0, 0.0), c + vec2(5.0, 0.0)], Stroke::new(1.0, Color32::from_black_alpha(90)));
                    p.line_segment([c - vec2(0.0, 5.0), c + vec2(0.0, 5.0)], Stroke::new(1.0, Color32::from_black_alpha(90)));
                    if resp.double_clicked() {
                        g.rodas[i][0] = 0.0;
                        g.rodas[i][1] = 0.0;
                        comeco = true;
                    } else if (resp.dragged() || resp.clicked())
                        && let Some(pt) = resp.interact_pointer_pos()
                    {
                        // arraste fino: o ponto anda devagar perto do centro
                        let d = (pt - c) / raio;
                        let len = d.length();
                        let d = if len > 1.0 { d / len } else { d };
                        g.rodas[i][0] = (d.x as f64 * 1000.0).round() / 1000.0;
                        g.rodas[i][1] = (-d.y as f64 * 1000.0).round() / 1000.0;
                        comeco |= resp.drag_started() || resp.clicked();
                    }
                    let ponto = c + vec2(g.rodas[i][0] as f32, -g.rodas[i][1] as f32) * raio;
                    p.circle_filled(ponto, 5.0, Color32::from_black_alpha(140));
                    p.circle_stroke(ponto, 5.0, Stroke::new(1.5, TEXTO));
                    if resp.hovered() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::Crosshair);
                    }
                    resp.on_hover_text(format!("{nome}: arraste o ponto para tingir; dois cliques voltam ao centro"));
                    ui.add_space(4.0);
                    ui.label(egui::RichText::new(*nome).size(11.5).color(TEXTO_FRACO));
                    ui.spacing_mut().slider_width = lado - 6.0;
                    let s = ui.add(egui::Slider::new(&mut g.rodas[i][2], -100.0..=100.0).step_by(1.0).show_value(false)).on_hover_text(format!("Luminância das {}: {:.0}", nome.to_lowercase(), g.rodas[i][2]));
                    comeco |= comeco_de_gesto(&s);
                });
            }
        });
        comeco
    }

    fn cor_curvas(&mut self, ui: &mut Ui, g: &mut Grade) -> bool {
        let mut comeco = false;
        let mut canal = self.cor_ui.canal_curva;
        ui.horizontal(|ui| {
            segmentado(ui, &mut canal, &[(0, "RGB"), (1, "Vermelho"), (2, "Verde"), (3, "Azul")]);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if g.curvas[canal] != cor::curva_neutra() && ui.small_button("Zerar").clicked() {
                    g.curvas[canal] = cor::curva_neutra();
                    comeco = true;
                }
            });
        });
        self.cor_ui.canal_curva = canal;
        ui.add_space(8.0);
        let lado = ui.available_width().min(260.0);
        let (r, resp) = ui.allocate_exact_size(vec2(lado, lado * 0.8), Sense::click_and_drag());
        let p = ui.painter_at(r.expand(4.0));
        p.rect_filled(r, 6.0, SUPERFICIE_2);
        for k in 1..4 {
            let f = k as f32 / 4.0;
            p.vline(r.left() + r.width() * f, r.y_range(), Stroke::new(1.0, DIVISOR));
            p.hline(r.x_range(), r.top() + r.height() * f, Stroke::new(1.0, DIVISOR));
        }
        p.line_segment([r.left_bottom(), r.right_top()], Stroke::new(1.0, BORDA));
        let tela = |q: [f32; 2]| Pos2::new(r.left() + q[0] * r.width(), r.bottom() - q[1] * r.height());
        let curva = |pt: Pos2| [((pt.x - r.left()) / r.width()).clamp(0.0, 1.0), ((r.bottom() - pt.y) / r.height()).clamp(0.0, 1.0)];
        let pts = &mut g.curvas[canal];
        // interação: pegar o ponto mais perto, ou criar um novo
        if resp.drag_started() || resp.clicked() || resp.double_clicked() {
            if let Some(pt) = resp.interact_pointer_pos() {
                let perto = pts.iter().enumerate().map(|(i, q)| (i, tela(*q).distance(pt))).filter(|(_, d)| *d < 9.0).min_by(|a, b| a.1.total_cmp(&b.1)).map(|(i, _)| i);
                if resp.double_clicked() {
                    // dois cliques num ponto do meio tira o ponto
                    if let Some(i) = perto.filter(|i| *i > 0 && *i + 1 < pts.len()) {
                        pts.remove(i);
                        comeco = true;
                    }
                    self.cor_ui.ponto = None;
                } else {
                    let i = match perto {
                        Some(i) => i,
                        None => {
                            let q = curva(pt);
                            let i = pts.iter().position(|a| a[0] > q[0]).unwrap_or(pts.len());
                            pts.insert(i, q);
                            i
                        }
                    };
                    self.cor_ui.ponto = Some(i);
                    comeco = true;
                }
            }
        }
        if resp.dragged()
            && let (Some(i), Some(pt)) = (self.cor_ui.ponto, resp.interact_pointer_pos())
            && i < pts.len()
        {
            let mut q = curva(pt);
            let n = pts.len();
            // as pontas só sobem e descem; os do meio ficam entre os vizinhos
            if i == 0 {
                q[0] = 0.0;
            } else if i + 1 == n {
                q[0] = 1.0;
            } else {
                q[0] = q[0].clamp(pts[i - 1][0] + 0.01, pts[i + 1][0] - 0.01);
            }
            pts[i] = [(q[0] * 1000.0).round() / 1000.0, (q[1] * 1000.0).round() / 1000.0];
        }
        if resp.drag_stopped() {
            self.cor_ui.ponto = None;
        }
        let cor_linha = match canal {
            1 => Color32::from_rgb(0xD8, 0x8A, 0x8A),
            2 => Color32::from_rgb(0x8A, 0xC8, 0x8E),
            3 => Color32::from_rgb(0x8E, 0xA8, 0xDC),
            _ => TEXTO,
        };
        let tab = filmcraft_engine::render::effects::curve_lut(pts, 128);
        let linha: Vec<Pos2> = tab.iter().enumerate().map(|(k, y)| tela([k as f32 / 127.0, y.clamp(0.0, 1.0)])).collect();
        p.add(egui::Shape::line(linha, Stroke::new(1.6, cor_linha)));
        for q in pts.iter() {
            p.circle_filled(tela(*q), 4.0, FUNDO);
            p.circle_stroke(tela(*q), 4.0, Stroke::new(1.4, cor_linha));
        }
        if resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Crosshair);
        }
        resp.on_hover_text("Clique para criar um ponto e arraste; dois cliques num ponto o tiram");
        comeco
    }

    fn cor_hsl(&mut self, ui: &mut Ui, g: &mut Grade) -> bool {
        let mut comeco = false;
        // conta-gotas: a faixa vem da cor clicada no visor
        let id_gotas = egui::Id::new("hsl-conta-gotas");
        if let Some(c) = super::seletor_cor::tirar_resultado(ui.ctx(), id_gotas) {
            self.cor_ui.faixa = super::seletor_cor::faixa_mais_perto([0, 1, 2].map(|k| egui::ecolor::gamma_u8_from_linear_f32(c[k])));
        }
        ui.label(egui::RichText::new("Escolha uma cor e mude só ela (ou pegue no visor com o conta-gotas).").size(11.5).color(TEXTO_FRACO));
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            for (i, (nome, graus)) in cor::FAIXAS.iter().enumerate() {
                let (r, resp) = ui.allocate_exact_size(vec2(22.0, 22.0), Sense::click());
                let a = graus.to_radians();
                let cor = cor_da_roda(a.cos(), a.sin());
                let cor = Color32::from_rgb(
                    (cor.r() as f32 * 1.4).min(235.0) as u8,
                    (cor.g() as f32 * 1.4).min(235.0) as u8,
                    (cor.b() as f32 * 1.4).min(235.0) as u8,
                );
                ui.painter().circle_filled(r.center(), 8.0, cor);
                let mexida = g.hsl[i].iter().any(|v| v.abs() > 1e-9);
                if self.cor_ui.faixa == i {
                    ui.painter().circle_stroke(r.center(), 10.5, Stroke::new(1.5, TEXTO));
                } else if mexida {
                    ui.painter().circle_stroke(r.center(), 10.5, Stroke::new(1.0, BORDA_FORTE));
                }
                if resp.on_hover_text(*nome).clicked() {
                    self.cor_ui.faixa = i;
                }
            }
            super::seletor_cor::botao_conta_gotas(ui, id_gotas);
        });
        ui.add_space(8.0);
        let f = self.cor_ui.faixa.min(cor::FAIXAS.len() - 1);
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new(cor::FAIXAS[f].0).size(12.0).color(TEXTO));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if g.hsl[f] != [0.0; 3] && ui.small_button("Zerar cor").clicked() {
                    g.hsl[f] = [0.0; 3];
                    comeco = true;
                }
            });
        });
        let largura = (ui.available_width() - 96.0).max(80.0);
        for (k, (nome, faixa)) in [("Matiz", -cor::GIRO_MAX..=cor::GIRO_MAX), ("Saturação", -100.0..=100.0), ("Luminância", -100.0..=100.0)].into_iter().enumerate() {
            ui.horizontal(|ui| {
                ui.add_sized(vec2(84.0, 18.0), egui::Label::new(egui::RichText::new(nome).size(12.0).color(TEXTO_FRACO)));
                ui.spacing_mut().slider_width = largura - 50.0;
                let r = ui.add(egui::Slider::new(&mut g.hsl[f][k], faixa).step_by(1.0));
                comeco |= comeco_de_gesto(&r);
            });
        }
        comeco
    }

    fn cor_lut(&mut self, ui: &mut Ui, c: &Clipe, g: &mut Grade) -> (bool, Option<edicao::Resultado>) {
        let mut comeco = false;
        let mut acao = None;
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Atual").size(12.0).color(TEXTO_FRACO));
            ui.label(egui::RichText::new(cor::nome_lut(&self.sessao, &g.lut)).size(12.0).color(TEXTO));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if !g.lut.is_empty() && ui.small_button("Tirar").clicked() {
                    acao = Some(cor::tirar_lut(&mut self.sessao, c.id));
                }
            });
        });
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            if ui.button("Carregar LUT…").on_hover_text("Arquivo .cube (1D ou 3D)").clicked() {
                let mut d = rfd::FileDialog::new().set_title("Carregar LUT").add_filter("LUT .cube", &["cube", "CUBE"]);
                if let Some(p) = lut::pasta_luts() {
                    d = d.set_directory(p);
                }
                if let Some(arq) = d.pick_file() {
                    acao = Some(cor::carregar_lut(&mut self.sessao, c.id, &arq));
                }
            }
            if ui.button("Abrir pasta").on_hover_text("Ponha seus .cube nesta pasta para vê-los na lista").clicked()
                && let Some(p) = lut::pasta_luts()
            {
                let _ = std::process::Command::new("explorer").arg(p).spawn();
                self.cor_ui.luts = None;
            }
        });
        if !g.lut.is_empty() {
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.add_sized(vec2(84.0, 18.0), egui::Label::new(egui::RichText::new("Intensidade").size(12.0).color(TEXTO_FRACO)));
                ui.spacing_mut().slider_width = (ui.available_width() - 60.0).max(60.0);
                let r = ui.add(egui::Slider::new(&mut g.lut_intensidade, 0.0..=100.0).step_by(1.0).suffix("%"));
                comeco |= comeco_de_gesto(&r);
            });
        }
        // a pasta do usuário, relida a cada 3 s
        let velha = self.cor_ui.luts.as_ref().is_none_or(|(t, _)| t.elapsed().as_secs() >= 3);
        if velha {
            // cada arquivo é lido uma vez (para a amostra de cores); os novos entram na próxima volta
            let antigos = self.cor_ui.luts.take().map(|l| l.1).unwrap_or_default();
            let lista = lut::pasta_luts()
                .map(|p| lut::listar(&p))
                .unwrap_or_default()
                .into_iter()
                .map(|p| {
                    let l = antigos.iter().find(|(a, _)| *a == p).map(|(_, l)| l.clone()).unwrap_or_else(|| lut::ler_arquivo(&p).ok());
                    (p, l)
                })
                .collect();
            self.cor_ui.luts = Some((Instant::now(), lista));
        }
        let lista = self.cor_ui.luts.as_ref().map(|l| l.1.clone()).unwrap_or_default();
        ui.add_space(8.0);
        rotulo(ui, "MINHAS LUTS");
        ui.add_space(4.0);
        if lista.is_empty() {
            ui.label(egui::RichText::new("Nenhuma ainda. Use \"Abrir pasta\" e copie seus arquivos .cube para lá.").size(11.5).color(TEXTO_FRACO));
        }
        let atual = cor::nome_lut(&self.sessao, &g.lut);
        for (arq, l) in lista {
            let nome = arq.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
            ui.horizontal(|ui| {
                // amostra: seis cores de referência passadas pela LUT (vazia = arquivo com erro)
                let (r, _) = ui.allocate_exact_size(vec2(48.0, 14.0), Sense::hover());
                let amostras = [[0.85, 0.62, 0.5], [0.2, 0.45, 0.75], [0.3, 0.6, 0.3], [0.9, 0.85, 0.6], [0.5, 0.5, 0.5], [0.12, 0.12, 0.14]];
                for (k, a) in amostras.iter().enumerate() {
                    let q = Rect::from_min_size(r.min + vec2(k as f32 * 8.0, 0.0), vec2(8.0, 14.0));
                    let cor = match &l {
                        Some(l) => {
                            let o = l.aplicar(*a).map(|v| (v.clamp(0.0, 1.0) * 255.0) as u8);
                            Color32::from_rgb(o[0], o[1], o[2])
                        }
                        None => SUPERFICIE_2,
                    };
                    ui.painter().rect_filled(q, 0.0, cor);
                }
                ui.painter().rect_stroke(r, 3.0, Stroke::new(1.0, BORDA), StrokeKind::Inside);
                let rot = if l.is_some() { nome.clone() } else { format!("{nome} (com erro)") };
                if ui.selectable_label(nome == atual, rot).clicked() {
                    acao = Some(cor::carregar_lut(&mut self.sessao, c.id, &arq));
                }
            });
        }
        (comeco, acao)
    }
}
