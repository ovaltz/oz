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

#[derive(Default)]
pub(super) struct EstadoMidia {
    /// Miniatura pronta de cada arquivo (as que ainda não chegaram ficam pedidas ao servidor).
    pub miniaturas: HashMap<ItemId, TextureHandle>,
    /// Lista em vez de grade.
    pub em_lista: bool,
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
                let (txt, dica) = if self.midia_ui.em_lista { ("Grade", "Mostrar em cartões com miniatura") } else { ("Lista", "Mostrar em lista") };
                if ui.small_button(txt).on_hover_text(dica).clicked() {
                    self.midia_ui.em_lista = !self.midia_ui.em_lista;
                }
            });
        });
        ui.add_space(8.0);
        let mut acao: Option<AcaoMidia> = None;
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
        let largura = ((ui.available_width() - recuo - gap) / 2.0).floor().max(60.0);
        for par in itens.chunks(2) {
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
            let (r, resp) = ui.allocate_exact_size(vec2(largura, alt_img + 22.0), Sense::click_and_drag());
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
        if resp.drag_started() || resp.dragged() {
            resp.dnd_set_drag_payload(Carga::Item(item));
        }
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
    fn duracao_curta_mostra_minutos_e_horas() {
        assert_eq!(duracao_curta(regua::tick(12.4)), "0:12");
        assert_eq!(duracao_curta(regua::tick(65.0)), "1:05");
        assert_eq!(duracao_curta(regua::tick(3723.0)), "1:02:03");
    }
}
