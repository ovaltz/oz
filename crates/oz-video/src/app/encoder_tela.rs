//! Tela do OZ Encoder (Converter mídia), aberta pela tela inicial: arrasta os arquivos, escolhe
//! o formato e converte em segundo plano, com a fila à mostra.

use super::*;
use crate::encoder::{self, Destino, Estado, Qualidade, Tamanho, Tipo};
use std::path::PathBuf;

pub(super) struct EncoderUi {
    pub fila: encoder::Fila,
    /// Arquivos escolhidos que ainda não entraram na fila.
    pub pendentes: Vec<PathBuf>,
    /// Formato escolhido para cada tipo (vídeo, áudio, imagem).
    pub destinos: [&'static str; 3],
    pub qualidade: Qualidade,
    pub tamanho: Tamanho,
    pub pasta: Option<PathBuf>,
    pub baixando: Option<std::sync::mpsc::Receiver<Result<PathBuf, String>>>,
    pub aviso: Option<String>,
}

impl Default for EncoderUi {
    fn default() -> Self {
        Self { fila: encoder::Fila::default(), pendentes: Vec::new(), destinos: ["mp4", "mp3", "jpg"], qualidade: Qualidade::Media, tamanho: Tamanho::Original, pasta: None, baixando: None, aviso: None }
    }
}

fn ix(t: Tipo) -> usize {
    match t {
        Tipo::Video => 0,
        Tipo::Audio => 1,
        Tipo::Imagem => 2,
    }
}

const ERRO: Color32 = Color32::from_rgb(0xE5, 0x8A, 0x6A);
const OK: Color32 = Color32::from_rgb(0x7F, 0xD1, 0x9B);

fn icone_tipo(p: &egui::Painter, c: Pos2, t: Tipo, cor: Color32) {
    let s = Stroke::new(1.4, cor);
    match t {
        Tipo::Video => {
            p.rect_stroke(Rect::from_center_size(c, vec2(18.0, 13.0)), 2.5, s, StrokeKind::Middle);
            p.add(egui::Shape::convex_polygon(vec![c + vec2(-2.5, -3.5), c + vec2(4.0, 0.0), c + vec2(-2.5, 3.5)], cor, Stroke::NONE));
        }
        Tipo::Audio => {
            for (k, h) in [4.0, 9.0, 13.0, 7.0, 10.0, 5.0].iter().enumerate() {
                let x = c.x - 7.5 + 3.0 * k as f32;
                p.line_segment([Pos2::new(x, c.y - h / 2.0), Pos2::new(x, c.y + h / 2.0)], s);
            }
        }
        Tipo::Imagem => {
            let r = Rect::from_center_size(c, vec2(18.0, 14.0));
            p.rect_stroke(r, 2.5, s, StrokeKind::Middle);
            p.circle_filled(r.left_top() + vec2(5.0, 4.5), 1.6, cor);
            p.add(egui::Shape::line(vec![r.left_bottom() + vec2(2.0, -2.0), r.center() + vec2(-1.0, 1.0), r.center() + vec2(2.0, 3.0), r.right_bottom() + vec2(-2.0, -5.0)], s));
        }
    }
}

fn titulo_secao(ui: &mut Ui, t: &str) {
    ui.label(egui::RichText::new(t).font(tema::mono(10.5)).color(ROTULO));
    ui.add_space(8.0);
}

/// Chip de formato. Devolve se foi clicado.
fn chip_formato(ui: &mut Ui, d: Destino, ativo: bool, serve: bool, largura: f32) -> bool {
    let (r, resp) = ui.allocate_exact_size(vec2(largura, 52.0), Sense::click());
    let p = ui.painter();
    let (fundo, borda) = if ativo { (SELECIONADO, Stroke::new(1.5, DESTAQUE)) } else if resp.hovered() { (SUPERFICIE_2, Stroke::new(1.0, BORDA_FORTE)) } else { (SUPERFICIE, Stroke::new(1.0, BORDA)) };
    p.rect(r, RAIO, fundo, borda, StrokeKind::Inside);
    let cor = if !serve { Color32::from_gray(0x55) } else { TEXTO };
    p.text(r.center() - vec2(0.0, 7.0), Align2::CENTER_CENTER, d.nome, tema::forte(14.0), cor);
    let sub = if d.so_audio { "só o som" } else if d.aceita.contains(&Tipo::Imagem) { "imagem" } else { "vídeo" };
    p.text(r.center() + vec2(0.0, 11.0), Align2::CENTER_CENTER, sub, egui::FontId::proportional(10.5), if serve { TEXTO_FRACO } else { Color32::from_gray(0x44) });
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, ativo, d.nome));
    resp.on_hover_text(d.dica).clicked()
}

impl OzVideo {
    pub(super) fn abrir_encoder(&mut self) {
        self.tela = Tela::Encoder;
    }

    #[cfg(test)]
    pub(super) fn encoder_adicionar_teste(&mut self, arquivos: Vec<PathBuf>) {
        self.encoder_adicionar(arquivos);
    }

    fn encoder_adicionar(&mut self, arquivos: Vec<PathBuf>) {
        let mut ignorados = 0;
        for a in arquivos {
            if encoder::tipo_de(&a).is_some() {
                if !self.encoder.pendentes.contains(&a) {
                    self.encoder.pendentes.push(a);
                }
            } else {
                ignorados += 1;
            }
        }
        self.encoder.aviso = (ignorados > 0).then(|| format!("{ignorados} arquivo(s) de um tipo que o conversor não conhece ficaram de fora."));
    }

    fn encoder_converter(&mut self) {
        let Some(ff) = encoder::achar_ffmpeg() else {
            self.encoder.aviso = Some("Falta o conversor (ffmpeg): baixe pelo botão ao lado.".into());
            return;
        };
        let (q, t, pasta) = (self.encoder.qualidade, self.encoder.tamanho, self.encoder.pasta.clone());
        for p in std::mem::take(&mut self.encoder.pendentes) {
            let Some(tipo) = encoder::tipo_de(&p) else { continue };
            if let Some(d) = encoder::destino(self.encoder.destinos[ix(tipo)]) {
                self.encoder.fila.adicionar(p, d, q, t, pasta.clone());
            }
        }
        self.encoder.aviso = None;
        self.encoder.fila.comecar(ff, {
            let ctx = self.ctx_encoder.clone();
            move || {
                if let Some(c) = &ctx {
                    c.request_repaint();
                }
            }
        });
    }

    pub(super) fn tela_encoder(&mut self, ui: &mut Ui) {
        self.ctx_encoder = Some(ui.ctx().clone());
        // arquivos soltos na janela entram na lista
        let soltos: Vec<PathBuf> = ui.ctx().input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).filter(|p| !p.as_os_str().is_empty()).collect());
        if !soltos.is_empty() {
            self.encoder_adicionar(soltos);
        }
        if let Some(rx) = &self.encoder.baixando {
            match rx.try_recv() {
                Ok(Ok(_)) => {
                    self.encoder.baixando = None;
                    self.encoder.aviso = Some("Conversor pronto.".into());
                }
                Ok(Err(e)) => {
                    self.encoder.baixando = None;
                    self.encoder.aviso = Some(e);
                }
                Err(_) => ui.ctx().request_repaint_after(std::time::Duration::from_millis(200)),
            }
        }
        let trabalhos = self.encoder.fila.copia();
        if trabalhos.iter().any(|t| matches!(t.estado, Estado::Convertendo(_))) {
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(150));
        }

        let area = ui.max_rect().shrink2(vec2(40.0, 28.0));
        let mut ui = ui.new_child(egui::UiBuilder::new().max_rect(area).layout(egui::Layout::top_down(egui::Align::Min)));
        let ui = &mut ui;
        // topo: voltar, marca e o estado da fila
        ui.horizontal(|ui| {
            if ui.add(egui::Button::new(egui::RichText::new("‹  Início").size(13.0)).frame(false)).clicked() {
                self.tela = Tela::Entrada;
            }
            ui.add_space(16.0);
            let (r, _) = ui.allocate_exact_size(vec2(28.0, 28.0), Sense::hover());
            ui.painter().rect_filled(r, 8.0, DESTAQUE);
            ui.painter().add(egui::Shape::line(vec![r.center() + vec2(-6.0, -3.0), r.center() + vec2(5.0, -3.0), r.center() + vec2(2.0, -6.0)], Stroke::new(1.6, FUNDO)));
            ui.painter().add(egui::Shape::line(vec![r.center() + vec2(6.0, 3.0), r.center() + vec2(-5.0, 3.0), r.center() + vec2(-2.0, 6.0)], Stroke::new(1.6, FUNDO)));
            ui.label(egui::RichText::new("oz encoder").font(tema::marca(18.0)));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let feitos = trabalhos.iter().filter(|t| matches!(t.estado, Estado::Pronto(_))).count();
                let ativos = trabalhos.iter().filter(|t| matches!(t.estado, Estado::Esperando | Estado::Convertendo(_))).count();
                let txt = if ativos > 0 { format!("Convertendo · faltam {ativos}") } else if feitos > 0 { format!("{feitos} pronto(s)") } else { "Converter mídia".into() };
                ui.label(egui::RichText::new(txt).color(TEXTO_FRACO));
            });
        });
        ui.add_space(20.0);

        let largura = ui.available_width();
        let lado = (largura * 0.34).clamp(300.0, 420.0);
        let lista_w = largura - lado - 20.0;
        let alto = ui.available_height();
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 20.0;
            // lista (pendentes + fila)
            ui.allocate_ui_with_layout(vec2(lista_w, alto), egui::Layout::top_down(egui::Align::Min), |ui| {
                self.encoder_lista(ui, &trabalhos, lista_w, alto);
            });
            ui.allocate_ui_with_layout(vec2(lado, alto), egui::Layout::top_down(egui::Align::Min), |ui| {
                self.encoder_opcoes(ui, lado);
            });
        });
    }

    fn encoder_lista(&mut self, ui: &mut Ui, trabalhos: &[encoder::Trabalho], largura: f32, alto: f32) {
        let vazio = self.encoder.pendentes.is_empty() && trabalhos.is_empty();
        let arrastando = ui.ctx().input(|i| !i.raw.hovered_files.is_empty());
        let alvo_h = if vazio { alto - 10.0 } else { 74.0 };
        let (r, resp) = ui.allocate_exact_size(vec2(largura, alvo_h), Sense::click());
        let p = ui.painter();
        p.rect(r, RAIO_PAINEL, if arrastando { SELECIONADO } else { PAINEL }, Stroke::new(1.0, if arrastando || resp.hovered() { BORDA_FORTE } else { BORDA }), StrokeKind::Inside);
        // tracejado por dentro: área de soltar
        let dentro = r.shrink(10.0);
        let pts = [dentro.left_top(), dentro.right_top(), dentro.right_bottom(), dentro.left_bottom(), dentro.left_top()];
        for s in pts.windows(2) {
            p.add(egui::Shape::dashed_line(&[s[0], s[1]], Stroke::new(1.0, Color32::from_gray(0x3A)), 6.0, 5.0));
        }
        if vazio {
            let c = r.center() - vec2(0.0, 30.0);
            for (k, t) in [Tipo::Video, Tipo::Audio, Tipo::Imagem].into_iter().enumerate() {
                icone_tipo(p, c + vec2(-40.0 + 40.0 * k as f32, 0.0), t, TEXTO_FRACO);
            }
            p.text(c + vec2(0.0, 40.0), Align2::CENTER_CENTER, "Arraste vídeos, áudios ou imagens para cá", tema::forte(16.0), TEXTO);
            p.text(c + vec2(0.0, 64.0), Align2::CENTER_CENTER, "ou clique para escolher · MP4, MOV, MP3, WAV, JPG, PNG, WEBP, HEIC do iPhone…", egui::FontId::proportional(12.5), TEXTO_FRACO);
        } else {
            p.text(r.center(), Align2::CENTER_CENTER, "+  Arraste mais arquivos ou clique para escolher", egui::FontId::proportional(13.0), TEXTO_FRACO);
        }
        if resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, "Escolher arquivos para converter"));
        if resp.clicked()
            && let Some(v) = rfd::FileDialog::new().set_title("Arquivos para converter").pick_files()
        {
            self.encoder_adicionar(v);
        }
        if vazio {
            return;
        }
        ui.add_space(14.0);
        let mut tirar_pendente: Option<usize> = None;
        let mut acao: Option<(u64, u8)> = None;
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 6.0;
            for (k, p) in self.encoder.pendentes.iter().enumerate() {
                let tipo = encoder::tipo_de(p).unwrap_or(Tipo::Video);
                let d = encoder::destino(self.encoder.destinos[ix(tipo)]);
                let status = "Pronto para converter".to_string();
                if linha(ui, largura, tipo, &nome_de(p), d.map(|d| d.nome), &status, TEXTO_FRACO, None, "Tirar da lista") == Some(1) {
                    tirar_pendente = Some(k);
                }
            }
            for t in trabalhos.iter().rev() {
                let (status, cor, prog) = match &t.estado {
                    Estado::Esperando => ("Na fila".to_string(), TEXTO_FRACO, None),
                    Estado::Convertendo(x) => (format!("Convertendo · {:.0}%", x * 100.0), TEXTO, Some(*x)),
                    Estado::Pronto(s) => (format!("Pronto · {}", nome_de(s)), OK, None),
                    Estado::Erro(e) => (e.clone(), ERRO, None),
                    Estado::Cancelado => ("Cancelado".into(), TEXTO_FRACO, None),
                };
                let dica = if matches!(t.estado, Estado::Esperando | Estado::Convertendo(_)) { "Cancelar" } else { "Tirar da lista" };
                let status = if matches!(t.estado, Estado::Pronto(_)) { format!("{status} · clique para abrir a pasta") } else { status };
                match linha(ui, largura, t.tipo, &nome_de(&t.entrada), Some(t.destino.nome), &status, cor, prog, dica) {
                    Some(1) if matches!(t.estado, Estado::Esperando | Estado::Convertendo(_)) => acao = Some((t.id, 1)),
                    Some(1) => acao = Some((t.id, 2)),
                    Some(2) => acao = Some((t.id, 3)),
                    _ => {}
                }
            }
        });
        if let Some(k) = tirar_pendente {
            self.encoder.pendentes.remove(k);
        }
        match acao {
            Some((id, 1)) => self.encoder.fila.cancelar(id),
            Some((id, 2)) => self.encoder.fila.tirar(id),
            Some((id, 3)) => {
                if let Some(Estado::Pronto(s)) = trabalhos.iter().find(|t| t.id == id).map(|t| t.estado.clone()) {
                    let _ = std::process::Command::new("explorer").arg(format!("/select,{}", s.display())).spawn();
                }
            }
            _ => {}
        }
    }

    fn encoder_opcoes(&mut self, ui: &mut Ui, largura: f32) {
        egui::Frame::new().fill(PAINEL).stroke(Stroke::new(1.0, BORDA)).corner_radius(RAIO_PAINEL).inner_margin(egui::Margin::same(18)).show(ui, |ui| {
            ui.set_width(largura - 36.0);
            let w = ui.available_width();
            // conversor ausente: baixar
            if encoder::achar_ffmpeg().is_none() {
                ui.label(egui::RichText::new("Falta o conversor").font(tema::forte(14.0)));
                ui.add_space(4.0);
                ui.label(egui::RichText::new("O OZ Encoder usa o ffmpeg, gratuito (cerca de 100 MB). Ele é baixado uma vez só.").small().color(TEXTO_FRACO));
                ui.add_space(8.0);
                if self.encoder.baixando.is_some() {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label("Baixando o conversor…");
                    });
                } else if ui.button("Baixar o conversor").clicked() {
                    let (tx, rx) = std::sync::mpsc::channel();
                    std::thread::spawn(move || {
                        let _ = tx.send(encoder::baixar_ffmpeg());
                    });
                    self.encoder.baixando = Some(rx);
                }
                ui.add_space(14.0);
                ui.separator();
                ui.add_space(10.0);
            }
            // um formato para cada tipo que está na lista (sem nada na lista: os três)
            let mut tipos: Vec<Tipo> = self.encoder.pendentes.iter().filter_map(|p| encoder::tipo_de(p)).collect();
            tipos.sort_by_key(|t| ix(*t));
            tipos.dedup();
            if tipos.is_empty() {
                tipos = vec![Tipo::Video, Tipo::Audio, Tipo::Imagem];
            }
            let col = 4.0;
            let cw = (w - 6.0 * (col - 1.0)) / col;
            for tipo in &tipos {
                titulo_secao(ui, &format!("{} PARA", match tipo {
                    Tipo::Video => "VÍDEOS",
                    Tipo::Audio => "ÁUDIOS",
                    Tipo::Imagem => "IMAGENS",
                }));
                let opcoes: Vec<Destino> = encoder::DESTINOS.iter().copied().filter(|d| d.aceita.contains(tipo)).collect();
                let mut escolhido = None;
                for linha in opcoes.chunks(4) {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        for d in linha {
                            if chip_formato(ui, *d, d.id == self.encoder.destinos[ix(*tipo)], true, cw) {
                                escolhido = Some(d.id);
                            }
                        }
                    });
                    ui.add_space(6.0);
                }
                if let Some(id) = escolhido {
                    self.encoder.destinos[ix(*tipo)] = id;
                }
                ui.add_space(8.0);
            }
            let so_audio = tipos.iter().all(|t| *t == Tipo::Audio) || tipos.iter().all(|t| encoder::destino(self.encoder.destinos[ix(*t)]).is_some_and(|d| d.so_audio));
            ui.add_space(10.0);
            titulo_secao(ui, "QUALIDADE");
            segmentado_largo(ui, &mut self.encoder.qualidade, &[(Qualidade::Alta, "Alta"), (Qualidade::Media, "Equilibrada"), (Qualidade::Leve, "Leve")]);
            if !so_audio {
                ui.add_space(16.0);
                titulo_secao(ui, "TAMANHO");
                segmentado_largo(ui, &mut self.encoder.tamanho, &[(Tamanho::Original, "Original"), (Tamanho::P1080, "1080p"), (Tamanho::P720, "720p")]);
            }
            ui.add_space(16.0);
            titulo_secao(ui, "SALVAR EM");
            let texto = self.encoder.pasta.as_ref().map_or("A mesma pasta do arquivo".to_string(), |p| p.display().to_string());
            ui.label(egui::RichText::new(cortar(&texto, 46)).color(TEXTO_2)).on_hover_text(&texto);
            ui.horizontal(|ui| {
                if ui.small_button("Escolher pasta…").clicked()
                    && let Some(p) = rfd::FileDialog::new().set_title("Salvar os convertidos em").pick_folder()
                {
                    self.encoder.pasta = Some(p);
                }
                if self.encoder.pasta.is_some() && ui.small_button("Mesma do arquivo").clicked() {
                    self.encoder.pasta = None;
                }
            });
            ui.add_space(20.0);
            let n = self.encoder.pendentes.len();
            let rotulo = if n == 0 { "Converter".to_string() } else { format!("Converter {n} arquivo{}", if n == 1 { "" } else { "s" }) };
            let botao = egui::Button::new(egui::RichText::new(rotulo).color(FUNDO).font(tema::forte(14.0))).fill(DESTAQUE).corner_radius(8.0).min_size(vec2(w, 40.0));
            if ui.add_enabled(n > 0, botao).clicked() {
                self.encoder_converter();
            }
            let terminados = self.encoder.fila.copia().iter().any(|t| !matches!(t.estado, Estado::Esperando | Estado::Convertendo(_)));
            if terminados {
                ui.add_space(8.0);
                if ui.small_button("Limpar os terminados").clicked() {
                    self.encoder.fila.tirar_terminados();
                }
            }
            if let Some(a) = &self.encoder.aviso {
                ui.add_space(10.0);
                ui.label(egui::RichText::new(a).small().color(ERRO));
            }
        });
    }
}

fn nome_de(p: &std::path::Path) -> String {
    p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()
}

/// Uma linha da lista. Devolve 1 (botão ✕/cancelar) ou 2 (clique na linha: abrir pasta).
#[allow(clippy::too_many_arguments)]
fn linha(ui: &mut Ui, largura: f32, tipo: Tipo, nome: &str, para: Option<&str>, status: &str, cor: Color32, progresso: Option<f32>, dica_x: &str) -> Option<u8> {
    let (r, resp) = ui.allocate_exact_size(vec2(largura, 54.0), Sense::click());
    let p = ui.painter();
    p.rect(r, RAIO, if resp.hovered() { SUPERFICIE_2 } else { PAINEL }, Stroke::new(1.0, BORDA), StrokeKind::Inside);
    icone_tipo(p, Pos2::new(r.left() + 26.0, r.center().y), tipo, TEXTO_FRACO);
    p.text(Pos2::new(r.left() + 52.0, r.top() + 18.0), Align2::LEFT_CENTER, cortar(nome, 60), tema::forte(13.0), TEXTO);
    p.text(Pos2::new(r.left() + 52.0, r.top() + 37.0), Align2::LEFT_CENTER, cortar(status, 80), egui::FontId::proportional(11.5), cor);
    if let Some(d) = para {
        let g = p.layout_no_wrap(format!("→ {d}"), tema::mono(11.0), TEXTO_2);
        let caixa = Rect::from_min_size(Pos2::new(r.right() - 64.0 - g.size().x, r.center().y - 11.0), g.size() + vec2(14.0, 8.0));
        p.rect_filled(caixa, 5.0, SUPERFICIE);
        p.galley(caixa.min + vec2(7.0, 4.0), g, TEXTO_2);
    }
    if let Some(x) = progresso {
        let barra = Rect::from_min_size(Pos2::new(r.left() + 52.0, r.bottom() - 6.0), vec2((r.width() - 120.0) * x, 2.5));
        p.rect_filled(Rect::from_min_size(barra.min, vec2(r.width() - 120.0, 2.5)), 1.0, SUPERFICIE);
        p.rect_filled(barra, 1.0, DESTAQUE);
    }
    let x = Rect::from_center_size(Pos2::new(r.right() - 26.0, r.center().y), vec2(26.0, 26.0));
    let rx = ui.interact(x, ui.id().with(("enc-x", nome, status)), Sense::click());
    let px = ui.painter();
    if rx.hovered() {
        px.rect_filled(x, 6.0, SELECIONADO);
    }
    let c = x.center();
    let cx = if rx.hovered() { TEXTO } else { TEXTO_FRACO };
    px.line_segment([c + vec2(-4.0, -4.0), c + vec2(4.0, 4.0)], Stroke::new(1.4, cx));
    px.line_segment([c + vec2(4.0, -4.0), c + vec2(-4.0, 4.0)], Stroke::new(1.4, cx));
    rx.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, format!("{dica_x} {nome}")));
    if rx.on_hover_text(dica_x).clicked() {
        return Some(1);
    }
    if resp.clicked() {
        return Some(2);
    }
    None
}
