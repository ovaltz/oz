//! Tela de entrada no visual do protótipo v2: fundo quase preto, marca "oz vídeo" na fonte da
//! marca, cartões em painéis com cantos de 10 px e tons de cinza. A ação principal é
//! "Novo projeto" (painel grande à esquerda, botão claro); Abrir, Exemplo, Cortes e
//! Configurações ficam à direita, e os Recentes em grade embaixo.

use super::*;

const RAIO: f32 = 10.0;

/// Os formatos da entrada: os três do projeto, 4:5 (tamanho livre 1080×1350) e Personalizado.
#[derive(Clone, Copy, PartialEq)]
enum Opcao {
    Pronto(projeto::Formato),
    QuatroCinco,
    Livre,
}

impl Opcao {
    fn rotulo(self) -> &'static str {
        match self {
            Opcao::Pronto(projeto::Formato::Horizontal) => "16:9",
            Opcao::Pronto(projeto::Formato::Vertical) => "9:16",
            Opcao::Pronto(projeto::Formato::Quadrado) => "1:1",
            Opcao::Pronto(_) | Opcao::Livre => "Personalizado",
            Opcao::QuatroCinco => "4:5",
        }
    }
    fn uso(self) -> &'static str {
        match self {
            Opcao::Pronto(f) => f.uso(),
            Opcao::QuatroCinco => "Feed retrato",
            Opcao::Livre => "Você escolhe",
        }
    }
}

fn painel(ui: &mut Ui, conteudo: impl FnOnce(&mut Ui)) -> egui::Response {
    egui::Frame::new().fill(PAINEL).stroke(Stroke::new(1.0, BORDA)).corner_radius(RAIO).inner_margin(18.0).show(ui, |ui| {
        ui.set_width(ui.available_width());
        conteudo(ui)
    })
    .response
}

fn titulo_secao(ui: &mut Ui, t: &str) {
    ui.label(egui::RichText::new(t).font(tema::mono(10.5)).color(ROTULO));
}

impl OzVideo {
    pub(super) fn tela_entrada_v2(&mut self, ui: &mut Ui) {
        let area = ui.max_rect();
        ui.painter().rect_filled(area, 0.0, FUNDO);
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            let largura = 1040.0_f32.min(ui.available_width() - 48.0).max(320.0);
            let sobra = ((ui.available_width() - largura) / 2.0).max(0.0);
            ui.horizontal(|ui| {
                ui.add_space(sobra);
                ui.vertical(|ui| {
                    ui.set_width(largura);
                    ui.add_space(40.0);
                    self.cabecalho_entrada(ui);
                    ui.add_space(28.0);
                    let col_dir = 300.0_f32.min(largura * 0.34);
                    let lado_a_lado = largura >= 760.0;
                    if lado_a_lado {
                        ui.horizontal_top(|ui| {
                            ui.spacing_mut().item_spacing.x = 16.0;
                            ui.vertical(|ui| {
                                ui.set_width(largura - col_dir - 16.0);
                                self.painel_novo_projeto(ui);
                            });
                            ui.vertical(|ui| {
                                ui.set_width(col_dir);
                                self.acoes_entrada(ui);
                            });
                        });
                    } else {
                        self.painel_novo_projeto(ui);
                        ui.add_space(16.0);
                        self.acoes_entrada(ui);
                    }
                    ui.add_space(28.0);
                    self.recentes_entrada(ui, largura);
                    if let Some(a) = &self.aviso {
                        ui.add_space(12.0);
                        ui.label(egui::RichText::new(a).small().color(Color32::from_rgb(0xE5, 0x8A, 0x6A)));
                    }
                    ui.add_space(40.0);
                });
            });
        });
    }

    fn cabecalho_entrada(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            let (r, _) = ui.allocate_exact_size(vec2(34.0, 34.0), Sense::hover());
            ui.painter().rect_filled(r, 9.0, DESTAQUE);
            let c = r.center();
            ui.painter().add(egui::Shape::convex_polygon(vec![c + vec2(-3.5, -6.0), c + vec2(-3.5, 6.0), c + vec2(6.0, 0.0)], FUNDO, Stroke::NONE));
            ui.add_space(4.0);
            ui.label(egui::RichText::new("oz vídeo").font(tema::marca(28.0)).color(TEXTO));
        });
    }

    fn painel_novo_projeto(&mut self, ui: &mut Ui) {
        painel(ui, |ui| {
            ui.label(egui::RichText::new("Novo projeto").font(tema::forte(18.0)).color(TEXTO));
            ui.add_space(2.0);
            ui.label(egui::RichText::new("Escolha o formato. Dá para mudar depois nas configurações do projeto.").size(12.0).color(TEXTO_FRACO));
            ui.add_space(14.0);
            let opcoes = [
                Opcao::Pronto(projeto::Formato::Horizontal),
                Opcao::Pronto(projeto::Formato::Vertical),
                Opcao::Pronto(projeto::Formato::Quadrado),
                Opcao::QuatroCinco,
                Opcao::Livre,
            ];
            let id_livre = egui::Id::new("entrada-v2-livre");
            let marcou_livre: bool = ui.ctx().data(|d| d.get_temp(id_livre)).unwrap_or(false);
            let atual = match self.escolha.formato {
                projeto::Formato::Personalizado(..) if marcou_livre => Opcao::Livre,
                projeto::Formato::Personalizado(1080, 1350) => Opcao::QuatroCinco,
                projeto::Formato::Personalizado(..) => Opcao::Livre,
                f => Opcao::Pronto(f),
            };
            let n = opcoes.len() as f32;
            let w = ((ui.available_width() - 8.0 * (n - 1.0)) / n).max(80.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
                for o in opcoes {
                    let (tw, th) = match o {
                        Opcao::Pronto(f) => f.tamanho(),
                        Opcao::QuatroCinco => (1080, 1350),
                        Opcao::Livre => self.escolha.livre,
                    };
                    if cartao_formato_v2(ui, o, (tw, th), self.escolha.fps, atual == o, w).clicked() {
                        ui.ctx().data_mut(|d| d.insert_temp(id_livre, o == Opcao::Livre));
                        self.escolha.formato = match o {
                            Opcao::Pronto(f) => f,
                            Opcao::QuatroCinco => projeto::Formato::personalizado(1080, 1350),
                            Opcao::Livre => projeto::Formato::personalizado(self.escolha.livre.0, self.escolha.livre.1),
                        };
                    }
                }
            });
            if atual == Opcao::Livre {
                ui.add_space(10.0);
                ui.horizontal_wrapped(|ui| {
                    let (mut w, mut h) = self.escolha.livre;
                    ui.label(egui::RichText::new("Largura").color(TEXTO_FRACO));
                    let a = ui.add(egui::DragValue::new(&mut w).range(16..=8192).speed(2.0).suffix(" px"));
                    ui.label(egui::RichText::new("×").color(ROTULO));
                    ui.label(egui::RichText::new("Altura").color(TEXTO_FRACO));
                    let b = ui.add(egui::DragValue::new(&mut h).range(16..=8192).speed(2.0).suffix(" px"));
                    if a.changed() || b.changed() {
                        self.escolha.livre = (w, h);
                    }
                    for (nome, tam) in [("21:9 · 2560×1080", (2560, 1080)), ("4K · 3840×2160", (3840, 2160)), ("2K vertical · 1440×2560", (1440, 2560))] {
                        if aba(ui, nome, self.escolha.livre == tam).clicked() {
                            self.escolha.livre = tam;
                        }
                    }
                    let f = projeto::Formato::personalizado(self.escolha.livre.0, self.escolha.livre.1);
                    self.escolha.formato = f;
                    self.escolha.livre = f.tamanho();
                });
            }
            ui.add_space(16.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(egui::RichText::new("Nome").color(TEXTO_FRACO));
                ui.add(egui::TextEdit::singleline(&mut self.escolha.nome).desired_width(220.0));
                ui.add_space(8.0);
                for fps in [24.0, 30.0, 60.0] {
                    if aba(ui, &format!("{fps:.0} FPS"), self.escolha.fps == fps).clicked() {
                        self.escolha.fps = fps;
                    }
                }
            });
            ui.add_space(10.0);
            // onde o projeto nasce (a pasta dele e a da mídia ficam lá dentro)
            ui.horizontal_wrapped(|ui| {
                ui.label(egui::RichText::new("Salvar em").color(TEXTO_FRACO));
                let raiz = pasta_projeto::raiz_escolhida();
                let texto = raiz.as_ref().map_or("—".to_string(), |p| p.display().to_string());
                ui.label(egui::RichText::new(cortar(&texto, 52)).color(TEXTO_2)).on_hover_text(&texto);
                if ui.small_button("Escolher pasta…").clicked()
                    && let Some(p) = rfd::FileDialog::new().set_title("Pasta dos projetos").pick_folder()
                {
                    pasta_projeto::lembrar_raiz(&p);
                }
                if raiz != pasta_projeto::raiz_padrao() && ui.small_button("Voltar ao padrão").on_hover_text("Documentos\\OZ Vídeo").clicked()
                    && let Some(p) = pasta_projeto::raiz_padrao()
                {
                    pasta_projeto::lembrar_raiz(&p);
                }
            });
            ui.add_space(16.0);
            let criar = egui::Button::new(egui::RichText::new("Criar projeto").color(FUNDO).font(tema::forte(14.0))).fill(DESTAQUE).corner_radius(8.0).min_size(vec2(160.0, 36.0));
            if ui.add(criar).clicked() {
                self.criar_projeto();
            }
        });
    }

    fn acoes_entrada(&mut self, ui: &mut Ui) {
        ui.spacing_mut().item_spacing.y = 8.0;
        let acoes: [(&str, &str, u8); 4] = [
            ("Abrir projeto…  Ctrl+O", "Um arquivo .ozvideo do computador", 0),
            ("Converter mídia", "Vídeo, áudio e imagem: MP4, MP3, JPG, PNG, WEBP, HEIC do iPhone…", 1),
            ("Achar cortes num vídeo longo", "Podcast ou live: os melhores momentos em 9:16 com legenda", 2),
            ("Configurações", "Placa de vídeo, pastas e preferências", 3),
        ];
        for (nome, dica, k) in acoes {
            if cartao_acao(ui, nome, dica, k).clicked() {
                match k {
                    0 => self.dialogo_abrir(),
                    1 => self.abrir_encoder(),
                    2 => self.abrir_cortes(),
                    _ => self.abrir_configuracoes(),
                }
            }
        }
    }

    fn recentes_entrada(&mut self, ui: &mut Ui, largura: f32) {
        titulo_secao(ui, "RECENTES");
        ui.add_space(10.0);
        let recentes = projeto::recentes();
        if recentes.is_empty() {
            ui.label(egui::RichText::new("Nenhum projeto ainda. Crie um novo acima ou abra o exemplo.").color(TEXTO_FRACO));
            return;
        }
        let colunas = ((largura + 12.0) / 212.0).floor().clamp(1.0, 5.0);
        let w = (largura - 12.0 * (colunas - 1.0)) / colunas;
        let mut abrir: Option<std::path::PathBuf> = None;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(12.0, 12.0);
            for p in recentes.iter().take(10) {
                if cartao_recente(ui, p, w).clicked() {
                    abrir = Some(p.clone());
                }
            }
        });
        if let Some(p) = abrir {
            self.abrir_projeto(&p);
        }
    }
}

/// Cartão de formato: ícone do formato na proporção, nome curto, resolução · FPS e uso.
fn cartao_formato_v2(ui: &mut Ui, o: Opcao, (w, h): (u32, u32), fps: f64, escolhido: bool, largura: f32) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(vec2(largura, 132.0), Sense::click());
    let p = ui.painter();
    let (fundo, borda) = if escolhido {
        (SELECIONADO, Stroke::new(1.5, DESTAQUE))
    } else if resp.hovered() {
        (SUPERFICIE, Stroke::new(1.0, BORDA_FORTE))
    } else {
        (SUPERFICIE, Stroke::new(1.0, BORDA))
    };
    p.rect(r, RAIO, fundo, borda, StrokeKind::Inside);
    let escala = 44.0 / w.max(h).max(1) as f32;
    let forma = Rect::from_center_size(Pos2::new(r.center().x, r.top() + 38.0), vec2((w as f32 * escala).max(8.0), (h as f32 * escala).max(8.0)));
    let cor_forma = if escolhido { DESTAQUE } else { TEXTO_FRACO };
    if o == Opcao::Livre {
        // tracejado: o tamanho é livre
        let pts = [forma.left_top(), forma.right_top(), forma.right_bottom(), forma.left_bottom(), forma.left_top()];
        for s in pts.windows(2) {
            p.add(egui::Shape::dashed_line(&[s[0], s[1]], Stroke::new(1.3, cor_forma), 4.0, 3.0));
        }
    } else {
        p.rect_stroke(forma, 3.0, Stroke::new(1.5, cor_forma), StrokeKind::Inside);
    }
    p.text(Pos2::new(r.center().x, r.top() + 78.0), Align2::CENTER_CENTER, o.rotulo(), tema::forte(13.5), TEXTO);
    p.text(Pos2::new(r.center().x, r.top() + 97.0), Align2::CENTER_CENTER, format!("{w}×{h} · {fps:.0} FPS"), tema::mono(10.0), TEXTO_FRACO);
    p.text(Pos2::new(r.center().x, r.top() + 114.0), Align2::CENTER_CENTER, o.uso(), egui::FontId::proportional(10.5), ROTULO);
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let nome = o.rotulo();
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, nome));
    resp
}

/// Desenho do ícone de cada ação, dentro de um quadrado arredondado.
fn icone_acao(p: &egui::Painter, r: Rect, k: u8, cor: Color32) {
    let c = r.center();
    let s = Stroke::new(1.5, cor);
    match k {
        // pasta abrindo
        0 => {
            p.add(egui::Shape::line(vec![c + vec2(-8.0, 6.0), c + vec2(-8.0, -6.0), c + vec2(-3.0, -6.0), c + vec2(-1.0, -4.0), c + vec2(7.0, -4.0), c + vec2(7.0, -1.0)], s));
            p.add(egui::Shape::closed_line(vec![c + vec2(-8.0, 6.0), c + vec2(-5.0, -1.0), c + vec2(10.0, -1.0), c + vec2(7.0, 6.0)], s));
        }
        // duas setas: converter
        1 => {
            p.add(egui::Shape::line(vec![c + vec2(-8.0, -3.0), c + vec2(7.0, -3.0), c + vec2(3.5, -6.5)], s));
            p.add(egui::Shape::line(vec![c + vec2(8.0, 3.0), c + vec2(-7.0, 3.0), c + vec2(-3.5, 6.5)], s));
        }
        // tesoura (cortes)
        2 => {
            p.circle_stroke(c + vec2(-5.0, 5.0), 3.0, s);
            p.circle_stroke(c + vec2(5.0, 5.0), 3.0, s);
            p.line_segment([c + vec2(-3.0, 3.0), c + vec2(6.0, -8.0)], s);
            p.line_segment([c + vec2(3.0, 3.0), c + vec2(-6.0, -8.0)], s);
        }
        // engrenagem
        _ => {
            for k in 0..8 {
                let a = k as f32 * std::f32::consts::TAU / 8.0;
                let d = vec2(a.cos(), a.sin());
                p.line_segment([c + d * 6.5, c + d * 9.0], Stroke::new(2.2, cor));
            }
            p.circle_stroke(c, 6.5, s);
            p.circle_stroke(c, 2.5, s);
        }
    }
}

/// Cartão de ação (Abrir, Exemplo, Cortes, Configurações): ícone, título e uma linha de explicação.
fn cartao_acao(ui: &mut Ui, nome: &str, dica: &str, k: u8) -> egui::Response {
    let largura = ui.available_width();
    let texto_x = 64.0;
    let galeria = ui.painter().layout(dica.to_string(), egui::FontId::proportional(11.5), TEXTO_FRACO, largura - texto_x - 32.0);
    let altura = (40.0 + galeria.size().y).max(64.0);
    let (r, resp) = ui.allocate_exact_size(vec2(largura, altura), Sense::click());
    let p = ui.painter();
    let (fundo, borda) = if resp.hovered() { (SUPERFICIE, Stroke::new(1.0, BORDA_FORTE)) } else { (PAINEL, Stroke::new(1.0, BORDA)) };
    p.rect(r, RAIO, fundo, borda, StrokeKind::Inside);
    let caixa = Rect::from_min_size(Pos2::new(r.left() + 14.0, r.center().y - 18.0), vec2(36.0, 36.0));
    p.rect_filled(caixa, 8.0, if resp.hovered() { SELECIONADO } else { SUPERFICIE_2 });
    icone_acao(p, caixa, k, if resp.hovered() { TEXTO } else { TEXTO_2 });
    let topo = r.center().y - (19.0 + galeria.size().y) / 2.0;
    p.text(Pos2::new(r.left() + texto_x, topo), Align2::LEFT_TOP, nome, tema::forte(13.0), TEXTO);
    p.galley(Pos2::new(r.left() + texto_x, topo + 19.0), galeria, TEXTO_FRACO);
    p.text(Pos2::new(r.right() - 16.0, r.center().y), Align2::RIGHT_CENTER, "›", egui::FontId::proportional(16.0), if resp.hovered() { TEXTO } else { ROTULO });
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let n = nome.to_string();
    resp.widget_info(move || egui::WidgetInfo::labeled(egui::WidgetType::Button, true, n.clone()));
    resp
}

/// Data de modificação do arquivo, como "14/11/2026".
fn data_do_arquivo(p: &std::path::Path) -> String {
    let Ok(t) = std::fs::metadata(p).and_then(|m| m.modified()) else { return String::new() };
    let Ok(d) = t.duration_since(std::time::UNIX_EPOCH) else { return String::new() };
    // dias desde 1970 → data civil (algoritmo de Howard Hinnant)
    let z = (d.as_secs() / 86_400) as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let dia = doy - (153 * mp + 2) / 5 + 1;
    let mes = if mp < 10 { mp + 3 } else { mp - 9 };
    let ano = yoe + era * 400 + i64::from(mes <= 2);
    format!("{dia:02}/{mes:02}/{ano}")
}

/// Cartão de projeto recente: área de miniatura (o projeto não guarda imagem, então mostra a
/// inicial do nome), nome e data.
fn cartao_recente(ui: &mut Ui, caminho: &std::path::Path, largura: f32) -> egui::Response {
    let nome = caminho.file_stem().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    let alt_mini = largura * 9.0 / 16.0;
    let (r, resp) = ui.allocate_exact_size(vec2(largura, alt_mini + 52.0), Sense::click());
    let p = ui.painter();
    let borda = if resp.hovered() { Stroke::new(1.0, BORDA_FORTE) } else { Stroke::new(1.0, BORDA) };
    p.rect(r, RAIO, PAINEL, borda, StrokeKind::Inside);
    let mini = Rect::from_min_size(r.min + vec2(6.0, 6.0), vec2(largura - 12.0, alt_mini - 6.0));
    p.rect_filled(mini, 7.0, if resp.hovered() { SELECIONADO } else { SUPERFICIE });
    match miniatura_projeto::textura(ui.ctx(), caminho) {
        Some(t) => {
            // a imagem cobre a área mantendo a proporção (corta as sobras)
            let [w, h] = t.size();
            let (ra, ia) = (mini.width() / mini.height(), w as f32 / h.max(1) as f32);
            let uv = if ia > ra { let f = ra / ia; Rect::from_min_max(Pos2::new(0.5 - f / 2.0, 0.0), Pos2::new(0.5 + f / 2.0, 1.0)) } else { let f = ia / ra; Rect::from_min_max(Pos2::new(0.0, 0.5 - f / 2.0), Pos2::new(1.0, 0.5 + f / 2.0)) };
            egui::Image::new((t.id(), mini.size())).uv(uv).corner_radius(7.0).tint(if resp.hovered() { Color32::WHITE } else { Color32::from_gray(225) }).paint_at(ui, mini);
        }
        None => {
            // sem miniatura (projeto salvo antes desta versão): ícone de filme
            let c = mini.center();
            let cor = BORDA_FORTE;
            p.rect_stroke(Rect::from_center_size(c, vec2(34.0, 24.0)), 4.0, Stroke::new(1.5, cor), StrokeKind::Middle);
            p.add(egui::Shape::convex_polygon(vec![c + vec2(-4.0, -6.0), c + vec2(7.0, 0.0), c + vec2(-4.0, 6.0)], cor, Stroke::NONE));
        }
    }
    let galeria = p.layout_no_wrap(cortar(&nome, 28), tema::forte(12.5), TEXTO);
    p.galley(Pos2::new(r.left() + 12.0, mini.bottom() + 10.0), galeria, TEXTO);
    p.text(Pos2::new(r.left() + 12.0, mini.bottom() + 30.0), Align2::LEFT_TOP, data_do_arquivo(caminho), tema::mono(10.0), ROTULO);
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let dica = caminho.display().to_string();
    resp.widget_info(move || egui::WidgetInfo::labeled(egui::WidgetType::Button, true, nome.clone()));
    resp.on_hover_text(dica)
}

#[cfg(test)]
mod testes {
    use super::*;
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable;

    fn entrada(tamanho: egui::Vec2) -> Harness<'static, OzVideo> {
        let mut h = Harness::builder().with_size(tamanho).build_eframe(|cc| OzVideo::new(cc));
        h.run_steps(2);
        h.state_mut().tela = Tela::Entrada;
        h.run_steps(3);
        h
    }

    #[test]
    fn entrada_v2_tem_as_acoes_e_cria_no_4_5() {
        let mut h = entrada(egui::vec2(1440.0, 900.0));
        for rotulo in ["Novo projeto", "16:9", "9:16", "1:1", "4:5", "Personalizado", "Converter mídia", "Achar cortes num vídeo longo", "Configurações", "RECENTES", "Criar projeto"] {
            let _ = h.get_by_label(rotulo);
        }
        h.get_by_label("4:5").click();
        h.run_steps(2);
        assert_eq!(h.state().escolha.formato, projeto::Formato::Personalizado(1080, 1350));
        h.get_by_label("Criar projeto").click();
        h.run_steps(3);
        let q = h.state().sessao.active_sequence().expect("projeto criado");
        assert_eq!((q.settings.width, q.settings.height), (1080, 1350));
    }

    #[test]
    fn entrada_v2_cabe_numa_janela_estreita() {
        let mut h = entrada(egui::vec2(700.0, 700.0));
        h.get_by_label("Criar projeto").click();
        h.run_steps(3);
        assert!(h.state().tela == Tela::Editor);
    }

    #[test]
    fn data_civil() {
        // 1970-01-01 não tem arquivo: só confere que um arquivo existente dá uma data dd/mm/aaaa
        let d = data_do_arquivo(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml").as_path());
        assert_eq!(d.len(), 10);
        assert_eq!(&d[2..3], "/");
    }

    // Imagem da tela: o egui_kittest daqui está sem o recurso "wgpu" (render/snapshot); ligar
    // exigiria mudar dependências. Fica para quando o dono autorizar.
}
