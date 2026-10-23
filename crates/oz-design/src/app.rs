//! A janela do OZ Design: topo (marca, menus, documento, abas, Exportar), camadas, faixa de
//! ferramentas, visor, propriedades e barra de status.
//!
//! O feeling é do Illustrator (as ferramentas são as do VectorCraft, por baixo); a aparência é
//! do OZ. Toda edição é um comando do motor e entra no desfazer; arrastar um número no painel é
//! um passo só.

use std::path::{Path, PathBuf};

use egui::{Color32, Key, Pos2, Rect, RichText, Sense, Stroke, Vec2, vec2};
use oz_nucleo::icones::{self, Ferramenta as Icone};
use oz_nucleo::roda;
use oz_nucleo::tema::{self, mono, rotulo, secao};
use serde_json::{Value, json};
use vectorcraft_engine::ViewInfo;
use vectorcraft_geom::Point;
use vectorcraft_tools::{Mods, PointerEvent, PointerKind, ScreenFrame, ToolKey};

use crate::arquivo;
use crate::preferencias::{self, FUNDOS, Preferencias};
use crate::efeitos;
use crate::layout;
use crate::documento::{self, Documento, EstiloTexto, Gradiente, No, tipo_pt};
use crate::visor::{self, Desenhista, Vista};

/// Uma ferramenta (id do VectorCraft, ou "mao", que é nossa).
pub struct Ferramenta {
    pub id: &'static str,
    pub nome: &'static str,
    pub tecla: Option<Key>,
    /// O atalho é com Shift (Shift+M: Construtor de formas; M: Retângulo).
    pub shift: bool,
    pub atalho: &'static str,
    pub icone: Icone,
}

const fn f(id: &'static str, nome: &'static str, tecla: Option<Key>, shift: bool, atalho: &'static str, icone: Icone) -> Ferramenta {
    Ferramenta { id, nome, tecla, shift, atalho, icone }
}

pub const MAO: &str = "mao";

/// A faixa de ferramentas em grupos, como no Illustrator: a faixa mostra uma por grupo (a última
/// usada); botão direito no botão mostra as outras do grupo.
pub const GRUPOS: &[&[Ferramenta]] = &[
    &[f("selection", "Seleção", Some(Key::V), false, "V", Icone::Selecao)],
    &[
        f("directSelection", "Seleção direta", Some(Key::A), false, "A", Icone::SelecaoDireta),
        f("groupSelection", "Seleção de grupo", None, false, "", Icone::SelecaoDireta),
    ],
    &[
        f("pen", "Caneta", Some(Key::P), false, "P", Icone::Caneta),
        f("curvature", "Curvatura", Some(Key::Backtick), true, "Shift+~", Icone::Caneta),
        f("addAnchor", "Adicionar ponto", Some(Key::Plus), false, "+", Icone::Caneta),
        f("deleteAnchor", "Apagar ponto", Some(Key::Minus), false, "−", Icone::Caneta),
        f("anchorPoint", "Ponto de âncora", Some(Key::C), true, "Shift+C", Icone::Caneta),
    ],
    &[
        f("type", "Texto", Some(Key::T), false, "T", Icone::Texto),
        f("areaType", "Texto em área", None, false, "", Icone::Texto),
        f("typeOnPath", "Texto em caminho", None, false, "", Icone::Texto),
    ],
    &[
        f("lineSegment", "Linha", Some(Key::Backslash), false, "\\", Icone::Linha),
        f("arc", "Arco", None, false, "", Icone::Linha),
        f("spiral", "Espiral", None, false, "", Icone::Linha),
    ],
    &[
        f("rectangle", "Retângulo", Some(Key::M), false, "M", Icone::Retangulo),
        f("roundedRectangle", "Retângulo arredondado", None, false, "", Icone::Retangulo),
        f("ellipse", "Elipse", Some(Key::L), false, "L", Icone::Elipse),
        f("polygon", "Polígono", None, false, "", Icone::Estrela),
        f("star", "Estrela", None, false, "", Icone::Estrela),
    ],
    &[
        f("paintbrush", "Pincel", Some(Key::B), false, "B", Icone::Pincel),
        f("blobBrush", "Pincel de bolha", Some(Key::B), true, "Shift+B", Icone::Pincel),
        f("pencil", "Lápis", Some(Key::N), false, "N", Icone::Lapis),
        f("smooth", "Suavizar", None, false, "", Icone::Lapis),
    ],
    &[
        f("eraser", "Borracha", Some(Key::E), true, "Shift+E", Icone::Borracha),
        f("scissors", "Tesoura", Some(Key::C), false, "C", Icone::Navalha),
        f("knife", "Faca", None, false, "", Icone::Navalha),
    ],
    &[
        f("rotate", "Girar", Some(Key::R), false, "R", Icone::Girar),
        f("reflect", "Refletir", Some(Key::O), false, "O", Icone::Girar),
    ],
    &[
        f("scale", "Escala", Some(Key::S), false, "S", Icone::Escala),
        f("shear", "Inclinar", None, false, "", Icone::Escala),
        f("reshape", "Remodelar", None, false, "", Icone::Escala),
        f("freeTransform", "Transformação livre", Some(Key::E), false, "E", Icone::Escala),
    ],
    &[
        f("width", "Largura", Some(Key::W), true, "Shift+W", Icone::Largura),
        f("warp", "Deformar", Some(Key::R), true, "Shift+R", Icone::Largura),
        f("twirl", "Torcer", None, false, "", Icone::Largura),
        f("pucker", "Franzir", None, false, "", Icone::Largura),
        f("bloat", "Inchar", None, false, "", Icone::Largura),
    ],
    &[
        f("shapeBuilder", "Construtor de formas", Some(Key::M), true, "Shift+M", Icone::Construtor),
        f("livePaintBucket", "Pintura dinâmica", Some(Key::K), false, "K", Icone::Construtor),
    ],
    &[
        f("gradient", "Gradiente", Some(Key::G), false, "G", Icone::Gradiente),
        f("mesh", "Malha", Some(Key::U), false, "U", Icone::Gradiente),
    ],
    &[
        f("eyedropper", "Conta-gotas", Some(Key::I), false, "I", Icone::ContaGotas),
        f("measure", "Medida", None, false, "", Icone::ContaGotas),
    ],
    &[f("blend", "Mistura", Some(Key::W), false, "W", Icone::Mistura)],
    &[f("artboard", "Prancheta", Some(Key::O), true, "Shift+O", Icone::Prancheta)],
    &[f(MAO, "Mão", Some(Key::H), false, "H", Icone::Mao)],
];

/// Todas as ferramentas, grupo por grupo.
pub fn todas_ferramentas() -> impl Iterator<Item = &'static Ferramenta> {
    GRUPOS.iter().flat_map(|g| g.iter())
}

/// O grupo (índice) de uma ferramenta.
pub fn grupo_de(id: &str) -> Option<usize> {
    GRUPOS.iter().position(|g| g.iter().any(|f| f.id == id))
}

/// O que cada posição da roda escolhe (no sentido do relógio a partir de cima).
pub const RODA: [&str; 8] = ["selection", "directSelection", "pen", "type", "rectangle", "ellipse", "star", MAO];

pub fn ferramenta(id: &str) -> &'static Ferramenta {
    todas_ferramentas().find(|f| f.id == id).unwrap_or(&GRUPOS[0][0])
}

/// Tamanhos prontos do "Novo documento": (nome, largura, altura, gráfica). Os de tela em pixels;
/// os de gráfica em milímetros.
pub const FORMATOS: [(&str, f64, f64, bool); 9] = [
    ("Post quadrado", 1080.0, 1080.0, false),
    ("Post retrato", 1080.0, 1350.0, false),
    ("Story / Reels", 1080.0, 1920.0, false),
    ("Paisagem 16:9", 1920.0, 1080.0, false),
    ("A4", 210.0, 297.0, true),
    ("A5", 148.0, 210.0, true),
    ("A3", 297.0, 420.0, true),
    ("Carta", 215.9, 279.4, true),
    ("Cartão de visita", 90.0, 50.0, true),
];

/// O que está escolhido na janela "Novo documento" (medidas na unidade escolhida).
#[derive(Clone, Debug, PartialEq)]
pub struct NovoDialogo {
    pub formato: Option<usize>,
    pub largura: f64,
    pub altura: f64,
    pub mm: bool,
    pub cmyk: bool,
    pub sangria: f64,
    pub margem: f64,
}

impl Default for NovoDialogo {
    fn default() -> Self {
        Self::do_formato(0)
    }
}

impl NovoDialogo {
    /// Escolher um formato pronto: os de gráfica já vêm em mm, CMYK, 3 mm de sangria e margem.
    pub fn do_formato(i: usize) -> Self {
        let (_, largura, altura, grafica) = FORMATOS[i];
        let margem = if !grafica { 0.0 } else if largura.min(altura) < 100.0 { 4.0 } else { 10.0 };
        Self { formato: Some(i), largura, altura, mm: grafica, cmyk: grafica, sangria: if grafica { 3.0 } else { 0.0 }, margem }
    }

    /// Em pontos, para o motor.
    pub fn config(&self) -> documento::NovoDoc {
        let pt = |v: f64| if self.mm { documento::mm(v) } else { v };
        documento::NovoDoc { largura: pt(self.largura), altura: pt(self.altura), cmyk: self.cmyk, sangria: pt(self.sangria), margem: pt(self.margem) }
    }

    /// Trocar px ↔ mm mantendo o tamanho de verdade.
    fn trocar_unidade(&mut self, mm: bool) {
        if mm == self.mm {
            return;
        }
        let f = if mm { 25.4 / 72.0 } else { 72.0 / 25.4 };
        for v in [&mut self.largura, &mut self.altura, &mut self.sangria, &mut self.margem] {
            *v = (*v * f * 10.0).round() / 10.0;
        }
        self.mm = mm;
    }
}

/// O que fazer depois de responder "Salvar as mudanças?".
#[derive(Clone, Debug, PartialEq)]
pub enum Depois {
    Novo,
    Abrir(Option<PathBuf>),
    Exemplo,
    Fechar,
}

/// O que sai na exportação.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Alcance {
    Ativa,
    Todas,
    Selecao,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Janela {
    Novo(NovoDialogo),
    /// Clique sem arrastar com uma forma: o tamanho exato. `a`/`b` são largura/altura (retângulo,
    /// elipse), raio de fora/de dentro (estrela) ou comprimento/ângulo (linha).
    Forma { tipo: String, x: f64, y: f64, centro: bool, a: f64, b: f64, pontas: u32 },
    Exportar { formato: String, alcance: Alcance, escala: f64, fundo_branco: bool },
    SalvarMudancas(Depois),
    Erro(String),
}

pub struct OzDesign {
    pub doc: Documento,
    pub vista: Option<Vista>,
    desenhista: Desenhista,
    pub ferramenta: &'static str,
    /// Área do visor no último quadro.
    pub area_visor: Rect,
    pub status: String,
    pub janela: Option<Janela>,
    /// Um grupo de desfazer aberto por um arraste no painel (fecha quando o botão solta).
    grupo_aberto: bool,
    /// O botão do mouse estava apertado no visor (para mandar o "soltou" à ferramenta).
    apertado_no_visor: bool,
    ultimo_ponteiro: Option<Pos2>,
    /// Último ponto (no documento) de um arraste no visor.
    ultimo_arraste: Option<Point>,
    /// Roda aberta: centro na tela.
    pub roda: Option<Pos2>,
    renomeando: Option<(u64, String)>,
    /// Preferências de todos os documentos (cor do fundo) e onde ficam gravadas.
    pub preferencias: Preferencias,
    arquivo_preferencias: Option<PathBuf>,
    /// A prancheta ativa (índice): réguas contam dela, Ctrl+0 ajusta nela.
    pub prancheta: usize,
    renomeando_prancheta: Option<(usize, String)>,
    /// Símbolo em edição: (nome, ids da arte solta).
    pub editando_simbolo: Option<(String, Vec<u64>)>,
    /// Painel da esquerda na aba Símbolos (senão, Camadas).
    pub aba_simbolos: bool,
    /// A ferramenta que cada grupo da faixa mostra (a última usada nele).
    mostradas: Vec<&'static str>,
    /// Réguas e guias aparecendo (Ctrl+R).
    pub reguas: bool,
    /// Últimas medidas da janela de tamanho, por tipo de forma.
    medidas: Vec<(String, [f64; 2])>,
    ultimas_pontas: u32,
    /// Efeito com os parâmetros abertos no painel, e o catálogo (lido na primeira vez).
    efeito_aberto: Option<usize>,
    catalogo_efeitos: Option<Vec<(String, String, String)>>,
    /// Fontes do motor (lidas na primeira vez que o painel de texto aparece) e a busca.
    fontes: Option<Vec<String>>,
    busca_fonte: String,
    /// Editor de cor aberto embaixo de "Preenchimento" ou "Contorno", o texto do campo HEX e a
    /// cor de que esse texto saiu (o campo só é refeito quando a cor muda por fora).
    cor_aberta: Option<&'static str>,
    texto_hex: String,
    hex_de: String,
    /// Matiz do seletor (guardado: no branco, no preto e nos cinzas a cor não diz a matiz).
    matiz: f32,
    /// Painéis em abas (arrastar, juntar, redimensionar), o último layout gravado e o pedido de
    /// voltar ao padrão.
    pub dock: egui_dock::DockState<layout::Painel>,
    layout_gravado: String,
    restaurar_layout: bool,
    pode_fechar: bool,
    titulo: String,
}

impl OzDesign {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        tema::aplicar(&cc.egui_ctx);
        let doc = Documento::novo("Sem título", 1080.0, 1080.0).expect("documento novo");
        let mut app = OzDesign {
            doc,
            vista: None,
            desenhista: Desenhista::novo(&cc.egui_ctx),
            ferramenta: "selection",
            area_visor: Rect::NOTHING,
            status: String::new(),
            janela: None,
            grupo_aberto: false,
            apertado_no_visor: false,
            ultimo_ponteiro: None,
            ultimo_arraste: None,
            roda: None,
            renomeando: None,
            preferencias: Preferencias::ler(preferencias::caminho().as_deref()),
            arquivo_preferencias: preferencias::caminho(),
            prancheta: 0,
            renomeando_prancheta: None,
            editando_simbolo: None,
            aba_simbolos: false,
            mostradas: GRUPOS.iter().map(|g| g[0].id).collect(),
            reguas: true,
            medidas: vec![],
            ultimas_pontas: 5,
            efeito_aberto: None,
            cor_aberta: None,
            texto_hex: String::new(),
            hex_de: String::new(),
            matiz: 0.0,
            catalogo_efeitos: None,
            fontes: None,
            busca_fonte: String::new(),
            dock: if cfg!(test) { layout::padrao() } else { layout::carregar() },
            layout_gravado: String::new(),
            restaurar_layout: false,
            pode_fechar: false,
            titulo: String::new(),
        };
        // Abrir o app com um .ozdesign (dois cliques no arquivo), ou com o exemplo.
        match std::env::args().nth(1) {
            Some(a) if a == "--exemplo" => app.abrir_exemplo(),
            Some(a) if a.ends_with(&format!(".{}", arquivo::EXTENSAO)) => app.abrir_de(Path::new(&a)),
            _ => {}
        }
        app
    }

    // ---------- documento ----------

    /// Roda um comando; um erro vai para a barra de status.
    pub fn executar(&mut self, comando: &str, params: Value) -> Option<Value> {
        match self.doc.executar(comando, params) {
            Ok(v) => Some(v),
            Err(e) => {
                self.status = e;
                None
            }
        }
    }

    fn info_vista(&self) -> ViewInfo {
        let area = self.area_visor;
        let vista = self.vista.unwrap_or(Vista { zoom: 1.0, centro: Point::ZERO });
        let screen = (area.width() > 0.0).then(|| ScreenFrame {
            origin: vista.doc(area, area.min),
            right: vectorcraft_geom::Vec2::new(1.0 / vista.zoom, 0.0),
            down: vectorcraft_geom::Vec2::new(0.0, 1.0 / vista.zoom),
            size: (area.width() as f64, area.height() as f64),
        });
        ViewInfo { zoom: vista.zoom, screen, artboard: self.prancheta, ..Default::default() }
    }

    /// Troca a cor do fundo em volta das pranchetas e grava para a próxima vez.
    pub fn mudar_fundo(&mut self, cor: Color32) {
        self.preferencias.fundo = cor.to_opaque();
        self.preferencias.gravar(self.arquivo_preferencias.as_deref());
    }

    /// [x, y, largura, altura] da prancheta ativa.
    pub fn prancheta_ativa(&self) -> [f64; 4] {
        let todas = self.doc.pranchetas();
        todas.get(self.prancheta).or(todas.first()).map(|p| p.1).unwrap_or([0.0, 0.0, 1080.0, 1080.0])
    }

    /// Torna a prancheta `i` ativa e mostra ela inteira.
    pub fn ir_para_prancheta(&mut self, i: usize) {
        self.prancheta = i;
        self.vista = Some(Vista::ajustar(self.area_visor, self.prancheta_ativa()));
        if self.ferramenta == "artboard" {
            self.doc.sessao.set_tool_option("active", &json!(i));
        }
    }

    /// Prancheta nova do tamanho da ativa, à direita da última.
    pub fn nova_prancheta(&mut self) {
        let [_, _, l, a] = self.prancheta_ativa();
        let n = self.doc.pranchetas().len();
        if self.executar("artboard.new", json!({"width": l, "height": a, "name": format!("Prancheta {}", n + 1)})).is_some() {
            self.ir_para_prancheta(n);
        }
    }

    pub fn escolher_ferramenta(&mut self, id: &'static str) {
        self.ferramenta = ferramenta(id).id;
        if let Some(g) = grupo_de(self.ferramenta) {
            self.mostradas[g] = self.ferramenta;
        }
        if id != MAO {
            let v = self.info_vista();
            if let Err(e) = self.doc.sessao.select_tool(id, v) {
                self.status = e.to_string();
            }
            if id == "artboard" {
                self.doc.sessao.set_tool_option("active", &json!(self.prancheta));
            }
            self.doc.atualizar_estado();
        }
    }

    fn tratar_pedidos(&mut self, pedidos: Vec<vectorcraft_engine::UiRequest>) {
        for p in pedidos {
            match p {
                vectorcraft_engine::UiRequest::SwitchTool(id) => {
                    if let Some(f) = todas_ferramentas().find(|f| f.id == id) {
                        self.ferramenta = f.id;
                    } else {
                        let v = self.info_vista();
                        let _ = self.doc.sessao.select_tool(&id, v);
                    }
                }
                vectorcraft_engine::UiRequest::Status(s) => self.status = s,
                vectorcraft_engine::UiRequest::Dialog(tipo, args) if matches!(tipo.as_str(), "rectangle" | "ellipse" | "star" | "lineSegment") => {
                    let [a, b] = self.ultimas_medidas(&tipo);
                    self.janela = Some(Janela::Forma {
                        x: args["x"].as_f64().unwrap_or(0.0),
                        y: args["y"].as_f64().unwrap_or(0.0),
                        centro: args["alt"].as_bool().unwrap_or(false),
                        a,
                        b,
                        pontas: self.ultimas_pontas,
                        tipo,
                    });
                }
                vectorcraft_engine::UiRequest::Dialog(..) | vectorcraft_engine::UiRequest::Place(_) => {}
            }
        }
        self.doc.atualizar_estado();
    }

    /// Manda um evento do mouse para a ferramenta.
    pub fn ponteiro(&mut self, tipo: PointerKind, doc: Point, mods: Mods) {
        let v = self.info_vista();
        match self.doc.sessao.pointer(&PointerEvent::new(tipo, doc.x, doc.y).with_mods(mods), v) {
            Ok(p) => self.tratar_pedidos(p),
            Err(e) => self.status = e.to_string(),
        }
        // A ferramenta Prancheta escolhe a prancheta ativa com o clique.
        if self.ferramenta == "artboard"
            && let Some(i) = self.doc.sessao.tool_options()["active"].as_u64()
        {
            self.prancheta = (i as usize).min(self.doc.pranchetas().len().saturating_sub(1));
        }
    }

    fn tecla_ferramenta(&mut self, tecla: ToolKey, mods: Mods) -> bool {
        let v = self.info_vista();
        match self.doc.sessao.tool_key(tecla, mods, v) {
            Ok(p) => {
                self.tratar_pedidos(p);
                true
            }
            Err(_) => false,
        }
    }

    /// Medidas da última forma criada pela janela (cada tipo lembra as suas).
    fn ultimas_medidas(&self, tipo: &str) -> [f64; 2] {
        self.medidas.iter().find(|(t, _)| t == tipo).map(|(_, m)| *m).unwrap_or(match tipo {
            "star" => [100.0, 40.0],
            "lineSegment" => [200.0, 0.0],
            _ => [200.0, 200.0],
        })
    }

    /// Cria a forma da janela de tamanho e deixa ela selecionada.
    pub fn criar_forma(&mut self, tipo: &str, x: f64, y: f64, centro: bool, a: f64, b: f64, pontas: u32) {
        let (comando, params) = match tipo {
            "rectangle" | "ellipse" => {
                let (x0, y0) = if centro { (x - a / 2.0, y - b / 2.0) } else { (x, y) };
                (format!("shape.{tipo}"), json!({"x": x0, "y": y0, "width": a, "height": b}))
            }
            "star" => ("shape.star".to_string(), json!({"cx": x, "cy": y, "radius1": a, "radius2": b, "points": pontas})),
            _ => {
                let rad = b.to_radians();
                ("shape.line".to_string(), json!({"x1": x, "y1": y, "x2": x + a * rad.cos(), "y2": y - a * rad.sin()}))
            }
        };
        if let Some(r) = self.executar(&comando, params) {
            self.executar("select.set", json!({"ids": [r["id"].clone()]}));
        }
        self.medidas.retain(|(t, _)| t != tipo);
        self.medidas.push((tipo.to_string(), [a, b]));
        if tipo == "star" {
            self.ultimas_pontas = pontas;
        }
    }

    pub fn desfazer(&mut self) {
        self.executar("edit.undo", json!({}));
    }

    pub fn refazer(&mut self) {
        self.executar("edit.redo", json!({}));
    }

    /// Apaga o que está selecionado (ou o ponto escolhido com a Seleção direta).
    pub fn apagar(&mut self) {
        let v = self.info_vista();
        if self.doc.sessao.tool_claims_key(ToolKey::Delete, v) {
            self.tecla_ferramenta(ToolKey::Delete, Mods::default());
        } else if !self.doc.selecao().ids.is_empty() {
            self.executar("edit.clear", json!({}));
        }
    }

    /// Abre (ou continua) um passo do desfazer que junta várias mudanças seguidas.
    fn comecar_grupo(&mut self, nome: &str) {
        if !self.grupo_aberto {
            self.executar("edit.undoGroup.begin", json!({"label": nome}));
            self.grupo_aberto = true;
        }
    }

    fn fechar_grupo(&mut self) {
        if self.grupo_aberto {
            self.grupo_aberto = false;
            self.executar("edit.undoGroup.end", json!({}));
        }
    }

    // ---------- arquivos ----------

    #[cfg(test)]
    pub fn novo_documento(&mut self, largura: f64, altura: f64) {
        self.novo_documento_com(documento::NovoDoc::tela(largura, altura));
    }

    pub fn novo_documento_com(&mut self, c: documento::NovoDoc) {
        match Documento::novo_com("Sem título", c) {
            Ok(d) => {
                self.doc = d;
                self.prancheta = 0;
                self.vista = None;
                self.escolher_ferramenta("selection");
            }
            Err(e) => self.janela = Some(Janela::Erro(e)),
        }
    }

    pub fn abrir_exemplo(&mut self) {
        match crate::exemplo::cartaz() {
            Ok(d) => {
                self.doc = d;
                self.prancheta = 0;
                self.vista = None;
                self.escolher_ferramenta("selection");
            }
            Err(e) => self.janela = Some(Janela::Erro(format!("Não deu para montar o exemplo: {e}"))),
        }
    }

    pub fn abrir_de(&mut self, caminho: &Path) {
        match arquivo::abrir(caminho) {
            Ok(d) => {
                self.doc = d;
                self.prancheta = 0;
                self.vista = None;
                self.escolher_ferramenta("selection");
                self.status = match self.doc.avisos.len() {
                    0 => format!("Aberto: {}", caminho.display()),
                    n => format!("Aberto: {} · {n} aviso(s): {}", caminho.display(), self.doc.avisos.join("; ")),
                };
            }
            Err(e) => self.janela = Some(Janela::Erro(format!("Não deu para abrir {}: {e}", caminho.display()))),
        }
    }

    pub fn salvar_em(&mut self, caminho: &Path) -> bool {
        let caminho = if caminho.extension().is_some_and(|e| e == arquivo::EXTENSAO) { caminho.to_path_buf() } else { caminho.with_extension(arquivo::EXTENSAO) };
        match arquivo::salvar(&mut self.doc, &caminho) {
            Ok(()) => {
                self.status = format!("Salvo: {}", caminho.display());
                true
            }
            Err(e) => {
                self.janela = Some(Janela::Erro(format!("Não deu para salvar: {e}")));
                false
            }
        }
    }

    /// Ctrl+S: salva onde já está, ou pergunta onde.
    fn salvar(&mut self) -> bool {
        match self.doc.caminho.clone() {
            Some(c) => self.salvar_em(&c),
            None => self.salvar_como(),
        }
    }

    fn salvar_como(&mut self) -> bool {
        let nome = format!("{}.{}", self.doc.nome(), arquivo::EXTENSAO);
        match rfd::FileDialog::new().add_filter("OZ Design", &[arquivo::EXTENSAO]).set_file_name(nome).save_file() {
            Some(c) => self.salvar_em(&c),
            None => false,
        }
    }

    fn escolher_para_abrir() -> Option<PathBuf> {
        let mut todos = vec![arquivo::EXTENSAO];
        todos.extend(arquivo::DE_FORA);
        rfd::FileDialog::new()
            .add_filter("Todos que o OZ Design abre", &todos)
            .add_filter("OZ Design", &[arquivo::EXTENSAO])
            .add_filter("Illustrator, SVG, PDF, EPS", &arquivo::DE_FORA)
            .pick_file()
    }

    /// Novo, abrir ou fechar: pergunta antes se há mudança não salva.
    pub fn pedir(&mut self, depois: Depois) {
        if self.doc.sujo() {
            self.janela = Some(Janela::SalvarMudancas(depois));
        } else {
            self.fazer(depois);
        }
    }

    fn fazer(&mut self, depois: Depois) {
        match depois {
            Depois::Novo => self.janela = Some(Janela::Novo(NovoDialogo::default())),
            Depois::Abrir(caminho) => {
                if let Some(c) = caminho.or_else(Self::escolher_para_abrir) {
                    self.abrir_de(&c);
                }
            }
            Depois::Exemplo => self.abrir_exemplo(),
            Depois::Fechar => self.pode_fechar = true,
        }
    }

    /// Abre a janela de exportar.
    fn exportar(&mut self, formato: &str) {
        self.janela = Some(Janela::Exportar { formato: formato.to_string(), alcance: Alcance::Ativa, escala: 1.0, fundo_branco: false });
    }

    /// Exporta para `caminho` (a janela de exportar chama depois de perguntar onde salvar).
    pub fn exportar_para(&mut self, caminho: &Path, formato: &str, alcance: Alcance, escala: f64, fundo_branco: bool) -> bool {
        let mut p = json!({"format": formato, "path": caminho.to_string_lossy()});
        let raster = matches!(formato, "png" | "jpg" | "webp" | "tiff");
        match alcance {
            Alcance::Ativa => p["artboard"] = json!(self.prancheta),
            Alcance::Todas if raster => p["useArtboards"] = json!(true),
            Alcance::Todas => p["range"] = json!("all"),
            Alcance::Selecao => p["selectedOnly"] = json!(true),
        }
        if formato == "pdf" && self.doc.estado().sangria.iter().any(|b| *b > 0.0) {
            // a página cresce pela sangria do documento, com marcas de corte
            p["bleed"] = json!({"useDocument": true});
            p["marks"] = json!({"trim": true});
        }
        if raster {
            p["scale"] = json!(escala);
            if fundo_branco {
                p["background"] = json!("white");
            }
        }
        match self.executar("document.export", p) {
            Some(_) => {
                self.status = format!("Exportado: {}", caminho.display());
                true
            }
            None => false,
        }
    }

    /// Coloca uma imagem ou arte de fora (PNG, JPG, SVG, PDF, .ai, EPS, PSD…) com o centro em
    /// `centro`, embutida no documento (o .ozdesign leva junto).
    pub fn colocar(&mut self, caminho: &Path, centro: Point) -> bool {
        let Some(r) = self.executar("file.place", json!({"path": caminho.to_string_lossy()})) else { return false };
        let id = r["id"].clone().as_u64().or_else(|| r["ids"][0].as_u64());
        if let Some(id) = id {
            self.executar("select.set", json!({"ids": [id]}));
            if let Some([x, y, l, a]) = self.doc.selecao().caixa {
                self.executar("object.move", json!({"dx": centro.x - (x + l / 2.0), "dy": centro.y - (y + a / 2.0)}));
            }
        }
        self.status = format!("Colocado: {}", caminho.display());
        true
    }

    fn escolher_para_colocar(&mut self) {
        let filtros = ["png", "jpg", "jpeg", "svg", "pdf", "ai", "eps", "psd", "tif", "tiff", "webp", "gif", "bmp"];
        if let Some(c) = rfd::FileDialog::new().add_filter("Imagens e artes", &filtros).pick_file() {
            let centro = self.vista.map(|v| v.centro).unwrap_or(Point::ZERO);
            self.colocar(&c, centro);
        }
    }

    // ---------- teclado ----------

    fn teclado(&mut self, ctx: &egui::Context) {
        // Caixa de texto do painel com o foco: as teclas são dela.
        if ctx.memory(|m| m.focused().is_some()) || self.janela.is_some() {
            return;
        }
        let (eventos, m) = ctx.input(|i| (i.events.clone(), i.modifiers));
        let mods = Mods { shift: m.shift, alt: m.alt, cmd: m.command, ctrl: m.ctrl, space: false };
        // Texto sendo digitado no documento (ferramenta Texto).
        if self.doc.sessao.tool_wants_text() {
            for e in eventos {
                match e.clone() {
                    egui::Event::Text(t) => {
                        let v = self.info_vista();
                        if let Ok(p) = self.doc.sessao.tool_text(&t, v) {
                            self.tratar_pedidos(p);
                        }
                    }
                    // Ctrl+A: o texto todo (o motor seleciona o texto quando a ferramenta edita)
                    egui::Event::Key { key: Key::A, pressed: true, modifiers, .. } if modifiers.command => {
                        self.executar("select.all", json!({}));
                    }
                    egui::Event::Key { key, pressed: true, .. } => {
                        if let Some(t) = tecla_do_motor(key) {
                            self.tecla_ferramenta(t, mods);
                        }
                    }
                    // copiar/recortar o trecho escolhido para a área de transferência do Windows
                    egui::Event::Copy | egui::Event::Cut => {
                        if let Some(t) = self.texto_escolhido() {
                            ctx.copy_text(t);
                            if e == egui::Event::Cut {
                                self.tecla_ferramenta(ToolKey::Delete, mods);
                            }
                        }
                    }
                    // colar texto que veio de qualquer programa
                    egui::Event::Paste(t) => {
                        let v = self.info_vista();
                        if let Ok(p) = self.doc.sessao.tool_text(&t, v) {
                            self.tratar_pedidos(p);
                        }
                    }
                    _ => {}
                }
            }
            return;
        }
        for e in eventos {
            match e {
                egui::Event::Copy => {
                    self.executar("edit.copy", json!({}));
                }
                egui::Event::Cut => {
                    self.executar("edit.cut", json!({}));
                }
                egui::Event::Paste(_) => {
                    self.executar("edit.paste", json!({"center": self.centro_da_vista()}));
                }
                egui::Event::Key { key, pressed: true, repeat, modifiers, .. } => self.atalho(key, repeat, modifiers, mods),
                _ => {}
            }
        }
    }

    /// O trecho de texto escolhido enquanto a ferramenta Texto edita.
    pub fn texto_escolhido(&mut self) -> Option<String> {
        let o = self.doc.sessao.tool_options();
        let (id, a, b) = (o["editing"].as_u64()?, o["start"].as_u64()?, o["end"].as_u64()?);
        if a >= b {
            return None;
        }
        let r = self.doc.sessao.execute("text.getRange", &json!({"id": id, "start": a, "end": b})).ok()?;
        r["text"].as_str().map(str::to_string).filter(|t| !t.is_empty())
    }

    fn centro_da_vista(&self) -> [f64; 2] {
        self.vista.map(|v| [v.centro.x, v.centro.y]).unwrap_or([0.0, 0.0])
    }

    fn atalho(&mut self, key: Key, repetida: bool, m: egui::Modifiers, mods: Mods) {
        if m.command {
            match key {
                Key::Z if m.shift => self.refazer(),
                Key::Z => self.desfazer(),
                Key::Y => self.refazer(),
                Key::S if m.shift => {
                    self.salvar_como();
                }
                Key::S => {
                    self.salvar();
                }
                Key::O => self.pedir(Depois::Abrir(None)),
                Key::N => self.pedir(Depois::Novo),
                Key::G if m.shift => {
                    self.executar("object.ungroup", json!({}));
                }
                Key::G => {
                    self.executar("object.group", json!({}));
                }
                Key::D => {
                    self.executar("edit.duplicate", json!({"dx": 10, "dy": 10}));
                }
                Key::A if m.shift => {
                    self.executar("select.none", json!({}));
                }
                Key::A => {
                    self.executar("select.all", json!({}));
                }
                Key::CloseBracket => {
                    self.executar(if m.shift { "object.arrange.bringToFront" } else { "object.arrange.bringForward" }, json!({}));
                }
                Key::OpenBracket => {
                    self.executar(if m.shift { "object.arrange.sendToBack" } else { "object.arrange.sendBackward" }, json!({}));
                }
                Key::Num0 => self.vista = Some(Vista::ajustar(self.area_visor, self.prancheta_ativa())),
                Key::R => self.reguas = !self.reguas,
                Key::P if m.shift => self.escolher_para_colocar(),
                Key::E => self.exportar("png"),
                Key::Num7 if m.alt => {
                    self.executar("object.clippingMask.release", json!({}));
                }
                Key::Num7 => {
                    self.executar("object.clippingMask.make", json!({}));
                }
                Key::Semicolon if m.alt => {
                    self.executar("view.guides.lock", json!({}));
                }
                Key::Num1 => {
                    if let Some(v) = &mut self.vista {
                        v.zoom = 1.0;
                    }
                }
                Key::Equals | Key::Plus => self.zoom_centro(1.25),
                Key::Minus => self.zoom_centro(0.8),
                _ => {}
            }
            return;
        }
        match key {
            Key::Delete | Key::Backspace => self.apagar(),
            Key::Escape if self.editando_simbolo.is_some() => self.concluir_simbolo(),
            Key::Q if !repetida => self.roda = self.ultimo_ponteiro.or(Some(self.area_visor.center())),
            _ => {
                if let Some(t) = tecla_do_motor(key).filter(|t| matches!(t, ToolKey::Enter | ToolKey::Escape | ToolKey::Up | ToolKey::Down | ToolKey::Left | ToolKey::Right)) {
                    self.tecla_ferramenta(t, mods);
                } else if !repetida && let Some(f) = todas_ferramentas().find(|f| f.tecla == Some(key) && f.shift == m.shift) {
                    self.escolher_ferramenta(f.id);
                }
            }
        }
    }

    fn zoom_centro(&mut self, fator: f64) {
        let area = self.area_visor;
        if let Some(v) = &mut self.vista {
            v.zoom_em(area, area.center(), fator);
        }
    }

    // ---------- partes da tela ----------

    fn topo(&mut self, ui: &mut egui::Ui) {
        let faixa = ui.max_rect();
        // documento no centro da faixa, sempre no meio da janela
        let sujo = if self.doc.sujo() { " •" } else { "" };
        let [_, _, l, a] = self.prancheta_ativa();
        let nome = ui.painter().layout_no_wrap(format!("{}{sujo}", self.doc.nome()), tema::forte(13.0), tema::TEXTO);
        let modo = if self.doc.estado().cmyk { "CMYK" } else { "RGB" };
        let medida = ui.painter().layout_no_wrap(format!("{l:.0}×{a:.0} · {modo}"), mono(10.5), tema::ROTULO);
        let pilula = Rect::from_center_size(faixa.center(), vec2(nome.size().x + medida.size().x + 40.0, 28.0));
        ui.painter().rect(pilula, 255.0, tema::SUPERFICIE, Stroke::new(1.0, tema::BORDA), egui::StrokeKind::Inside);
        let y = pilula.center().y;
        let x = pilula.left() + 14.0;
        let largura_nome = nome.size().x;
        ui.painter().galley(Pos2::new(x, y - nome.size().y / 2.0), nome, tema::TEXTO);
        ui.painter().galley(Pos2::new(x + largura_nome + 12.0, y - medida.size().y / 2.0), medida, tema::ROTULO);

        ui.horizontal_centered(|ui| {
            ui.add_space(6.0);
            let (r, _) = ui.allocate_exact_size(vec2(22.0, 22.0), Sense::hover());
            ui.painter().rect_filled(r, 6.0, tema::DESTAQUE);
            icones::ferramenta(ui.painter(), r.shrink(5.0), Icone::Caneta, tema::FUNDO);
            ui.label(RichText::new("oz design").font(tema::marca(17.0)).color(tema::DESTAQUE));
            ui.add_space(14.0);
            // menus só em texto, como no protótipo
            ui.scope(|ui| {
                let w = &mut ui.style_mut().visuals.widgets;
                w.inactive.weak_bg_fill = Color32::TRANSPARENT;
                w.inactive.bg_stroke = Stroke::NONE;
                self.menus(ui);
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add_space(8.0);
                let botao = egui::Button::new(RichText::new("Exportar").color(tema::FUNDO).font(tema::forte(12.5))).fill(tema::DESTAQUE).corner_radius(255);
                if ui.add(botao).clicked() {
                    self.exportar("png");
                }
            });
        });
    }

    /// Vetor | Páginas | Telas. Só o Vetor existe por enquanto.
    fn abas(&mut self, ui: &mut egui::Ui) {
        egui::Frame::new().fill(tema::SUPERFICIE_2).stroke(Stroke::new(1.0, tema::BORDA)).corner_radius(255).inner_margin(2.0).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                for (nome, ativa, fase) in [("Vetor", true, ""), ("Páginas", false, "Fase 2"), ("Telas", false, "Fase 4")] {
                    let texto = RichText::new(nome).color(if ativa { tema::FUNDO } else { tema::ROTULO });
                    let b = egui::Button::new(texto).fill(if ativa { tema::DESTAQUE } else { Color32::TRANSPARENT }).corner_radius(255).stroke(Stroke::NONE);
                    let r = ui.add_enabled(ativa, b);
                    if !ativa {
                        r.on_disabled_hover_text(format!("Em breve ({fase})"));
                    }
                }
            });
        });
    }

    fn menus(&mut self, ui: &mut egui::Ui) {
        ui.menu_button("Arquivo", |ui| {
            if ui.add(egui::Button::new("Novo…").shortcut_text("Ctrl+N")).clicked() {
                self.pedir(Depois::Novo);
            }
            if ui.add(egui::Button::new("Abrir…").shortcut_text("Ctrl+O")).clicked() {
                self.pedir(Depois::Abrir(None));
            }
            if ui.button("Abrir exemplo").clicked() {
                self.pedir(Depois::Exemplo);
            }
            ui.separator();
            if ui.add(egui::Button::new("Salvar").shortcut_text("Ctrl+S")).clicked() {
                self.salvar();
            }
            if ui.add(egui::Button::new("Salvar como…").shortcut_text("Ctrl+Shift+S")).clicked() {
                self.salvar_como();
            }
            ui.separator();
            if ui.add(egui::Button::new("Colocar imagem…").shortcut_text("Ctrl+Shift+P")).clicked() {
                self.escolher_para_colocar();
            }
            if ui.add(egui::Button::new("Exportar…").shortcut_text("Ctrl+E")).clicked() {
                self.exportar("png");
            }
        });
        ui.menu_button("Editar", |ui| {
            let itens: [(&str, &str, &str, Value); 8] = [
                ("Desfazer", "Ctrl+Z", "edit.undo", json!({})),
                ("Refazer", "Ctrl+Shift+Z", "edit.redo", json!({})),
                ("Recortar", "Ctrl+X", "edit.cut", json!({})),
                ("Copiar", "Ctrl+C", "edit.copy", json!({})),
                ("Colar", "Ctrl+V", "edit.paste", json!({"center": self.centro_da_vista()})),
                ("Duplicar", "Ctrl+D", "edit.duplicate", json!({"dx": 10, "dy": 10})),
                ("Selecionar tudo", "Ctrl+A", "select.all", json!({})),
                ("Tirar seleção", "Ctrl+Shift+A", "select.none", json!({})),
            ];
            for (nome, atalho, comando, params) in itens {
                if ui.add(egui::Button::new(nome).shortcut_text(atalho)).clicked() {
                    self.executar(comando, params);
                }
            }
            ui.separator();
            if ui.add(egui::Button::new("Apagar").shortcut_text("Delete")).clicked() {
                self.apagar();
            }
        });
        ui.menu_button("Objeto", |ui| {
            for (nome, atalho, comando) in [
                ("Agrupar", "Ctrl+G", "object.group"),
                ("Desagrupar", "Ctrl+Shift+G", "object.ungroup"),
                ("Trazer para a frente", "Ctrl+Shift+]", "object.arrange.bringToFront"),
                ("Trazer um para cima", "Ctrl+]", "object.arrange.bringForward"),
                ("Enviar um para baixo", "Ctrl+[", "object.arrange.sendBackward"),
                ("Enviar para trás", "Ctrl+Shift+[", "object.arrange.sendToBack"),
                ("Criar máscara de recorte", "Ctrl+7", "object.clippingMask.make"),
                ("Soltar máscara de recorte", "Ctrl+Alt+7", "object.clippingMask.release"),
                ("Desvincular do símbolo", "", "symbol.breakLink"),
                ("Travar", "Ctrl+2", "object.lock"),
                ("Destravar tudo", "Ctrl+Alt+2", "object.unlockAll"),
                ("Esconder", "Ctrl+3", "object.hide"),
                ("Mostrar tudo", "Ctrl+Alt+3", "object.showAll"),
            ] {
                if ui.add(egui::Button::new(nome).shortcut_text(atalho)).clicked() {
                    self.executar(comando, json!({}));
                }
            }
        });
        ui.menu_button("Combinar", |ui| {
            for (nome, comando, _) in PATHFINDER {
                if ui.button(nome).clicked() {
                    self.executar(comando, json!({}));
                }
            }
        });
        ui.menu_button("Exibir", |ui| {
            if ui.add(egui::Button::new("Ajustar à tela").shortcut_text("Ctrl+0")).clicked() {
                self.vista = Some(Vista::ajustar(self.area_visor, self.prancheta_ativa()));
            }
            if ui.add(egui::Button::new("Tamanho real (100%)").shortcut_text("Ctrl+1")).clicked()
                && let Some(v) = &mut self.vista
            {
                v.zoom = 1.0;
            }
            ui.separator();
            if ui.button("Restaurar layout padrão").on_hover_text("Painéis de volta aos lugares de fábrica").clicked() {
                self.restaurar_layout = true;
            }
            ui.menu_button("Cor do fundo", |ui| {
                for (nome, cor) in FUNDOS {
                    if ui.selectable_label(self.preferencias.fundo == cor, nome).clicked() {
                        self.mudar_fundo(cor);
                    }
                }
                ui.separator();
                ui.horizontal(|ui| {
                    let mut c = self.preferencias.fundo;
                    if ui.color_edit_button_srgba(&mut c).changed() {
                        self.mudar_fundo(c);
                    }
                    ui.label("Outra cor");
                });
            });
            if ui.add(egui::Button::new(if self.reguas { "Esconder réguas" } else { "Mostrar réguas" }).shortcut_text("Ctrl+R")).clicked() {
                self.reguas = !self.reguas;
            }
            if ui.add(egui::Button::new("Travar / destravar guias").shortcut_text("Ctrl+Alt+;")).clicked() {
                self.executar("view.guides.lock", json!({}));
            }
            if ui.button("Apagar todas as guias").clicked() {
                self.executar("view.guides.clear", json!({}));
            }
            ui.separator();
            if ui.add(egui::Button::new("Aproximar").shortcut_text("Ctrl+=")).clicked() {
                self.zoom_centro(1.25);
            }
            if ui.add(egui::Button::new("Afastar").shortcut_text("Ctrl+−")).clicked() {
                self.zoom_centro(0.8);
            }
        });
    }

    fn faixa_ferramentas(&mut self, ui: &mut egui::Ui) {
        ui.add_space(6.0);
        egui::ScrollArea::vertical().scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden).show(ui, |ui| {
            ui.vertical_centered(|ui| {
                for (g, grupo) in GRUPOS.iter().enumerate() {
                    let mostrada = ferramenta(self.mostradas.get(g).copied().unwrap_or(grupo[0].id));
                    let ativa = grupo.iter().any(|f| f.id == self.ferramenta);
                    let (r, resp) = ui.allocate_exact_size(vec2(34.0, 32.0), Sense::click());
                    if ativa {
                        ui.painter().rect_filled(r, 8.0, tema::DESTAQUE);
                    } else if resp.hovered() {
                        ui.painter().rect_filled(r, 8.0, tema::SELECIONADO);
                    }
                    let cor = if ativa { tema::FUNDO } else { tema::TEXTO_FRACO };
                    icones::ferramenta(ui.painter(), r.shrink(8.5), mostrada.icone, cor);
                    if grupo.len() > 1 {
                        // triângulo no canto: tem mais ferramentas no grupo
                        let c = r.right_bottom() + vec2(-4.0, -4.0);
                        ui.painter().add(egui::Shape::convex_polygon(vec![c, c + vec2(-4.0, 0.0), c + vec2(0.0, -4.0)], cor, Stroke::NONE));
                    }
                    let dica = if mostrada.atalho.is_empty() { mostrada.nome.to_string() } else { format!("{} ({})", mostrada.nome, mostrada.atalho) };
                    let dica = if grupo.len() > 1 { format!("{dica}\nBotão direito: mais ferramentas") } else { dica };
                    let resp = nomear(resp, &format!("Ferramenta {}", mostrada.nome)).on_hover_text(dica);
                    if resp.clicked() {
                        self.escolher_ferramenta(mostrada.id);
                    }
                    if grupo.len() > 1 {
                        egui::Popup::context_menu(&resp).show(|ui| {
                            for fe in grupo.iter() {
                                ui.horizontal(|ui| {
                                    let (ri, _) = ui.allocate_exact_size(vec2(16.0, 16.0), Sense::hover());
                                    icones::ferramenta(ui.painter(), ri, fe.icone, tema::TEXTO_FRACO);
                                    let texto = if fe.atalho.is_empty() { fe.nome.to_string() } else { format!("{}   {}", fe.nome, fe.atalho) };
                                    if ui.selectable_label(self.ferramenta == fe.id, texto).clicked() {
                                        self.escolher_ferramenta(fe.id);
                                        ui.close();
                                    }
                                });
                            }
                        });
                    }
                    ui.add_space(1.0);
                }
            });
        });
    }

    fn pranchetas(&mut self, ui: &mut egui::Ui) {
        let todas = self.doc.pranchetas();
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            rotulo(ui, &format!("Pranchetas · {}", todas.len()));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.small_button("+").on_hover_text("Nova prancheta do mesmo tamanho").clicked() {
                    self.nova_prancheta();
                }
            });
        });
        ui.add_space(4.0);
        egui::ScrollArea::vertical().id_salt("lista_pranchetas").show(ui, |ui| {
            for (i, (nome, [_, _, l, a])) in todas.iter().enumerate() {
                let ativa = i == self.prancheta;
                let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), Sense::click());
                if ativa {
                    ui.painter().rect_filled(r, 6.0, tema::SELECIONADO);
                } else if resp.hovered() {
                    ui.painter().rect_filled(r, 6.0, tema::SUPERFICIE);
                }
                ui.painter().text(Pos2::new(r.left() + 8.0, r.center().y), egui::Align2::LEFT_CENTER, format!("{:02}", i + 1), mono(9.5), tema::ROTULO);
                let apagar = Rect::from_center_size(Pos2::new(r.right() - 12.0, r.center().y), vec2(16.0, 16.0));
                let pode_apagar = todas.len() > 1;
                let apagar_resp = ui.interact(apagar, resp.id.with("apagar"), if pode_apagar { Sense::click() } else { Sense::hover() });
                if pode_apagar && (resp.hovered() || apagar_resp.hovered()) {
                    ui.painter().text(apagar.center(), egui::Align2::CENTER_CENTER, "×", egui::FontId::proportional(14.0), if apagar_resp.hovered() { tema::TEXTO } else { tema::ROTULO });
                } else {
                    ui.painter().text(Pos2::new(r.right() - 8.0, r.center().y), egui::Align2::RIGHT_CENTER, format!("{l:.0}×{a:.0}"), mono(9.0), tema::ROTULO);
                }
                match &mut self.renomeando_prancheta {
                    Some((j, texto)) if *j == i => {
                        let caixa = Rect::from_min_max(Pos2::new(r.left() + 28.0, r.top() + 2.0), Pos2::new(r.right() - 70.0, r.bottom() - 2.0));
                        let campo = ui.put(caixa, egui::TextEdit::singleline(texto));
                        campo.request_focus();
                        if campo.lost_focus() {
                            let novo = texto.trim().to_string();
                            self.renomeando_prancheta = None;
                            if !novo.is_empty() && !ui.input(|k| k.key_pressed(Key::Escape)) {
                                self.executar("artboard.setProps", json!({"index": i, "name": novo}));
                            }
                        }
                    }
                    _ => {
                        ui.painter().text(Pos2::new(r.left() + 30.0, r.center().y), egui::Align2::LEFT_CENTER, nome, egui::FontId::proportional(12.5), if ativa { tema::TEXTO } else { tema::TEXTO_2 });
                    }
                }
                if pode_apagar && apagar_resp.clicked() {
                    if self.executar("artboard.delete", json!({"index": i})).is_some() {
                        self.prancheta = self.prancheta.min(todas.len() - 2);
                    }
                } else if resp.double_clicked() {
                    self.renomeando_prancheta = Some((i, nome.clone()));
                } else if resp.clicked() {
                    self.ir_para_prancheta(i);
                }
            }
        });
    }

    /// Camadas | Símbolos, como as abas do painel da esquerda do protótipo.
    fn abas_esquerda(&mut self, ui: &mut egui::Ui) {
        ui.add_space(10.0);
        egui::Frame::new().fill(tema::SUPERFICIE_2).stroke(Stroke::new(1.0, tema::BORDA)).corner_radius(255).inner_margin(2.0).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                for (aba, nome) in [(false, "Camadas"), (true, "Símbolos")] {
                    let ativa = self.aba_simbolos == aba;
                    let b = egui::Button::new(RichText::new(nome).color(if ativa { tema::FUNDO } else { tema::ROTULO })).fill(if ativa { tema::DESTAQUE } else { Color32::TRANSPARENT }).corner_radius(255).stroke(Stroke::NONE);
                    if ui.add(b).clicked() {
                        self.aba_simbolos = aba;
                    }
                }
            });
        });
        if self.aba_simbolos {
            self.simbolos(ui);
        } else {
            self.camadas(ui);
        }
    }

    /// Transforma a seleção num símbolo (ela vira a primeira cópia).
    pub fn novo_simbolo(&mut self) {
        let n = self.doc.estado().simbolos.len() + 1;
        self.executar("symbol.new", json!({"name": format!("Símbolo {n}"), "registration": 4}));
    }

    /// Começa a editar o símbolo da cópia selecionada (a cópia vira arte solta até Concluir).
    pub fn editar_simbolo(&mut self) {
        if let Some(r) = self.executar("symbol.edit", json!({})) {
            let nome = r["name"].as_str().unwrap_or_default().to_string();
            let ids = r["ids"].as_array().map(|a| a.iter().filter_map(Value::as_u64).collect()).unwrap_or_default();
            self.editando_simbolo = Some((nome, ids));
        }
    }

    /// Grava a arte editada no símbolo: todas as cópias atualizam.
    pub fn concluir_simbolo(&mut self) {
        if let Some((nome, ids)) = self.editando_simbolo.take() {
            self.executar("symbol.update", json!({"name": nome, "ids": ids}));
        }
    }

    /// Põe uma cópia do símbolo no centro da vista.
    pub fn colocar_simbolo(&mut self, nome: &str) {
        let c = self.vista.map(|v| v.centro).unwrap_or(Point::ZERO);
        if let Some(r) = self.executar("symbol.place", json!({"name": nome, "x": c.x, "y": c.y})) {
            self.executar("select.set", json!({"ids": [r["id"].clone()]}));
        }
    }

    fn simbolos(&mut self, ui: &mut egui::Ui) {
        let simbolos = self.doc.estado().simbolos.clone();
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            rotulo(ui, &format!("Símbolos · {}", simbolos.len()));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let pode = !self.doc.selecao().ids.is_empty();
                if nomear(ui.add_enabled(pode, egui::Button::new("+").small()), "Novo símbolo").on_hover_text("Transformar a seleção em símbolo").on_disabled_hover_text("Selecione a arte que vai virar símbolo").clicked() {
                    self.novo_simbolo();
                }
            });
        });
        ui.add_space(6.0);
        if simbolos.is_empty() {
            ui.label(RichText::new("Símbolo é uma arte reutilizável: edite uma vez e todas as cópias mudam. Selecione a arte e clique em +.").small().color(tema::TEXTO_FRACO));
        }
        egui::ScrollArea::vertical().id_salt("lista_simbolos").auto_shrink([false, false]).show(ui, |ui| {
            for (nome, usos) in &simbolos {
                let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 26.0), Sense::click());
                if resp.hovered() {
                    ui.painter().rect_filled(r, 6.0, tema::SUPERFICIE);
                }
                ui.painter().text(Pos2::new(r.left() + 8.0, r.center().y), egui::Align2::LEFT_CENTER, nome, egui::FontId::proportional(12.5), tema::TEXTO);
                let n = if *usos == 1 { "1 USO".to_string() } else { format!("{usos} USOS") };
                ui.painter().text(Pos2::new(r.right() - 8.0, r.center().y), egui::Align2::RIGHT_CENTER, n, mono(9.5), tema::ROTULO);
                let resp = nomear(resp, nome).on_hover_text("Clique: colocar uma cópia · botão direito: mais");
                if resp.clicked() {
                    self.colocar_simbolo(nome);
                }
                resp.context_menu(|ui| {
                    if ui.button("Colocar uma cópia").clicked() {
                        self.colocar_simbolo(nome);
                        ui.close();
                    }
                    if ui.button("Apagar símbolo (as cópias viram arte comum)").clicked() {
                        self.executar("symbol.delete", json!({"name": nome, "expandInstances": true}));
                        ui.close();
                    }
                });
            }
        });
    }

    fn camadas(&mut self, ui: &mut egui::Ui) {
        ui.add_space(4.0);
        rotulo(ui, &format!("Camadas · {}", self.doc.estado().objetos));
        ui.add_space(6.0);
        let camadas = self.doc.camadas().to_vec();
        let selecionados = self.doc.selecao().ids.clone();
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            for c in &camadas {
                self.linha_camada(ui, c, 0, &selecionados);
            }
        });
    }

    fn linha_camada(&mut self, ui: &mut egui::Ui, no: &No, nivel: usize, selecionados: &[u64]) {
        let selecionado = selecionados.contains(&no.id);
        let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 26.0), Sense::click());
        let p = ui.painter();
        if selecionado {
            p.rect_filled(r, 6.0, tema::SELECIONADO);
            p.rect_stroke(r, 6.0, Stroke::new(1.0, tema::BORDA_FORTE), egui::StrokeKind::Inside);
        } else if resp.hovered() {
            p.rect_filled(r, 6.0, tema::SUPERFICIE);
        }
        let x = r.left() + 8.0 + nivel as f32 * 14.0;
        let cor = if no.visivel { tema::TEXTO } else { tema::ROTULO };
        let fonte = if no.tipo == "Layer" { tema::forte(12.5) } else { egui::FontId::proportional(12.5) };
        // olho à direita
        let olho = Rect::from_center_size(Pos2::new(r.right() - 16.0, r.center().y), vec2(14.0, 14.0));
        let olho_resp = ui.interact(olho, resp.id.with("olho"), Sense::click());
        icones::olho(ui.painter(), olho, if olho_resp.hovered() { tema::TEXTO } else { tema::ROTULO }, !no.visivel);
        if olho_resp.clicked() {
            self.executar("layer.setProps", json!({"ids": [no.id], "visible": !no.visivel}));
        }
        let tipo = if no.tipo == "Layer" { "" } else { tipo_pt(&no.tipo) };
        let rotulo_tipo = tipo.to_uppercase();
        if !rotulo_tipo.is_empty() && !no.nome.starts_with('<') {
            ui.painter().text(Pos2::new(olho.left() - 8.0, r.center().y), egui::Align2::RIGHT_CENTER, &rotulo_tipo, mono(9.5), tema::ROTULO);
        }
        match &mut self.renomeando {
            Some((id, texto)) if *id == no.id => {
                let caixa = Rect::from_min_max(Pos2::new(x - 4.0, r.top() + 2.0), Pos2::new(olho.left() - 8.0, r.bottom() - 2.0));
                let resp = ui.put(caixa, egui::TextEdit::singleline(texto).font(egui::FontId::proportional(12.5)));
                resp.request_focus();
                if resp.lost_focus() {
                    let nome = texto.trim().to_string();
                    let id = *id;
                    self.renomeando = None;
                    if !nome.is_empty() && !ui.input(|i| i.key_pressed(Key::Escape)) {
                        self.executar("layer.setProps", json!({"ids": [id], "name": nome}));
                    }
                }
            }
            _ => {
                ui.painter().text(Pos2::new(x, r.center().y), egui::Align2::LEFT_CENTER, no.rotulo(), fonte, cor);
            }
        }
        if resp.double_clicked() {
            self.renomeando = Some((no.id, no.rotulo()));
        } else if resp.clicked() {
            if no.tipo == "Layer" {
                self.executar("layer.setCurrent", json!({"id": no.id}));
            } else if ui.input(|i| i.modifiers.shift) {
                let mut ids: Vec<u64> = selecionados.to_vec();
                if let Some(i) = ids.iter().position(|i| *i == no.id) {
                    ids.remove(i);
                } else {
                    ids.push(no.id);
                }
                self.executar("select.set", json!({"ids": ids}));
            } else {
                self.executar("select.set", json!({"ids": [no.id]}));
            }
        }
        if no.tipo != "Layer" || !no.filhos.is_empty() {
            for f in &no.filhos {
                self.linha_camada(ui, f, nivel + 1, selecionados);
            }
        }
    }

    fn propriedades(&mut self, ui: &mut egui::Ui) {
        ui.add_space(4.0);
        rotulo(ui, "Propriedades");
        let sel = self.doc.selecao().clone();
        let titulo = match sel.ids.len() {
            0 => "Nada selecionado".to_string(),
            1 => tipo_pt(&sel.tipo).to_string(),
            n => format!("{n} objetos"),
        };
        ui.label(RichText::new(titulo).font(tema::forte(15.0)));
        if sel.ids.is_empty() {
            ui.label(RichText::new("As cores abaixo valem para a próxima forma desenhada.").color(tema::TEXTO_FRACO).small());
        }
        if let Some([x, y, l, a]) = sel.caixa.filter(|_| !sel.ids.is_empty()) {
            secao(ui, "Posição e tamanho");
            egui::Grid::new("caixa").num_columns(4).spacing(vec2(8.0, 6.0)).show(ui, |ui| {
                for (linha, campos) in [[("X", "x", x), ("Y", "y", y)], [("L", "width", l), ("A", "height", a)]].iter().enumerate() {
                    for (nome, chave, valor) in campos {
                        ui.label(RichText::new(*nome).font(mono(10.5)).color(tema::ROTULO));
                        let mut v = *valor;
                        let r = ui.add(egui::DragValue::new(&mut v).speed(1.0).max_decimals(1).range(if linha == 1 { 0.1..=1e6 } else { -1e6..=1e6 }));
                        if r.changed() && (v - valor).abs() > 1e-9 {
                            self.comecar_grupo("Posição e tamanho");
                            self.executar("object.setBounds", json!({*chave: v, "reference": 0}));
                        }
                    }
                    ui.end_row();
                }
            });
        }

        if let Some(t) = &sel.texto {
            self.secao_texto(ui, t);
        }

        secao(ui, "Cores");
        let cores = [
            ("Preenchimento", "paint.setFill", sel.preenchimento.clone(), sel.preenchimento_cmyk),
            ("Contorno", "paint.setStroke", sel.contorno.clone(), sel.contorno_cmyk),
        ];
        for (nome, comando, atual, cmyk) in cores {
            let gradiente = if comando == "paint.setFill" { sel.gradiente.clone() } else { None };
            let aberto = self.cor_aberta == Some(nome) && gradiente.is_none();
            ui.horizontal(|ui| {
                let rgb = atual.as_deref().and_then(hex).unwrap_or([255, 255, 255]);
                let borda = if aberto { tema::DESTAQUE } else { tema::BORDA_FORTE };
                let amostra = egui::Button::new("").fill(Color32::from_rgb(rgb[0], rgb[1], rgb[2])).stroke(Stroke::new(1.0, borda)).corner_radius(4.0).min_size(vec2(36.0, 20.0));
                let r = ui.add_enabled_ui(gradiente.is_none(), |ui| ui.add(amostra)).inner;
                let r = nomear(r, if comando == "paint.setFill" { "Cor do preenchimento" } else { "Cor do contorno" });
                let r = match (&atual, &gradiente) {
                    (Some(h), None) => r.on_hover_text(format!("{} (clique para editar)", h.to_uppercase())),
                    _ => r,
                };
                if r.clicked() {
                    self.cor_aberta = if aberto { None } else { Some(nome) };
                }
                if let Some(g) = &gradiente {
                    faixa_gradiente(ui.painter(), r.rect.shrink(1.0), g);
                } else if atual.is_none() {
                    let q = r.rect.shrink(1.0);
                    ui.painter().rect_filled(q, 2.0, tema::SUPERFICIE_2);
                    ui.painter().line_segment([q.left_bottom(), q.right_top()], Stroke::new(1.5, tema::ERRO));
                }
                ui.label(nome);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let nenhum = atual.is_none() && gradiente.is_none();
                    if ui.selectable_label(nenhum, RichText::new("NENHUM").font(mono(9.5))).on_hover_text("Sem cor").clicked() && !nenhum {
                        self.executar(comando, json!({"none": true}));
                    }
                });
            });
            if comando == "paint.setFill" && !sel.ids.is_empty() {
                ui.indent("tipo_preenchimento", |ui| {
                    ui.horizontal(|ui| {
                        let tem = gradiente.is_some();
                        if ui.selectable_label(!tem, "Cor").clicked() && tem {
                            let cor = gradiente.as_ref().and_then(|g| g.paradas.first().map(|p| p.1.clone())).unwrap_or("#ffffff".into());
                            self.executar(comando, json!({"color": cor}));
                        }
                        if ui.selectable_label(tem, "Gradiente").on_hover_text("Preencher com gradiente").clicked() && !tem {
                            let inicio = atual.clone().unwrap_or("#ffffff".into());
                            let g = Gradiente { radial: false, angulo: 0.0, paradas: vec![(0.0, inicio), (1.0, "#000000".into())] };
                            self.executar(comando, json!({"gradient": g.params()}));
                        }
                    });
                });
            }
            if aberto {
                self.editor_cor(ui, nome, comando, atual.as_deref(), cmyk);
            }
            if let Some(g) = &gradiente {
                self.secao_gradiente(ui, g);
            }
        }
        ui.add_space(8.0);
        self.secao_amostras(ui, sel.preenchimento.clone());
        secao(ui, "Contorno");
        ui.horizontal(|ui| {
            ui.label("Espessura");
            let mut e = sel.espessura;
            if ui.add(egui::DragValue::new(&mut e).speed(0.1).range(0.0..=1000.0).max_decimals(2).suffix(" px")).changed() && (e - sel.espessura).abs() > 1e-9 {
                self.comecar_grupo("Espessura");
                self.executar("stroke.set", json!({"weight": e}));
            }
        });
        if !sel.ids.is_empty() && sel.contorno.is_some() {
            self.opcoes_contorno(ui, &sel.contorno_opcoes);
        }
        if let Some((raio, tipo)) = sel.cantos.clone().filter(|_| !sel.ids.is_empty()) {
            secao(ui, "Cantos");
            ui.horizontal_wrapped(|ui| {
                let mut r = raio;
                if ui.add(egui::DragValue::new(&mut r).speed(0.5).range(0.0..=10000.0).max_decimals(1).suffix(" px")).on_hover_text("Raio dos cantos (também dá para arrastar as bolinhas dentro dos cantos)").changed() && (r - raio).abs() > 1e-9 {
                    self.comecar_grupo("Cantos");
                    self.executar("object.setLiveShape", json!({"radius": r, "kind": tipo}));
                }
                for (valor, nome) in [("round", "Redondo"), ("invertedRound", "Invertido"), ("chamfer", "Chanfrado")] {
                    if ui.selectable_label(tipo == valor, nome).clicked() && tipo != valor {
                        self.executar("object.setLiveShape", json!({"kind": valor, "radius": raio.max(10.0)}));
                    }
                }
            });
        }
        if !sel.ids.is_empty() {
            secao(ui, "Opacidade");
            let mut o = sel.opacidade;
            if ui.add(egui::Slider::new(&mut o, 0.0..=100.0).suffix("%").max_decimals(0)).changed() && (o - sel.opacidade).abs() > 1e-9 {
                self.comecar_grupo("Opacidade");
                self.executar("transparency.set", json!({"opacity": o}));
            }
            let atual = MESCLAGENS.iter().find(|(m, _)| *m == sel.mesclagem).map(|(_, n)| *n).unwrap_or("Normal");
            let mut escolhido = None;
            egui::ComboBox::from_id_salt("mesclagem").width(160.0).selected_text(atual).show_ui(ui, |ui| {
                for (motor, nome) in MESCLAGENS {
                    if ui.selectable_label(motor == sel.mesclagem, nome).clicked() {
                        escolhido = Some(motor);
                    }
                }
            });
            if let Some(m) = escolhido {
                self.executar("transparency.set", json!({"blend": m}));
            }
            tema::divisoria(ui);
            self.secao_efeitos(ui, &sel.efeitos);
            self.secao_alinhar(ui, sel.ids.len());
            if sel.ids.len() >= 2 {
                self.secao_pathfinder(ui);
            }
            secao(ui, "Organizar");
            ui.horizontal_wrapped(|ui| {
                let mut botoes = vec![("Frente", "object.arrange.bringToFront"), ("Trás", "object.arrange.sendToBack"), ("Agrupar", "object.group"), ("Desagrupar", "object.ungroup")];
                if sel.ids.len() >= 2 {
                    botoes.push(("Máscara de recorte", "object.clippingMask.make"));
                }
                if sel.tipo == "Symbol" {
                    botoes.push(("Desvincular do símbolo", "symbol.breakLink"));
                    if ui.button("Editar símbolo").on_hover_text("Ou dois cliques na cópia").clicked() {
                        self.editar_simbolo();
                    }
                }
                if sel.tipo == "Clip Group" {
                    botoes.push(("Soltar máscara", "object.clippingMask.release"));
                }
                for (nome, comando) in botoes {
                    if ui.button(nome).clicked() {
                        self.executar(comando, json!({}));
                    }
                }
            });
        }
    }

    /// Aplica um efeito (com os valores padrão dele) no que está selecionado.
    pub fn aplicar_efeito(&mut self, id: &str) {
        if self.executar("effect.apply", json!({"effect": id})).is_some() {
            self.efeito_aberto = Some(self.doc.selecao().efeitos.len().saturating_sub(1));
        }
    }

    /// Muda um parâmetro do efeito `indice` (arrastes seguidos são um passo do desfazer).
    pub fn mudar_efeito(&mut self, indice: usize, chave: &str, valor: Value, arrastando: bool) {
        if arrastando {
            self.comecar_grupo("Efeito");
        }
        self.executar("effect.setParams", json!({"index": indice, "params": {chave: valor}}));
    }

    fn secao_efeitos(&mut self, ui: &mut egui::Ui, efeitos: &[efeitos::Efeito]) {
        ui.horizontal(|ui| {
            rotulo(ui, "Efeitos");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.menu_button("+ Efeito", |ui| {
                    for (id, nome) in efeitos::FAVORITOS {
                        if ui.button(nome).clicked() {
                            self.aplicar_efeito(id);
                            ui.close();
                        }
                    }
                    ui.separator();
                    let catalogo = self.catalogo_efeitos.get_or_insert_with(|| self.doc.catalogo_efeitos()).clone();
                    let mut grupos: Vec<String> = vec![];
                    for (_, _, g) in &catalogo {
                        if !grupos.contains(g) {
                            grupos.push(g.clone());
                        }
                    }
                    for g in grupos {
                        ui.menu_button(&g, |ui| {
                            egui::ScrollArea::vertical().max_height(420.0).show(ui, |ui| {
                                for (id, nome, _) in catalogo.iter().filter(|(_, _, gg)| *gg == g) {
                                    if ui.button(nome).clicked() {
                                        self.aplicar_efeito(id);
                                        ui.close();
                                    }
                                }
                            });
                        });
                    }
                });
            });
        });
        let catalogo = self.catalogo_efeitos.get_or_insert_with(|| self.doc.catalogo_efeitos()).clone();
        for (i, e) in efeitos.iter().enumerate() {
            let nome = catalogo.iter().find(|(id, _, _)| *id == e.id).map(|(_, n, _)| n.clone()).unwrap_or_else(|| e.id.clone());
            let aberto = self.efeito_aberto == Some(i);
            ui.horizontal(|ui| {
                let (olho, r) = ui.allocate_exact_size(vec2(16.0, 16.0), Sense::click());
                icones::olho(ui.painter(), olho, if r.hovered() { tema::TEXTO } else { tema::ROTULO }, !e.visivel);
                if nomear(r, &format!("Mostrar {nome}")).clicked() {
                    self.executar("effect.setParams", json!({"index": i, "visible": !e.visivel}));
                }
                if ui.selectable_label(aberto, &nome).clicked() {
                    self.efeito_aberto = if aberto { None } else { Some(i) };
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if nomear(ui.small_button("×"), &format!("Tirar {nome}")).on_hover_text("Tirar o efeito").clicked() {
                        self.executar("effect.remove", json!({"index": i}));
                        self.efeito_aberto = None;
                    }
                });
            });
            if aberto && let Some(campos) = e.parametros.as_object() {
                ui.indent(("efeito", i), |ui| {
                    egui::Grid::new(("parametros", i)).num_columns(2).spacing(vec2(8.0, 4.0)).show(ui, |ui| {
                        for (chave, valor) in campos {
                            if valor.is_array() || valor.is_object() || valor.is_null() {
                                continue;
                            }
                            ui.label(RichText::new(efeitos::parametro(chave)).color(tema::TEXTO_FRACO));
                            if let Some(mut n) = valor.as_f64() {
                                let inteiro = valor.is_i64() || valor.is_u64();
                                let r = ui.add(egui::DragValue::new(&mut n).speed(if inteiro { 0.2 } else { 0.5 }).range(efeitos::faixa(chave)).max_decimals(if inteiro { 0 } else { 1 }));
                                if r.changed() {
                                    let v = if inteiro { json!(n.round() as i64) } else { json!(n) };
                                    self.mudar_efeito(i, chave, v, true);
                                }
                            } else if let Some(b) = valor.as_bool() {
                                let mut b2 = b;
                                if ui.checkbox(&mut b2, "").changed() {
                                    self.mudar_efeito(i, chave, json!(b2), false);
                                }
                            } else if let Some(t) = valor.as_str() {
                                if let Some(rgb) = hex(t) {
                                    let mut c = rgb;
                                    if ui.color_edit_button_srgb(&mut c).changed() {
                                        self.mudar_efeito(i, chave, json!(format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2])), true);
                                    }
                                } else if let Some(ops) = efeitos::opcoes(chave) {
                                    let atual = ops.iter().find(|(v, _)| *v == t).map(|(_, n)| *n).unwrap_or(t);
                                    let mut escolha = None;
                                    egui::ComboBox::from_id_salt(("opcao", i, chave.as_str())).selected_text(atual).show_ui(ui, |ui| {
                                        for (v, n) in ops {
                                            if ui.selectable_label(*v == t, *n).clicked() {
                                                escolha = Some(*v);
                                            }
                                        }
                                    });
                                    if let Some(v) = escolha {
                                        self.mudar_efeito(i, chave, json!(v), false);
                                    }
                                } else {
                                    ui.label(RichText::new(t).color(tema::ROTULO));
                                }
                            }
                            ui.end_row();
                        }
                    });
                });
            }
        }
    }

    /// Editor de uma cor: o seletor, e os campos HEX, RGB e CMYK (arrastar = um passo do desfazer).
    fn editor_cor(&mut self, ui: &mut egui::Ui, nome: &'static str, comando: &str, atual: Option<&str>, cmyk: Option<([f64; 4], bool)>) {
        let rgb = atual.and_then(hex).unwrap_or([255, 255, 255]);
        let hex_atual = texto_hex(rgb);
        if self.hex_de != hex_atual {
            self.hex_de = hex_atual.clone();
            self.texto_hex = hex_atual.clone();
        }
        let titulo = |ui: &mut egui::Ui, t: &str| ui.label(RichText::new(t).font(mono(10.0)).color(tema::ROTULO));
        ui.add_space(4.0);
        egui::Frame::new().fill(tema::SUPERFICIE_2).corner_radius(6.0).inner_margin(10.0).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 8.0;
            if let Some(novo) = seletor_cor(ui, rgb, &mut self.matiz) {
                self.comecar_grupo(nome);
                self.executar(comando, json!({"color": texto_hex(novo)}));
            }
            egui::Grid::new(("editor_cor", nome)).num_columns(2).spacing([12.0, 8.0]).show(ui, |ui| {
                let l = titulo(ui, "HEX");
                let t = ui.add(egui::TextEdit::singleline(&mut self.texto_hex).desired_width(90.0).font(mono(12.0))).labelled_by(l.id);
                if t.gained_focus() {
                    // clicou no campo: o código inteiro fica escolhido, para digitar por cima
                    if let Some(mut estado) = egui::TextEdit::load_state(ui.ctx(), t.id) {
                        let fim = egui::text::CCursor::new(self.texto_hex.chars().count());
                        estado.cursor.set_char_range(Some(egui::text::CCursorRange::two(egui::text::CCursor::new(0), fim)));
                        estado.store(ui.ctx(), t.id);
                    }
                }
                if t.lost_focus() {
                    match ler_hex(&self.texto_hex) {
                        Some(novo) if novo != rgb => {
                            self.executar(comando, json!({"color": texto_hex(novo)}));
                        }
                        _ => self.texto_hex = hex_atual.clone(),
                    }
                }
                ui.end_row();

                titulo(ui, "RGB");
                ui.horizontal(|ui| {
                    let mut v = rgb;
                    for (i, letra) in ["R", "G", "B"].into_iter().enumerate() {
                        ui.add(egui::DragValue::new(&mut v[i]).range(0..=255).prefix(format!("{letra} ")));
                    }
                    if v != rgb {
                        self.comecar_grupo(nome);
                        self.executar(comando, json!({"color": texto_hex(v)}));
                    }
                });
                ui.end_row();

                titulo(ui, "CMYK");
                let tinta = cmyk.map_or([0.0; 4], |c| c.0);
                ui.horizontal_wrapped(|ui| {
                    let mut v = tinta;
                    for (i, letra) in ["C", "M", "Y", "K"].into_iter().enumerate() {
                        ui.add(egui::DragValue::new(&mut v[i]).range(0.0..=100.0).speed(0.5).max_decimals(1).prefix(format!("{letra} ")).suffix("%"));
                    }
                    if v.iter().zip(tinta).any(|(a, b)| (a - b).abs() > 1e-9) {
                        self.comecar_grupo(nome);
                        self.executar(comando, json!({"color": {"c": v[0], "m": v[1], "y": v[2], "k": v[3]}}));
                    }
                });
                ui.end_row();
            });
            let nota = if cmyk.is_some_and(|c| c.1) { "Cor em CMYK (tintas de gráfica)" } else { "Cor em RGB (tela)" };
            ui.label(RichText::new(nota).small().color(tema::TEXTO_FRACO));
        });
        ui.add_space(4.0);
    }

    /// As amostras do documento: clique pinta o preenchimento, Shift+clique o contorno, botão
    /// direito apaga; "+" guarda a cor do preenchimento.
    fn secao_amostras(&mut self, ui: &mut egui::Ui, atual: Option<String>) {
        let amostras = self.doc.estado().amostras.clone();
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(3.0, 3.0);
            for a in &amostras {
                let (r, resp) = ui.allocate_exact_size(vec2(17.0, 17.0), Sense::click());
                match a.cor.as_deref().and_then(hex) {
                    Some([cr, cg, cb]) => {
                        ui.painter().rect_filled(r, 3.0, Color32::from_rgb(cr, cg, cb));
                    }
                    None => {
                        let g = Gradiente { radial: false, angulo: 0.0, paradas: vec![(0.0, "#ffffff".into()), (1.0, "#000000".into())] };
                        faixa_gradiente(ui.painter(), r, &g);
                    }
                }
                let marcada = a.cor.is_some() && a.cor == atual;
                ui.painter().rect_stroke(r, 3.0, Stroke::new(if marcada { 1.5 } else { 1.0 }, if marcada { tema::DESTAQUE } else { tema::BORDA }), egui::StrokeKind::Inside);
                let resp = nomear(resp, &a.nome).on_hover_text(format!("{}{}", a.nome, a.cor.as_deref().map(|c| format!(" · {}", c.to_uppercase())).unwrap_or_default()));
                if resp.clicked() {
                    let comando = if ui.input(|i| i.modifiers.shift) { "paint.setStroke" } else { "paint.setFill" };
                    self.executar(comando, json!({"swatch": a.nome}));
                }
                if resp.secondary_clicked() {
                    self.executar("swatch.delete", json!({"name": a.nome}));
                }
            }
            if let Some(c) = &atual
                && nomear(ui.small_button("+"), "Nova amostra").on_hover_text("Guardar a cor do preenchimento como amostra").clicked()
            {
                self.executar("swatch.new", json!({"color": c}));
            }
        });
    }

    /// Pontas, cantos, posição do contorno e tracejado. Uma linha por opção, quebrando quando o
    /// painel é estreito: nada aqui pode alargar o painel (BUG-0006).
    fn opcoes_contorno(&mut self, ui: &mut egui::Ui, o: &Value) {
        let mut mudanca: Option<Value> = None;
        for (rotulo_, chave, opcoes) in [
            ("Pontas", "cap", [("butt", "Retas"), ("round", "Redondas"), ("square", "Quadradas")]),
            ("Cantos", "join", [("miter", "Vivos"), ("round", "Redondos"), ("bevel", "Chanfrados")]),
            ("Posição", "align", [("center", "Centro"), ("inside", "Dentro"), ("outside", "Fora")]),
        ] {
            ui.horizontal_wrapped(|ui| {
                ui.add_sized(vec2(58.0, 18.0), egui::Label::new(RichText::new(rotulo_).color(tema::TEXTO_FRACO)));
                for (valor, nome) in opcoes {
                    if ui.selectable_label(o[chave].as_str() == Some(valor), nome).clicked() {
                        mudanca = Some(json!({chave: valor}));
                    }
                }
            });
        }
        ui.horizontal_wrapped(|ui| {
            ui.add_sized(vec2(58.0, 18.0), egui::Label::new(RichText::new("Tracejado").color(tema::TEXTO_FRACO)));
            let traco = o["dash"].as_array().map(|d| d.iter().filter_map(Value::as_f64).collect::<Vec<_>>());
            let mut liga = traco.is_some();
            if ui.checkbox(&mut liga, "").changed() {
                mudanca = Some(json!({"dash": if liga { json!([12.0, 6.0]) } else { Value::Null }}));
            }
            if let Some(d) = traco {
                let (mut t, mut e) = (d.first().copied().unwrap_or(12.0), d.get(1).copied().unwrap_or(6.0));
                let a = ui.add(egui::DragValue::new(&mut t).range(0.0..=1000.0).max_decimals(1)).on_hover_text("Traço");
                let b = ui.add(egui::DragValue::new(&mut e).range(0.0..=1000.0).max_decimals(1)).on_hover_text("Espaço");
                if a.changed() || b.changed() {
                    self.comecar_grupo("Tracejado");
                    mudanca = Some(json!({"dash": [t, e]}));
                }
            }
        });
        if let Some(m) = mudanca {
            self.executar("stroke.set", m);
        }
    }

    fn secao_texto(&mut self, ui: &mut egui::Ui, t: &EstiloTexto) {
        secao(ui, "Texto");
        let fontes = self.fontes.get_or_insert_with(|| self.doc.fontes()).clone();
        let mut escolhida = None;
        egui::ComboBox::from_id_salt("fonte").width(ui.available_width() - 4.0).selected_text(&t.fonte).show_ui(ui, |ui| {
            ui.add(egui::TextEdit::singleline(&mut self.busca_fonte).hint_text("Buscar fonte"));
            let busca = self.busca_fonte.to_lowercase();
            egui::ScrollArea::vertical().max_height(280.0).show(ui, |ui| {
                for f in fontes.iter().filter(|f| busca.is_empty() || f.to_lowercase().contains(&busca)) {
                    if ui.selectable_label(*f == t.fonte, f).clicked() {
                        escolhida = Some(f.clone());
                    }
                }
            });
        });
        if let Some(f) = escolhida {
            self.executar("text.setStyle", json!({"font": f}));
        }
        ui.horizontal(|ui| {
            let mut estilo = None;
            egui::ComboBox::from_id_salt("estilo").width(110.0).selected_text(&t.estilo).show_ui(ui, |ui| {
                for e in ["Regular", "Light", "Medium", "SemiBold", "Bold", "Black", "Italic", "Bold Italic"] {
                    if ui.selectable_label(e == t.estilo, e).clicked() {
                        estilo = Some(e);
                    }
                }
            });
            if let Some(e) = estilo {
                self.executar("text.setStyle", json!({"style": e}));
            }
            let mut tamanho = t.tamanho;
            if ui.add(egui::DragValue::new(&mut tamanho).speed(0.5).range(1.0..=2000.0).max_decimals(1).suffix(" px")).on_hover_text("Tamanho").changed() && (tamanho - t.tamanho).abs() > 1e-9 {
                self.comecar_grupo("Tamanho do texto");
                self.executar("text.setStyle", json!({"size": tamanho}));
            }
        });
        ui.horizontal(|ui| {
            ui.label(RichText::new("Espaçamento").color(tema::TEXTO_FRACO));
            let mut e = t.espacamento;
            if ui.add(egui::DragValue::new(&mut e).speed(1.0).range(-1000.0..=10000.0).max_decimals(0)).changed() && (e - t.espacamento).abs() > 1e-9 {
                self.comecar_grupo("Espaçamento");
                self.executar("text.setStyle", json!({"tracking": e}));
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                for (jeito, dica) in [("right", "À direita"), ("center", "Centralizado"), ("left", "À esquerda")] {
                    let (r, resp) = ui.allocate_exact_size(vec2(24.0, 20.0), Sense::click());
                    if resp.hovered() {
                        ui.painter().rect_filled(r, 4.0, tema::SELECIONADO);
                    }
                    icone_texto(ui.painter(), r.shrink2(vec2(5.0, 4.0)), jeito, tema::TEXTO_FRACO);
                    if nomear(resp, dica).on_hover_text(dica).clicked() {
                        self.executar("text.setStyle", json!({"justify": jeito}));
                    }
                }
            });
        });
        ui.add_space(12.0);
    }

    fn secao_gradiente(&mut self, ui: &mut egui::Ui, g: &Gradiente) {
        ui.indent("gradiente", |ui| {
            ui.horizontal(|ui| {
                for (radial, nome) in [(false, "Linear"), (true, "Radial")] {
                    if ui.selectable_label(g.radial == radial, nome).clicked() && g.radial != radial {
                        let novo = Gradiente { radial, ..g.clone() };
                        self.executar("paint.setFill", json!({"gradient": novo.params()}));
                    }
                }
                if !g.radial {
                    let mut a = g.angulo;
                    if ui.add(egui::DragValue::new(&mut a).speed(1.0).range(-180.0..=180.0).max_decimals(0).suffix("°")).on_hover_text("Ângulo").changed() && (a - g.angulo).abs() > 1e-9 {
                        self.comecar_grupo("Ângulo do gradiente");
                        let novo = Gradiente { angulo: a, ..g.clone() };
                        self.executar("paint.setFill", json!({"gradient": novo.params()}));
                    }
                }
            });
            ui.horizontal_wrapped(|ui| {
                let mut novo = g.clone();
                let mut mudou = false;
                let mut tirar = None;
                for (i, (_, cor)) in novo.paradas.iter_mut().enumerate() {
                    let mut rgb = hex(cor).unwrap_or([0, 0, 0]);
                    let r = ui.color_edit_button_srgb(&mut rgb);
                    if r.changed() {
                        *cor = format!("#{:02x}{:02x}{:02x}", rgb[0], rgb[1], rgb[2]);
                        mudou = true;
                    }
                    if r.secondary_clicked() {
                        tirar = Some(i);
                    }
                }
                if let Some(i) = tirar.filter(|_| novo.paradas.len() > 2) {
                    novo.paradas.remove(i);
                    self.executar("paint.setFill", json!({"gradient": novo.params()}));
                } else if mudou {
                    self.comecar_grupo("Cores do gradiente");
                    self.executar("paint.setFill", json!({"gradient": novo.params()}));
                }
                if ui.small_button("+").on_hover_text("Mais uma cor (botão direito numa cor tira ela)").clicked() {
                    let mut novo = g.clone();
                    let ultima = novo.paradas.last().map(|p| p.1.clone()).unwrap_or("#000000".into());
                    let n = novo.paradas.len() as f32;
                    for (i, p) in novo.paradas.iter_mut().enumerate() {
                        p.0 = i as f32 / n;
                    }
                    novo.paradas.push((1.0, ultima));
                    self.executar("paint.setFill", json!({"gradient": novo.params()}));
                }
            });
        });
    }

    /// Alinha a seleção; um objeto sozinho alinha na prancheta.
    pub fn alinhar(&mut self, horizontal: Option<&str>, vertical: Option<&str>) {
        let alvo = if self.doc.selecao().ids.len() > 1 { "selection" } else { "artboard" };
        let mut p = json!({"to": alvo});
        if let Some(h) = horizontal {
            p["horizontal"] = json!(h);
        }
        if let Some(v) = vertical {
            p["vertical"] = json!(v);
        }
        self.executar("object.align", p);
    }

    fn secao_alinhar(&mut self, ui: &mut egui::Ui, n: usize) {
        secao(ui, if n > 1 { "Alinhar" } else { "Alinhar na prancheta" });
        ui.horizontal(|ui| {
            for op in ALINHAR {
                let (r, resp) = ui.allocate_exact_size(vec2(28.0, 24.0), Sense::click());
                if resp.hovered() {
                    ui.painter().rect_filled(r, 5.0, tema::SELECIONADO);
                }
                icone_alinhar(ui.painter(), r.shrink(5.0), op.0, tema::TEXTO_FRACO);
                if nomear(resp, op.1).on_hover_text(op.1).clicked() {
                    match op.0 {
                        "esq" => self.alinhar(Some("left"), None),
                        "centroH" => self.alinhar(Some("center"), None),
                        "dir" => self.alinhar(Some("right"), None),
                        "topo" => self.alinhar(None, Some("top")),
                        "meioV" => self.alinhar(None, Some("center")),
                        _ => self.alinhar(None, Some("bottom")),
                    }
                }
            }
        });
        if n >= 3 {
            ui.horizontal(|ui| {
                for (op, dica, params) in [("distH", "Distribuir na horizontal", json!({"horizontal": "center"})), ("distV", "Distribuir na vertical", json!({"vertical": "center"}))] {
                    let (r, resp) = ui.allocate_exact_size(vec2(28.0, 24.0), Sense::click());
                    if resp.hovered() {
                        ui.painter().rect_filled(r, 5.0, tema::SELECIONADO);
                    }
                    icone_alinhar(ui.painter(), r.shrink(5.0), op, tema::TEXTO_FRACO);
                    if nomear(resp, dica).on_hover_text(dica).clicked() {
                        self.executar("object.distribute", params);
                    }
                }
            });
        }
    }

    fn secao_pathfinder(&mut self, ui: &mut egui::Ui) {
        secao(ui, "Combinar formas");
        egui::Grid::new("pathfinder").num_columns(2).spacing(vec2(6.0, 6.0)).show(ui, |ui| {
            for (i, (nome, comando, dica)) in PATHFINDER.iter().enumerate() {
                if ui.add_sized(vec2(118.0, 22.0), egui::Button::new(*nome)).on_hover_text(*dica).clicked() {
                    self.executar(comando, json!({}));
                }
                if i % 2 == 1 {
                    ui.end_row();
                }
            }
        });
    }

    fn barra_status(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_centered(|ui| {
            ui.add_space(8.0);
            let zoom = self.vista.map(|v| v.zoom * 100.0).unwrap_or(100.0);
            ui.label(RichText::new(format!("{zoom:.0}%")).font(mono(10.5)).color(tema::ROTULO));
            ui.label(RichText::new("·").color(tema::ROTULO));
            ui.label(RichText::new(ferramenta(self.ferramenta).nome.to_uppercase()).font(mono(10.5)).color(tema::ROTULO));
            ui.add_space(12.0);
            ui.label(RichText::new(&self.status).small().color(tema::TEXTO_FRACO));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add_space(8.0);
                ui.label(RichText::new("Q: roda de ferramentas").small().color(tema::ROTULO));
            });
        });
    }

    // ---------- visor ----------

    fn visor(&mut self, ui: &mut egui::Ui) {
        let total = ui.available_rect_before_wrap();
        let area = if self.reguas { Rect::from_min_max(total.min + vec2(REGUA, REGUA), total.max) } else { total };
        let resp = ui.interact(area, ui.id().with("visor"), Sense::click_and_drag());
        ui.allocate_rect(total, Sense::hover());
        self.area_visor = area;
        let ctx = ui.ctx().clone();
        if self.reguas {
            self.reguas(ui, total, area);
        }
        let ativa = self.prancheta_ativa();
        let vista = *self.vista.get_or_insert_with(|| Vista::ajustar(area, ativa));
        let (m, ponteiro, espaco, meio, rolagem, zoom_pinça) = ctx.input(|i| {
            (i.modifiers, i.pointer.hover_pos(), i.key_down(Key::Space), i.pointer.middle_down(), i.smooth_scroll_delta, i.zoom_delta())
        });
        let mods = Mods { shift: m.shift, alt: m.alt, cmd: m.command, ctrl: m.ctrl, space: espaco };
        if let Some(p) = ponteiro.filter(|p| area.contains(*p)) {
            self.ultimo_ponteiro = Some(p);
        }

        // zoom (Ctrl + roda ou pinça) e rolagem
        if resp.hovered() {
            let mut v = vista;
            if zoom_pinça != 1.0 {
                v.zoom_em(area, ponteiro.unwrap_or(area.center()), zoom_pinça as f64);
            } else if rolagem != Vec2::ZERO {
                v.arrastar(rolagem);
            }
            self.vista = Some(v);
        }

        // mão: ferramenta Mão, Espaço segurado ou botão do meio
        let mao = self.ferramenta == MAO || espaco || meio;
        if mao {
            if resp.dragged() {
                if let Some(v) = &mut self.vista {
                    v.arrastar(resp.drag_delta());
                }
                ctx.set_cursor_icon(egui::CursorIcon::Grabbing);
            } else if resp.hovered() {
                ctx.set_cursor_icon(egui::CursorIcon::Grab);
            }
        } else if self.roda.is_none() {
            let vista = self.vista.unwrap_or(vista);
            let em_doc = |p: Pos2| vista.doc(area, p);
            if resp.drag_started_by(egui::PointerButton::Primary) {
                let origem = ctx.input(|i| i.pointer.press_origin()).unwrap_or(area.center());
                self.ponteiro(PointerKind::Down, em_doc(origem), mods);
                self.apertado_no_visor = true;
            }
            if resp.dragged_by(egui::PointerButton::Primary)
                && let Some(p) = ponteiro
            {
                self.ultimo_arraste = Some(em_doc(p));
                self.ponteiro(PointerKind::Drag, em_doc(p), mods);
            }
            if self.apertado_no_visor && resp.drag_stopped() {
                self.apertado_no_visor = false;
                // Solto fora da janela (sem posição do mouse): termina no último ponto arrastado.
                let fim = ponteiro.map(em_doc).or(self.ultimo_arraste.take()).unwrap_or_else(|| em_doc(area.center()));
                self.ponteiro(PointerKind::Up, fim, mods);
            } else if resp.clicked_by(egui::PointerButton::Primary)
                && let Some(p) = ctx.input(|i| i.pointer.interact_pos())
            {
                ui.memory_mut(|m| m.surrender_focus(resp.id));
                ctx.memory_mut(|m| m.stop_text_input());
                self.ponteiro(PointerKind::Down, em_doc(p), mods);
                self.ponteiro(PointerKind::Up, em_doc(p), mods);
                if resp.double_clicked() {
                    // dois cliques numa cópia de símbolo com a Seleção: edita o símbolo
                    let sel = self.doc.selecao();
                    if self.ferramenta == "selection" && sel.ids.len() == 1 && sel.tipo == "Symbol" {
                        self.editar_simbolo();
                    } else {
                        self.ponteiro(PointerKind::DoubleClick, em_doc(p), mods);
                    }
                }
            } else if resp.hovered() && !resp.dragged() && ctx.input(|i| i.pointer.delta() != Vec2::ZERO) && let Some(p) = ponteiro {
                self.ponteiro(PointerKind::Move, em_doc(p), mods);
            }
            if resp.hovered()
                && let Some(p) = ponteiro
            {
                let info = self.info_vista();
                let c = self.doc.sessao.cursor(em_doc(p), mods, info);
                ctx.set_cursor_icon(visor::ponteiro(c));
            }
        }

        // desenho: o quadro pronto mais novo e as guias por cima
        let vista = self.vista.unwrap_or(vista);
        let ppp = ctx.pixels_per_point();
        self.desenhista.receber(&ctx);
        self.desenhista.pedir(self.doc.doc(), self.doc.revisao(), area, vista, ppp);
        let p = ui.painter_at(area);
        p.rect_filled(area, 0.0, self.preferencias.fundo);
        // sombra e contorno das pranchetas, para elas aparecerem em qualquer fundo
        let bordas: Vec<Rect> = self
            .doc
            .pranchetas()
            .iter()
            .map(|(_, [x, y, l, a])| Rect::from_min_max(vista.tela(area, Point::new(*x, *y)), vista.tela(area, Point::new(x + l, y + a))))
            .collect();
        for r in &bordas {
            p.add(egui::epaint::Shadow { offset: [0, 2], blur: 10, spread: 0, color: Color32::from_black_alpha(45) }.as_shape(*r, 0.0));
        }
        self.desenhista.desenhar(&p, area, vista);
        let contorno = if self.preferencias.fundo_claro() { Color32::from_gray(150) } else { Color32::from_gray(70) };
        for r in &bordas {
            p.rect_stroke(*r, 0.0, Stroke::new(1.0, contorno), egui::StrokeKind::Outside);
        }
        // sangria: linha vermelha em volta de cada prancheta (como no Illustrator)
        let [cima, baixo, esq, dir] = self.doc.estado().sangria;
        if cima.max(baixo).max(esq).max(dir) > 0.0 {
            let z = vista.zoom as f32;
            for r in &bordas {
                let fora = Rect::from_min_max(r.min - vec2(esq as f32, cima as f32) * z, r.max + vec2(dir as f32, baixo as f32) * z);
                p.rect_stroke(fora, 0.0, Stroke::new(1.0, Color32::from_rgb(0xE5, 0x3E, 0x3E)), egui::StrokeKind::Middle);
            }
        }
        let info = self.info_vista();
        let guias = self.doc.sessao.overlays(info);
        // com a ferramenta Prancheta o motor já escreve o nome das pranchetas
        let nomes = if self.ferramenta == "artboard" { vec![] } else { self.doc.pranchetas() };
        for (i, (nome, [x, y, _, _])) in nomes.iter().enumerate() {
            // acima da sangria, quando tem
            let canto = vista.tela(area, Point::new(*x, *y - self.doc.estado().sangria[0]));
            let cor = match (self.preferencias.fundo_claro(), i == self.prancheta) {
                (true, true) => Color32::from_gray(40),
                (true, false) => Color32::from_gray(110),
                (false, true) => tema::TEXTO_FRACO,
                (false, false) => tema::ROTULO,
            };
            p.text(canto - vec2(0.0, 4.0), egui::Align2::LEFT_BOTTOM, format!("{:02} · {nome}", i + 1), mono(9.5), cor);
        }
        visor::desenhar_guias_do_documento(&p, area, vista, &self.doc.sessao, self.preferencias.fundo_claro());
        visor::desenhar_selecao(&p, area, vista, &self.doc.sessao);
        visor::desenhar_guias(&p, area, vista, &guias);
        // editando um símbolo: faixa com o nome e Concluir
        if let Some((nome, _)) = self.editando_simbolo.clone() {
            let faixa = Rect::from_center_size(Pos2::new(area.center().x, area.top() + 28.0), vec2(330.0, 30.0));
            ui.scope_builder(egui::UiBuilder::new().max_rect(faixa), |ui| {
                egui::Frame::new().fill(tema::DESTAQUE).corner_radius(255).inner_margin(vec2(12.0, 4.0)).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(format!("Editando “{nome}”")).color(tema::FUNDO).font(tema::forte(12.5)));
                        let b = egui::Button::new(RichText::new("Concluir").color(tema::DESTAQUE)).fill(tema::FUNDO).corner_radius(255);
                        if ui.add(b).on_hover_text("Atualiza todas as cópias (Esc)").clicked() {
                            self.concluir_simbolo();
                        }
                    });
                });
            });
        }
        // abas por cima do visor, como "Vídeo completo | Só motion" no OZ Vídeo
        let canto = Rect::from_min_size(area.min + vec2(14.0, 12.0), vec2(300.0, 32.0));
        ui.scope_builder(egui::UiBuilder::new().max_rect(canto), |ui| self.abas(ui));
    }

    /// Réguas em cima e à esquerda do visor, contadas a partir do canto da prancheta. Arrastar de
    /// uma régua para o desenho cria uma guia (de cima: horizontal; da esquerda: vertical).
    fn reguas(&mut self, ui: &mut egui::Ui, total: Rect, area: Rect) {
        let Some(vista) = self.vista.or_else(|| Some(Vista::ajustar(area, self.prancheta_ativa()))) else { return };
        let topo = Rect::from_min_max(Pos2::new(area.left(), total.top()), Pos2::new(total.right(), area.top()));
        let esquerda = Rect::from_min_max(Pos2::new(total.left(), area.top()), Pos2::new(area.left(), total.bottom()));
        let p = ui.painter_at(total);
        p.rect_filled(Rect::from_min_max(total.min, Pos2::new(total.right(), area.top())), 0.0, tema::FUNDO);
        p.rect_filled(esquerda, 0.0, tema::FUNDO);
        p.line_segment([topo.left_bottom(), topo.right_bottom()], Stroke::new(1.0, tema::DIVISOR));
        p.line_segment([esquerda.right_top(), esquerda.right_bottom()], Stroke::new(1.0, tema::DIVISOR));
        let [ox, oy, _, _] = self.prancheta_ativa();
        let passo = passo_regua(vista.zoom);
        let traco = Stroke::new(1.0, tema::BORDA_FORTE);
        // de cima
        let (d0, d1) = (vista.doc(area, topo.left_top()).x - ox, vista.doc(area, topo.right_top()).x - ox);
        let mut v = (d0 / passo).floor() * passo;
        while v <= d1 {
            let x = vista.tela(area, Point::new(v + ox, 0.0)).x;
            p.line_segment([Pos2::new(x, topo.bottom() - 7.0), Pos2::new(x, topo.bottom())], traco);
            for k in 1..5 {
                let xm = vista.tela(area, Point::new(v + ox + passo * k as f64 / 5.0, 0.0)).x;
                p.line_segment([Pos2::new(xm, topo.bottom() - 3.0), Pos2::new(xm, topo.bottom())], traco);
            }
            p.text(Pos2::new(x + 3.0, topo.top() + 2.0), egui::Align2::LEFT_TOP, numero_regua(v), mono(8.5), tema::ROTULO);
            v += passo;
        }
        // da esquerda
        let (d0, d1) = (vista.doc(area, esquerda.left_top()).y - oy, vista.doc(area, esquerda.left_bottom()).y - oy);
        let mut v = (d0 / passo).floor() * passo;
        while v <= d1 {
            let y = vista.tela(area, Point::new(0.0, v + oy)).y;
            p.line_segment([Pos2::new(esquerda.right() - 7.0, y), Pos2::new(esquerda.right(), y)], traco);
            for k in 1..5 {
                let ym = vista.tela(area, Point::new(0.0, v + oy + passo * k as f64 / 5.0)).y;
                p.line_segment([Pos2::new(esquerda.right() - 3.0, ym), Pos2::new(esquerda.right(), ym)], traco);
            }
            let rotulo = numero_regua(v);
            for (i, c) in rotulo.chars().enumerate() {
                p.text(Pos2::new(esquerda.left() + 5.0, y + 2.0 + i as f32 * 9.0), egui::Align2::CENTER_TOP, c, mono(8.5), tema::ROTULO);
            }
            v += passo;
        }
        // onde está o mouse
        if let Some(m) = ui.input(|i| i.pointer.hover_pos()).filter(|m| area.contains(*m)) {
            p.line_segment([Pos2::new(m.x, topo.top()), Pos2::new(m.x, topo.bottom())], Stroke::new(1.0, tema::TEXTO_FRACO));
            p.line_segment([Pos2::new(esquerda.left(), m.y), Pos2::new(esquerda.right(), m.y)], Stroke::new(1.0, tema::TEXTO_FRACO));
        }
        // arrastar uma guia para fora da régua
        for (faixa, vertical, nome) in [(topo, false, "régua de cima"), (esquerda, true, "régua da esquerda")] {
            let r = ui.interact(faixa, ui.id().with(nome), Sense::drag());
            if r.hovered() {
                ui.ctx().set_cursor_icon(if vertical { egui::CursorIcon::ResizeHorizontal } else { egui::CursorIcon::ResizeVertical });
            }
            let Some(m) = ui.input(|i| i.pointer.interact_pos()) else { continue };
            let em_doc = vista.doc(area, m);
            let info = self.info_vista();
            let tipo = if r.drag_stopped() {
                Some(PointerKind::Up)
            } else if r.dragged() {
                Some(PointerKind::Drag)
            } else {
                None
            };
            if let Some(tipo) = tipo {
                let ev = PointerEvent::new(tipo, em_doc.x, em_doc.y);
                if let Err(e) = self.doc.sessao.ruler_guide(vertical, &ev, area.contains(m), info) {
                    self.status = e.to_string();
                }
                self.doc.atualizar_estado();
            }
        }
    }

    fn desenhar_roda(&mut self, ctx: &egui::Context) {
        let Some(centro) = self.roda else { return };
        let (ponteiro, solta) = ctx.input(|i| (i.pointer.hover_pos(), i.key_released(Key::Q) || !i.key_down(Key::Q)));
        let escolha = ponteiro.and_then(|p| roda::posicao([centro.x, centro.y], [p.x, p.y]));
        let p = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("roda")));
        p.circle_filled(centro, 96.0, Color32::from_rgba_unmultiplied(12, 12, 12, 235));
        p.circle_stroke(centro, 96.0, Stroke::new(1.0, tema::BORDA_FORTE));
        for (i, id) in RODA.iter().enumerate() {
            let [x, y] = roda::ponto_da_posicao([centro.x, centro.y], i, 64.0);
            let r = Rect::from_center_size(Pos2::new(x, y), vec2(34.0, 34.0));
            let ativa = escolha == Some(i);
            if ativa {
                p.rect_filled(r, 10.0, tema::DESTAQUE);
            }
            icones::ferramenta(&p, r.shrink(9.0), ferramenta(id).icone, if ativa { tema::FUNDO } else { tema::TEXTO });
        }
        let nome = escolha.map(|i| ferramenta(RODA[i]).nome).unwrap_or("Ferramentas");
        p.text(centro, egui::Align2::CENTER_CENTER, nome.to_uppercase(), mono(9.5), tema::TEXTO_FRACO);
        if solta {
            self.roda = None;
            if let Some(i) = escolha {
                self.escolher_ferramenta(RODA[i]);
            }
        }
    }

    fn janelas(&mut self, ctx: &egui::Context) {
        let Some(janela) = self.janela.clone() else { return };
        let mut fechar = false;
        let titulo = match &janela {
            Janela::Novo(_) => "Novo documento",
            Janela::SalvarMudancas(_) => "Salvar as mudanças?",
            Janela::Exportar { .. } => "Exportar",
            Janela::Forma { tipo, .. } => match tipo.as_str() {
                "rectangle" => "Retângulo",
                "ellipse" => "Elipse",
                "star" => "Estrela",
                _ => "Linha",
            },
            Janela::Erro(_) => "Algo deu errado",
        };
        let moldura = egui::Frame::window(&ctx.global_style()).inner_margin(egui::Margin::same(20));
        egui::Window::new(titulo).frame(moldura).collapsible(false).resizable(false).anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO).show(ctx, |ui| match janela.clone() {
            Janela::Novo(mut n) => {
                ui.spacing_mut().item_spacing = vec2(10.0, 10.0);
                ui.set_width(520.0);
                let cartao = |ui: &mut egui::Ui, n: &mut NovoDialogo, i: usize| {
                    let (nome, l, a, grafica) = FORMATOS[i];
                    let medida = if grafica { format!("{l} × {a} mm") } else { format!("{l:.0} × {a:.0} px") };
                    let texto = RichText::new(format!("{nome}\n{medida}"));
                    let escolhido = n.formato == Some(i);
                    let borda = if escolhido { Stroke::new(1.5, tema::DESTAQUE) } else { Stroke::new(1.0, tema::BORDA) };
                    if ui.add_sized(vec2(160.0, 48.0), egui::Button::new(texto).selected(escolhido).stroke(borda).corner_radius(10)).clicked() {
                        *n = NovoDialogo::do_formato(i);
                    }
                };
                rotulo(ui, "Para tela");
                ui.horizontal_wrapped(|ui| (0..4).for_each(|i| cartao(ui, &mut n, i)));
                ui.add_space(6.0);
                rotulo(ui, "Para gráfica");
                ui.horizontal_wrapped(|ui| (4..FORMATOS.len()).for_each(|i| cartao(ui, &mut n, i)));
                ui.add_space(14.0);

                let unidade = if n.mm { " mm" } else { " px" };
                let antes = n.clone();
                egui::Grid::new("novo_medidas").num_columns(2).spacing(vec2(16.0, 12.0)).show(ui, |ui| {
                    rotulo(ui, "Tamanho");
                    ui.horizontal(|ui| {
                        ui.add(egui::DragValue::new(&mut n.largura).range(1.0..=20000.0).max_decimals(1).prefix("L ").suffix(unidade));
                        ui.add(egui::DragValue::new(&mut n.altura).range(1.0..=20000.0).max_decimals(1).prefix("A ").suffix(unidade));
                        ui.add_space(8.0);
                        let mut mm = n.mm;
                        ui.selectable_value(&mut mm, false, "px");
                        ui.selectable_value(&mut mm, true, "mm");
                        n.trocar_unidade(mm);
                    });
                    ui.end_row();
                    rotulo(ui, "Cor");
                    ui.horizontal(|ui| {
                        ui.selectable_value(&mut n.cmyk, false, "RGB · tela").on_hover_text("Para telas: redes, vídeo, site");
                        ui.selectable_value(&mut n.cmyk, true, "CMYK · gráfica").on_hover_text("Para imprimir: as cores ficam em tintas");
                    });
                    ui.end_row();
                    rotulo(ui, "Sangria");
                    let maximo = if n.mm { 25.4 } else { 72.0 };
                    ui.add(egui::DragValue::new(&mut n.sangria).range(0.0..=maximo).max_decimals(1).suffix(unidade))
                        .on_hover_text("Quanto o desenho passa da borda para a gráfica cortar sem filete branco (3 mm é o comum). Aparece como uma linha vermelha.");
                    ui.end_row();
                    rotulo(ui, "Margens");
                    ui.add(egui::DragValue::new(&mut n.margem).range(0.0..=10000.0).max_decimals(1).suffix(unidade))
                        .on_hover_text("Área de segurança: guias dentro da prancheta para textos e logos não ficarem perto do corte.");
                    ui.end_row();
                });
                if (n.largura, n.altura) != (antes.largura, antes.altura) && n.mm == antes.mm {
                    n.formato = None;
                }
                ui.add_space(16.0);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let criar = egui::Button::new(RichText::new("Criar").color(tema::FUNDO).strong()).fill(tema::DESTAQUE).min_size(vec2(96.0, 30.0));
                    if ui.add(criar).clicked() {
                        self.novo_documento_com(n.config());
                        fechar = true;
                    }
                    if ui.add(egui::Button::new("Cancelar").min_size(vec2(96.0, 30.0))).clicked() {
                        fechar = true;
                    }
                });
                if !fechar {
                    self.janela = Some(Janela::Novo(n));
                }
            }
            Janela::SalvarMudancas(depois) => {
                ui.label(format!("“{}” tem mudanças que não foram salvas.", self.doc.nome()));
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.button("Salvar").clicked() {
                        fechar = true;
                        self.janela = None;
                        if self.salvar() {
                            self.fazer(depois.clone());
                        }
                    }
                    if ui.button("Não salvar").clicked() {
                        fechar = true;
                        self.janela = None;
                        self.fazer(depois.clone());
                    }
                    if ui.button("Cancelar").clicked() {
                        fechar = true;
                    }
                });
            }
            Janela::Forma { tipo, x, y, centro, mut a, mut b, mut pontas } => {
                let (rotulo_a, rotulo_b, sufixo_b) = match tipo.as_str() {
                    "star" => ("Raio de fora", "Raio de dentro", " px"),
                    "lineSegment" => ("Comprimento", "Ângulo", "°"),
                    _ => ("Largura", "Altura", " px"),
                };
                egui::Grid::new("medidas").num_columns(2).spacing(vec2(10.0, 8.0)).show(ui, |ui| {
                    ui.label(rotulo_a);
                    ui.add(egui::DragValue::new(&mut a).range(0.1..=100000.0).max_decimals(2).suffix(" px"));
                    ui.end_row();
                    ui.label(rotulo_b);
                    let faixa = if tipo == "lineSegment" { -360.0..=360.0 } else { 0.1..=100000.0 };
                    ui.add(egui::DragValue::new(&mut b).range(faixa).max_decimals(2).suffix(sufixo_b));
                    ui.end_row();
                    if tipo == "star" {
                        ui.label("Pontas");
                        ui.add(egui::DragValue::new(&mut pontas).range(3..=100));
                        ui.end_row();
                    }
                });
                ui.add_space(8.0);
                let enter = ui.input(|i| i.key_pressed(Key::Enter));
                ui.horizontal(|ui| {
                    if ui.button("OK").clicked() || enter {
                        fechar = true;
                        self.criar_forma(&tipo, x, y, centro, a, b, pontas);
                    }
                    if ui.button("Cancelar").clicked() || ui.input(|i| i.key_pressed(Key::Escape)) {
                        fechar = true;
                    }
                });
                if !fechar {
                    self.janela = Some(Janela::Forma { tipo: tipo.clone(), x, y, centro, a, b, pontas });
                }
            }
            Janela::Exportar { mut formato, mut alcance, mut escala, mut fundo_branco } => {
                ui.spacing_mut().item_spacing = vec2(10.0, 10.0);
                ui.set_width(460.0);
                rotulo(ui, "Formato");
                ui.horizontal_wrapped(|ui| {
                    let formatos = [
                        ("png", "PNG", "imagem"),
                        ("jpg", "JPG", "foto"),
                        ("svg", "SVG", "site"),
                        ("pdf", "PDF", "impressão"),
                        ("eps", "EPS", "vetor"),
                        ("ai", "Illustrator", ".ai"),
                        ("webp", "WebP", "site, leve"),
                        ("tiff", "TIFF", "gráfica"),
                    ];
                    for (f, nome, uso) in formatos {
                        let escolhido = formato == f;
                        let borda = if escolhido { Stroke::new(1.5, tema::DESTAQUE) } else { Stroke::new(1.0, tema::BORDA) };
                        let mut texto = egui::text::LayoutJob::default();
                        texto.append(nome, 0.0, egui::TextFormat { font_id: egui::FontId::proportional(13.0), color: tema::TEXTO, ..Default::default() });
                        texto.append(&format!("\n{uso}"), 0.0, egui::TextFormat { font_id: egui::FontId::proportional(11.0), color: tema::TEXTO_FRACO, ..Default::default() });
                        let b = egui::Button::new(texto).selected(escolhido).stroke(borda).corner_radius(10);
                        if nomear(ui.add_sized(vec2(104.0, 46.0), b), nome).clicked() {
                            formato = f.to_string();
                        }
                    }
                });
                ui.add_space(12.0);
                rotulo(ui, "O que exportar");
                let n = self.doc.pranchetas().len();
                let nome_ativa = self.doc.pranchetas().get(self.prancheta).map(|p| p.0.clone()).unwrap_or_default();
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 8.0;
                    ui.radio_value(&mut alcance, Alcance::Ativa, format!("Prancheta ativa ({nome_ativa})"));
                    ui.add_enabled_ui(n > 1, |ui| ui.radio_value(&mut alcance, Alcance::Todas, format!("Todas as pranchetas ({n})")));
                    ui.add_enabled_ui(!self.doc.selecao().ids.is_empty(), |ui| ui.radio_value(&mut alcance, Alcance::Selecao, "Só o que está selecionado"));
                });
                let raster = matches!(formato.as_str(), "png" | "jpg" | "webp" | "tiff");
                if raster {
                    ui.add_space(12.0);
                    rotulo(ui, "Tamanho");
                    ui.horizontal(|ui| {
                        for e in [0.5, 1.0, 2.0, 3.0, 4.0] {
                            if ui.add(egui::Button::new(format!("{e}×")).selected(escala == e).min_size(vec2(44.0, 28.0))).clicked() {
                                escala = e;
                            }
                        }
                    });
                    if formato != "jpg" {
                        ui.add_space(4.0);
                        ui.checkbox(&mut fundo_branco, "Fundo branco (sem transparência)");
                    }
                }
                if formato == "pdf" && self.doc.estado().sangria.iter().any(|b| *b > 0.0) {
                    ui.add_space(4.0);
                    ui.label(RichText::new("Sai com a sangria do documento e marcas de corte.").color(tema::TEXTO_FRACO));
                }
                ui.add_space(16.0);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let exportar = egui::Button::new(RichText::new("Exportar…").color(tema::FUNDO).strong()).fill(tema::DESTAQUE).min_size(vec2(110.0, 30.0));
                    if ui.add(exportar).clicked() {
                        fechar = true;
                        let nome = format!("{}.{formato}", self.doc.nome());
                        if let Some(c) = rfd::FileDialog::new().add_filter(formato.to_uppercase(), &[formato.as_str()]).set_file_name(nome).save_file() {
                            self.exportar_para(&c, &formato, alcance, escala, fundo_branco);
                        }
                    }
                    if ui.add(egui::Button::new("Cancelar").min_size(vec2(96.0, 30.0))).clicked() {
                        fechar = true;
                    }
                });
                if !fechar {
                    self.janela = Some(Janela::Exportar { formato, alcance, escala, fundo_branco });
                }
            }
            Janela::Erro(texto) => {
                ui.label(texto);
                if ui.button("OK").clicked() {
                    fechar = true;
                }
            }
        });
        if fechar && self.janela.as_ref() == Some(&janela) {
            self.janela = None;
        }
    }
}

/// Teclas que as ferramentas do motor entendem.
fn tecla_do_motor(k: Key) -> Option<ToolKey> {
    Some(match k {
        Key::Enter => ToolKey::Enter,
        Key::Escape => ToolKey::Escape,
        Key::Backspace => ToolKey::Backspace,
        Key::Delete => ToolKey::Delete,
        Key::ArrowUp => ToolKey::Up,
        Key::ArrowDown => ToolKey::Down,
        Key::ArrowLeft => ToolKey::Left,
        Key::ArrowRight => ToolKey::Right,
        Key::Tab => ToolKey::Tab,
        Key::Home => ToolKey::Home,
        Key::End => ToolKey::End,
        _ => return None,
    })
}

/// Largura das réguas (pontos de tela).
pub const REGUA: f32 = 18.0;

/// Distância entre os números da régua (em pontos do documento): 1, 2 ou 5 × 10ⁿ, com pelo
/// menos 70 pontos de tela entre um e outro.
pub fn passo_regua(zoom: f64) -> f64 {
    let alvo = 70.0 / zoom.max(1e-9);
    let base = 10f64.powf(alvo.log10().floor());
    [1.0, 2.0, 5.0, 10.0].into_iter().map(|m| m * base).find(|p| *p >= alvo).unwrap_or(10.0 * base)
}

fn numero_regua(v: f64) -> String {
    let s = format!("{v:.2}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" { "0".into() } else { s.into() }
}

/// Dá nome a um botão desenhado só com ícone (leitor de tela e testes acham pelo nome).
fn nomear(resp: egui::Response, nome: &str) -> egui::Response {
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, nome));
    resp
}

/// Modos de mesclagem: (nome no motor, nome em português).
pub const MESCLAGENS: [(&str, &str); 16] = [
    ("Normal", "Normal"),
    ("Darken", "Escurecer"),
    ("Multiply", "Multiplicação"),
    ("Color Burn", "Superexposição de cor"),
    ("Lighten", "Clarear"),
    ("Screen", "Tela"),
    ("Color Dodge", "Subexposição de cor"),
    ("Overlay", "Sobrepor"),
    ("Soft Light", "Luz indireta"),
    ("Hard Light", "Luz direta"),
    ("Difference", "Diferença"),
    ("Exclusion", "Exclusão"),
    ("Hue", "Matiz"),
    ("Saturation", "Saturação"),
    ("Color", "Cor"),
    ("Luminosity", "Luminosidade"),
];

/// Botões de alinhar: (código do ícone, dica).
const ALINHAR: [(&str, &str); 6] = [
    ("esq", "Alinhar à esquerda"),
    ("centroH", "Centralizar na horizontal"),
    ("dir", "Alinhar à direita"),
    ("topo", "Alinhar no topo"),
    ("meioV", "Centralizar na vertical"),
    ("base", "Alinhar na base"),
];

/// O Pathfinder do Illustrator: (nome, comando, dica).
pub const PATHFINDER: [(&str, &str, &str); 10] = [
    ("Unir", "object.pathfinder.unite", "Junta as formas numa só"),
    ("Subtrair frente", "object.pathfinder.minusFront", "A forma de cima recorta a de baixo"),
    ("Interseção", "object.pathfinder.intersect", "Fica só onde as formas se cruzam"),
    ("Excluir", "object.pathfinder.exclude", "Tira onde as formas se cruzam"),
    ("Dividir", "object.pathfinder.divide", "Corta em pedaços em todo cruzamento"),
    ("Aparar", "object.pathfinder.trim", "Tira as partes escondidas"),
    ("Mesclar", "object.pathfinder.merge", "Aparar e juntar as da mesma cor"),
    ("Cortar", "object.pathfinder.crop", "A forma de cima corta as de baixo"),
    ("Contorno", "object.pathfinder.outline", "Vira só as linhas"),
    ("Subtrair fundo", "object.pathfinder.minusBack", "As de baixo recortam a de cima"),
];

/// Ícones de alinhar e distribuir, desenhados na hora.
fn icone_alinhar(p: &egui::Painter, r: Rect, op: &str, cor: Color32) {
    let s = Stroke::new(1.3, cor);
    let (w, h) = (r.width(), r.height());
    let barra = |x0: f32, y0: f32, x1: f32, y1: f32| Rect::from_min_max(r.min + vec2(x0 * w, y0 * h), r.min + vec2(x1 * w, y1 * h));
    match op {
        "esq" | "centroH" | "dir" => {
            let x = match op {
                "esq" => 0.0,
                "centroH" => 0.5,
                _ => 1.0,
            };
            p.line_segment([r.min + vec2(x * w, 0.0), r.min + vec2(x * w, h)], s);
            let (a, b) = match op {
                "esq" => ((0.12, 0.85), (0.12, 0.6)),
                "centroH" => ((0.1, 0.9), (0.25, 0.75)),
                _ => ((0.15, 0.88), (0.4, 0.88)),
            };
            p.rect_filled(barra(a.0, 0.12, a.1, 0.42), 1.0, cor);
            p.rect_filled(barra(b.0, 0.58, b.1, 0.88), 1.0, cor);
        }
        "topo" | "meioV" | "base" => {
            let y = match op {
                "topo" => 0.0,
                "meioV" => 0.5,
                _ => 1.0,
            };
            p.line_segment([r.min + vec2(0.0, y * h), r.min + vec2(w, y * h)], s);
            let (a, b) = match op {
                "topo" => ((0.12, 0.85), (0.12, 0.6)),
                "meioV" => ((0.1, 0.9), (0.25, 0.75)),
                _ => ((0.15, 0.88), (0.4, 0.88)),
            };
            p.rect_filled(barra(0.12, a.0, 0.42, a.1), 1.0, cor);
            p.rect_filled(barra(0.58, b.0, 0.88, b.1), 1.0, cor);
        }
        "distH" => {
            for x in [0.1, 0.45, 0.8] {
                p.rect_filled(barra(x, 0.2, x + 0.12, 0.8), 1.0, cor);
            }
        }
        _ => {
            for y in [0.1, 0.45, 0.8] {
                p.rect_filled(barra(0.2, y, 0.8, y + 0.12), 1.0, cor);
            }
        }
    }
}

/// Linhas de texto alinhadas à esquerda, ao centro ou à direita.
fn icone_texto(p: &egui::Painter, r: Rect, jeito: &str, cor: Color32) {
    let s = Stroke::new(1.3, cor);
    for (i, frac) in [1.0, 0.6, 0.85, 0.5].iter().enumerate() {
        let y = r.top() + r.height() * i as f32 / 3.0;
        let l = r.width() * frac;
        let x0 = match jeito {
            "left" => r.left(),
            "center" => r.center().x - l / 2.0,
            _ => r.right() - l,
        };
        p.line_segment([Pos2::new(x0, y), Pos2::new(x0 + l, y)], s);
    }
}

/// O gradiente desenhado numa faixa (amostra do painel).
fn faixa_gradiente(p: &egui::Painter, r: Rect, g: &Gradiente) {
    let mut malha = egui::Mesh::default();
    for (o, cor) in &g.paradas {
        let [cr, cg, cb] = hex(cor).unwrap_or([0, 0, 0]);
        let c = Color32::from_rgb(cr, cg, cb);
        let x = r.left() + r.width() * o.clamp(0.0, 1.0);
        let i = malha.vertices.len() as u32;
        malha.colored_vertex(Pos2::new(x, r.top()), c);
        malha.colored_vertex(Pos2::new(x, r.bottom()), c);
        if i >= 2 {
            malha.add_triangle(i - 2, i - 1, i);
            malha.add_triangle(i - 1, i, i + 1);
        }
    }
    p.add(malha);
}

/// O seletor de cor: quadrado de saturação (para a direita) e brilho (para cima), e a faixa de
/// matiz embaixo. Devolve a cor nova quando a pessoa clica ou arrasta.
fn seletor_cor(ui: &mut egui::Ui, rgb: [u8; 3], matiz: &mut f32) -> Option<[u8; 3]> {
    use egui::ecolor::Hsva;
    let hsva = Hsva::from(Color32::from_rgb(rgb[0], rgb[1], rgb[2]));
    // no cinza a matiz não existe: fica a última escolhida
    if hsva.s > 0.001 && hsva.v > 0.001 {
        *matiz = hsva.h;
    }
    let (s, v) = (hsva.s, hsva.v);
    let largura = ui.available_width().clamp(160.0, 320.0);
    let mut nova = None;

    let (quadro, r) = ui.allocate_exact_size(vec2(largura, largura * 0.62), Sense::click_and_drag());
    let r = nomear(r, "Saturação e brilho");
    let p = ui.painter_at(quadro);
    let mut malha = egui::Mesh::default();
    const N: usize = 16;
    for j in 0..=N {
        for i in 0..=N {
            let (fs, fv) = (i as f32 / N as f32, 1.0 - j as f32 / N as f32);
            let pos = quadro.min + vec2(fs * quadro.width(), (1.0 - fv) * quadro.height());
            malha.colored_vertex(pos, Hsva::new(*matiz, fs, fv, 1.0).into());
        }
    }
    for j in 0..N as u32 {
        for i in 0..N as u32 {
            let a = j * (N as u32 + 1) + i;
            let b = a + N as u32 + 1;
            malha.add_triangle(a, a + 1, b);
            malha.add_triangle(a + 1, b + 1, b);
        }
    }
    p.add(malha);
    p.rect_stroke(quadro, 4.0, Stroke::new(1.0, tema::BORDA), egui::StrokeKind::Inside);
    let marca = quadro.min + vec2(s * quadro.width(), (1.0 - v) * quadro.height());
    p.circle_stroke(marca, 6.0, Stroke::new(2.0, Color32::WHITE));
    p.circle_stroke(marca, 7.5, Stroke::new(1.0, Color32::from_black_alpha(160)));
    if let Some(pos) = r.interact_pointer_pos().filter(|_| r.clicked() || r.dragged()) {
        let fs = ((pos.x - quadro.min.x) / quadro.width()).clamp(0.0, 1.0);
        let fv = 1.0 - ((pos.y - quadro.min.y) / quadro.height()).clamp(0.0, 1.0);
        nova = Some(Hsva::new(*matiz, fs, fv, 1.0));
    }

    let (faixa, r) = ui.allocate_exact_size(vec2(largura, 14.0), Sense::click_and_drag());
    let r = nomear(r, "Matiz");
    let p = ui.painter_at(faixa);
    let mut malha = egui::Mesh::default();
    for i in 0..=36u32 {
        let f = i as f32 / 36.0;
        let x = faixa.min.x + f * faixa.width();
        let c: Color32 = Hsva::new(f, 1.0, 1.0, 1.0).into();
        malha.colored_vertex(egui::pos2(x, faixa.min.y), c);
        malha.colored_vertex(egui::pos2(x, faixa.max.y), c);
        if i > 0 {
            malha.add_triangle(2 * i - 2, 2 * i - 1, 2 * i);
            malha.add_triangle(2 * i - 1, 2 * i + 1, 2 * i);
        }
    }
    p.add(malha);
    let x = faixa.min.x + *matiz * faixa.width();
    p.rect_stroke(Rect::from_center_size(egui::pos2(x, faixa.center().y), vec2(6.0, faixa.height() + 4.0)), 2.0, Stroke::new(2.0, Color32::WHITE), egui::StrokeKind::Middle);
    if let Some(pos) = r.interact_pointer_pos().filter(|_| r.clicked() || r.dragged()) {
        *matiz = ((pos.x - faixa.min.x) / faixa.width()).clamp(0.0, 0.9999);
        // cinza escolhendo matiz: ganha cor (senão a faixa não muda nada)
        let (s, v) = if s < 0.001 || v < 0.001 { (1.0, 1.0) } else { (s, v) };
        nova = Some(Hsva::new(*matiz, s, v, 1.0));
    }
    nova.map(|h| {
        let c = Color32::from(h);
        [c.r(), c.g(), c.b()]
    })
    .filter(|c| *c != rgb)
}

/// RGB → `#RRGGBB`.
fn texto_hex(c: [u8; 3]) -> String {
    format!("#{:02X}{:02X}{:02X}", c[0], c[1], c[2])
}

/// O que a pessoa digitou no campo HEX → RGB: com ou sem `#`, 6 dígitos ou 3 (`#f80` = `#ff8800`).
fn ler_hex(s: &str) -> Option<[u8; 3]> {
    let s = s.trim();
    let s = s.strip_prefix('#').unwrap_or(s);
    match s.len() {
        6 => hex(&format!("#{s}")),
        3 if s.chars().all(|c| c.is_ascii_hexdigit()) => hex(&format!("#{}", s.chars().flat_map(|c| [c, c]).collect::<String>())),
        _ => None,
    }
}

/// `#rrggbb` → RGB.
fn hex(s: &str) -> Option<[u8; 3]> {
    let s = s.strip_prefix('#')?;
    if s.len() != 6 {
        return None;
    }
    let n = u32::from_str_radix(s, 16).ok()?;
    Some([(n >> 16) as u8, (n >> 8) as u8, n as u8])
}

impl eframe::App for OzDesign {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        // Fechar a janela com mudança não salva: pergunta antes.
        if ctx.input(|i| i.viewport().close_requested()) && !self.pode_fechar && self.doc.sujo() {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.janela = Some(Janela::SalvarMudancas(Depois::Fechar));
        }
        if self.pode_fechar && self.janela.is_none() {
            self.pode_fechar = false;
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            // o pedido de fechar vem de novo e agora passa
            self.doc.marcar_salvo();
        }
        let titulo = format!("{}{} — oz design", self.doc.nome(), if self.doc.sujo() { " •" } else { "" });
        if titulo != self.titulo {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(titulo.clone()));
            self.titulo = titulo;
        }

        self.teclado(&ctx);
        // arquivos soltos na janela: .ozdesign abre, o resto é colocado onde o mouse está
        let soltos: Vec<PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).filter(|p| !p.as_os_str().is_empty()).collect());
        for c in soltos {
            if c.extension().is_some_and(|e| e == arquivo::EXTENSAO) {
                self.pedir(Depois::Abrir(Some(c)));
            } else {
                let centro = match (self.vista, self.ultimo_ponteiro) {
                    (Some(v), Some(p)) => v.doc(self.area_visor, p),
                    (Some(v), None) => v.centro,
                    _ => Point::ZERO,
                };
                self.colocar(&c, centro);
            }
        }

        egui::Panel::top("topo").exact_size(48.0).frame(egui::Frame::new().fill(tema::FUNDO)).show(ui, |ui| self.topo(ui));
        egui::Panel::bottom("status").exact_size(24.0).frame(egui::Frame::new().fill(tema::FUNDO)).show(ui, |ui| self.barra_status(ui));
        // painéis em abas: o dock sai do app enquanto desenha (as abas usam o app inteiro)
        let mut dock = std::mem::replace(&mut self.dock, egui_dock::DockState::new(Vec::new()));
        egui::CentralPanel::no_frame().frame(egui::Frame::new().fill(tema::FUNDO)).show(ui, |ui| {
            let estilo = layout::estilo(ui.style());
            // o egui_dock soma no raio do tema (pílula = 255) e estoura: raio normal só na área do
            // dock; cada aba volta ao estilo do tema
            let tema_app = ui.style().clone();
            layout::raio_seguro(ui.style_mut());
            egui_dock::DockArea::new(&mut dock)
                .style(estilo)
                .show_close_buttons(false)
                .show_leaf_collapse_buttons(false)
                .show_leaf_close_all_buttons(false)
                .hidable_tab_bars(true)
                .show_inside(ui, &mut Abas { app: self, tema: tema_app });
        });
        self.dock = dock;
        self.guardar_layout(&ctx);

        self.desenhar_roda(&ctx);
        self.janelas(&ctx);

        // O arraste de um número ou de uma cor no painel terminou: fecha o passo do desfazer.
        if self.grupo_aberto && !ctx.input(|i| i.pointer.any_down()) && !egui::Popup::is_any_open(&ctx) {
            self.fechar_grupo();
        }
    }
}

#[cfg(test)]
#[path = "testes_tela.rs"]
mod testes_tela;

// ---------- painéis em abas ----------

struct Abas<'a> {
    app: &'a mut OzDesign,
    /// Estilo do tema (o dock desenha com raio reduzido; o conteúdo usa o do tema).
    tema: std::sync::Arc<egui::Style>,
}

impl egui_dock::TabViewer for Abas<'_> {
    type Tab = layout::Painel;

    fn id(&mut self, tab: &mut Self::Tab) -> egui::Id {
        egui::Id::new(("painel", *tab as u8))
    }

    fn title(&mut self, tab: &mut Self::Tab) -> egui::WidgetText {
        RichText::new(tab.nome()).size(12.5).into()
    }

    fn ui(&mut self, ui: &mut egui::Ui, tab: &mut Self::Tab) {
        ui.set_style(self.tema.clone());
        let app = &mut *self.app;
        match tab {
            layout::Painel::Camadas => {
                egui::Frame::new().inner_margin(egui::Margin::symmetric(14, 8)).show(ui, |ui| {
                    ui.set_min_size(ui.available_size());
                    app.abas_esquerda(ui);
                });
            }
            layout::Painel::Pranchetas => {
                egui::Frame::new().inner_margin(egui::Margin::symmetric(14, 8)).show(ui, |ui| {
                    ui.set_min_size(ui.available_size());
                    app.pranchetas(ui);
                });
            }
            layout::Painel::Visor => {
                egui::Panel::left("ferramentas").exact_size(52.0).frame(egui::Frame::new().fill(tema::FUNDO).stroke(Stroke::new(1.0, tema::DIVISOR))).show(ui, |ui| app.faixa_ferramentas(ui));
                egui::CentralPanel::default().frame(egui::Frame::new().fill(app.preferencias.fundo)).show(ui, |ui| app.visor(ui));
            }
            layout::Painel::Propriedades => {
                // a largura só muda pela divisória: o conteúdo nunca alarga o painel (BUG-0006)
                egui::Frame::new().inner_margin(egui::Margin::symmetric(16, 8)).show(ui, |ui| {
                    ui.set_min_size(ui.available_size());
                    let largura = ui.available_width();
                    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                        ui.set_max_width(largura);
                        app.propriedades(ui)
                    });
                });
            }
        }
    }

    fn context_menu(&mut self, ui: &mut egui::Ui, _tab: &mut Self::Tab, _path: egui_dock::NodePath) {
        if ui.button("Restaurar layout padrão").clicked() {
            self.app.restaurar_layout = true;
            ui.close();
        }
    }

    fn is_closeable(&self, _tab: &Self::Tab) -> bool {
        false
    }

    fn allowed_in_windows(&self, _tab: &mut Self::Tab) -> bool {
        false
    }

    fn scroll_bars(&self, _tab: &Self::Tab) -> [bool; 2] {
        // cada painel cuida da própria rolagem (o visor não rola)
        [false, false]
    }
}

impl OzDesign {
    /// Restaura o padrão quando pedido e grava o layout quando ele muda (fora de arrastes).
    fn guardar_layout(&mut self, ctx: &egui::Context) {
        if std::mem::take(&mut self.restaurar_layout) {
            self.dock = layout::padrao();
        }
        if ctx.input(|i| i.pointer.any_down()) {
            return;
        }
        layout::ajustar_barras(&mut self.dock);
        let texto = layout::para_texto(&self.dock);
        if texto != self.layout_gravado {
            if !self.layout_gravado.is_empty() {
                layout::salvar(&texto);
            }
            self.layout_gravado = texto;
        }
    }
}
