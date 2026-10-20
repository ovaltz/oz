//! A tela do OZ Vídeo.
//!
//! Dois modos:
//! - **Edição:** timeline principal com as trilhas do vídeo. O motion aparece como um clipe só.
//! - **Motion:** dois cliques num clipe de motion abrem a timeline dele. A régua continua no
//!   tempo do vídeo inteiro; embaixo fica o vídeo completo como faixa única de referência, e as
//!   camadas do motion aparecem alinhadas ao ponto em que o clipe está.

use std::collections::HashMap;
use std::time::Instant;

use egui::{Align2, Color32, CornerRadius, Pos2, Rect, Sense, Stroke, StrokeKind, TextureHandle, TextureOptions, Ui, vec2};
use filmcraft_engine::Session;
use filmcraft_project::ClipId;
use filmcraft_time::Tick;
use oz_ponte::FonteMotion;
use oz_ponte::timeline_motion::{FaixaCamada, MapaTempo, faixas};
use serde_json::json;

use crate::modelo::{self, Clipe, Tipo, Trilha};
use crate::regua::{self, Regua};
use crate::tema::{self, *};
use crate::visor;

const ALTURA_TRILHA: f32 = 34.0;
const ALTURA_REGUA: f32 = 30.0;
const LARGURA_CABECA: f32 = 132.0;
/// Pontos da onda de áudio por segundo.
const PONTOS_ONDA_POR_SEG: u32 = 50;
/// Uma miniatura da faixa de referência a cada quantos segundos.
const PASSO_MINIATURA: f64 = 1.0;

struct MotionAberto {
    clip: ClipId,
    nome: String,
    mapa: MapaTempo,
    fonte: FonteMotion,
    faixas: Vec<FaixaCamada>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Vista {
    VideoCompleto,
    SoMotion,
}

pub struct OzVideo {
    sessao: Session,
    trilhas: Vec<Trilha>,
    duracao: Tick,
    fps: f64,
    cursor: Tick,
    regua: Regua,
    regua_ajustada: bool,
    /// Largura da área de clipes no último quadro desenhado.
    largura_pista: f32,
    selecionado: Option<ClipId>,
    motion: Option<MotionAberto>,
    vista: Vista,
    tocando: Option<(Instant, Tick)>,
    visor: Option<TextureHandle>,
    visor_chave: Option<(i64, bool, u64)>,
    miniaturas: HashMap<i64, TextureHandle>,
    /// Onda do som da sequência (calculada numa thread; `None` enquanto calcula).
    onda: Option<Vec<f32>>,
    onda_chegando: Option<std::sync::mpsc::Receiver<Vec<f32>>>,
    aviso: Option<String>,
    hardware: String,
}

impl OzVideo {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        tema::aplicar(&cc.egui_ctx);
        let hardware = format!("{:?}", oz_motor::ligar_hardware());
        let mut sessao = oz_motor::nova_sessao();
        let aviso = abrir_exemplo(&mut sessao).err();
        let mut app = Self {
            sessao,
            trilhas: Vec::new(),
            duracao: Tick::ZERO,
            fps: 30.0,
            cursor: regua::tick(6.0),
            regua: Regua { x0: 0.0, px_por_seg: 40.0, inicio_seg: 0.0 },
            regua_ajustada: false,
            largura_pista: 900.0,
            selecionado: None,
            motion: None,
            vista: Vista::VideoCompleto,
            tocando: None,
            visor: None,
            visor_chave: None,
            miniaturas: HashMap::new(),
            onda: None,
            onda_chegando: None,
            aviso,
            hardware,
        };
        app.recarregar();
        // `--abrir-motion` (e `--so-motion`) abre direto a timeline do primeiro motion: usado nos
        // testes da tela, para não precisar clicar
        let args: Vec<String> = std::env::args().collect();
        if args.iter().any(|a| a == "--abrir-motion" || a == "--so-motion") {
            let primeiro = app.trilhas.iter().flat_map(|t| &t.clipes).find(|c| c.tipo == Tipo::Motion).map(|c| c.id);
            if let Some(id) = primeiro {
                app.selecionado = Some(id);
                app.abrir_motion(id);
                if args.iter().any(|a| a == "--so-motion") {
                    app.vista = Vista::SoMotion;
                }
            }
        }
        app
    }

    /// Relê a sequência do FilmCraft depois de qualquer mudança.
    fn recarregar(&mut self) {
        if let Some(seq) = self.sessao.active_sequence() {
            self.trilhas = modelo::trilhas(&self.sessao.project, seq);
            self.fps = seq.settings.frame_rate.num as f64 / seq.settings.frame_rate.den.max(1) as f64;
        }
        self.duracao = modelo::duracao(&self.trilhas);
        self.visor_chave = None;
        self.miniaturas.clear();
        // a onda do som é recalculada fora da tela, para não travar
        self.onda = None;
        self.onda_chegando = oz_motor::CalculoOnda::da_sessao(&self.sessao, PONTOS_ONDA_POR_SEG).map(|calc| {
            let (tx, rx) = std::sync::mpsc::channel();
            std::thread::spawn(move || {
                let _ = tx.send(calc.calcular());
            });
            rx
        });
    }

    fn clipe(&self, id: ClipId) -> Option<&Clipe> {
        self.trilhas.iter().flat_map(|t| &t.clipes).find(|c| c.id == id)
    }

    fn abrir_motion(&mut self, id: ClipId) {
        let Some(c) = self.clipe(id).cloned() else { return };
        let Some(arquivo) = &c.arquivo_motion else { return };
        let resultado = std::fs::read(arquivo).map_err(|e| e.to_string()).and_then(|b| FonteMotion::from_bytes(&c.nome, &b).map_err(|e| e.to_string()));
        match resultado {
            Ok(fonte) => {
                let mapa = MapaTempo { inicio_clipe: c.inicio, corte_inicio: c.corte_inicio, duracao: Tick(c.fim.0 - c.inicio.0) };
                let faixas = faixas(fonte.projeto(), fonte.comp(), &mapa);
                // a timeline do motion abre a partir do clipe, com um pouco do vídeo antes e depois
                let dur = regua::seg(mapa.duracao).max(1.0);
                let largura = self.largura_pista.max(300.0);
                self.regua.px_por_seg = (largura / (dur * 2.0) as f32).clamp(4.0, 2000.0);
                self.regua.inicio_seg = regua::seg(c.inicio) - dur * 0.5;
                if !mapa.visivel_em(self.cursor) {
                    self.cursor = c.inicio;
                }
                let nome = c.nome.strip_suffix(".ozmotion").unwrap_or(&c.nome).to_string();
                self.motion = Some(MotionAberto { clip: id, nome, mapa, fonte, faixas });
                self.vista = Vista::VideoCompleto;
                self.visor_chave = None;
            }
            Err(e) => self.aviso = Some(format!("Não consegui abrir o motion: {e}")),
        }
    }

    fn fechar_motion(&mut self) {
        self.motion = None;
        self.visor_chave = None;
        self.regua_ajustada = false;
    }

    fn atualizar_visor(&mut self, ctx: &egui::Context) {
        let so_motion = self.motion.is_some() && self.vista == Vista::SoMotion;
        let chave = (self.cursor.0, so_motion, self.sessao.revision);
        if self.visor_chave == Some(chave) && self.visor.is_some() {
            return;
        }
        let imagem = if so_motion {
            let m = self.motion.as_ref().expect("motion aberto");
            let t = m.mapa.video_para_motion(self.cursor);
            Some(visor::do_motion_sobre_xadrez(&m.fonte.quadro(t, 0.5)))
        } else {
            match self.sessao.try_render_program_with_offline_at(0.5, self.cursor) {
                Ok((img, _)) => Some(visor::do_programa(&img)),
                Err(e) => {
                    self.aviso = Some(e.to_string());
                    None
                }
            }
        };
        if let Some(img) = imagem {
            match &mut self.visor {
                Some(t) => t.set(img, TextureOptions::LINEAR),
                None => self.visor = Some(ctx.load_texture("visor", img, TextureOptions::LINEAR)),
            }
        }
        self.visor_chave = Some(chave);
    }

    /// Gera aos poucos (duas por quadro) as miniaturas da faixa "vídeo completo".
    fn gerar_miniaturas(&mut self, ctx: &egui::Context) {
        let total = (regua::seg(self.duracao) / PASSO_MINIATURA).ceil() as i64;
        let mut feitas = 0;
        for i in 0..total {
            if feitas >= 2 {
                ctx.request_repaint();
                break;
            }
            if self.miniaturas.contains_key(&i) {
                continue;
            }
            let t = regua::tick(i as f64 * PASSO_MINIATURA);
            if let Ok((img, _)) = self.sessao.try_render_program_with_offline_at(0.0625, t) {
                self.miniaturas.insert(i, ctx.load_texture(format!("mini{i}"), visor::do_programa(&img), TextureOptions::LINEAR));
            }
            feitas += 1;
        }
    }

    fn arquivos_soltos(&mut self, ctx: &egui::Context) {
        let soltos: Vec<String> = ctx.input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_string_lossy().to_string()).filter(|p| !p.is_empty()).collect());
        for caminho in soltos {
            let r = self.sessao.execute("graphics.newFromFile", json!({"path": caminho, "time": self.cursor.0}));
            if let Err(e) = r {
                self.aviso = Some(format!("Não consegui importar: {e}"));
            }
            self.recarregar();
        }
    }

    fn teclado(&mut self, ctx: &egui::Context) {
        let (espaco, esc, esq, dir) = ctx.input(|i| {
            (i.key_pressed(egui::Key::Space), i.key_pressed(egui::Key::Escape), i.key_pressed(egui::Key::ArrowLeft), i.key_pressed(egui::Key::ArrowRight))
        });
        if espaco {
            self.alternar_play();
        }
        if esc && self.motion.is_some() {
            self.fechar_motion();
        }
        let quadro = regua::tick(1.0 / self.fps);
        if esq {
            self.cursor = Tick((self.cursor.0 - quadro.0).max(0));
        }
        if dir {
            self.cursor = Tick((self.cursor.0 + quadro.0).min(self.duracao.0));
        }
    }

    fn alternar_play(&mut self) {
        self.tocando = match self.tocando {
            Some(_) => None,
            None => Some((Instant::now(), self.cursor)),
        };
    }

    fn avancar_play(&mut self, ctx: &egui::Context) {
        let Some((inicio, de)) = self.tocando else { return };
        let mut fim = self.duracao;
        if let Some(m) = &self.motion {
            // no motion o play toca só o trecho do clipe
            fim = m.mapa.fim_clipe();
        }
        let t = Tick(de.0 + regua::tick(inicio.elapsed().as_secs_f64()).0);
        if t >= fim {
            self.cursor = fim;
            self.tocando = None;
        } else {
            self.cursor = t;
            ctx.request_repaint();
        }
    }
}

impl eframe::App for OzVideo {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.arquivos_soltos(&ctx);
        self.teclado(&ctx);
        self.avancar_play(&ctx);
        self.atualizar_visor(&ctx);
        if let Some(rx) = &self.onda_chegando {
            match rx.try_recv() {
                Ok(onda) => {
                    self.onda = Some(onda);
                    self.onda_chegando = None;
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => ctx.request_repaint_after(std::time::Duration::from_millis(100)),
                Err(std::sync::mpsc::TryRecvError::Disconnected) => self.onda_chegando = None,
            }
        }
        if self.motion.is_some() {
            self.gerar_miniaturas(&ctx);
        }

        let moldura = |cor: Color32| egui::Frame::new().fill(cor).inner_margin(egui::Margin::symmetric(16, 0));
        egui::Panel::top("topo").exact_size(52.0).frame(moldura(FUNDO)).show(ui, |ui| self.topo(ui));
        egui::Panel::bottom("timeline").exact_size(300.0).resizable(true).frame(egui::Frame::new().fill(FUNDO)).show(ui, |ui| self.timeline(ui));
        egui::Panel::left("camadas").exact_size(264.0).frame(egui::Frame::new().fill(FUNDO).inner_margin(egui::Margin::same(14))).show(ui, |ui| self.painel_esquerdo(ui));
        egui::Panel::right("propriedades").exact_size(304.0).frame(egui::Frame::new().fill(FUNDO).inner_margin(egui::Margin::same(16))).show(ui, |ui| self.painel_direito(ui));
        egui::CentralPanel::no_frame().frame(egui::Frame::new().fill(FUNDO_VISOR)).show(ui, |ui| self.area_visor(ui));
    }
}

// ---------------------------------------------------------------------------------------------
// Partes da tela
// ---------------------------------------------------------------------------------------------

impl OzVideo {
    fn topo(&mut self, ui: &mut Ui) {
        ui.horizontal_centered(|ui| {
            let (r, _) = ui.allocate_exact_size(vec2(28.0, 28.0), Sense::hover());
            ui.painter().rect_filled(r, 8.0, DESTAQUE);
            let c = r.center();
            ui.painter().add(egui::Shape::convex_polygon(vec![c + vec2(-3.0, -5.0), c + vec2(-3.0, 5.0), c + vec2(5.0, 0.0)], FUNDO, Stroke::NONE));
            ui.label(egui::RichText::new("oz vídeo").font(tema::forte(16.0)));
            ui.add_space(14.0);
            let nome_seq = self.sessao.active_sequence().map(|_| "Sequência").unwrap_or("Sem sequência");
            match &self.motion {
                None => {
                    ui.label(egui::RichText::new(nome_seq).color(TEXTO));
                }
                Some(m) => {
                    if ui.link(egui::RichText::new(nome_seq).color(TEXTO_FRACO)).clicked() {
                        self.fechar_motion();
                        return;
                    }
                    ui.label(egui::RichText::new("›").color(ROTULO));
                    pilula(ui, COR_MOTION, &m.nome.clone());
                    ui.label(egui::RichText::new("EDITANDO MOTION").font(tema::mono(11.0)).color(ROTULO));
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if self.motion.is_some() && ui.button("Voltar à timeline").clicked() {
                    self.fechar_motion();
                }
                ui.label(egui::RichText::new(format!("PLACA DE VÍDEO: {}", resumo_hardware(&self.hardware))).font(tema::mono(10.5)).color(ROTULO));
            });
        });
        let r = ui.max_rect();
        ui.painter().hline(r.x_range(), r.bottom(), Stroke::new(1.0, DIVISOR));
    }

    fn painel_esquerdo(&mut self, ui: &mut Ui) {
        if let Some(m) = &self.motion {
            rotulo(ui, &format!("ELEMENTOS DO MOTION · {}", m.faixas.len()));
            ui.add_space(6.0);
            for f in &m.faixas {
                linha_lista(ui, COR_MOTION, &f.nome, &format!("{} KEYS", f.keyframes.len()), false);
            }
            ui.add_space(12.0);
            ui.label(egui::RichText::new("O tempo da régua é o do vídeo inteiro: o motion começa onde o clipe está.").small().color(TEXTO_FRACO));
            return;
        }
        rotulo(ui, "CAMADAS NO CURSOR");
        ui.add_space(6.0);
        let no_cursor: Vec<Clipe> = self.trilhas.iter().flat_map(|t| &t.clipes).filter(|c| c.inicio <= self.cursor && self.cursor < c.fim).cloned().collect();
        if no_cursor.is_empty() {
            ui.label(egui::RichText::new("Nada neste ponto.").color(TEXTO_FRACO));
        }
        for c in no_cursor {
            if linha_lista(ui, cor_tipo(c.tipo), &c.nome, c.tipo.rotulo(), self.selecionado == Some(c.id)).clicked() {
                self.selecionado = Some(c.id);
            }
        }
        ui.add_space(16.0);
        ui.label(egui::RichText::new("Arraste vídeos ou arquivos .ozmotion para cá para importar.").small().color(TEXTO_FRACO));
        if let Some(a) = &self.aviso {
            ui.add_space(8.0);
            ui.label(egui::RichText::new(a).small().color(Color32::from_rgb(0xE5, 0x8A, 0x6A)));
        }
        let r = ui.max_rect().expand(14.0);
        ui.painter().vline(r.right(), r.y_range(), Stroke::new(1.0, DIVISOR));
    }

    fn painel_direito(&mut self, ui: &mut Ui) {
        let r = ui.max_rect().expand(16.0);
        ui.painter().vline(r.left(), r.y_range(), Stroke::new(1.0, DIVISOR));
        rotulo(ui, "PROPRIEDADES");
        let Some(c) = self.selecionado.and_then(|id| self.clipe(id)).cloned() else {
            ui.add_space(6.0);
            ui.label(egui::RichText::new("Selecione um clipe.").color(TEXTO_FRACO));
            return;
        };
        ui.label(egui::RichText::new(&c.nome).font(tema::forte(14.0)));
        ui.add_space(10.0);
        egui::Grid::new("props").num_columns(2).spacing(vec2(12.0, 8.0)).show(ui, |ui| {
            campo(ui, "Tipo", c.tipo.rotulo());
            campo(ui, "Início", &regua::timecode(c.inicio, self.fps));
            campo(ui, "Fim", &regua::timecode(c.fim, self.fps));
            campo(ui, "Duração", &regua::timecode(Tick(c.fim.0 - c.inicio.0), self.fps));
        });
        if c.tipo == Tipo::Motion {
            ui.add_space(14.0);
            if ui.button("Abrir motion").clicked() {
                self.abrir_motion(c.id);
            }
            ui.label(egui::RichText::new("Ou dois cliques no clipe.").small().color(TEXTO_FRACO));
        }
    }

    fn area_visor(&mut self, ui: &mut Ui) {
        let total = ui.available_rect_before_wrap();
        // barra de cima: vídeo completo / só motion
        let barra = Rect::from_min_size(total.min, vec2(total.width(), 48.0));
        let transporte = Rect::from_min_max(Pos2::new(total.left(), total.bottom() - 52.0), total.max);
        let palco = Rect::from_min_max(Pos2::new(total.left(), barra.bottom()), Pos2::new(total.right(), transporte.top()));

        let mut b = ui.new_child(egui::UiBuilder::new().max_rect(barra.shrink2(vec2(16.0, 8.0))).layout(egui::Layout::left_to_right(egui::Align::Center)));
        if self.motion.is_some() {
            for (v, nome) in [(Vista::VideoCompleto, "Vídeo completo"), (Vista::SoMotion, "Só motion")] {
                if aba(&mut b, nome, self.vista == v).clicked() {
                    self.vista = v;
                }
            }
        } else {
            rotulo(&mut b, "VISOR");
        }

        if let Some(tex) = &self.visor {
            let [w, h] = tex.size();
            let escala = (palco.width() / w as f32).min(palco.height() / h as f32) * 0.92;
            let r = Rect::from_center_size(palco.center(), vec2(w as f32, h as f32) * escala);
            ui.painter().image(tex.id(), r, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
        }

        let mut t = ui.new_child(egui::UiBuilder::new().max_rect(transporte).layout(egui::Layout::left_to_right(egui::Align::Center)));
        t.add_space((transporte.width() / 2.0 - 140.0).max(16.0));
        t.label(egui::RichText::new(regua::timecode(self.cursor, self.fps)).font(tema::mono(12.0)));
        let icone = if self.tocando.is_some() { "❚❚" } else { "▶" };
        if t.add(egui::Button::new(egui::RichText::new(icone).color(FUNDO)).fill(DESTAQUE).min_size(vec2(40.0, 30.0))).clicked() {
            self.alternar_play();
        }
        let dica = if self.motion.is_some() { "PLAY MANUAL · SÓ O TRECHO DO MOTION" } else { "PLAY MANUAL · ESPAÇO" };
        t.label(egui::RichText::new(dica).font(tema::mono(11.0)).color(ROTULO));
    }

    fn timeline(&mut self, ui: &mut Ui) {
        let area = ui.available_rect_before_wrap();
        ui.painter().hline(area.x_range(), area.top(), Stroke::new(1.0, DIVISOR));
        let cabecalho = Rect::from_min_size(area.min, vec2(area.width(), 40.0));
        let corpo = Rect::from_min_max(Pos2::new(area.left(), cabecalho.bottom()), area.max);
        let titulo = match &self.motion {
            None => "TIMELINE".to_string(),
            Some(m) => format!("TIMELINE DO MOTION · {} · RÉGUA NO TEMPO DO VÍDEO", m.nome.to_uppercase()),
        };
        ui.painter().text(cabecalho.left_center() + vec2(16.0, 0.0), Align2::LEFT_CENTER, titulo, tema::mono(10.5), ROTULO);
        ui.painter().hline(area.x_range(), cabecalho.bottom(), Stroke::new(1.0, DIVISOR_FRACO));

        let cabecas = Rect::from_min_max(corpo.min, Pos2::new(corpo.left() + LARGURA_CABECA, corpo.bottom()));
        let pista = Rect::from_min_max(Pos2::new(cabecas.right(), corpo.top()), Pos2::new(corpo.right() - 16.0, corpo.bottom()));
        self.regua.x0 = pista.left();
        self.largura_pista = pista.width();
        if !self.regua_ajustada && self.duracao > Tick::ZERO && self.motion.is_none() {
            self.regua.px_por_seg = (pista.width() / regua::seg(self.duracao).max(1.0) as f32).clamp(4.0, 2000.0);
            self.regua.inicio_seg = 0.0;
            self.regua_ajustada = true;
        }

        let resp = ui.interact(pista, ui.id().with("pista"), Sense::click_and_drag());
        // zoom com Ctrl + roda; rolagem com a roda
        if resp.hovered() {
            let (rolagem, ctrl, ponteiro) = ui.input(|i| (i.smooth_scroll_delta, i.modifiers.ctrl, i.pointer.hover_pos()));
            if ctrl && rolagem.y != 0.0 {
                self.regua.zoom_em(ponteiro.map_or(pista.center().x, |p| p.x), (rolagem.y / 200.0).exp());
            } else if rolagem.x != 0.0 || rolagem.y != 0.0 {
                let d = if rolagem.x != 0.0 { rolagem.x } else { rolagem.y };
                self.regua.inicio_seg -= f64::from(d / self.regua.px_por_seg);
            }
        }

        // `p` desenha só dentro da área de clipes; `cab` só na coluna dos nomes das trilhas
        let p = ui.painter_at(pista);
        let cab = ui.painter_at(Rect::from_min_max(corpo.min, Pos2::new(pista.left(), corpo.bottom())));
        let linhas_h = ui.painter_at(corpo);
        let regua_r = Rect::from_min_size(pista.min, vec2(pista.width(), ALTURA_REGUA));
        self.desenhar_regua(&p, regua_r);
        let mut y = regua_r.bottom();

        let mut clique_duplo: Option<ClipId> = None;
        let mut clique: Option<ClipId> = None;
        let ponteiro = resp.interact_pointer_pos();

        match &self.motion {
            None => {
                for tr in &self.trilhas {
                    let linha = Rect::from_min_size(Pos2::new(pista.left(), y), vec2(pista.width(), ALTURA_TRILHA));
                    cab.text(Pos2::new(cabecas.left() + 16.0, linha.center().y), Align2::LEFT_CENTER, &tr.sigla, tema::mono(11.0), TEXTO_FRACO);
                    linhas_h.hline(corpo.x_range(), linha.top(), Stroke::new(1.0, DIVISOR_FRACO));
                    for c in &tr.clipes {
                        let r = Rect::from_x_y_ranges(self.regua.x(c.inicio)..=self.regua.x(c.fim), (linha.top() + 5.0)..=(linha.bottom() - 5.0));
                        let sel = self.selecionado == Some(c.id);
                        desenhar_clipe(&p, r, cor_tipo(c.tipo), &c.nome, sel);
                        if let Some(pt) = ponteiro {
                            if r.contains(pt) {
                                if resp.double_clicked() {
                                    clique_duplo = Some(c.id);
                                } else if resp.clicked() {
                                    clique = Some(c.id);
                                }
                            }
                        }
                    }
                    y += ALTURA_TRILHA;
                }
            }
            Some(m) => {
                // fora do clipe o motion não aparece: área escurecida
                let ini = self.regua.x(m.mapa.inicio_clipe).max(pista.left());
                let fim = self.regua.x(m.mapa.fim_clipe()).min(pista.right());
                for f in &m.faixas {
                    let linha = Rect::from_min_size(Pos2::new(pista.left(), y), vec2(pista.width(), 32.0));
                    cab.text(Pos2::new(cabecas.left() + 16.0, linha.center().y), Align2::LEFT_CENTER, cortar(&f.nome, 16), tema::mono(11.0), TEXTO_2);
                    linhas_h.hline(corpo.x_range(), linha.top(), Stroke::new(1.0, DIVISOR_FRACO));
                    let r = Rect::from_x_y_ranges(self.regua.x(f.inicio)..=self.regua.x(f.fim), (linha.top() + 7.0)..=(linha.bottom() - 7.0));
                    p.rect(r, 5.0, MOTION_BARRA, Stroke::new(1.0, MOTION_BORDA), StrokeKind::Inside);
                    for k in &f.keyframes {
                        let c = Pos2::new(self.regua.x(*k), linha.center().y);
                        p.add(egui::Shape::convex_polygon(vec![c + vec2(0.0, -5.0), c + vec2(5.0, 0.0), c + vec2(0.0, 5.0), c + vec2(-5.0, 0.0)], DESTAQUE, Stroke::NONE));
                    }
                    y += 32.0;
                }
                // faixa de referência: o vídeo inteiro numa linha só
                let linha = Rect::from_min_size(Pos2::new(pista.left(), y + 6.0), vec2(pista.width(), 44.0));
                cab.text(Pos2::new(cabecas.left() + 16.0, linha.center().y), Align2::LEFT_CENTER, "VÍDEO", tema::mono(11.0), TEXTO_FRACO);
                linhas_h.hline(corpo.x_range(), linha.top() - 6.0, Stroke::new(1.0, DIVISOR));
                let fim_video = self.regua.x(self.duracao);
                p.rect_filled(Rect::from_x_y_ranges(self.regua.x(Tick::ZERO)..=fim_video, linha.y_range()), 4.0, SUPERFICIE);
                for (i, tex) in &self.miniaturas {
                    let t0 = regua::tick(*i as f64 * PASSO_MINIATURA);
                    let t1 = regua::tick((*i + 1) as f64 * PASSO_MINIATURA);
                    let r = Rect::from_x_y_ranges(self.regua.x(t0)..=self.regua.x(t1).min(fim_video), linha.y_range());
                    if r.width() > 1.0 {
                        // recorta a miniatura na largura do trecho, mantendo a proporção
                        let [w, h] = tex.size();
                        let fracao = ((r.width() / r.height()) / (w as f32 / h as f32)).min(1.0);
                        p.image(tex.id(), r, Rect::from_min_max(Pos2::new(0.5 - fracao / 2.0, 0.0), Pos2::new(0.5 + fracao / 2.0, 1.0)), Color32::from_gray(200));
                    }
                }
                // faixa de áudio: a onda do som já mixado, para guiar o tempo pela fala e pela música
                let audio = Rect::from_min_size(Pos2::new(pista.left(), linha.bottom() + 4.0), vec2(pista.width(), 36.0));
                cab.text(Pos2::new(cabecas.left() + 16.0, audio.center().y), Align2::LEFT_CENTER, "ÁUDIO", tema::mono(11.0), TEXTO_FRACO);
                p.rect_filled(Rect::from_x_y_ranges(self.regua.x(Tick::ZERO)..=fim_video, audio.y_range()), 4.0, SUPERFICIE);
                match &self.onda {
                    Some(onda) => desenhar_onda(&p, audio, &self.regua, onda, fim_video),
                    None => {
                        p.text(audio.left_center() + vec2(10.0, 0.0), Align2::LEFT_CENTER, "CALCULANDO O SOM…", tema::mono(10.0), ROTULO);
                    }
                }
                let referencia = Rect::from_x_y_ranges(ini..=fim, linha.top()..=audio.bottom());

                let sombra = Color32::from_black_alpha(150);
                p.rect_filled(Rect::from_x_y_ranges(pista.left()..=ini, regua_r.bottom()..=y), 0.0, sombra);
                p.rect_filled(Rect::from_x_y_ranges(fim..=pista.right(), regua_r.bottom()..=y), 0.0, sombra);
                for x in [self.regua.x(m.mapa.inicio_clipe), self.regua.x(m.mapa.fim_clipe())] {
                    p.vline(x, regua_r.top()..=audio.bottom(), Stroke::new(1.0, COR_MOTION));
                }
                p.rect_stroke(referencia, 4.0, Stroke::new(1.5, COR_MOTION), StrokeKind::Outside);
            }
        }

        // clique/arraste na pista move o cursor
        if let Some(pt) = ponteiro {
            if resp.dragged() || resp.clicked() {
                let t = self.regua.tempo(pt.x);
                self.cursor = Tick(t.0.clamp(0, self.duracao.0));
            }
        }
        if let Some(id) = clique {
            self.selecionado = Some(id);
        }
        if let Some(id) = clique_duplo {
            self.selecionado = Some(id);
            if self.clipe(id).is_some_and(|c| c.tipo == Tipo::Motion) {
                self.abrir_motion(id);
            }
        }
        if let Some(m) = &self.motion {
            if !self.trilhas.iter().flat_map(|t| &t.clipes).any(|c| c.id == m.clip) {
                self.fechar_motion();
            }
        }

        // cursor
        let x = self.regua.x(self.cursor);
        if pista.x_range().contains(x) {
            p.vline(x, regua_r.top()..=corpo.bottom(), Stroke::new(1.0, CURSOR));
            p.rect_filled(Rect::from_center_size(Pos2::new(x, regua_r.top() + 10.0), vec2(11.0, 14.0)), CornerRadius { nw: 3, ne: 3, sw: 6, se: 6 }, CURSOR);
        }
    }

    fn desenhar_regua(&self, p: &egui::Painter, r: Rect) {
        let passo = self.regua.passo_marcas();
        let primeiro = (self.regua.inicio_seg / passo).floor() as i64;
        let ultimo = ((self.regua.inicio_seg + f64::from(r.width() / self.regua.px_por_seg)) / passo).ceil() as i64;
        for i in primeiro.max(0)..=ultimo {
            let s = i as f64 * passo;
            let x = self.regua.x(regua::tick(s));
            if !r.x_range().contains(x) {
                continue;
            }
            p.vline(x, (r.top() + 8.0)..=r.bottom(), Stroke::new(1.0, Color32::from_gray(0x2A)));
            p.text(Pos2::new(x + 4.0, r.top() + 10.0), Align2::LEFT_TOP, regua::rotulo(s), tema::mono(10.0), ROTULO);
        }
        if let Some(m) = &self.motion {
            // barra fina de "trecho do motion" na régua
            let a = self.regua.x(m.mapa.inicio_clipe).max(r.left());
            let b = self.regua.x(m.mapa.fim_clipe()).min(r.right());
            if b > a {
                p.rect_filled(Rect::from_x_y_ranges(a..=b, (r.top() + 2.0)..=(r.top() + 5.0)), 2.0, COR_MOTION);
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Peças pequenas
// ---------------------------------------------------------------------------------------------

fn cor_tipo(t: Tipo) -> Color32 {
    match t {
        Tipo::Video => COR_VIDEO,
        Tipo::Audio => COR_AUDIO,
        Tipo::Motion => COR_MOTION,
    }
}

fn desenhar_clipe(p: &egui::Painter, r: Rect, cor: Color32, nome: &str, selecionado: bool) {
    if r.width() < 1.0 {
        return;
    }
    let fundo = Color32::from_rgb(cor.r() / 3, cor.g() / 3, cor.b() / 3);
    let borda = if selecionado { Stroke::new(1.5, DESTAQUE) } else { Stroke::new(1.0, cor) };
    p.rect(r, 5.0, fundo, borda, StrokeKind::Inside);
    p.rect_filled(Rect::from_min_size(r.min, vec2(r.width(), 3.0)), CornerRadius { nw: 5, ne: 5, sw: 0, se: 0 }, cor);
    if r.width() > 30.0 {
        let max = ((r.width() - 12.0) / 6.5) as usize;
        p.text(r.left_center() + vec2(8.0, 1.0), Align2::LEFT_CENTER, cortar(nome, max), egui::FontId::proportional(11.5), TEXTO);
    }
}

/// Onda espelhada (para cima e para baixo do centro): em cada coluna de pixel, o pico do trecho
/// de tempo que ela cobre.
fn desenhar_onda(p: &egui::Painter, r: Rect, regua: &Regua, onda: &[f32], fim_video: f32) {
    let por_seg = f64::from(PONTOS_ONDA_POR_SEG);
    let cor = Color32::from_rgb(0x7F, 0xA8, 0xC9);
    let meio = r.center().y;
    let altura = r.height() / 2.0 - 3.0;
    let mut x = r.left().max(regua.x(Tick::ZERO));
    while x < r.right().min(fim_video) {
        let a = (regua::seg(regua.tempo(x)) * por_seg).floor().max(0.0) as usize;
        let b = ((regua::seg(regua.tempo(x + 1.0)) * por_seg).ceil() as usize).max(a + 1).min(onda.len());
        if a < b {
            let pico = onda[a..b].iter().cloned().fold(0.0, f32::max);
            let h = (pico.sqrt() * altura).max(0.5);
            p.vline(x, (meio - h)..=(meio + h), Stroke::new(1.0, cor));
        }
        x += 1.0;
    }
}

fn cortar(s: &str, max: usize) -> String {
    if s.chars().count() <= max { s.to_string() } else { s.chars().take(max.saturating_sub(1)).chain(std::iter::once('…')).collect() }
}

fn rotulo(ui: &mut Ui, texto: &str) {
    ui.label(egui::RichText::new(texto).font(tema::mono(10.5)).color(ROTULO));
}

fn campo(ui: &mut Ui, nome: &str, valor: &str) {
    ui.label(egui::RichText::new(nome).small().color(TEXTO_FRACO));
    ui.label(egui::RichText::new(valor).font(tema::mono(12.0)));
    ui.end_row();
}

fn pilula(ui: &mut Ui, cor: Color32, texto: &str) {
    egui::Frame::new().fill(SUPERFICIE).stroke(Stroke::new(1.0, BORDA)).corner_radius(255).inner_margin(egui::Margin::symmetric(12, 4)).show(ui, |ui| {
        ui.horizontal(|ui| {
            let (r, _) = ui.allocate_exact_size(vec2(9.0, 9.0), Sense::hover());
            ui.painter().rect_filled(r, 3.0, cor);
            ui.label(egui::RichText::new(texto).font(tema::forte(13.0)));
        });
    });
}

fn aba(ui: &mut Ui, texto: &str, ativa: bool) -> egui::Response {
    let (fundo, cor) = if ativa { (DESTAQUE, FUNDO) } else { (SUPERFICIE_2, TEXTO_FRACO) };
    ui.add(egui::Button::new(egui::RichText::new(texto).color(cor)).fill(fundo).stroke(Stroke::NONE))
}

fn linha_lista(ui: &mut Ui, cor: Color32, nome: &str, tipo: &str, selecionado: bool) -> egui::Response {
    let largura = ui.available_width();
    let (r, resp) = ui.allocate_exact_size(vec2(largura, 34.0), Sense::click());
    let p = ui.painter();
    if selecionado {
        p.rect(r, 10.0, SELECIONADO, Stroke::new(1.0, BORDA_FORTE), StrokeKind::Inside);
    } else if resp.hovered() {
        p.rect_filled(r, 10.0, SUPERFICIE);
    }
    p.rect_filled(Rect::from_center_size(r.left_center() + vec2(16.0, 0.0), vec2(10.0, 10.0)), 3.0, cor);
    p.text(r.left_center() + vec2(30.0, 0.0), Align2::LEFT_CENTER, cortar(nome, 24), egui::FontId::proportional(12.5), if selecionado { Color32::WHITE } else { TEXTO_2 });
    p.text(r.right_center() - vec2(10.0, 0.0), Align2::RIGHT_CENTER, tipo, tema::mono(10.0), ROTULO);
    resp
}

fn resumo_hardware(h: &str) -> String {
    if h.contains("Available") { h.split('"').nth(1).unwrap_or("ligada").to_uppercase() } else { "NÃO".into() }
}

/// Projeto de exemplo enquanto não há tela de "novo projeto": a demo do FilmCraft com a tarja
/// animada da demo do EffectCraft por cima, aos 3 s.
fn abrir_exemplo(s: &mut Session) -> Result<(), String> {
    s.execute("file.openDemoProject", json!({})).map_err(|e| e.to_string())?;
    let p = effectcraft_engine::demo::demo_project();
    let comp = p.items.values().find(|i| i.name == "Lower Third" && p.comp(i.id).is_some()).map(|i| i.id).ok_or("demo sem tarja")?;
    let pasta = std::env::temp_dir().join("oz-video");
    std::fs::create_dir_all(&pasta).map_err(|e| e.to_string())?;
    let arq = pasta.join("Tarja.ozmotion");
    std::fs::write(&arq, oz_ponte::escrever_arquivo(&p, comp)).map_err(|e| e.to_string())?;
    s.execute("graphics.newFromFile", json!({"path": arq.to_string_lossy(), "time": regua::tick(3.0).0})).map_err(|e| e.to_string())?;
    Ok(())
}
