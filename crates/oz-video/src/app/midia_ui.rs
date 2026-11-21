//! Painel Mídia (como no protótipo v2): grade de cartões com miniatura 16:10, a duração no canto
//! e o nome embaixo; pastas por cima. Importar só traz para cá (não põe na timeline); para a
//! timeline a mídia vai arrastando o cartão (com fantasma no tempo de destino) ou com dois cliques
//! (no cursor). As miniaturas são montadas nas threads do servidor de quadros e guardadas aqui.

use super::*;
use filmcraft_project::{BinId, ItemId, ItemKind};

/// O que se arrasta de um painel para a timeline.
#[derive(Clone)]
pub(super) enum Carga {
    Item(ItemId),
    Preset(packs::Preset),
}

pub(super) struct EstadoMidia {
    /// Miniatura pronta de cada arquivo (as que ainda não chegaram ficam pedidas ao servidor).
    pub miniaturas: HashMap<ItemId, TextureHandle>,
    /// Lista em vez de grade.
    pub em_lista: bool,
    /// Largura desejada dos cartões (zoom da grade); `None` = padrão.
    pub tamanho: Option<f32>,
    /// Prévia ao passar o mouse: quadros pequenos já prontos de cada mídia (um por fatia).
    pub previa: HashMap<(ItemId, usize), TextureHandle>,
    salvo: Option<f32>,
}

impl Default for EstadoMidia {
    fn default() -> Self {
        let (em_lista, tamanho) = carregar_pref();
        Self { miniaturas: HashMap::new(), em_lista, tamanho, salvo: tamanho, previa: HashMap::new() }
    }
}

impl EstadoMidia {
    pub fn tamanho(&self) -> f32 {
        self.tamanho.unwrap_or(TAMANHO_PADRAO)
    }
    fn tamanho_mudou(&mut self) -> bool {
        let m = self.salvo != self.tamanho;
        self.salvo = self.tamanho;
        m
    }
}

/// Quantos quadros a prévia ao passar o mouse usa por mídia (pedidos na primeira passada).
pub(super) const QUADROS_PREVIA: usize = 16;

/// Qual fatia da prévia mostrar para o mouse em `frac` (0 = borda esquerda, 1 = direita).
pub(super) fn fatia_do_mouse(frac: f32, n: usize) -> usize {
    ((frac.clamp(0.0, 1.0) * n as f32).floor() as usize).min(n.saturating_sub(1))
}

/// O tempo da mídia mostrado na fatia `k` (o meio dela).
pub(super) fn tempo_da_fatia(dur: Tick, k: usize, n: usize) -> Tick {
    Tick(((k as f64 + 0.5) / n.max(1) as f64 * dur.0 as f64) as i64)
}

/// Largura dos cartões: de ~5 colunas pequenas a 1 grande.
pub(super) const TAMANHO_MIN: f32 = 56.0;
pub(super) const TAMANHO_MAX: f32 = 420.0;
const TAMANHO_PADRAO: f32 = 120.0;

/// Quantas colunas cabem com cartões de `tamanho` px, e a largura de cada uma (enchendo a linha).
pub(super) fn colunas_da_grade(largura: f32, gap: f32, tamanho: f32) -> (usize, f32) {
    let n = (((largura + gap) / (tamanho + gap)).floor() as usize).clamp(1, 6);
    (n, ((largura - gap * (n as f32 - 1.0)) / n as f32).floor().max(40.0))
}

fn arquivo_pref() -> Option<std::path::PathBuf> {
    if cfg!(test) {
        return None;
    }
    std::env::var("APPDATA").ok().map(|a| std::path::PathBuf::from(a).join("oz-video").join("midia.json"))
}

fn carregar_pref() -> (bool, Option<f32>) {
    let v = arquivo_pref().and_then(|a| std::fs::read_to_string(a).ok()).and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok()).unwrap_or_default();
    (v["lista"].as_bool().unwrap_or(false), v["tamanho"].as_f64().map(|t| (t as f32).clamp(TAMANHO_MIN, TAMANHO_MAX)))
}

fn salvar_pref(e: &EstadoMidia) {
    let Some(a) = arquivo_pref() else { return };
    if let Some(p) = a.parent() {
        let _ = std::fs::create_dir_all(p);
    }
    let _ = std::fs::write(a, json!({"lista": e.em_lista, "tamanho": e.tamanho}).to_string());
}

#[derive(Clone, Copy)]
enum Icone {
    Grade,
    Lista,
}

/// Botão quadrado com ícone desenhado no app (cantos de 6 px; o ativo com fundo mais claro).
fn botao_icone(ui: &mut Ui, icone: Icone, ativo: bool, dica: &str) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(vec2(24.0, 22.0), Sense::click());
    let p = ui.painter();
    let fundo = if ativo { SUPERFICIE_2 } else if resp.hovered() { SUPERFICIE } else { Color32::TRANSPARENT };
    p.rect(r, 6.0, fundo, Stroke::new(1.0, if ativo { BORDA_FORTE } else { Color32::TRANSPARENT }), StrokeKind::Inside);
    let cor = if ativo { TEXTO } else if resp.hovered() { TEXTO_2 } else { TEXTO_FRACO };
    let c = r.center();
    match icone {
        Icone::Grade => {
            for (dx, dy) in [(-3.5, -3.5), (3.5, -3.5), (-3.5, 3.5), (3.5, 3.5)] {
                p.rect_filled(Rect::from_center_size(c + vec2(dx, dy), vec2(5.0, 5.0)), 1.5, cor);
            }
        }
        Icone::Lista => {
            for dy in [-4.0, 0.0, 4.0] {
                p.rect_filled(Rect::from_center_size(c + vec2(-5.0, dy), vec2(2.0, 2.0)), 0.5, cor);
                p.hline((c.x - 2.5)..=(c.x + 6.5), c.y + dy, Stroke::new(1.5, cor));
            }
        }
    }
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, dica));
    resp.on_hover_text(dica)
}

pub(super) enum AcaoMidia {
    Colocar(ItemId),
    Mover(ItemId, Option<BinId>),
    Renomear(BinId, String),
    Apagar(BinId),
}

#[derive(Clone, Copy, PartialEq)]
enum TipoMidia {
    Video,
    Imagem,
    Audio,
    Motion,
}

impl OzVideo {
    /// Importa os arquivos só para o painel Mídia (motion vai para o cursor, pack instala) e
    /// mostra o painel. Usado pelo Ctrl+I, Arquivo › Importar e arrastar arquivos para a janela.
    pub(super) fn importar_arquivos(&mut self, caminhos: Vec<String>) {
        let mut algum = false;
        for caminho in caminhos {
            let minusc = caminho.to_ascii_lowercase();
            if minusc.ends_with(&format!(".{}", packs::EXTENSAO_PACK)) {
                self.importar_pack(std::path::Path::new(&caminho));
                continue;
            }
            let r = if minusc.ends_with(".ozmotion") {
                // motion continua indo para o cursor (é um gráfico do projeto, não um arquivo de mídia)
                edicao::importar(&mut self.sessao, &caminho, self.cursor).map(|_| ())
            } else {
                algum = true;
                edicao::importar_para_midia(&mut self.sessao, &caminho).map(|_| ())
            };
            if let Err(e) = r {
                self.aviso = Some(format!("Não consegui importar {caminho}: {e}"));
            }
        }
        self.recarregar();
        if algum {
            self.mostrar_aba(AbaEsquerda::Midia);
            // cópia para a pasta do projeto, em segundo plano
            self.organizar_midia();
        }
    }

    pub(super) fn arquivos_soltos(&mut self, ctx: &egui::Context) {
        let soltos: Vec<String> = ctx.input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_string_lossy().to_string()).filter(|p| !p.is_empty()).collect());
        if !soltos.is_empty() {
            self.importar_arquivos(soltos);
        }
    }

    pub(super) fn dialogo_importar(&mut self) {
        let arquivos = rfd::FileDialog::new()
            .set_title("Importar mídia")
            .add_filter("Vídeo, áudio, imagem e motion", &["mp4", "mov", "mkv", "webm", "avi", "mp3", "wav", "m4a", "aac", "flac", "png", "jpg", "jpeg", "webp", "ozmotion"])
            .pick_files()
            .unwrap_or_default();
        self.importar_arquivos(arquivos.iter().map(|a| a.to_string_lossy().to_string()).collect());
    }

    fn tipo_midia(&self, item: ItemId) -> Option<(TipoMidia, Tick)> {
        let pi = self.sessao.project.item(item)?;
        let ItemKind::Media(m) = &pi.kind else { return None };
        let tipo = if modelo::caminho_motion(&self.sessao.project, item).is_some() {
            TipoMidia::Motion
        } else if m.info.has_video() && (m.info.duration.0 <= 0 || m.info.kind == filmcraft_media::MediaKind::Still) {
            TipoMidia::Imagem
        } else if m.info.has_video() {
            TipoMidia::Video
        } else {
            TipoMidia::Audio
        };
        Some((tipo, pi.duration()))
    }

    /// Um quadro da prévia ao passar o mouse. Na primeira passada pede todas as fatias ao
    /// servidor de quadros (montadas fora da tela, pequenas); depois ficam guardadas aqui.
    fn quadro_previa(&mut self, ctx: &egui::Context, item: ItemId, k: usize, dur: Tick) -> Option<TextureHandle> {
        if let Some(t) = self.midia_ui.previa.get(&(item, k)) {
            return Some(t.clone());
        }
        let mut pronta = None;
        for j in 0..QUADROS_PREVIA {
            if self.midia_ui.previa.contains_key(&(item, j)) {
                continue;
            }
            if let Some(img) = self.quadros.miniatura_item(&self.sessao, item, tempo_da_fatia(dur, j, QUADROS_PREVIA), 200.0) {
                let tex = ctx.load_texture(format!("previa{}-{j}", item.0), quadros::para_tela(&img), TextureOptions::LINEAR);
                if j == k {
                    pronta = Some(tex.clone());
                }
                self.midia_ui.previa.insert((item, j), tex);
            }
        }
        if pronta.is_none() {
            ctx.request_repaint_after(std::time::Duration::from_millis(60));
            // enquanto não chega, a fatia pronta mais perto
            return (0..QUADROS_PREVIA).filter_map(|j| self.midia_ui.previa.get(&(item, j)).map(|t| (j.abs_diff(k), t.clone()))).min_by_key(|(d, _)| *d).map(|(_, t)| t);
        }
        pronta
    }

    /// Miniatura do arquivo (pede ao servidor de quadros se ainda não tem).
    fn miniatura_midia(&mut self, ctx: &egui::Context, item: ItemId, tipo: TipoMidia, dur: Tick) -> Option<TextureHandle> {
        if let Some(t) = self.midia_ui.miniaturas.get(&item) {
            return Some(t.clone());
        }
        if !matches!(tipo, TipoMidia::Video | TipoMidia::Imagem) {
            return None;
        }
        // um quadro a 1/3 da duração (o começo costuma ser preto)
        let t = Tick(dur.0 / 3);
        match self.quadros.miniatura_item(&self.sessao, item, t, 240.0) {
            Some(img) => {
                let tex = ctx.load_texture(format!("midia{}", item.0), quadros::para_tela(&img), TextureOptions::LINEAR);
                self.midia_ui.miniaturas.insert(item, tex.clone());
                Some(tex)
            }
            None => {
                ctx.request_repaint_after(std::time::Duration::from_millis(120));
                None
            }
        }
    }

    /// Mídia do projeto em pastas (como no Premiere): dois cliques põem no cursor, arrastar leva
    /// para a timeline, botão direito move entre pastas; pastas abrem, fecham, renomeiam e apagam.
    pub(super) fn painel_midia(&mut self, ui: &mut Ui) {
        let arvore = midia::arvore(&self.sessao);
        let todas = midia::pastas(&self.sessao);
        let n_itens = self.sessao.project.items.values().filter(|i| matches!(i.kind, ItemKind::Media(_))).count();
        ui.horizontal(|ui| {
            rotulo(ui, &format!("MÍDIA · {n_itens}"));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.small_button("+ Pasta").on_hover_text("Nova pasta para organizar a mídia").clicked() {
                    let nome = format!("Pasta {}", todas.len() + 1);
                    match midia::criar_pasta(&mut self.sessao, &nome, None) {
                        Ok(id) => {
                            self.pastas_abertas.insert(id.0);
                            self.renomear_pasta = Some((id, nome));
                        }
                        Err(e) => self.aviso = Some(e),
                    }
                }
                // lista e grade: dois ícones lado a lado, o ativo destacado
                if botao_icone(ui, Icone::Lista, self.midia_ui.em_lista, "Lista").clicked() {
                    self.midia_ui.em_lista = true;
                    salvar_pref(&self.midia_ui);
                }
                if botao_icone(ui, Icone::Grade, !self.midia_ui.em_lista, "Grade").clicked() {
                    self.midia_ui.em_lista = false;
                    salvar_pref(&self.midia_ui);
                }
            });
        });
        if !self.midia_ui.em_lista {
            // tamanho dos cartões: de uma coluna grande a cinco pequenas (também Ctrl + roda na grade)
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("Tamanho").size(11.5).color(TEXTO_FRACO));
                ui.spacing_mut().slider_width = (ui.available_width() - 8.0).max(40.0);
                let mut t = self.midia_ui.tamanho();
                let r = ui.add(egui::Slider::new(&mut t, TAMANHO_MIN..=TAMANHO_MAX).show_value(false)).on_hover_text("Tamanho dos cartões · Ctrl + roda sobre a grade");
                if r.changed() {
                    self.midia_ui.tamanho = Some(t);
                }
                if !r.dragged() && self.midia_ui.tamanho_mudou() {
                    salvar_pref(&self.midia_ui);
                }
            });
        }
        egui::CollapsingHeader::new(egui::RichText::new("Efeitos sonoros").size(12.0).color(TEXTO_FRACO)).id_salt("sons-embutidos").show(ui, |ui| self.biblioteca_sons(ui));
        ui.add_space(8.0);
        let mut acao: Option<AcaoMidia> = None;
        let grade = ui.available_rect_before_wrap();
        if !self.midia_ui.em_lista && ui.rect_contains_pointer(grade) {
            let z = ui.input(|i| i.zoom_delta());
            if z != 1.0 {
                self.midia_ui.tamanho = Some((self.midia_ui.tamanho() * z).clamp(TAMANHO_MIN, TAMANHO_MAX));
            }
        }
        egui::ScrollArea::vertical().auto_shrink([false, false]).max_height(ui.available_height() - 40.0).show(ui, |ui| {
            if arvore.is_empty() {
                ui.label(egui::RichText::new("Nada importado ainda. Ctrl+I ou arraste arquivos para a janela.").color(TEXTO_FRACO));
            }
            self.nos_midia(ui, &arvore, 0, &todas, &mut acao);
        });
        if ui.small_button("Importar mídia…").clicked() {
            self.dialogo_importar();
        }
        match acao {
            Some(AcaoMidia::Colocar(id)) => {
                let r = edicao::colocar_item(&mut self.sessao, id, self.cursor).map(|_| ());
                self.depois_de_editar(r);
            }
            Some(AcaoMidia::Mover(id, pasta)) => {
                if let Err(e) = midia::mover(&mut self.sessao, id, pasta) {
                    self.aviso = Some(e);
                }
            }
            Some(AcaoMidia::Renomear(id, nome)) => {
                if let Err(e) = midia::renomear_pasta(&mut self.sessao, id, &nome) {
                    self.aviso = Some(e);
                }
            }
            Some(AcaoMidia::Apagar(id)) => {
                if let Err(e) = midia::apagar_pasta(&mut self.sessao, id) {
                    self.aviso = Some(e);
                }
            }
            None => {}
        }
    }

    fn nos_midia(&mut self, ui: &mut Ui, nos: &[midia::No], nivel: usize, todas: &[(BinId, String, usize)], acao: &mut Option<AcaoMidia>) {
        // pastas primeiro (uma por linha), depois os arquivos em grade
        let mut itens: Vec<ItemId> = Vec::new();
        for no in nos {
            match no {
                midia::No::Pasta { id, nome, filhos } => self.linha_pasta_midia(ui, *id, nome, filhos, nivel, todas, acao),
                midia::No::Item(i) => itens.push(*i),
            }
        }
        let recuo = nivel as f32 * 14.0;
        if self.midia_ui.em_lista {
            for item in itens {
                ui.horizontal(|ui| {
                    ui.add_space(recuo);
                    self.cartao_midia(ui, item, ui.available_width(), true, todas, acao);
                });
            }
            return;
        }
        let gap = ui.spacing().item_spacing.x;
        let (colunas, largura) = colunas_da_grade(ui.available_width() - recuo, gap, self.midia_ui.tamanho());
        for par in itens.chunks(colunas) {
            ui.horizontal(|ui| {
                ui.add_space(recuo);
                for item in par {
                    self.cartao_midia(ui, *item, largura, false, todas, acao);
                }
            });
            ui.add_space(6.0);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn linha_pasta_midia(&mut self, ui: &mut Ui, id: BinId, nome: &str, filhos: &[midia::No], nivel: usize, todas: &[(BinId, String, usize)], acao: &mut Option<AcaoMidia>) {
        let aberta = self.pastas_abertas.contains(&id.0);
        // pasta sendo renomeada: caixa de texto no lugar do nome
        if let Some((rid, texto)) = &mut self.renomear_pasta
            && *rid == id
        {
            let mut t = texto.clone();
            let r = ui
                .horizontal(|ui| {
                    ui.add_space(nivel as f32 * 14.0);
                    ui.add(egui::TextEdit::singleline(&mut t).desired_width(ui.available_width()))
                })
                .inner;
            if !r.has_focus() && !r.lost_focus() {
                r.request_focus();
            }
            *texto = t.clone();
            if r.lost_focus() {
                *acao = Some(AcaoMidia::Renomear(id, t));
                self.renomear_pasta = None;
            }
            return;
        }
        let r = linha_pasta(ui, nivel, nome, filhos.len(), aberta);
        if r.clicked() {
            if aberta {
                self.pastas_abertas.remove(&id.0);
            } else {
                self.pastas_abertas.insert(id.0);
            }
        }
        r.context_menu(|ui| {
            if ui.button("Renomear pasta").clicked() {
                self.renomear_pasta = Some((id, nome.to_string()));
                ui.close();
            }
            if ui.button("Apagar pasta (os arquivos ficam)").clicked() {
                *acao = Some(AcaoMidia::Apagar(id));
                ui.close();
            }
        });
        if aberta {
            self.nos_midia(ui, filhos, nivel + 1, todas, acao);
        }
    }

    /// Um arquivo: cartão (miniatura 16:10 com a duração no canto e o nome embaixo) ou linha.
    fn cartao_midia(&mut self, ui: &mut Ui, item: ItemId, largura: f32, linha: bool, todas: &[(BinId, String, usize)], acao: &mut Option<AcaoMidia>) {
        let Some((tipo, dur)) = self.tipo_midia(item) else { return };
        let nome = self.sessao.project.item(item).map(|i| i.name.clone()).unwrap_or_default();
        let mini = if linha { None } else { self.miniatura_midia(ui.ctx(), item, tipo, dur) };
        let cor = match tipo {
            TipoMidia::Motion => COR_MOTION,
            TipoMidia::Audio => COR_MUSICA,
            _ => COR_VIDEO,
        };
        let resp = if linha {
            let rotulo_tipo = match tipo {
                TipoMidia::Motion => "MOTION",
                TipoMidia::Imagem => "IMAGEM",
                TipoMidia::Video => "VÍDEO",
                TipoMidia::Audio => "ÁUDIO",
            };
            linha_lista(ui, cor, &nome, rotulo_tipo, false).interact(Sense::click_and_drag())
        } else {
            let alt_img = (largura * 10.0 / 16.0).round();
            // id fixo por arquivo: o arraste não se perde se algo antes do cartão mudar na tela
            let (r, _) = ui.allocate_exact_size(vec2(largura, alt_img + 22.0), Sense::hover());
            let resp = ui.interact(r, egui::Id::new(("cartao_midia", item.0)), Sense::click_and_drag());
            let img = Rect::from_min_size(r.min, vec2(largura, alt_img));
            let p = ui.painter();
            p.rect_filled(img, 6.0, SUPERFICIE);
            match (&mini, tipo) {
                (Some(t), _) => {
                    // preenche o 16:10 cortando as sobras, sem esticar
                    let [w, h] = t.size();
                    let (aw, ah) = (w as f32 / h.max(1) as f32, img.width() / img.height());
                    let uv = if aw > ah {
                        let f = ah / aw;
                        Rect::from_min_max(Pos2::new((1.0 - f) / 2.0, 0.0), Pos2::new((1.0 + f) / 2.0, 1.0))
                    } else {
                        let f = aw / ah;
                        Rect::from_min_max(Pos2::new(0.0, (1.0 - f) / 2.0), Pos2::new(1.0, (1.0 + f) / 2.0))
                    };
                    p.image(t.id(), img.shrink(0.5), uv, Color32::WHITE);
                }
                (None, TipoMidia::Audio) => icone_onda(p, img, COR_MUSICA),
                (None, TipoMidia::Motion) => {
                    p.text(img.center(), Align2::CENTER_CENTER, "MOTION", tema::mono(10.0), COR_MOTION);
                }
                _ => {}
            }
            // prévia ao passar o mouse: a posição horizontal escolhe o quadro (vídeo) e uma linha
            // fina mostra onde está; imagem fixa não muda; áudio mostra a linha andando na onda
            if let Some(h) = ui.ctx().pointer_hover_pos().filter(|h| img.contains(*h) && !resp.dragged())
                && matches!(tipo, TipoMidia::Video | TipoMidia::Audio)
                && dur.0 > 0
            {
                let frac = (h.x - img.left()) / img.width().max(1.0);
                if tipo == TipoMidia::Video {
                    let k = fatia_do_mouse(frac, QUADROS_PREVIA);
                    if let Some(t) = self.quadro_previa(ui.ctx(), item, k, dur) {
                        let p = ui.painter();
                        let [w, hh] = t.size();
                        let (aw, ah) = (w as f32 / hh.max(1) as f32, img.width() / img.height());
                        let uv = if aw > ah {
                            let f = ah / aw;
                            Rect::from_min_max(Pos2::new((1.0 - f) / 2.0, 0.0), Pos2::new((1.0 + f) / 2.0, 1.0))
                        } else {
                            let f = aw / ah;
                            Rect::from_min_max(Pos2::new(0.0, (1.0 - f) / 2.0), Pos2::new(1.0, (1.0 + f) / 2.0))
                        };
                        p.image(t.id(), img.shrink(0.5), uv, Color32::WHITE);
                    }
                }
                ui.painter().vline(h.x, img.shrink(1.0).y_range(), Stroke::new(1.0, Color32::from_white_alpha(200)));
            }
            let p = ui.painter();
            let borda = if resp.hovered() || resp.dragged() { DESTAQUE } else { BORDA };
            p.rect_stroke(img, 6.0, Stroke::new(1.0, borda), StrokeKind::Inside);
            if tipo != TipoMidia::Imagem && dur.0 > 0 {
                let g = p.layout_no_wrap(duracao_curta(dur), tema::mono(9.5), TEXTO);
                let caixa = Rect::from_min_size(img.right_bottom() - g.size() - vec2(12.0, 8.0), g.size() + vec2(8.0, 4.0));
                p.rect_filled(caixa, 4.0, Color32::from_black_alpha(170));
                p.galley(caixa.min + vec2(4.0, 2.0), g, TEXTO);
            }
            p.text(Pos2::new(r.left() + 2.0, img.bottom() + 5.0), Align2::LEFT_TOP, cortar(&nome, ((largura / 7.0) as usize).max(6)), egui::FontId::proportional(11.5), if resp.hovered() { TEXTO } else { TEXTO_2 });
            resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &nome));
            resp
        };
        if resp.hovered() && !resp.dragged() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
        }
        // o aperto em cima do cartão marca o que foi pego (pela posição, sem depender de quem o
        // egui acha que está sendo arrastado); o arraste começa quando o mouse anda
        self.pegar_se_apertou(ui, resp.rect, Carga::Item(item));
        let resp = resp.on_hover_text(format!("{nome}\nArraste para a timeline · dois cliques: põe no cursor · botão direito: mover para pasta"));
        if resp.double_clicked() {
            *acao = Some(AcaoMidia::Colocar(item));
        }
        resp.context_menu(|ui| {
            if ui.button("Pôr no cursor").clicked() {
                *acao = Some(AcaoMidia::Colocar(item));
                ui.close();
            }
            ui.separator();
            ui.label(egui::RichText::new("MOVER PARA").font(tema::mono(10.0)).color(ROTULO));
            if ui.button("Fora das pastas").clicked() {
                *acao = Some(AcaoMidia::Mover(item, None));
                ui.close();
            }
            for (pid, pnome, pn) in todas {
                if ui.button(format!("{}{pnome}", "   ".repeat(*pn))).clicked() {
                    *acao = Some(AcaoMidia::Mover(item, Some(*pid)));
                    ui.close();
                }
            }
        });
    }
}

/// "0:12", "1:05:03".
fn duracao_curta(t: Tick) -> String {
    let s = regua::seg(t).round() as i64;
    if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60) } else { format!("{}:{:02}", s / 60, s % 60) }
}

/// Ícone de onda (barras) no meio do cartão de um áudio.
fn icone_onda(p: &egui::Painter, r: Rect, cor: Color32) {
    let alturas = [0.25, 0.55, 0.85, 0.45, 1.0, 0.6, 0.3, 0.75, 0.4, 0.2];
    let passo = 6.0;
    let x0 = r.center().x - passo * (alturas.len() as f32 - 1.0) / 2.0;
    let h = r.height() * 0.45;
    for (i, a) in alturas.iter().enumerate() {
        let x = x0 + i as f32 * passo;
        p.vline(x, (r.center().y - h * a / 2.0)..=(r.center().y + h * a / 2.0), Stroke::new(2.5, cor));
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn previa_mouse_escolhe_a_fatia_e_o_tempo() {
        assert_eq!(fatia_do_mouse(0.0, 16), 0);
        assert_eq!(fatia_do_mouse(1.0, 16), 15, "a borda direita é a última fatia");
        assert_eq!(fatia_do_mouse(-0.3, 16), 0);
        assert_eq!(fatia_do_mouse(0.5, 16), 8);
        // dois pontos na mesma fatia usam o mesmo quadro guardado
        assert_eq!(fatia_do_mouse(0.51, 16), fatia_do_mouse(0.55, 16));
        let d = regua::tick(16.0);
        assert_eq!(tempo_da_fatia(d, 0, 16), regua::tick(0.5));
        assert_eq!(tempo_da_fatia(d, 15, 16), regua::tick(15.5));
    }

    #[test]
    fn colunas_vao_de_uma_a_cinco() {
        assert_eq!(colunas_da_grade(300.0, 8.0, TAMANHO_MAX).0, 1);
        assert_eq!(colunas_da_grade(300.0, 8.0, TAMANHO_MIN).0, 4);
        assert_eq!(colunas_da_grade(340.0, 8.0, TAMANHO_MIN).0, 5);
        let (n, w) = colunas_da_grade(300.0, 8.0, 120.0);
        assert!(n == 2 && (w * 2.0 + 8.0 - 300.0).abs() < 1.0, "as colunas enchem a linha");
    }

    #[test]
    fn duracao_curta_mostra_minutos_e_horas() {
        assert_eq!(duracao_curta(regua::tick(12.4)), "0:12");
        assert_eq!(duracao_curta(regua::tick(65.0)), "1:05");
        assert_eq!(duracao_curta(regua::tick(3723.0)), "1:02:03");
    }
}

impl OzVideo {
    /// Biblioteca de efeitos sonoros: a pasta Documentos\OZ Vídeo\Efeitos sonoros, com os sons
    /// que vêm no app e os que a pessoa vai pondo (subpasta = grupo). Clicou, entra no cursor.
    fn biblioteca_sons(&mut self, ui: &mut Ui) {
        let Some(pasta) = crate::sons::preparar_biblioteca() else {
            ui.label(egui::RichText::new("Não achei a pasta Documentos.").small().color(TEXTO_FRACO));
            return;
        };
        // a pasta é relida a cada 3 s (a pessoa pode pôr arquivos com o app aberto)
        let id = egui::Id::new("lista-sons");
        let agora = ui.input(|i| i.time);
        let (lido, mut lista): (f64, Vec<crate::sons::Item>) = ui.data(|d| d.get_temp(id)).unwrap_or((-10.0, Vec::new()));
        let mut reler = agora - lido > 3.0;
        ui.horizontal(|ui| {
            if ui.small_button("Abrir pasta").on_hover_text(format!("Ponha seus sons aqui (subpastas viram grupos)
{}", pasta.display())).clicked() {
                let _ = std::process::Command::new("explorer").arg(&pasta).spawn();
            }
            if ui.small_button("Adicionar sons…").on_hover_text("Copia arquivos de áudio para a biblioteca").clicked()
                && let Some(arqs) = rfd::FileDialog::new().set_title("Adicionar sons à biblioteca").add_filter("Áudio", &["wav", "mp3", "aac", "m4a", "ogg", "flac", "opus", "aif"]).pick_files()
            {
                let n = crate::sons::adicionar(&pasta, &arqs);
                self.aviso = Some(format!("{n} som(s) adicionado(s) à biblioteca."));
                reler = true;
            }
        });
        if reler {
            lista = crate::sons::listar(&pasta);
            ui.data_mut(|d| d.insert_temp(id, (agora, lista.clone())));
        }
        ui.ctx().request_repaint_after(std::time::Duration::from_secs(3));
        let busca_id = egui::Id::new("busca-sons");
        let mut busca: String = ui.data(|d| d.get_temp(busca_id)).unwrap_or_default();
        if lista.len() > 8 {
            ui.add(egui::TextEdit::singleline(&mut busca).hint_text("Buscar som").desired_width(f32::INFINITY));
            ui.data_mut(|d| d.insert_temp(busca_id, busca.clone()));
        }
        let b = busca.trim().to_lowercase();
        let mut grupo_atual: Option<String> = None;
        let mut escolhido: Option<std::path::PathBuf> = None;
        let filtrados: Vec<&crate::sons::Item> = lista.iter().filter(|i| b.is_empty() || i.nome.to_lowercase().contains(&b) || i.grupo.to_lowercase().contains(&b)).collect();
        if filtrados.is_empty() {
            ui.label(egui::RichText::new(if lista.is_empty() { "Nenhum som ainda." } else { "Nada com esse nome." }).small().color(TEXTO_FRACO));
        }
        let mut k = 0;
        while k < filtrados.len() {
            let g = filtrados[k].grupo.clone();
            if grupo_atual.as_ref() != Some(&g) {
                if !g.is_empty() {
                    ui.add_space(4.0);
                    ui.label(egui::RichText::new(&g).size(11.0).color(TEXTO_FRACO));
                }
                grupo_atual = Some(g.clone());
            }
            ui.horizontal_wrapped(|ui| {
                while k < filtrados.len() && filtrados[k].grupo == g {
                    let it = filtrados[k];
                    let dica = crate::sons::Som::TODOS.iter().find(|s| s.nome() == it.nome && it.grupo.is_empty()).map(|s| s.dica().to_string()).unwrap_or_else(|| it.arquivo.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default());
                    if ui.small_button(&it.nome).on_hover_text(format!("{dica} · entra no cursor")).clicked() {
                        escolhido = Some(it.arquivo.clone());
                    }
                    k += 1;
                }
            });
        }
        if let Some(arq) = escolhido {
            let r = edicao::importar(&mut self.sessao, &arq.to_string_lossy(), self.cursor).map(|_| ());
            self.depois_de_editar(r);
            // vai para a pasta do projeto, como toda mídia
            self.organizar_midia();
        }
    }
}
