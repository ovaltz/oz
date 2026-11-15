//! Tela "Cortes" (13/11): do vídeo longo aos cortes prontos em 9:16.
//!
//! Três passos: escolher o vídeo (e o relatório do OZ Live, se for live) → o app ouve o vídeo e
//! acha os momentos → lista para aprovar, ajustar e exportar (ou abrir no editor).
//! Todo trabalho pesado roda fora da thread da tela, com progresso e cancelar.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::{Receiver, TryRecvError};

use super::*;
use crate::cortes::{self, Corte, Origem, Palavra};
use crate::cortes_fluxo;
use crate::transcricao::Trabalho;

const MODELO_FALA: &str = "whisper-base";
/// Quantos momentos de uma live entram na análise (os mais fortes).
const MAX_MOMENTOS: usize = 20;

pub(super) struct ItemCorte {
    pub corte: Corte,
    pub aprovado: bool,
}

struct Montado {
    sessao: Session,
    formato: filmcraft_project::ItemId,
    nome: String,
}

enum Etapa {
    Montar,
    BaixandoRosto(Receiver<Result<(), String>>, Box<Montado>),
    Rosto(Box<Montado>, Box<rosto::Seguidor>),
    Exportando(Box<Montado>, u64),
}

pub(super) struct Fila {
    ordem: Vec<usize>,
    k: usize,
    etapa: Etapa,
    /// Em vez de exportar, abre o corte no editor (um corte só).
    abrir: bool,
}

pub(super) enum Estado {
    Entrada,
    BaixandoModelo(Trabalho<()>),
    Ouvindo(Trabalho<Vec<Palavra>>),
    Pensando { rx: Receiver<Result<Vec<Corte>, String>>, feito: Arc<AtomicU32>, total: u32, cancelar: Arc<AtomicBool> },
    /// Sem chave da API: a pessoa copia o pedido de cada bloco para o claude.ai e cola a resposta.
    PeloSite { blocos: Vec<(f64, f64)>, k: usize, resposta: String, achados: Vec<Corte>, erro: Option<String> },
    Lista,
    Exportando(Fila),
}

pub(super) struct TelaCortes {
    video: Option<PathBuf>,
    relatorio: Option<cortes::Relatorio>,
    relatorio_nome: String,
    /// Diferença em segundos entre o começo do relatório e o começo do vídeo.
    ajuste: f64,
    sessao: Option<Session>,
    duracao: f64,
    palavras: Vec<Palavra>,
    momentos: Vec<Corte>,
    pub(super) itens: Vec<ItemCorte>,
    sel: usize,
    pub(super) estado: Estado,
    aviso: Option<String>,
    legendas: bool,
    preset: usize,
    seguir_rosto: bool,
    pasta: PathBuf,
    chave_nova: String,
    quadros: Option<quadros::Quadros>,
    previa: Option<(TextureHandle, (usize, i64))>,
    /// Onde a prévia está dentro do corte (0 a 1).
    previa_pos: f32,
    feitos: Vec<String>,
    pub(super) auto_exportar: bool,
    /// Tipo de vídeo (ver `cortes::MODELOS`).
    pub(super) modelo: &'static str,
}

impl Default for TelaCortes {
    fn default() -> Self {
        Self {
            video: None,
            relatorio: None,
            relatorio_nome: String::new(),
            ajuste: 0.0,
            sessao: None,
            duracao: 0.0,
            palavras: Vec::new(),
            momentos: Vec::new(),
            itens: Vec::new(),
            sel: 0,
            estado: Estado::Entrada,
            aviso: None,
            legendas: true,
            preset: 0,
            seguir_rosto: true,
            pasta: exportar::pasta_padrao().join("oz cortes"),
            chave_nova: String::new(),
            quadros: None,
            previa: None,
            previa_pos: 0.0,
            feitos: Vec::new(),
            auto_exportar: false,
            modelo: "podcast",
        }
    }
}

/// A chave do Claude. Nos testes nunca há chave (nada de chamar a API de verdade).
fn chave_da_ia() -> Option<String> {
    if cfg!(test) { None } else { ia::chave_salva() }
}

fn hms(seg: f64) -> String {
    let s = seg.max(0.0).round() as i64;
    if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, (s / 60) % 60, s % 60) } else { format!("{}:{:02}", s / 60, s % 60) }
}

fn nome_de_arquivo(t: &str) -> String {
    let limpo: String = t.chars().map(|c| if c.is_alphanumeric() || c == ' ' || c == '-' { c } else { ' ' }).collect();
    let limpo = limpo.split_whitespace().collect::<Vec<_>>().join(" ");
    if limpo.is_empty() { "corte".into() } else { limpo.chars().take(60).collect() }
}

/// Pede ao Claude os cortes de cada bloco da transcrição (thread).
fn pensar_fala(chave: String, palavras: Vec<Palavra>, duracao: f64, modelo: &'static str, feito: Arc<AtomicU32>, cancelar: Arc<AtomicBool>) -> Result<Vec<Corte>, String> {
    let blocos = cortes::janelas(duracao);
    let por_bloco = (cortes::quantos(duracao) / blocos.len().max(1)).max(2) + 1;
    let mut achados = Vec::new();
    let mut ultimo_erro = None;
    for (de, ate) in &blocos {
        if cancelar.load(Ordering::Relaxed) {
            return Err("cancelado".into());
        }
        let texto = cortes::texto_com_tempo(&palavras, *de, *ate);
        if !texto.trim().is_empty() {
            match ia::pedir_json(&chave, &cortes::instrucoes_modelo(por_bloco, modelo), &texto, &cortes::esquema()).and_then(|r| cortes::ler_resposta(&r, *de, *ate, Origem::Fala)) {
                Ok(c) => achados.extend(c),
                Err(e) => ultimo_erro = Some(e),
            }
        }
        feito.fetch_add(1, Ordering::Relaxed);
    }
    if achados.is_empty() {
        return Err(ultimo_erro.unwrap_or_else(|| "A IA não achou nenhum trecho bom nesse vídeo.".into()));
    }
    let mut v = cortes::finalizar(cortes::juntar_repetidos(achados), &palavras, duracao);
    v.truncate(cortes::quantos(duracao));
    Ok(v)
}

/// Dá título, descrição, nota e bordas a cada momento da live (thread). Um momento que a IA não
/// conseguir analisar continua na lista, sem título.
fn pensar_live(chave: String, palavras: Vec<Palavra>, momentos: Vec<Corte>, feito: Arc<AtomicU32>, cancelar: Arc<AtomicBool>) -> Result<Vec<Corte>, String> {
    let mut saida = Vec::new();
    for m in momentos {
        if cancelar.load(Ordering::Relaxed) {
            return Err("cancelado".into());
        }
        let texto = cortes::texto_do_momento(&m, &palavras);
        let r = ia::pedir_json(&chave, &cortes::instrucoes_titulo(), &texto, &cortes::esquema()).and_then(|r| cortes::ler_resposta(&r, m.inicio, m.fim, Origem::Live));
        let mut c = m.clone();
        if let Ok(Some(ia)) = r.map(|v| v.into_iter().next()) {
            c.inicio = ia.inicio;
            c.fim = ia.fim;
            c.titulo = ia.titulo;
            c.descricao = ia.descricao;
            c.nota = ia.nota;
            c.motivos.extend(ia.motivos);
        }
        saida.push(c);
        feito.fetch_add(1, Ordering::Relaxed);
    }
    Ok(saida)
}

impl OzVideo {
    pub(super) fn abrir_cortes(&mut self) {
        self.tela = Tela::Cortes;
    }

    fn cortes_escolher_video(&mut self) {
        let Some(p) = rfd::FileDialog::new().set_title("Vídeo para cortar").add_filter("Vídeo", &["mp4", "mov", "mkv", "webm", "m4v", "avi", "ts", "flv"]).pick_file() else { return };
        self.cortes_carregar_video(p);
    }

    pub(super) fn cortes_carregar_video(&mut self, p: PathBuf) {
        match cortes_fluxo::abrir_video(&p.to_string_lossy(), "cortes") {
            Ok((s, dur)) => {
                let c = &mut self.cortes;
                c.quadros = Some(quadros::Quadros::novo(&s, 96 * 1024 * 1024));
                c.sessao = Some(s);
                c.duracao = dur;
                c.video = Some(p);
                c.aviso = None;
                c.itens.clear();
                c.palavras.clear();
                c.previa = None;
                c.estado = Estado::Entrada;
            }
            Err(e) => self.cortes.aviso = Some(e),
        }
    }

    fn cortes_escolher_relatorio(&mut self) {
        let mut d = rfd::FileDialog::new().set_title("Relatório do OZ Live").add_filter("Relatório", &["json"]);
        if let Ok(home) = std::env::var("USERPROFILE") {
            let pasta = PathBuf::from(home).join("Documents").join("OZ Live").join("Relatórios");
            if pasta.is_dir() {
                d = d.set_directory(pasta);
            }
        }
        let Some(p) = d.pick_file() else { return };
        self.cortes_carregar_relatorio(p);
    }

    pub(super) fn cortes_carregar_relatorio(&mut self, p: PathBuf) {
        match std::fs::read_to_string(&p).map_err(|e| e.to_string()).and_then(|t| cortes::ler_relatorio(&t)) {
            Ok(r) => {
                // gravação do OBS começa junto com a live; VOD da plataforma tem a diferença medida
                self.cortes.ajuste = r.deslocamentos.iter().find(|(k, _)| k == "obs").or(r.deslocamentos.first()).map(|(_, v)| *v).unwrap_or(0.0);
                self.cortes.relatorio_nome = p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                self.cortes.relatorio = Some(r);
                self.cortes.aviso = None;
            }
            Err(e) => self.cortes.aviso = Some(e),
        }
    }

    /// Começa a análise: baixa o modelo de fala se faltar, depois ouve o vídeo.
    pub(super) fn cortes_analisar(&mut self) {
        let pronto = self.transcritor_teste.is_some() || transcricao::modelos().iter().any(|m| m.id == MODELO_FALA && m.baixado);
        if !pronto {
            self.cortes.estado = Estado::BaixandoModelo(transcricao::baixar(MODELO_FALA));
            return;
        }
        self.cortes_ouvir();
    }

    fn cortes_ouvir(&mut self) {
        let c = &mut self.cortes;
        let Some(s) = &c.sessao else { return };
        // live: só as janelas dos momentos mais fortes; fala: o vídeo inteiro
        let trechos = match &c.relatorio {
            Some(r) => {
                let mut m = cortes::momentos_da_live(r, c.ajuste, c.duracao);
                m.truncate(MAX_MOMENTOS);
                if m.is_empty() {
                    c.aviso = Some("Esse relatório não tem nenhum momento marcado (clipa, marcação, doação ou chat agitado).".into());
                    return;
                }
                let t = m.iter().map(|x| ((x.inicio - 5.0).max(0.0), x.fim + 5.0)).collect();
                c.momentos = m;
                t
            }
            None => vec![(0.0, c.duracao)],
        };
        let t = match &self.transcritor_teste {
            Some(t) => Ok(t.clone()),
            None => transcricao::carregar(MODELO_FALA),
        };
        match t.and_then(|t| transcricao::transcrever_trechos(s, t, Some("pt".into()), trechos)) {
            Ok(tr) => c.estado = Estado::Ouvindo(tr),
            Err(e) => {
                c.aviso = Some(e);
                c.estado = Estado::Entrada;
            }
        }
    }

    /// Com a fala pronta: pede os cortes à IA (ou segue sem ela na live).
    fn cortes_pensar(&mut self) {
        let chave = chave_da_ia();
        let c = &mut self.cortes;
        let live = c.relatorio.is_some();
        if live {
            // bordas pela fala, quando há
            for m in &mut c.momentos {
                let (a, b) = cortes::ajustar_bordas(&c.palavras, m.inicio, m.fim, 3.0);
                if b - a >= cortes::DURACAO_MIN {
                    m.inicio = a;
                    m.fim = b;
                }
            }
        }
        let Some(chave) = chave else {
            if live {
                let m = std::mem::take(&mut c.momentos);
                self.cortes_mostrar_lista(m);
            } else {
                c.estado = Estado::PeloSite { blocos: cortes::janelas(c.duracao), k: 0, resposta: String::new(), achados: Vec::new(), erro: None };
            }
            return;
        };
        let (tx, rx) = std::sync::mpsc::channel();
        let feito = Arc::new(AtomicU32::new(0));
        let cancelar = Arc::new(AtomicBool::new(false));
        let (f, k) = (feito.clone(), cancelar.clone());
        let palavras = c.palavras.clone();
        let total;
        if live {
            let momentos = c.momentos.clone();
            total = momentos.len() as u32;
            std::thread::spawn(move || {
                let _ = tx.send(pensar_live(chave, palavras, momentos, f, k));
            });
        } else {
            let dur = c.duracao;
            let modelo = c.modelo;
            total = cortes::janelas(dur).len() as u32;
            std::thread::spawn(move || {
                let _ = tx.send(pensar_fala(chave, palavras, dur, modelo, f, k));
            });
        }
        c.estado = Estado::Pensando { rx, feito, total, cancelar };
    }

    fn cortes_mostrar_lista(&mut self, cortes: Vec<Corte>) {
        let c = &mut self.cortes;
        c.itens = cortes
            .into_iter()
            .enumerate()
            .map(|(i, mut corte)| {
                if corte.titulo.trim().is_empty() {
                    corte.titulo = format!("Momento {}", i + 1);
                }
                // aprovados de saída: os de nota boa (ou todos, sem nota)
                let aprovado = corte.nota.map(|n| n.total() >= 50).unwrap_or(true);
                ItemCorte { corte, aprovado }
            })
            .collect();
        c.sel = 0;
        c.previa = None;
        c.previa_pos = 0.0;
        c.estado = Estado::Lista;
    }

    /// Anda os trabalhos em segundo plano (chamado a cada quadro da tela de Cortes).
    fn cortes_andar(&mut self, ctx: &egui::Context) {
        let estado = std::mem::replace(&mut self.cortes.estado, Estado::Entrada);
        self.cortes.estado = match estado {
            Estado::BaixandoModelo(t) => match t.resultado.try_recv() {
                Ok(Ok(())) => {
                    self.cortes_ouvir();
                    return;
                }
                Ok(Err(e)) => {
                    self.cortes.aviso = Some(format!("Não consegui baixar o modelo de fala: {e}"));
                    Estado::Entrada
                }
                Err(TryRecvError::Empty) => {
                    ctx.request_repaint_after(std::time::Duration::from_millis(150));
                    Estado::BaixandoModelo(t)
                }
                Err(_) => Estado::Entrada,
            },
            Estado::Ouvindo(t) => match t.resultado.try_recv() {
                Ok(Ok(p)) => {
                    self.cortes.palavras = p;
                    if self.cortes.relatorio.is_none() && self.cortes.palavras.len() < 20 {
                        self.cortes.aviso = Some("Quase não achei fala nesse vídeo. Para live de jogo, escolha também o relatório do OZ Live.".into());
                        Estado::Entrada
                    } else {
                        self.cortes_pensar();
                        return;
                    }
                }
                Ok(Err(e)) => {
                    if e != "cancelado" {
                        self.cortes.aviso = Some(format!("A transcrição parou: {e}"));
                    }
                    Estado::Entrada
                }
                Err(TryRecvError::Empty) => {
                    ctx.request_repaint_after(std::time::Duration::from_millis(150));
                    Estado::Ouvindo(t)
                }
                Err(_) => Estado::Entrada,
            },
            Estado::Pensando { rx, feito, total, cancelar } => match rx.try_recv() {
                Ok(Ok(v)) => {
                    self.cortes_mostrar_lista(v);
                    return;
                }
                Ok(Err(e)) => {
                    if e != "cancelado" {
                        self.cortes.aviso = Some(e);
                    }
                    Estado::Entrada
                }
                Err(TryRecvError::Empty) => {
                    ctx.request_repaint_after(std::time::Duration::from_millis(200));
                    Estado::Pensando { rx, feito, total, cancelar }
                }
                Err(_) => Estado::Entrada,
            },
            Estado::Exportando(f) => {
                self.cortes_andar_fila(ctx, f);
                return;
            }
            outro => outro,
        };
    }

    fn cortes_comecar_fila(&mut self, ordem: Vec<usize>, abrir: bool) {
        if ordem.is_empty() {
            return;
        }
        self.cortes.feitos.clear();
        self.cortes.aviso = None;
        self.cortes.estado = Estado::Exportando(Fila { ordem, k: 0, etapa: Etapa::Montar, abrir });
    }

    /// Monta o projeto do corte: vídeo aparado, fala, legenda e 9:16.
    fn cortes_montar(&mut self, i: usize) -> Result<Montado, String> {
        let c = &self.cortes;
        let item = c.itens.get(i).ok_or("corte não encontrado")?;
        let video = c.video.as_ref().ok_or("sem vídeo")?;
        let nome = nome_de_arquivo(&item.corte.titulo);
        let (mut s, _) = cortes_fluxo::abrir_video(&video.to_string_lossy(), &nome)?;
        aplicar_config_na_sessao(&mut s, &self.config);
        let presets = oz_ponte::legendas::presets();
        let estilo = c.legendas.then(|| presets.get(c.preset).or(presets.first()).map(|p| p.estilo.clone())).flatten();
        let pasta = self.config.pasta_cache().join("cortes").join(format!("{nome} {}", std::process::id()));
        let p = cortes_fluxo::preparar(&mut s, item.corte.inicio, item.corte.fim, &c.palavras, estilo.as_ref(), &projeto::livre(&pasta))?;
        Ok(Montado { sessao: s, formato: p.formato, nome })
    }

    fn cortes_andar_fila(&mut self, ctx: &egui::Context, mut f: Fila) {
        ctx.request_repaint_after(std::time::Duration::from_millis(60));
        let etapa = std::mem::replace(&mut f.etapa, Etapa::Montar);
        // o que fazer com um corte montado (com ou sem rosto seguido)
        enum Passo {
            Fica(Etapa),
            Pronto(Box<Montado>),
            Falhou(String),
            Proximo,
        }
        let passo = match etapa {
            Etapa::Montar => match self.cortes_montar(f.ordem[f.k]) {
                Err(e) => Passo::Falhou(e),
                Ok(m) => {
                    let m = Box::new(m);
                    if !self.cortes.seguir_rosto {
                        Passo::Pronto(m)
                    } else if !rosto::modelo_baixado() {
                        let (tx, rx) = std::sync::mpsc::channel();
                        std::thread::spawn(move || {
                            let _ = tx.send(rosto::baixar_modelo());
                        });
                        Passo::Fica(Etapa::BaixandoRosto(rx, m))
                    } else {
                        let dur = modelo::duracao(&m.sessao.active_sequence().map(|q| modelo::trilhas(&m.sessao.project, q)).unwrap_or_default());
                        match rosto::Seguidor::novo(&m.sessao, Tick::ZERO, dur, 0.5) {
                            Ok(a) => Passo::Fica(Etapa::Rosto(m, Box::new(a))),
                            Err(_) => Passo::Pronto(m),
                        }
                    }
                }
            },
            Etapa::BaixandoRosto(rx, m) => match rx.try_recv() {
                Ok(Ok(())) => {
                    let dur = modelo::duracao(&m.sessao.active_sequence().map(|q| modelo::trilhas(&m.sessao.project, q)).unwrap_or_default());
                    match rosto::Seguidor::novo(&m.sessao, Tick::ZERO, dur, 0.5) {
                        Ok(a) => Passo::Fica(Etapa::Rosto(m, Box::new(a))),
                        Err(_) => Passo::Pronto(m),
                    }
                }
                Err(TryRecvError::Empty) => Passo::Fica(Etapa::BaixandoRosto(rx, m)),
                // sem o detector, o corte sai com a janela no meio
                _ => Passo::Pronto(m),
            },
            Etapa::Rosto(mut m, mut a) => {
                let inicio = std::time::Instant::now();
                while !a.terminou() && inicio.elapsed() < std::time::Duration::from_millis(25) {
                    a.andar(&m.sessao, 1);
                }
                if !a.terminou() {
                    ctx.request_repaint();
                    Passo::Fica(Etapa::Rosto(m, a))
                } else {
                    if a.com_rosto() > 0 {
                        let _ = formatos::seguir_caminho(&mut m.sessao, m.formato, &a.resultado());
                    }
                    Passo::Pronto(m)
                }
            }
            Etapa::Exportando(m, job) => match exportar::situacao(&m.sessao, job) {
                exportar::Situacao::Andando(_) => Passo::Fica(Etapa::Exportando(m, job)),
                exportar::Situacao::Pronto { caminho, .. } => {
                    self.cortes.feitos.push(caminho);
                    Passo::Proximo
                }
                exportar::Situacao::Falhou(e) => Passo::Falhou(e),
            },
        };
        match passo {
            Passo::Fica(e) => {
                f.etapa = e;
                self.cortes.estado = Estado::Exportando(f);
            }
            Passo::Pronto(m) => {
                let mut m = *m;
                if f.abrir {
                    // abre no editor, já no 9:16
                    self.cortes.estado = Estado::Lista;
                    let (formato, nome) = (m.formato, m.nome.clone());
                    self.trocar_sessao(m.sessao, None, nome);
                    self.abrir_formato(formato);
                    return;
                }
                let _ = std::fs::create_dir_all(&self.cortes.pasta);
                let caminho = projeto::livre(&self.cortes.pasta.join(format!("{}.mp4", m.nome)));
                let pedido = exportar::Pedido {
                    caminho: caminho.to_string_lossy().to_string(),
                    tipo: exportar::TipoArquivo::Mp4,
                    sequencia: Some(m.formato.0),
                    placa_de_video: self.previa.is_some(),
                    trecho: None,
                    escala: 1.0,
                    tamanho: None,
                    ajuste: exportar::Ajuste::Preencher,
                };
                match exportar::iniciar(&mut m.sessao, &pedido) {
                    Ok(job) => {
                        f.etapa = Etapa::Exportando(Box::new(m), job);
                        self.cortes.estado = Estado::Exportando(f);
                    }
                    Err(e) => self.cortes_proximo_da_fila(f, Some(e)),
                }
            }
            Passo::Falhou(e) => self.cortes_proximo_da_fila(f, Some(e)),
            Passo::Proximo => self.cortes_proximo_da_fila(f, None),
        }
    }

    fn cortes_proximo_da_fila(&mut self, mut f: Fila, erro: Option<String>) {
        if let Some(e) = erro {
            let titulo = self.cortes.itens.get(f.ordem[f.k]).map(|i| i.corte.titulo.clone()).unwrap_or_default();
            self.cortes.aviso = Some(format!("\"{titulo}\" não saiu: {e}"));
        }
        f.k += 1;
        if f.k < f.ordem.len() && !f.abrir {
            f.etapa = Etapa::Montar;
            self.cortes.estado = Estado::Exportando(f);
        } else {
            self.cortes.estado = Estado::Lista;
        }
    }

    // -----------------------------------------------------------------------------------------
    // A tela
    // -----------------------------------------------------------------------------------------

    pub(super) fn tela_cortes(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        self.cortes_andar(&ctx);
        // `--cortes-exportar` (conferência sem mouse): exporta os aprovados assim que a lista chega
        if self.cortes.auto_exportar && matches!(self.cortes.estado, Estado::Lista) && !self.cortes.itens.is_empty() {
            self.cortes.auto_exportar = false;
            let ordem = self.cortes.itens.iter().enumerate().filter(|(_, i)| i.aprovado).map(|(k, _)| k).collect();
            self.cortes_comecar_fila(ordem, false);
        }
        if self.tela != Tela::Cortes {
            return; // abriu no editor
        }
        if let (Some(q), Some(s)) = (&mut self.cortes.quadros, &self.cortes.sessao) {
            q.acompanhar(s, &ctx);
        }
        // a lista usa a janela toda; os outros passos ficam numa coluna no meio, como a entrada
        let cheio = ui.max_rect().shrink2(vec2(32.0, 24.0));
        let area = if matches!(self.cortes.estado, Estado::Lista) {
            cheio
        } else {
            let largura = 760.0_f32.min(cheio.width());
            Rect::from_min_size(Pos2::new(cheio.center().x - largura / 2.0, cheio.top() + (cheio.height() * 0.12).min(90.0)), vec2(largura, cheio.height()))
        };
        let mut ui = ui.new_child(egui::UiBuilder::new().max_rect(area).layout(egui::Layout::top_down(egui::Align::Min)));
        let ui = &mut ui;

        ui.horizontal(|ui| {
            if botao_pilula(ui, "‹ Início", false, None).clicked() {
                let ocupado = !matches!(self.cortes.estado, Estado::Entrada | Estado::Lista | Estado::PeloSite { .. });
                if !ocupado {
                    self.tela = Tela::Entrada;
                }
            }
            ui.add_space(8.0);
            ui.label(egui::RichText::new("Cortes").font(tema::forte(24.0)));
            if let Some(v) = &self.cortes.video {
                ui.add_space(12.0);
                let nome = v.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                ui.label(egui::RichText::new(format!("{} · {}", cortar(&nome, 48), hms(self.cortes.duracao))).color(TEXTO_FRACO));
            }
        });
        ui.add_space(18.0);

        let acao: Option<Acao> = match &mut self.cortes.estado {
            Estado::Entrada => Self::cortes_ui_entrada(ui, &mut self.cortes),
            Estado::BaixandoModelo(t) => ui_progresso(ui, "Baixando o modelo de fala (uma vez só)…", t.fracao(), true),
            Estado::Ouvindo(t) => ui_progresso(ui, "Ouvindo o vídeo…", t.fracao(), true),
            Estado::Pensando { feito, total, .. } => {
                let f = feito.load(Ordering::Relaxed) as f32 / (*total).max(1) as f32;
                ui_progresso(ui, "Escolhendo os melhores momentos…", f, true)
            }
            Estado::PeloSite { .. } => Self::cortes_ui_site(ui, &mut self.cortes),
            Estado::Lista => self.cortes_ui_lista(ui),
            Estado::Exportando(f) => {
                let (texto, fr) = match &f.etapa {
                    Etapa::Montar => ("Preparando o corte…".to_string(), 0.0),
                    Etapa::BaixandoRosto(..) => ("Baixando o detector de rosto (uma vez só)…".to_string(), 0.0),
                    Etapa::Rosto(_, a) => ("Seguindo o rosto…".to_string(), a.fracao() * 0.3),
                    Etapa::Exportando(m, job) => match exportar::situacao(&m.sessao, *job) {
                        exportar::Situacao::Andando(x) => ("Exportando…".to_string(), 0.3 + x * 0.7),
                        _ => ("Exportando…".to_string(), 1.0),
                    },
                };
                let titulo = self.cortes.itens.get(f.ordem[f.k]).map(|i| i.corte.titulo.clone()).unwrap_or_default();
                let rotulo_fila = if f.abrir { format!("{texto}  ·  {}", cortar(&titulo, 40)) } else { format!("{texto}  ·  corte {} de {}  ·  {}", f.k + 1, f.ordem.len(), cortar(&titulo, 40)) };
                let geral = (f.k as f32 + fr) / f.ordem.len().max(1) as f32;
                ui_progresso(ui, &rotulo_fila, geral, true)
            }
        };
        if let Some(a) = &self.cortes.aviso {
            ui.add_space(10.0);
            ui.label(egui::RichText::new(a).color(Color32::from_rgb(0xE5, 0x8A, 0x6A)));
        }

        match acao {
            Some(Acao::EscolherVideo) => self.cortes_escolher_video(),
            Some(Acao::EscolherRelatorio) => self.cortes_escolher_relatorio(),
            Some(Acao::TirarRelatorio) => self.cortes.relatorio = None,
            Some(Acao::Analisar) => {
                self.cortes.aviso = None;
                self.cortes_analisar();
            }
            Some(Acao::Cancelar) => self.cortes_cancelar(),
            Some(Acao::SalvarChave) => {
                let chave = std::mem::take(&mut self.cortes.chave_nova);
                match ia::salvar_chave(&chave) {
                    Ok(()) => self.cortes_pensar(),
                    Err(e) => self.cortes.aviso = Some(e),
                }
            }
            Some(Acao::Lista(v)) => self.cortes_mostrar_lista(v),
            Some(Acao::Exportar) => {
                let ordem = self.cortes.itens.iter().enumerate().filter(|(_, i)| i.aprovado).map(|(k, _)| k).collect();
                self.cortes_comecar_fila(ordem, false);
            }
            Some(Acao::AbrirNoEditor(i)) => self.cortes_comecar_fila(vec![i], true),
            Some(Acao::Recomecar) => {
                self.cortes.itens.clear();
                self.cortes.estado = Estado::Entrada;
            }
            None => {}
        }
    }

    fn cortes_cancelar(&mut self) {
        match std::mem::replace(&mut self.cortes.estado, Estado::Entrada) {
            Estado::BaixandoModelo(t) => t.cancelar.store(true, Ordering::Relaxed),
            Estado::Ouvindo(t) => t.cancelar.store(true, Ordering::Relaxed),
            Estado::Pensando { cancelar, .. } => cancelar.store(true, Ordering::Relaxed),
            Estado::Exportando(mut f) => {
                if let Etapa::Exportando(m, job) = &mut f.etapa {
                    exportar::cancelar(&mut m.sessao, *job);
                }
                self.cortes.estado = Estado::Lista;
            }
            Estado::PeloSite { .. } => {}
            outro => self.cortes.estado = outro,
        }
    }

    fn cortes_ui_entrada(ui: &mut Ui, c: &mut TelaCortes) -> Option<Acao> {
        let mut acao = None;
        ui.set_max_width(720.0);
        rotulo(ui, "1 · O VÍDEO");
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            if botao_pilula(ui, if c.video.is_some() { "Trocar vídeo" } else { "Escolher vídeo" }, c.video.is_none(), None).clicked() {
                acao = Some(Acao::EscolherVideo);
            }
            ui.label(egui::RichText::new("Podcast, entrevista, aula ou a gravação da live.").color(TEXTO_FRACO));
        });
        ui.add_space(22.0);

        rotulo(ui, "2 · É UMA LIVE? (OPCIONAL)");
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            if botao_pilula(ui, if c.relatorio.is_some() { "Trocar relatório" } else { "Escolher relatório do OZ Live" }, false, None).clicked() {
                acao = Some(Acao::EscolherRelatorio);
            }
            if c.relatorio.is_some() && ui.small_button("Tirar").clicked() {
                acao = Some(Acao::TirarRelatorio);
            }
        });
        ui.add_space(6.0);
        match &c.relatorio {
            Some(r) => {
                let titulo = if r.titulo.is_empty() { c.relatorio_nome.clone() } else { r.titulo.clone() };
                ui.label(egui::RichText::new(format!("{} · {} de live · {} sinais do chat", cortar(&titulo, 50), hms(r.duracao), r.sinais.len())).color(TEXTO_2));
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("O vídeo começa").color(TEXTO_FRACO));
                    ui.add(egui::DragValue::new(&mut c.ajuste).speed(0.5).suffix(" s").range(-36000.0..=36000.0));
                    ui.label(egui::RichText::new("depois do começo do relatório (negativo = antes).").color(TEXTO_FRACO));
                });
                ui.label(egui::RichText::new("Gravação do OBS feita junto com a live costuma ser 0. Se os cortes saírem adiantados ou atrasados, ajuste aqui.").small().color(ROTULO));
            }
            None => {
                ui.label(egui::RichText::new("Com o relatório, os cortes vêm de onde o chat reagiu: clipa, marcações, doações e chat agitado. Sem ele, os cortes vêm da fala.").color(TEXTO_FRACO));
            }
        }
        ui.add_space(20.0);
        // o tipo de vídeo muda o que conta como bom momento
        ui.label(egui::RichText::new("TIPO DE VÍDEO").font(tema::mono(10.5)).color(ROTULO));
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
            for (id, nome, dica, _) in cortes::MODELOS {
                if aba(ui, nome, c.modelo == id).on_hover_text(dica).clicked() {
                    c.modelo = id;
                }
            }
        });
        if let Some(m) = cortes::MODELOS.iter().find(|m| m.0 == c.modelo) {
            ui.label(egui::RichText::new(m.2).small().color(TEXTO_FRACO));
        }
        ui.add_space(20.0);

        ui.horizontal(|ui| {
            ui.add_enabled_ui(c.video.is_some(), |ui| {
                if botao_pilula(ui, "Achar os cortes", true, None).clicked() {
                    acao = Some(Acao::Analisar);
                }
            });
            if chave_da_ia().is_none() {
                let texto = if c.relatorio.is_some() { "Sem a chave do Claude os momentos saem sem título e sem nota." } else { "Sem a chave do Claude, você copia o pedido para o site claude.ai e cola a resposta." };
                ui.label(egui::RichText::new(texto).small().color(ROTULO));
            }
        });
        acao
    }

    fn cortes_ui_site(ui: &mut Ui, c: &mut TelaCortes) -> Option<Acao> {
        let mut acao = None;
        let dur = c.duracao;
        let palavras = &c.palavras;
        let Estado::PeloSite { blocos, k, resposta, achados, erro } = &mut c.estado else { return None };
        ui.set_max_width(760.0);
        rotulo(ui, &format!("PELO SITE · PARTE {} DE {}", *k + 1, blocos.len()));
        ui.add_space(6.0);
        ui.label(egui::RichText::new("1. Copie o pedido.  2. Cole numa conversa nova em claude.ai.  3. Copie a resposta e cole aqui.").color(TEXTO_2));
        ui.add_space(10.0);
        let (de, ate) = blocos[*k];
        let por_bloco = (cortes::quantos(dur) / blocos.len().max(1)).max(2) + 1;
        ui.horizontal(|ui| {
            if botao_pilula(ui, "Copiar pedido", true, None).clicked() {
                ui.ctx().copy_text(ia::pedido_site(&cortes::instrucoes_modelo(por_bloco, c.modelo), &cortes::texto_com_tempo(palavras, de, ate), &cortes::esquema()));
            }
            if botao_pilula(ui, "Cancelar", false, None).clicked() {
                acao = Some(Acao::Recomecar);
            }
        });
        ui.add_space(10.0);
        ui.add(egui::TextEdit::multiline(resposta).desired_rows(8).desired_width(f32::INFINITY).hint_text("Cole aqui a resposta do Claude"));
        ui.add_space(8.0);
        if ui.add_enabled(!resposta.trim().is_empty(), egui::Button::new("Usar resposta")).clicked() {
            match ia::achar_json(resposta).ok_or_else(|| "Não achei o JSON na resposta. Cole a resposta inteira.".to_string()).and_then(|j| cortes::ler_resposta(j, de, ate, Origem::Fala)) {
                Ok(v) => {
                    achados.extend(v);
                    resposta.clear();
                    *erro = None;
                    *k += 1;
                    if *k >= blocos.len() {
                        let mut v = cortes::finalizar(cortes::juntar_repetidos(std::mem::take(achados)), palavras, dur);
                        v.truncate(cortes::quantos(dur));
                        acao = Some(Acao::Lista(v));
                    }
                }
                Err(e) => *erro = Some(e),
            }
        }
        if let Some(e) = erro {
            ui.label(egui::RichText::new(e.as_str()).small().color(Color32::from_rgb(0xE5, 0x8A, 0x6A)));
        }
        ui.add_space(18.0);
        rotulo(ui, "OU USE A CHAVE DA API (AUTOMÁTICO)");
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(&mut c.chave_nova).password(true).desired_width(320.0).hint_text("sk-ant-…"));
            if ui.add_enabled(!c.chave_nova.trim().is_empty(), egui::Button::new("Salvar e continuar")).clicked() {
                acao = Some(Acao::SalvarChave);
            }
        });
        acao
    }

    fn cortes_ui_lista(&mut self, ui: &mut Ui) -> Option<Acao> {
        let mut acao = None;
        if self.cortes.itens.is_empty() {
            ui.label(egui::RichText::new("Nenhum corte encontrado.").color(TEXTO_FRACO));
            if botao_pilula(ui, "Voltar", false, None).clicked() {
                acao = Some(Acao::Recomecar);
            }
            return acao;
        }
        let altura = ui.available_height() - 64.0;
        let largura = ui.available_width();
        let esq = (largura * 0.48).clamp(380.0, 620.0);
        ui.horizontal_top(|ui| {
            // ---- lista ----
            ui.allocate_ui_with_layout(vec2(esq, altura), egui::Layout::top_down(egui::Align::Min), |ui| {
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    let c = &mut self.cortes;
                    for i in 0..c.itens.len() {
                        let sel = c.sel == i;
                        let item = &mut c.itens[i];
                        let quadro = egui::Frame::new().fill(if sel { SELECIONADO } else { SUPERFICIE }).stroke(Stroke::new(1.0, if sel { BORDA_FORTE } else { BORDA })).corner_radius(10).inner_margin(egui::Margin::same(12));
                        let r = quadro
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    ui.checkbox(&mut item.aprovado, "");
                                    if let Some(n) = item.corte.nota {
                                        let (rr, _) = ui.allocate_exact_size(vec2(38.0, 24.0), Sense::hover());
                                        ui.painter().rect_filled(rr, 12.0, if n.total() >= 70 { DESTAQUE } else { ESCOLHIDO });
                                        ui.painter().text(rr.center(), Align2::CENTER_CENTER, n.total().to_string(), tema::forte(12.0), if n.total() >= 70 { FUNDO } else { TEXTO });
                                    }
                                    ui.vertical(|ui| {
                                        ui.label(egui::RichText::new(cortar(&item.corte.titulo, 60)).font(tema::forte(14.0)).color(if item.aprovado { TEXTO } else { TEXTO_FRACO }));
                                        ui.label(egui::RichText::new(format!("{} · começa em {}", hms(item.corte.duracao()), hms(item.corte.inicio))).small().color(TEXTO_FRACO));
                                        if !item.corte.motivos.is_empty() {
                                            ui.label(egui::RichText::new(cortar(&item.corte.motivos.join(" · "), 110)).small().color(ROTULO));
                                        }
                                    });
                                });
                            })
                            .response
                            .interact(Sense::click());
                        if r.clicked() && c.sel != i {
                            c.sel = i;
                            c.previa_pos = 0.0;
                        }
                        ui.add_space(6.0);
                    }
                });
            });
            ui.add_space(20.0);
            // ---- detalhe ----
            ui.allocate_ui_with_layout(vec2(ui.available_width(), altura), egui::Layout::top_down(egui::Align::Min), |ui| {
                ui.vertical(|ui| {
                    self.cortes_ui_previa(ui);
                    let c = &mut self.cortes;
                    let dur = c.duracao;
                    let i = c.sel.min(c.itens.len() - 1);
                    let item = &mut c.itens[i];
                    ui.add_space(10.0);
                    rotulo(ui, "TÍTULO");
                    ui.add(egui::TextEdit::singleline(&mut item.corte.titulo).desired_width(f32::INFINITY));
                    ui.add_space(6.0);
                    rotulo(ui, "DESCRIÇÃO DO POST");
                    ui.add(egui::TextEdit::multiline(&mut item.corte.descricao).desired_rows(2).desired_width(f32::INFINITY));
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new("Começo").color(TEXTO_FRACO));
                        let a = ui.add(egui::DragValue::new(&mut item.corte.inicio).speed(0.1).custom_formatter(|v, _| hms(v)).range(0.0..=dur));
                        ui.label(egui::RichText::new("Fim").color(TEXTO_FRACO));
                        let b = ui.add(egui::DragValue::new(&mut item.corte.fim).speed(0.1).custom_formatter(|v, _| hms(v)).range(0.0..=dur));
                        if a.changed() || b.changed() {
                            item.corte.fim = item.corte.fim.max(item.corte.inicio + 3.0).min(dur);
                        }
                        ui.label(egui::RichText::new(format!("{} s", item.corte.duracao().round())).color(ROTULO));
                    });
                    if let Some(n) = item.corte.nota {
                        ui.add_space(4.0);
                        ui.label(egui::RichText::new(format!("Nota {}: gancho {} · prende {} · valor {} · final {} (de 25 cada)", n.total(), n.gancho, n.prende, n.valor, n.final_)).small().color(ROTULO));
                    }
                    ui.add_space(8.0);
                    if botao_pilula(ui, "Abrir no editor", false, None).on_hover_text("Abre este corte no OZ Vídeo, já em 9:16, para refinar").clicked() {
                        acao = Some(Acao::AbrirNoEditor(i));
                    }
                });
            });
        });

        // ---- barra de baixo ----
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            let c = &mut self.cortes;
            ui.checkbox(&mut c.legendas, "Legenda");
            if c.legendas {
                let presets = oz_ponte::legendas::presets();
                let atual = presets.get(c.preset).map(|p| p.nome).unwrap_or("Clássico");
                egui::ComboBox::from_id_salt("cortes_preset").selected_text(atual).show_ui(ui, |ui| {
                    for (k, p) in presets.iter().enumerate() {
                        ui.selectable_value(&mut c.preset, k, p.nome);
                    }
                });
            }
            ui.add_space(8.0);
            ui.checkbox(&mut c.seguir_rosto, "Seguir o rosto");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let n = c.itens.iter().filter(|i| i.aprovado).count();
                ui.add_enabled_ui(n > 0, |ui| {
                    if botao_pilula(ui, &format!("Exportar {n} em 9:16"), true, None).clicked() {
                        acao = Some(Acao::Exportar);
                    }
                });
                if !c.feitos.is_empty() {
                    if ui.button("Abrir a pasta").clicked() {
                        let _ = std::process::Command::new("explorer").arg(&c.pasta).spawn();
                    }
                    ui.label(egui::RichText::new(format!("{} exportado(s)", c.feitos.len())).color(TEXTO_2));
                }
                if ui.button("Outro vídeo").clicked() {
                    acao = Some(Acao::Recomecar);
                }
            });
        });
        acao
    }

    /// Quadro do corte escolhido, com uma barra para andar dentro dele (sem som).
    fn cortes_ui_previa(&mut self, ui: &mut Ui) {
        let c = &mut self.cortes;
        let i = c.sel.min(c.itens.len().saturating_sub(1));
        let Some(item) = c.itens.get(i) else { return };
        let t = item.corte.inicio + item.corte.duracao() * f64::from(c.previa_pos);
        let tick = regua::tick(t);
        let largura = ui.available_width().min(520.0);
        let mut proporcao = 9.0 / 16.0;
        if let (Some(q), Some(s)) = (&c.quadros, &c.sessao) {
            if let Some(seq) = s.active_sequence() {
                proporcao = seq.settings.height as f32 / seq.settings.width.max(1) as f32;
            }
            let chave = (i, tick.0);
            if c.previa.as_ref().map(|p| p.1) != Some(chave)
                && let Some(seq) = s.state.active_sequence
                && let Some(img) = q.miniatura(s, seq, tick, 0.33, s.revision)
            {
                c.previa = Some((ui.ctx().load_texture("cortes_previa", quadros::para_tela(&img), TextureOptions::LINEAR), chave));
            }
        }
        let (r, _) = ui.allocate_exact_size(vec2(largura, largura * proporcao), Sense::hover());
        ui.painter().rect_filled(r, 10.0, FUNDO_VISOR);
        match &c.previa {
            Some((tex, _)) => {
                ui.painter().image(tex.id(), r, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
            }
            None => {
                ui.painter().text(r.center(), Align2::CENTER_CENTER, "carregando o quadro…", tema::forte(12.0), ROTULO);
            }
        }
        if c.previa.as_ref().map(|p| p.1) != Some((i, tick.0)) {
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(80));
        }
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().slider_width = largura - 70.0;
            ui.add(egui::Slider::new(&mut c.previa_pos, 0.0..=1.0).show_value(false));
            ui.label(egui::RichText::new(hms(t)).font(tema::mono(11.0)).color(TEXTO_FRACO));
        });
    }
}

enum Acao {
    EscolherVideo,
    EscolherRelatorio,
    TirarRelatorio,
    Analisar,
    Cancelar,
    SalvarChave,
    Lista(Vec<Corte>),
    Exportar,
    AbrirNoEditor(usize),
    Recomecar,
}

fn ui_progresso(ui: &mut Ui, texto: &str, fracao: f32, pode_cancelar: bool) -> Option<Acao> {
    let mut acao = None;
    ui.set_max_width(560.0);
    ui.label(egui::RichText::new(texto).color(TEXTO_2));
    ui.add_space(8.0);
    ui.add(egui::ProgressBar::new(fracao.clamp(0.0, 1.0)).desired_width(520.0).desired_height(6.0));
    ui.add_space(12.0);
    if pode_cancelar && botao_pilula(ui, "Cancelar", false, None).clicked() {
        acao = Some(Acao::Cancelar);
    }
    ui.ctx().request_repaint_after(std::time::Duration::from_millis(150));
    acao
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::Harness;

    const RELATORIO: &str = r#"{
        "inicio": "2026-10-31T12:00:37.000Z", "duracaoMs": 20000, "tituloPrincipal": "Live de teste",
        "listaMarcadores": [{"t": 6000, "rotulo": "virada", "em": "x"}],
        "eventos": [{"t": 5000, "tipo": "clipa"}, {"t": 5500, "tipo": "clipa"}, {"t": 15000, "tipo": "livepix", "valor": 20}]
    }"#;

    /// Põe um vídeo (uma mídia da demo, sozinha, no zero) e um relatório na tela de Cortes.
    fn com_live() -> Harness<'static, OzVideo> {
        let mut h = Harness::builder().with_size(egui::vec2(1440.0, 900.0)).build_eframe(|cc| OzVideo::new(cc));
        h.run_steps(2);
        let app = h.state_mut();
        let mut s = oz_motor::nova_sessao();
        s.execute("file.openDemoProject", json!({})).unwrap();
        let (item, _, dur) = transcricao::midias_com_audio(&s).into_iter().max_by_key(|m| m.2.0).unwrap();
        s.execute("file.newSequence", json!({"name": "teste", "width": 1920, "height": 1080, "fps": 30.0, "video": 3, "audio": 3})).unwrap();
        edicao::colocar_item(&mut s, item, Tick::ZERO).unwrap();
        app.cortes.duracao = dur.0 as f64 / filmcraft_time::TICKS_PER_SECOND as f64;
        app.cortes.quadros = Some(quadros::Quadros::novo(&s, 32 * 1024 * 1024));
        app.cortes.sessao = Some(s);
        app.cortes.video = Some(PathBuf::from("live.mp4"));
        app.cortes.relatorio = Some(cortes::ler_relatorio(RELATORIO).unwrap());
        app.transcritor_teste = Some(transcricao::tests::transcritor_fixo(&[("Olha", 0.5, 0.9), ("isso!", 1.0, 1.4)]));
        app.abrir_cortes();
        h.run_steps(2);
        h
    }

    fn esperar_lista(h: &mut Harness<'_, OzVideo>) {
        let inicio = std::time::Instant::now();
        while !matches!(h.state().cortes.estado, Estado::Lista) && inicio.elapsed().as_secs() < 60 {
            std::thread::sleep(std::time::Duration::from_millis(10));
            h.run_steps(1);
        }
    }

    #[test]
    fn live_com_relatorio_vira_lista_de_momentos_sem_travar_a_tela() {
        let mut h = com_live();
        assert!(matches!(h.state().cortes.estado, Estado::Entrada));
        h.state_mut().cortes_analisar();
        assert!(matches!(h.state().cortes.estado, Estado::Ouvindo(_)), "a transcrição roda em segundo plano");
        esperar_lista(&mut h);
        let c = &h.state().cortes;
        assert!(matches!(c.estado, Estado::Lista), "chegou na lista");
        // o vídeo de teste é curto: as janelas se tocam e viram um momento só, com todos os motivos
        assert_eq!(c.itens.len(), 1);
        assert!(c.itens[0].corte.motivos.iter().any(|m| m.starts_with("Live Pix")), "{:?}", c.itens[0].corte.motivos);
        assert!(c.itens.iter().all(|i| i.aprovado && !i.corte.titulo.is_empty()));
        assert!(c.itens[0].corte.motivos.iter().any(|m| m.contains("pedidos de clipe")), "{:?}", c.itens[0].corte.motivos);
        assert!(!c.palavras.is_empty(), "a fala das janelas foi guardada");
        h.run_steps(3); // a lista desenha sem pânico
    }

    #[test]
    fn cancelar_no_meio_volta_para_a_entrada() {
        let mut h = com_live();
        h.state_mut().cortes_analisar();
        h.state_mut().cortes_cancelar();
        h.run_steps(2);
        assert!(matches!(h.state().cortes.estado, Estado::Entrada));
    }

    #[test]
    fn relatorio_sem_sinais_avisa_em_vez_de_analisar() {
        let mut h = com_live();
        h.state_mut().cortes.relatorio = Some(cortes::ler_relatorio(r#"{"inicio":"x","duracaoMs":1000}"#).unwrap());
        h.state_mut().cortes_analisar();
        assert!(matches!(h.state().cortes.estado, Estado::Entrada));
        assert!(h.state().cortes.aviso.is_some());
    }

    #[test]
    fn nomes_e_tempos() {
        assert_eq!(hms(75.0), "1:15");
        assert_eq!(hms(3725.0), "1:02:05");
        assert_eq!(nome_de_arquivo("Ele não esperava: \"isso\"?"), "Ele não esperava isso");
        assert_eq!(nome_de_arquivo("???"), "corte");
    }
}
