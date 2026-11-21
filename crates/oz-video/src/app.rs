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
use effectcraft_project::{ItemId as EcItemId, Project as EcProject};
use oz_ponte::FonteMotion;
use oz_ponte::propriedades::{self, Prop, Suavizacao, Valor};
use oz_ponte::timeline_motion::{FaixaCamada, MapaTempo, faixas};
use serde_json::json;

use crate::alcas;
use crate::analise;
use crate::edicao;
use crate::ia;
use crate::rosto;
use crate::exportar;
use crate::formatos;
use crate::configuracoes;
use crate::icones;
use crate::layout;
use crate::midia;
use crate::ondas;
use crate::packs;
use crate::previa_gpu;
use crate::quadros;
use crate::projeto;
use crate::propriedades_clipe;
use crate::som;
use crate::transcricao;
use crate::modelo::{self, Clipe, Tipo, Trilha};
use crate::regua::{self, Regua};
use crate::roda;
use crate::tema::{self, *};
use crate::visor;

/// Altura padrão de uma trilha da timeline (Alt + roda muda).
mod cortes_tela;
mod painel_motion;
mod selecao_motion;
mod mascaras_ui;
mod icones_motion;
mod estilos_texto_ui;
mod entrada_v2;
mod trilho;
mod curva_ui;
mod barra_timeline;
mod batidas_ui;
mod movimentos_ui;
mod fila_ui;

/// Documentos\OZ Vídeo (onde nascem os projetos e mora a biblioteca de sons).
pub(crate) fn pasta_projetos_padrao() -> Option<std::path::PathBuf> {
    pasta_projeto::raiz_padrao()
}
mod animador_ui;
mod midia_ui;
mod copiar_colar;
mod rapido_extra;
mod rolagem_timeline;
mod soltar_midia;
mod config_projeto;
mod qualidade_previa;
mod previa_hover;
mod marcadores_ui;
mod cor_ui;
mod transicoes_ui;
mod seletor_cor;
mod audio_timeline;
mod inspetor_abas;
mod camadas_timeline;
mod global_motion;
mod esquerda_categorias;
mod miniatura_projeto;
mod menu_contexto;
mod cor_copiar;
mod cor_auto_ui;
mod trilhas_botoes;
mod tira_clipe;
mod duracao_motion;
mod encoder_tela;
mod pasta_projeto;
mod script_ui;
mod atalhos_motion;
use midia_ui::Carga;

const ALTURA_TRILHA: f32 = 38.0;
/// Zoom do visor: limites (fração do tamanho real do vídeo).
const ZOOM_VISOR_MIN: f32 = 0.05;
const ZOOM_VISOR_MAX: f32 = 8.0;
const ALTURA_REGUA: f32 = 24.0;
const LARGURA_CABECA: f32 = 190.0;
/// Pontos da onda de áudio por segundo.
const PONTOS_ONDA_POR_SEG: u32 = 50;
/// Uma miniatura da faixa de referência a cada quantos segundos.
const PASSO_MINIATURA: f64 = 1.0;

/// Uma versão do motion aberto (para o Ctrl+Z dentro do motion).
struct VersaoMotion {
    projeto: EcProject,
    comp: EcItemId,
    legendas: Option<oz_ponte::legendas::DadosLegendas>,
}

struct MotionAberto {
    clip: ClipId,
    /// O item de mídia do FilmCraft (para pedir que ele reabra o arquivo depois de editar).
    item: filmcraft_project::ItemId,
    arquivo: String,
    nome: String,
    mapa: MapaTempo,
    fonte: FonteMotion,
    faixas: Vec<FaixaCamada>,
    /// Quando o motion é uma legenda: as palavras e o estilo (para trocar o preset depois).
    legendas: Option<oz_ponte::legendas::DadosLegendas>,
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
    /// Onda de cada arquivo de áudio (para os clipes de áudio da timeline).
    ondas: ondas::Ondas,
    /// Batidas da música e movimentos de câmera (cartões BATIDA e MOVIMENTO).
    ritmo: batidas_ui::EstadoRitmo,
    onda_chegando: Option<std::sync::mpsc::Receiver<Vec<f32>>>,
    aviso: Option<String>,
    hardware: String,
    ferramenta: Ferramenta,
    arraste: Option<Arraste>,
    /// Versões anteriores do motion aberto (Ctrl+Z dentro do motion).
    desfazer_motion: Vec<VersaoMotion>,
    /// Muda a cada edição de motion, para o visor redesenhar.
    revisao_motion: u64,
    /// Onde as trilhas (ou as camadas do motion) foram desenhadas no último quadro.
    linhas_tela: Vec<(String, Rect)>,
    camadas_tela: Vec<Rect>,
    /// Camada do motion escolhida (painel de propriedades).
    camada_sel: Option<usize>,
    exportacao: Option<JanelaExport>,
    tela: Tela,
    /// Onde o projeto está salvo (`None` = ainda não foi salvo).
    caminho: Option<std::path::PathBuf>,
    nome_projeto: String,
    escolha: EscolhaNovo,
    pendente: Option<Pendente>,
    /// Já respondeu "salvar antes de fechar?": pode fechar a janela.
    pode_fechar: bool,
    ctx_fechar: bool,
    titulo_atual: String,
    /// Pôr o cursor na caixa de texto no próximo quadro (texto recém-criado).
    focar_texto: bool,
    /// Digitando na caixa de texto (para o Ctrl+Z desfazer a digitação inteira de uma vez).
    gesto_texto: bool,
    legendas: Option<JanelaLegendas>,
    analise: Option<JanelaAnalise>,
    /// Janela "Roteiro → vídeo" (IA).
    ia: Option<JanelaIa>,
    /// "Seguir rosto" em andamento (o formato e a análise, ou o download do detector).
    seguir: Option<SeguirRosto>,
    /// Versão do projeto com os formatos já sincronizados.
    rev_formatos: u64,
    roda: Option<Roda>,
    /// Pontos da Caneta ainda não terminados (espaço do motion).
    caneta: Vec<[f64; 2]>,
    /// Onde as transições estão na tela (desenhadas por cima dos clipes).
    transicoes_tela: Vec<Rect>,
    /// Duração das transições novas (quadros).
    quadros_transicao: i64,
    /// Tela de cor (cartões abertos, curva e faixa escolhidas, Antes/depois).
    cor_ui: cor_ui::EstadoCor,
    /// Galeria de transições e a transição escolhida na timeline.
    tr_ui: transicoes_ui::EstadoTransicoes,
    /// Arraste de uma borda do recorte: (lado 0..4, recorte no começo, primeiro passo feito).
    arraste_recorte: Option<(usize, [f64; 4], bool)>,
    /// Clipes escolhidos a mais (Shift + clique, ou o grupo do clipe clicado).
    selecao: Vec<ClipId>,
    /// Contexto do egui do último quadro (para ler Shift no clique da timeline).
    ctx_ultimo: egui::Context,
    shift_no_clique: bool,
    /// Pastas abertas na aba Mídia e a pasta sendo renomeada (id, texto).
    pastas_abertas: std::collections::HashSet<u64>,
    midia_ui: midia_ui::EstadoMidia,
    /// Camadas copiadas no motion (Ctrl+C), para colar neste ou em outro motion.
    copia_motion: Option<oz_ponte::camadas::Copia>,
    largura_cabeca: f32,
    /// Onde estão a barra horizontal, a vertical e a divisória dos nomes (testes e dicas).
    tela_rolagem: [Rect; 3],
    /// Altura total das trilhas e a parte visível (para a barra de rolagem vertical).
    trilhas_altura: (f32, f32),
    soltar: soltar_midia::EstadoSoltar,
    config_proj: Option<config_projeto::Rascunho>,
    renomear_pasta: Option<(filmcraft_project::BinId, String)>,
    /// Menu da ferramenta Forma aberto (botão direito), na posição do clique.
    /// Palavra escolhida no painel de texto (estilo só dela); `None` = texto inteiro.
    palavra_sel: Option<usize>,
    /// O que aparece fora da janela do formato no visor (protótipo: Escurecer/Ocultar/Mostrar).
    fora_do_quadro: ForaDoQuadro,
    /// Curva mostrada na SUAVIZAÇÃO DO KEYFRAME (a última escolhida). 
    /// Palavras da legenda de cada motion de legenda (arquivo → (início relativo, fim, texto)),
    /// para a timeline desenhar uma pílula por palavra.
    palavras_legenda: HashMap<String, Vec<(f64, f64, String)>>,
    /// Motion do clipe escolhido, lido para o Nível rápido (sem abrir o motion).
    motion_rapido: Option<MotionRapido>,
    /// Ctrl+Z das mudanças do Nível rápido: (arquivo, conteúdo antes, item, revisão da sessão).
    desfazer_rapido: Vec<(String, Vec<u8>, filmcraft_project::ItemId, u64)>,
    /// Aba do painel da esquerda (Camadas · Mídia · Presets, como no protótipo).
    aba_esquerda: AbaEsquerda,
    /// Ímã da timeline ligado.
    ima: bool,
    /// Guias de área segura no visor.
    area_segura: bool,
    /// Guia da rede (Reels, TikTok, Shorts) sobre o visor.
    guia_rede: crate::guias_redes::Rede,
    /// Altura das trilhas da timeline e rolagem vertical (quando não cabem).
    altura_trilha: f32,
    rolagem_trilhas: f32,
    /// Marcadores com nota: a caixinha de nota aberta, o arraste em curso, a lista aberta e a
    /// última cor usada.
    marcador_nota: Option<marcadores_ui::NotaAberta>,
    marcador_arraste: Option<(u64, Tick)>,
    lista_marcadores: Option<Pos2>,
    cor_marcador: edicao::CorMarcador,
    /// Zoom do visor (`None` = ajustar à área) e deslocamento da imagem.
    zoom_visor: Option<f32>,
    pan_visor: egui::Vec2,
    /// Zoom em uso no visor (para mostrar a %).
    zoom_mostrado: f32,
    /// F2 ou dois cliques na lista: o nome no painel de propriedades vira caixa de edição.
    renomear_agora: bool,
    /// A roda foi aberta com Shift + botão direito: fica aberta até o clique.
    roda_pelo_mouse: bool,
    encoder: encoder_tela::EncoderUi,
    organizador: pasta_projeto::Organizador,
    script: script_ui::JanelaScript,
    ctx_encoder: Option<egui::Context>,
    /// Pedido do menu da aba: levar o painel para uma borda da janela.
    mover_painel: Option<(layout::Painel, layout::Lado)>,
    fechar_painel: Option<layout::Painel>,
    /// Painéis em abas (arrastar, juntar, redimensionar) e o último layout gravado.
    dock: egui_dock::DockState<layout::Painel>,
    layout_gravado: String,
    restaurar_layout: bool,
    /// Pasta dos packs e os packs lidos dela.
    raiz_packs: std::path::PathBuf,
    packs: Vec<packs::Pack>,
    /// Miniaturas dos presets (feitas numa thread) e as que estão chegando.
    /// Miniatura de cada preset e o pedaço dela que aparece no cartão (onde está o conteúdo).
    miniaturas_presets: HashMap<std::path::PathBuf, (TextureHandle, Rect)>,
    miniaturas_presets_chegando: Option<std::sync::mpsc::Receiver<(std::path::PathBuf, egui::ColorImage, Rect)>>,
    /// Janela "Salvar como preset".
    janela_preset: Option<JanelaPreset>,
    /// Fontes instaladas (família, estilos), lidas em segundo plano ao abrir o app.
    fontes: ListaFontes,
    /// Busca na lista de fontes do painel de texto.
    busca_fonte: String,
    /// Configurações da pessoa (cache, memória, GPU/CPU).
    config: configuracoes::Configuracoes,
    /// Janela de Configurações aberta (cópia sendo editada).
    janela_config: Option<JanelaConfig>,
    /// Para religar a prévia de GPU quando a pessoa troca de CPU para GPU.
    render_state: Option<eframe::egui_wgpu::RenderState>,
    /// Prévia pela placa de vídeo (`None` sem GPU: o visor monta no processador).
    previa: Option<previa_gpu::PreviaGpu>,
    /// Quadros prontos montados fora da tela (visor e miniaturas).
    quadros: quadros::Quadros,
    /// Textura de GPU mostrada no visor (quando a prévia de GPU está em uso).
    visor_gpu: Option<(egui::TextureId, (u32, u32))>,
    /// `--medir-play`: (início, quadros diferentes mostrados, último quadro, arquivo do resultado).
    medicao: Option<(Instant, u32, i64, std::path::PathBuf)>,
    /// Quadro (da sequência) que a imagem do visor mostra de fato.
    quadro_mostrado: i64,
    /// Keyframes selecionados no motion: (camada, instante no tempo do vídeo).
    keys_sel: Vec<(usize, Tick)>,
    /// Mostrar a janela do formato derivado (ex.: 9:16) sobre a principal.
    janela_formato: bool,
    /// Prévia do formato derivado ao lado do visor (RESULTADO 9:16): a chave do quadro mostrado.
    resultado: Option<((filmcraft_project::ItemId, i64, u64), egui::TextureHandle)>,
    primeiro_passo_janela: bool,
    /// Último cálculo dos avisos do formato (cursor, revisões, janela) → avisos.
    #[allow(clippy::type_complexity)]
    avisos_cache: std::cell::RefCell<Option<((i64, u64, u64, [i64; 4]), Vec<AvisoFormato>)>>,
    /// A roda fica aberta sem segurar a tecla (só para conferir a tela).
    roda_presa: bool,
    /// O som tocando junto com o play.
    som: Option<som::Reproducao>,
    /// Onde o play deixou o cursor no último quadro (para perceber quando a pessoa o mudou).
    cursor_do_play: Tick,
    /// Arraste de uma alça no visor.
    arraste_visor: Option<ArrasteVisor>,
    /// Gesto na prancheta do motion (mover, escalar, girar ou caixa de seleção).
    arraste_sel: Option<selecao_motion::ArrasteSel>,
    /// Elementos escolhidos no motion (com `camada_sel` dentro: o principal).
    sel_motion: Vec<usize>,
    /// ALINHAR: ao vídeo (verdadeiro) ou à seleção.
    alinhar_ao_video: bool,
    /// ESCALONAR: quadros entre um elemento e o próximo.
    escalonar_quadros: u32,
    /// Editor de curva: a alça sendo puxada (1 = saída, 2 = entrada) e se o gesto é novo.
    curva_alca: Option<u8>,
    curva_gesto_novo: bool,
    /// Onde a imagem do visor foi desenhada no último quadro (testes).
    visor_tela: Option<Rect>,
    escolha_legendas: EscolhaLegendas,
    /// Nos testes, um transcritor que não precisa de modelo baixado.
    transcritor_teste: Option<std::sync::Arc<dyn filmcraft_speech::Transcriber>>,
    /// Tela "Cortes": achar os melhores momentos de um vídeo longo.
    cortes: cortes_tela::TelaCortes,
    /// Painéis do motion aberto: efeitos, controles de efeito e configurações de camada.
    pm: painel_motion::PainelMotion,
}

impl OzVideo {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        tema::aplicar(&cc.egui_ctx);
        let hardware = format!("{:?}", oz_motor::ligar_hardware());
        let args: Vec<String> = std::env::args().collect();
        // abre direto no editor com o exemplo: nos testes e com as opções de conferir a tela
        let exemplo = cfg!(test) || args.iter().any(|a| matches!(a.as_str(), "--exemplo" | "--abrir-motion" | "--efeitos-demo" | "--camada-demo" | "--curva-demo" | "--ia-motion-demo" | "--so-motion" | "--exportar" | "--novo-texto" | "--selecionar-clipe" | "--legendas" | "--legendas-demo" | "--legendas-demo-motion" | "--selecionar-pip" | "--analise" | "--roda" | "--formato-9-16" | "--medir-play" | "--configuracoes" | "--presets" | "--nova-forma" | "--tarja-demo" | "--midia" | "--recorte-demo" | "--transicao-demo" | "--nivel-rapido" | "--reposicionar-demo" | "--musica" | "--cor-demo" | "--voz-demo" | "--ia" | "--ia-feito" | "--rosto-demo"));
        let config = if cfg!(test) { configuracoes::Configuracoes::default() } else { configuracoes::Configuracoes::carregar() };
        let mut sessao = oz_motor::nova_sessao();
        aplicar_config_na_sessao(&mut sessao, &config);
        let aviso = if exemplo { abrir_exemplo(&mut sessao, &config.pasta_cache()).err() } else { None };
        let quadros = quadros::Quadros::novo(&sessao, config.bytes_cache_quadros());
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
            ondas: ondas::Ondas::default(),
            ritmo: Default::default(),
            onda_chegando: None,
            aviso,
            hardware,
            ferramenta: Ferramenta::Selecao,
            arraste: None,
            desfazer_motion: Vec::new(),
            revisao_motion: 0,
            linhas_tela: Vec::new(),
            camadas_tela: Vec::new(),
            camada_sel: None,
            exportacao: None,
            tela: if exemplo { Tela::Editor } else { Tela::Entrada },
            caminho: None,
            nome_projeto: "Exemplo".into(),
            escolha: EscolhaNovo::default(),
            pendente: None,
            pode_fechar: false,
            ctx_fechar: false,
            titulo_atual: String::new(),
            focar_texto: false,
            gesto_texto: false,
            legendas: None,
            analise: None,
            ia: None,
            seguir: None,
            rev_formatos: u64::MAX,
            roda: None,
            caneta: Vec::new(),
            transicoes_tela: Vec::new(),
            quadros_transicao: 12,
            cor_ui: Default::default(),
            tr_ui: Default::default(),
            arraste_recorte: None,
            selecao: Vec::new(),
            ctx_ultimo: cc.egui_ctx.clone(),
            shift_no_clique: false,
            pastas_abertas: std::collections::HashSet::new(),
            midia_ui: Default::default(),
            copia_motion: None,
            largura_cabeca: rolagem_timeline::carregar_largura_cabeca(),
            tela_rolagem: [Rect::NOTHING; 3],
            trilhas_altura: (0.0, 0.0),
            soltar: Default::default(),
            config_proj: None,
            renomear_pasta: None,
            palavra_sel: None,
            fora_do_quadro: ForaDoQuadro::Escurecer,
            palavras_legenda: HashMap::new(),
            motion_rapido: None,
            desfazer_rapido: Vec::new(),
            aba_esquerda: AbaEsquerda::Camadas,
            ima: true,
            area_segura: false,
            guia_rede: crate::guias_redes::Rede::Nenhuma,
            altura_trilha: ALTURA_TRILHA,
            rolagem_trilhas: 0.0,
            marcador_nota: None,
            marcador_arraste: None,
            lista_marcadores: None,
            cor_marcador: edicao::CorMarcador::Verde,
            zoom_visor: None,
            pan_visor: egui::Vec2::ZERO,
            zoom_mostrado: 1.0,
            renomear_agora: false,
            roda_pelo_mouse: false,
            encoder: Default::default(),
            organizador: Default::default(),
            script: Default::default(),
            ctx_encoder: None,
            mover_painel: None,
            fechar_painel: None,
            dock: if cfg!(test) { layout::padrao() } else { layout::carregar() },
            layout_gravado: String::new(),
            restaurar_layout: false,
            raiz_packs: if cfg!(test) { std::env::temp_dir().join(format!("oz-video-packs-tela-{}", std::process::id())) } else { packs::pasta_packs() },
            packs: Vec::new(),
            miniaturas_presets: HashMap::new(),
            miniaturas_presets_chegando: None,
            janela_preset: None,
            fontes: carregar_fontes(),
            busca_fonte: String::new(),
            config,
            janela_config: None,
            render_state: cc.wgpu_render_state.clone(),
            previa: None,
            quadros,
            visor_gpu: None,
            medicao: None,
            quadro_mostrado: -1,
            keys_sel: Vec::new(),
            janela_formato: false,
            resultado: None,
            primeiro_passo_janela: false,
            avisos_cache: std::cell::RefCell::new(None),
            roda_presa: false,
            som: None,
            cursor_do_play: Tick::ZERO,
            arraste_visor: None,
            arraste_sel: None,
            sel_motion: Vec::new(),
            alinhar_ao_video: false,
            escalonar_quadros: 3,
            curva_alca: None,
            curva_gesto_novo: true,
            visor_tela: None,
            escolha_legendas: EscolhaLegendas::default(),
            transcritor_teste: None,
            cortes: cortes_tela::TelaCortes::default(),
            pm: painel_motion::PainelMotion::default(),
        };
        app.religar_previa();
        app.recarregar_packs();
        app.recarregar();
        if args.iter().any(|a| a == "--cortes") {
            app.abrir_cortes();
            // conferência sem mouse: --cortes-video=<arquivo> --cortes-relatorio=<json> --cortes-analisar --cortes-exportar
            if let Some(v) = args.iter().find_map(|a| a.strip_prefix("--cortes-video=")) {
                app.cortes_carregar_video(std::path::PathBuf::from(v));
            }
            if let Some(r) = args.iter().find_map(|a| a.strip_prefix("--cortes-relatorio=")) {
                app.cortes_carregar_relatorio(std::path::PathBuf::from(r));
            }
            app.cortes.auto_exportar = args.iter().any(|a| a == "--cortes-exportar");
            if args.iter().any(|a| a == "--cortes-analisar") {
                app.cortes_analisar();
            }
        }
        // `--encoder [arquivos…]`: abre o OZ Encoder (com arquivos na lista, se vierem)
        if let Some(i) = args.iter().position(|a| a == "--encoder") {
            app.tela = Tela::Encoder;
            let v: Vec<std::path::PathBuf> = args[i + 1..].iter().filter(|a| !a.starts_with("--")).map(std::path::PathBuf::from).collect();
            app.encoder.pendentes = v;
        }
        // `--espaco=Nome`: abre num espaço de trabalho (para conferir a tela)
        if let Some(e) = args.iter().find_map(|a| a.strip_prefix("--espaco=")) {
            app.dock = layout::espaco(e);
        }
        if args.iter().any(|a| a == "--midia") {
            app.mostrar_aba(AbaEsquerda::Midia);
            for (id, _, _) in midia::pastas(&app.sessao) {
                app.pastas_abertas.insert(id.0);
            }
        }
        if args.iter().any(|a| a == "--presets") {
            app.mostrar_aba(AbaEsquerda::Presets);
        }
        if args.iter().any(|a| a == "--configuracoes") {
            app.abrir_configuracoes();
        }
        // um .ozvideo passado ao abrir (duplo clique no arquivo) abre direto
        if let Some(arquivo) = args.iter().skip(1).find(|a| a.to_ascii_lowercase().ends_with(&format!(".{}", projeto::EXTENSAO))) {
            app.abrir_projeto(std::path::Path::new(arquivo));
        }
        // um .ozpack passado ao abrir (duplo clique) é instalado
        if let Some(arquivo) = args.iter().skip(1).find(|a| a.to_ascii_lowercase().ends_with(&format!(".{}", packs::EXTENSAO_PACK))) {
            app.importar_pack(std::path::Path::new(arquivo));
        }
        // `--abrir-motion` (e `--so-motion`) abre direto a timeline do primeiro motion e
        // `--exportar` abre a janela de exportar: usados para conferir a tela sem clicar
        // `--medir-play <video> <resultado.txt> [--sem-gpu]`: abre o vídeo, dá play 5 s e grava
        // quantos quadros diferentes o visor mostrou (para medir a fluidez do play)
        if let Some(i) = args.iter().position(|a| a == "--medir-play") {
            if args.iter().any(|a| a == "--sem-gpu") {
                app.previa = None;
            }
            if let (Some(video), Some(saida)) = (args.get(i + 1), args.get(i + 2))
                && let Ok(mut s) = projeto::novo("Medição", projeto::Formato::Horizontal, 30.0)
            {
                // "exemplo" = o projeto de exemplo (várias camadas + motion)
                if video == "exemplo" {
                    let _ = abrir_exemplo(&mut s, &app.config.pasta_cache());
                } else {
                    let _ = edicao::importar(&mut s, video, Tick::ZERO);
                }
                app.trocar_sessao(s, None, "Medição".into());
                app.acompanhar_quadros(&cc.egui_ctx);
                app.alternar_play();
                app.medicao = Some((Instant::now(), 0, -1, std::path::PathBuf::from(saida)));
            }
        }
        if args.iter().any(|a| a == "--selecionar-pip") {
            let pip = app.trilhas.iter().find(|t| t.sigla == "V2").and_then(|t| t.clipes.first()).map(|c| (c.id, Tick((c.inicio.0 + c.fim.0) / 2)));
            if let Some((id, meio)) = pip {
                app.cursor = meio;
                app.selecionar(id);
            }
        }
        // `--transicao-demo`: dissolver na entrada do segundo clipe da V1, escolhido
        if args.iter().any(|a| a == "--transicao-demo")
            && let Some(c) = app.trilhas.iter().find(|t| t.sigla == "V1").and_then(|t| t.clipes.get(1)).map(|c| c.id)
        {
            let _ = edicao::aplicar_transicao(&mut app.sessao, c, true, "cross_dissolve", 24);
            app.recarregar();
            app.selecionar(c);
        }
        // `--recorte-demo`: o vídeo do canto recortado, com a ferramenta Recorte
        if args.iter().any(|a| a == "--recorte-demo") {
            let pip = app.trilhas.iter().find(|t| t.sigla == "V2").and_then(|t| t.clipes.first()).map(|c| (c.id, Tick((c.inicio.0 + c.fim.0) / 2)));
            if let Some((id, meio)) = pip {
                app.cursor = meio;
                app.selecionar(id);
                let _ = propriedades_clipe::escrever_recorte(&mut app.sessao, id, [18.0, 0.0, 18.0, 10.0], true);
                app.ferramenta = Ferramenta::Recorte;
            }
        }
        // `--reposicionar-demo`: o vídeo de cima pequeno no canto, fora do 9:16 (com `--feito`, já
        // reposicionado só no 9:16)
        if args.iter().any(|a| a == "--reposicionar-demo") {
            app.cursor = regua::tick(6.5);
            let t = app.cursor;
            let pip = app.trilhas.iter().find(|tr| tr.sigla == "V2").and_then(|tr| tr.clipes.iter().find(|c| c.inicio <= t && t < c.fim)).map(|c| c.id);
            if let Some(pip) = pip {
                let _ = propriedades_clipe::escrever(&mut app.sessao, pip, oz_ponte::propriedades::Prop::Escala, t, oz_ponte::propriedades::Valor::Um(30.0), true);
                let _ = propriedades_clipe::escrever(&mut app.sessao, pip, oz_ponte::propriedades::Prop::Posicao, t, oz_ponte::propriedades::Valor::XY(1700.0, 200.0), true);
                app.recarregar();
                app.criar_formato(projeto::Formato::Vertical);
                if args.iter().any(|a| a == "--feito")
                    && let Some(f) = app.formatos_derivados().into_iter().next()
                {
                    let _ = formatos::reposicionar_no_formato(&mut app.sessao, f.seq, pip, t);
                    app.recarregar();
                }
            }
        }
        if args.iter().any(|a| a == "--formato-9-16") {
            app.criar_formato(projeto::Formato::Vertical);
        }
        if args.iter().any(|a| a == "--roda") {
            let (itens, contexto) = app.itens_da_roda();
            app.roda = Some(Roda { centro: Pos2::new(720.0, 360.0), itens, contexto });
            app.roda_presa = true;
        }
        if args.iter().any(|a| a == "--analise") {
            app.abrir_analise();
        }
        if args.iter().any(|a| a == "--legendas") {
            app.abrir_legendas();
        }
        // legendas com falas fixas (sem modelo): para conferir o visual
        if args.iter().any(|a| a == "--legendas-demo" || a == "--legendas-demo-motion") {
            let falas = [("Fala", 6.0, 6.3), ("galera,", 6.35, 6.8), ("bem-vindos", 6.9, 7.5), ("à", 7.55, 7.65), ("live", 7.7, 8.1), ("de", 8.15, 8.25), ("hoje!", 8.3, 8.8)];
            let s = |x: f64| filmcraft_time::Tick((x * filmcraft_time::TICKS_PER_SECOND as f64) as i64);
            let palavras: Vec<oz_ponte::legendas::Palavra> = falas.iter().map(|(t, a, b)| oz_ponte::legendas::Palavra { texto: (*t).into(), inicio: s(*a), fim: s(*b) }).collect();
            if let Some(seq) = app.sessao.active_sequence() {
                let (w, h, fps) = (seq.settings.width, seq.settings.height, (seq.settings.frame_rate.num, seq.settings.frame_rate.den));
                if let Some((proj, comp, comeco)) = oz_ponte::legendas::motion_legendas(w, h, fps, &palavras, &Default::default()) {
                    let pasta = app.config.pasta_cache().join("exemplo");
                    let _ = std::fs::create_dir_all(&pasta);
                    let arq = pasta.join("Legendas-demo.ozmotion");
                    let dados = oz_ponte::legendas::DadosLegendas { palavras: palavras.clone(), estilo: Default::default() };
                    let _ = std::fs::write(&arq, oz_ponte::escrever_arquivo_com(&proj, comp, Some(json!({ oz_ponte::legendas::CHAVE_EXTRA: dados }))));
                    let r = app.sessao.execute("graphics.newFromFile", json!({"path": arq.to_string_lossy(), "time": comeco.0}));
                    app.recarregar();
                    app.cursor = s(7.8);
                    if let Some(clip) = r.as_ref().ok().and_then(|r| r["clip"].as_u64()).map(ClipId) {
                        app.selecionar(clip);
                    }
                    if args.iter().any(|a| a == "--legendas-demo-motion")
                        && let Some(clip) = r.ok().and_then(|r| r["clip"].as_u64()).map(ClipId)
                    {
                        app.selecionar(clip);
                        app.abrir_motion(clip);
                    }
                }
            }
        }
        // `--musica`: a música escolhida (painel de volume, fades e abaixar na fala)
        if args.iter().any(|a| a == "--musica") {
            let musica = app.trilhas.iter().flat_map(|t| &t.clipes).find(|c| app.cor_do_clipe(c) == COR_MUSICA).map(|c| c.id);
            if let Some(id) = musica {
                app.selecionar(id);
                let _ = edicao::fade_audio(&mut app.sessao, id, true, Some(1.0));
                app.recarregar();
            }
        }
        // `--cor-demo`: o vídeo do cursor escolhido, com o visual "Preto e branco"
        if args.iter().any(|a| a == "--cor-demo") {
            let no_cursor = app.trilhas.iter().find(|t| t.sigla == "V1").and_then(|t| t.clipes.iter().find(|c| c.inicio <= app.cursor && app.cursor < c.fim)).map(|c| c.id);
            if let Some(id) = no_cursor {
                app.selecionar(id);
                let _ = propriedades_clipe::escrever_cor(&mut app.sessao, id, &propriedades_clipe::Cor { contraste: 20.0, visual: 6, ..Default::default() }, true);
                app.recarregar();
            }
        }
        // `--voz-demo`: o áudio do cursor escolhido, com "Melhorar voz"
        if args.iter().any(|a| a == "--voz-demo") {
            let no_cursor = app.trilhas.iter().find(|t| t.sigla == "A1").and_then(|t| t.clipes.iter().find(|c| c.inicio <= app.cursor && app.cursor < c.fim)).map(|c| c.id);
            if let Some(id) = no_cursor {
                let _ = edicao::tratar_voz(&mut app.sessao, id, &edicao::Voz::MELHORAR, true);
                app.recarregar();
                app.selecionar(id);
            }
        }
        // `--ia-feito`: um script de exemplo (como o Claude devolveria) já montado na timeline
        if args.iter().any(|a| a == "--ia-feito")
            && let Ok(script) = ia::ler_script(r#"{"cenas":[
                {"texto":"3 lugares para ver o céu","midia":null,"segundos":2.5,"na_tela":"3 LUGARES PARA VER O CÉU","tarja":null,"transicao":null},
                {"texto":"Primeiro o pôr do sol no mar","midia":"Ocean_Sunset.mp4","segundos":3,"na_tela":"1. PÔR DO SOL","tarja":null,"transicao":"dissolver"},
                {"texto":"Depois a aurora boreal","midia":"Aurora_Timelapse.mp4","segundos":4,"na_tela":null,"tarja":{"nome":"Valtz","funcao":"criador"},"transicao":"dissolver"},
                {"texto":"E a cidade à noite. Segue o canal!","midia":"City_Night_Drive.mp4","segundos":3,"na_tela":"SEGUE O CANAL","tarja":null,"transicao":"preto"}
            ],"legendas":"Pop","musica":"Ambient_Score.wav","melhorar_voz":true,"visual":"Filme quente"}"#)
        {
            let inicio = app.duracao;
            let pasta = app.pasta_de_motions_novos();
            let _ = ia::montar(&mut app.sessao, &script, &pasta);
            app.recarregar();
            app.ler_palavras_das_legendas();
            app.cursor = Tick(inicio.0 + regua::tick(4.0).0);
        }
        // `--rosto-demo`: o vídeo de `OZ_ROSTO_MP4` no começo de uma sequência nova, com o 9:16
        // seguindo o rosto
        if args.iter().any(|a| a == "--rosto-demo")
            && let Ok(mp4) = std::env::var("OZ_ROSTO_MP4")
        {
            let _ = app.sessao.execute("file.newSequence", json!({"name": "Rosto", "width": 1920, "height": 1080, "fps": 30, "video": 1, "audio": 1}));
            let _ = edicao::importar(&mut app.sessao, &mp4, Tick::ZERO);
            app.recarregar();
            app.criar_formato(projeto::Formato::Vertical);
            if let (Some(f), Ok(mut a)) = (app.formatos_derivados().into_iter().next(), rosto::Seguidor::novo(&app.sessao, Tick::ZERO, app.duracao, 0.5)) {
                while !a.andar(&app.sessao, 4) {}
                let _ = formatos::seguir_caminho(&mut app.sessao, f.seq, &a.resultado());
                app.recarregar();
            }
            app.cursor = regua::tick(4.5);
        }
        // `--ia`: a janela Roteiro → vídeo aberta com um roteiro de exemplo
        if args.iter().any(|a| a == "--ia") {
            app.abrir_ia();
            if let Some(j) = app.ia.as_mut() {
                j.roteiro = "Abertura: \"3 lugares para ver o céu\".
Primeiro o pôr do sol no mar (Ocean_Sunset).
Depois a aurora boreal (Aurora_Timelapse), com a tarja Valtz · criador.
Fecha com a cidade à noite e o convite para seguir o canal.".into();
            }
        }
        if args.iter().any(|a| a == "--selecionar-clipe") {
            let no_cursor = app.trilhas.iter().find(|t| t.sigla == "V1").and_then(|t| t.clipes.iter().find(|c| c.inicio <= app.cursor && app.cursor < c.fim)).map(|c| c.id);
            if let Some(id) = no_cursor {
                app.selecionar(id);
            }
        }
        // `--nivel-rapido`: o primeiro motion escolhido, com o cursor logo depois da entrada
        if args.iter().any(|a| a == "--nivel-rapido") {
            let primeiro = app.trilhas.iter().flat_map(|t| &t.clipes).find(|c| c.tipo == Tipo::Motion).map(|c| (c.id, c.inicio));
            if let Some((id, inicio)) = primeiro {
                app.selecionar(id);
                app.cursor = Tick(inicio.0 + regua::tick(0.3).0);
            }
        }
        if args.iter().any(|a| a == "--novo-texto") {
            app.cursor = regua::tick(12.0);
            app.criar_texto();
            // `--texto-com-estilo`: já com fonte, contorno e sombra (para conferir a tela)
            if args.iter().any(|a| a == "--texto-com-estilo")
                && let Some(i) = app.camada_sel
            {
                app.focar_texto = false;
                app.editar_motion(true, move |p, c, _| {
                    let Some(mut t) = oz_ponte::criar::ler_texto(p, c, i) else { return false };
                    t.texto = "OZ VÍDEO".into();
                    t.contorno = 8.0;
                    t.cor = [1.0, 0.85, 0.2, 1.0];
                    let ok = oz_ponte::criar::escrever_texto(p, c, i, &t) && oz_ponte::criar::escrever_sombra(p, c, i, Some(Default::default()));
                    // a segunda palavra com estilo próprio
                    let pal = oz_ponte::criar::palavras(&t.texto);
                    let e = oz_ponte::criar::EstiloTrecho { fonte: "Anton".into(), estilo: "Regular".into(), tamanho: t.tamanho * 1.3, cor: [1.0, 1.0, 1.0, 1.0], espacamento: 40.0 };
                    ok && oz_ponte::criar::escrever_estilo_trecho(p, c, i, pal[1].0, pal[1].1, &e)
                });
                app.palavra_sel = Some(1);
            }
        }
        // `--tarja-demo`: retângulo + texto no mesmo motion (tarja montada no app)
        if args.iter().any(|a| a == "--tarja-demo") {
            app.cursor = regua::tick(12.0);
            app.criar_forma(oz_ponte::formas::TipoForma::Retangulo);
            app.criar_texto();
            app.focar_texto = false;
            app.editar_motion(true, |p, c, _| {
                let Some(mut t) = oz_ponte::criar::ler_texto(p, c, 0) else { return false };
                t.texto = "VALTZ · AO VIVO".into();
                t.cor = [0.04, 0.04, 0.04, 1.0];
                t.fonte = "Anton".into();
                t.estilo = "Regular".into();
                let ok = oz_ponte::criar::escrever_texto(p, c, 0, &t);
                let Some(mut f) = oz_ponte::formas::ler_forma(p, c, 1) else { return ok };
                f.cor = [0.96, 0.85, 0.04, 1.0];
                ok && oz_ponte::formas::escrever_forma(p, c, 1, &f)
            });
        }
        if args.iter().any(|a| a == "--nova-forma") {
            app.cursor = regua::tick(12.0);
            app.criar_forma(oz_ponte::formas::TipoForma::Retangulo);
        }
        if args.iter().any(|a| a == "--exportar") {
            app.abrir_exportar();
        }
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
        // `--efeitos-demo` (com `--abrir-motion`): dois efeitos no elemento escolhido e os painéis
        // de efeitos abertos; `--camada-demo`: a aba Camada
        if args.iter().any(|a| a == "--efeitos-demo") && app.motion.is_some() {
            let meio = app.motion.as_ref().map(|m| Tick(m.mapa.inicio_clipe.0 + m.mapa.duracao.0 / 2));
            if let Some(t) = meio {
                app.cursor = t;
            }
            for nome in ["gaussian blur", "glow"] {
                if let Some(inf) = oz_ponte::efeitos::buscar(nome).first() {
                    app.aplicar_efeito(inf.id);
                }
            }
            app.pm.esquerda = painel_motion::AbaElementos::Efeitos;
        }
        // `--ia-motion-demo` (com `--abrir-motion`): aplica um roteiro de exemplo, como se a IA
        // tivesse respondido
        if args.iter().any(|a| a == "--ia-motion-demo") && app.motion.is_some() {
            let roteiro = r##"{"limpar": true, "elementos": [
                {"tipo": "nulo", "nome": "Grupo", "x": 0.5, "y": 0.82},
                {"tipo": "retangulo", "nome": "Tarja", "largura": 0.46, "altura": 0.11, "cantos": 1, "cor": "#7A3CFF", "x": 0.3, "y": 0.82, "pai": "Grupo", "entrada": "deslizar", "efeitos": [{"nome": "Drop Shadow", "parametros": [{"nome": "Distance", "valor": [14]}, {"nome": "Softness", "valor": [30]}]}]},
                {"tipo": "texto", "nome": "Nome", "texto": "VALTER KOBAYASHI", "tamanho": 0.045, "cor": "#FFFFFF", "x": 0.3, "y": 0.815, "pai": "Grupo", "animacoes": [{"propriedade": "opacidade", "chaves": [{"t": 0.2, "valor": [0], "curva": "saida"}, {"t": 0.6, "valor": [100], "curva": "suave"}]}]},
                {"tipo": "texto", "nome": "Função", "texto": "diretor de arte", "tamanho": 0.028, "cor": "#E6D9FF", "x": 0.3, "y": 0.86, "pai": "Grupo", "animacoes": [{"propriedade": "opacidade", "chaves": [{"t": 0.35, "valor": [0], "curva": "saida"}, {"t": 0.75, "valor": [100], "curva": "suave"}]}]}
            ]}"##;
            if let Err(e) = app.ia_motion_aplicar(roteiro) {
                app.aviso = Some(e);
            }
            let meio = app.motion.as_ref().map(|m| Tick(m.mapa.inicio_clipe.0 + m.mapa.duracao.0 / 2));
            if let Some(t) = meio {
                app.cursor = t;
            }
            if args.iter().any(|a| a == "--ia-motion-janela") {
                app.abrir_ia_motion();
            }
        }
        // `--curva-demo` (com `--abrir-motion`): o cursor no primeiro keyframe de uma camada animada
        if args.iter().any(|a| a == "--curva-demo")
            && let Some((i, k)) = app.motion.as_ref().and_then(|m| m.faixas.iter().enumerate().find(|(_, f)| f.keyframes.len() >= 2).map(|(i, f)| (i, f.keyframes[0])))
        {
            app.selecionar_camada(i, selecao_motion::ModoSel::Unico);
            app.cursor = k;
        }
        if args.iter().any(|a| a == "--camada-demo") && app.motion.is_some() {
            app.novo_elemento(oz_ponte::camadas::adicionar_nulo);
            app.camada_sel = Some(1);
            app.pm.direita = painel_motion::AbaDireita::Camada;
        }
        // `--ajustar-legenda` (com `--legendas-demo --formato-9-16`): a legenda refeita só no 9:16
        if args.iter().any(|a| a == "--ajustar-legenda") {
            formatos::sincronizar(&mut app.sessao);
            let legenda = app.trilhas.iter().flat_map(|t| &t.clipes).find(|c| c.arquivo_motion.as_ref().is_some_and(|a| app.palavras_legenda.contains_key(a))).map(|c| c.id);
            if let (Some(id), Some(f)) = (legenda, app.formatos_derivados().into_iter().next()) {
                let pasta = app.pasta_de_motions_novos();
                if let Err(e) = formatos::ajustar_motion_no_formato(&mut app.sessao, f.seq, id, &pasta) {
                    app.aviso = Some(e);
                }
                app.recarregar();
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
        self.ler_palavras_das_legendas();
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
        let bytes = std::fs::read(arquivo).map_err(|e| e.to_string());
        let legendas: Option<oz_ponte::legendas::DadosLegendas> = bytes
            .as_ref()
            .ok()
            .and_then(|b| oz_ponte::ler_extras(b))
            .and_then(|e| serde_json::from_value(e.get(oz_ponte::legendas::CHAVE_EXTRA)?.clone()).ok());
        let resultado = bytes.and_then(|b| FonteMotion::from_bytes(&c.nome, &b).map_err(|e| e.to_string()));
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
                self.motion = Some(MotionAberto { clip: id, item: c.item, arquivo: arquivo.clone(), nome, mapa, fonte, faixas, legendas });
                self.desfazer_motion.clear();
                // escolhe a camada que aparece no cursor (senão a primeira)
                let cursor = self.cursor;
                self.camada_sel = self.motion.as_ref().filter(|m| !m.faixas.is_empty()).map(|m| m.faixas.iter().position(|f| f.inicio <= cursor && cursor < f.fim).unwrap_or(0));
                self.vista = Vista::VideoCompleto;
                self.visor_chave = None;
            }
            Err(e) => self.aviso = Some(format!("Não consegui abrir o motion: {e}")),
        }
    }

    fn fechar_motion(&mut self) {
        self.motion = None;
        self.keys_sel.clear();
        self.camada_sel = None;
        self.visor_chave = None;
        self.regua_ajustada = false;
    }

    fn atualizar_visor(&mut self, ctx: &egui::Context) {
        let so_motion = self.motion.is_some() && self.vista == Vista::SoMotion;
        // vídeo completo: pela placa de vídeo quando houver (decodifica à frente, play fluido)
        if !so_motion
            && let Some(p) = &mut self.previa
            && let Some(seq) = self.sessao.state.active_sequence
        {
            if p.quebrada() {
                self.previa = None;
                self.aviso = Some("A placa de vídeo deu erro; o visor passou a usar o processador.".into());
            } else {
                let revisao = qualidade_previa::revisao_e_rascunho(self.sessao.revision.wrapping_add(self.revisao_motion << 32), self.config.rascunho);
                // qualidade escolhida no visor (automática: metade tocando, cheia parado)
                let escala = self.config.qualidade.escala(self.tocando.is_some());
                match p.quadro(&self.quadros.servidor, &self.sessao, seq, self.cursor, escala, revisao, self.tocando.is_some()) {
                    Some(t) => {
                        self.visor_gpu = Some(t);
                        self.quadro_mostrado = p.quadro_na_tela().unwrap_or(-1);
                    }
                    // ainda decodificando: fica a imagem anterior até chegar
                    None => ctx.request_repaint_after(std::time::Duration::from_millis(16)),
                }
                if self.visor_gpu.is_some() {
                    return;
                }
            }
        }
        self.visor_gpu = None;
        let chave = (self.cursor.0, so_motion, self.revisao_da_previa().wrapping_add(((self.config.qualidade.escala(self.tocando.is_some()) * 100.0) as u64) * (1 << 40)));
        if self.visor_chave == Some(chave) && self.visor.is_some() {
            return;
        }
        let imagem = if so_motion {
            let m = self.motion.as_ref().expect("motion aberto");
            let t = m.mapa.video_para_motion(self.cursor);
            Some(visor::do_motion_sobre_xadrez(&m.fonte.quadro(t, 0.5)))
        } else if let Some(seq) = self.sessao.state.active_sequence {
            // montado nas threads do servidor de quadros: a tela mostra o pronto mais perto e
            // redesenha quando o pedido chegar
            let revisao = self.revisao_da_previa();
            let escala = self.config.qualidade.escala(self.tocando.is_some());
            match self.quadros.imagem(&self.sessao, seq, self.cursor, escala, revisao, self.tocando.is_some()) {
                Some((k, img)) => {
                    let exato = k.frame >= 0;
                    if exato {
                        self.quadro_mostrado = k.frame;
                    } else {
                        ctx.request_repaint_after(std::time::Duration::from_millis(16));
                    }
                    seletor_cor::guardar_imagem(ctx, seletor_cor::ImagemVisor::Quadro(img.clone()));
                    let imagem = quadros::para_tela(&img);
                    match &mut self.visor {
                        Some(t) => t.set(imagem, TextureOptions::LINEAR),
                        None => self.visor = Some(ctx.load_texture("visor", imagem, TextureOptions::LINEAR)),
                    }
                    // só guarda a chave quando chegou o quadro pedido (senão tenta de novo)
                    self.visor_chave = exato.then_some(chave);
                }
                None => ctx.request_repaint_after(std::time::Duration::from_millis(16)),
            }
            return;
        } else {
            None
        };
        if let Some(img) = imagem {
            seletor_cor::guardar_imagem(ctx, seletor_cor::ImagemVisor::Tela(std::sync::Arc::new(img.clone())));
            match &mut self.visor {
                Some(t) => t.set(img, TextureOptions::LINEAR),
                None => self.visor = Some(ctx.load_texture("visor", img, TextureOptions::LINEAR)),
            }
        }
        self.visor_chave = Some(chave);
        self.quadro_mostrado = (regua::seg(self.cursor) * self.fps).floor() as i64;
    }

    /// Miniaturas da faixa "vídeo completo": pedidas ao servidor de quadros (montadas fora da
    /// tela) e mostradas conforme ficam prontas.
    fn gerar_miniaturas(&mut self, ctx: &egui::Context) {
        let Some(seq) = self.sessao.state.active_sequence else { return };
        let revisao = self.sessao.revision.wrapping_add(self.revisao_motion << 32);
        let total = (regua::seg(self.duracao) / PASSO_MINIATURA).ceil() as i64;
        let mut faltando = false;
        for i in 0..total {
            if self.miniaturas.contains_key(&i) {
                continue;
            }
            let t = regua::tick(i as f64 * PASSO_MINIATURA);
            match self.quadros.miniatura(&self.sessao, seq, t, 0.0625, revisao) {
                Some(img) => {
                    self.miniaturas.insert(i, ctx.load_texture(format!("mini{i}"), quadros::para_tela(&img), TextureOptions::LINEAR));
                }
                None => faltando = true,
            }
        }
        if faltando {
            // o servidor redesenha a tela quando um quadro fica pronto; isto é só a garantia
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }
    }

    /// Mantém o servidor de quadros na sessão atual (abrir/criar projeto troca as mídias).
    fn acompanhar_quadros(&mut self, ctx: &egui::Context) {
        if self.quadros.acompanhar(&self.sessao, ctx)
            && let Some(p) = &mut self.previa
        {
            p.esquecer();
        }
    }

    fn teclado(&mut self, ctx: &egui::Context) {
        // digitando numa caixa (nome, texto): as teclas são da caixa
        if ctx.egui_wants_keyboard_input() {
            return;
        }
        // Ctrl + = / Ctrl + −: zoom da timeline (como no CapCut); Ctrl + 0 ajusta o vídeo inteiro
        let (mais, menos, zero) = ctx.input(|i| {
            let c = i.modifiers.command;
            (c && (i.key_pressed(egui::Key::Equals) || i.key_pressed(egui::Key::Plus)), c && i.key_pressed(egui::Key::Minus), c && i.key_pressed(egui::Key::Num0))
        });
        if mais || menos {
            let x = self.x_do_zoom();
            self.regua.zoom_em(x, if mais { 1.4 } else { 1.0 / 1.4 });
        }
        if zero {
            self.regua_ajustada = false;
        }
        // F2: renomeia o que está escolhido (clipe ou camada do motion)
        if ctx.input(|i| i.key_pressed(egui::Key::F2)) && (self.selecionado.is_some() || self.camada_sel.is_some()) {
            self.renomear_agora = true;
        }
        let (espaco, esc, esq, dir) = ctx.input(|i| {
            (i.key_pressed(egui::Key::Space), i.key_pressed(egui::Key::Escape), i.key_pressed(egui::Key::ArrowLeft), i.key_pressed(egui::Key::ArrowRight))
        });
        if espaco {
            self.alternar_play();
        }
        // com um desenho da Caneta pela metade, o Esc só cancela o desenho; com elementos
        // escolhidos, o primeiro Esc limpa a seleção
        let digitando = ctx.egui_wants_keyboard_input();
        if esc && self.motion.is_some() && self.caneta.is_empty() && !digitando {
            if self.selecao().is_empty() {
                self.fechar_motion();
            } else {
                self.limpar_selecao();
            }
        }
        // no motion, com elementos escolhidos, as setas empurram (Shift: 10 px), como no After e
        // no Illustrator; Ctrl+setas andam de quadro em quadro
        let (cima, baixo, shift, ctrl) = ctx.input(|i| (i.key_pressed(egui::Key::ArrowUp), i.key_pressed(egui::Key::ArrowDown), i.modifiers.shift, i.modifiers.command));
        if self.motion.is_some() && !digitando && !ctrl && !self.selecao().is_empty() && (esq || dir || cima || baixo) {
            let passo = if shift { 10.0 } else { 1.0 };
            let dx = if esq { -passo } else if dir { passo } else { 0.0 };
            let dy = if cima { -passo } else if baixo { passo } else { 0.0 };
            self.empurrar_selecao(dx, dy);
            return;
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
        if self.tocando.is_some() {
            self.parar_play();
            return;
        }
        // o som abre primeiro (leva alguns milissegundos); o relógio do vídeo começa depois,
        // para os dois andarem juntos
        self.som = None;
        if !cfg!(test) {
            match som::FonteSom::da_sessao(&self.sessao).map(|f| som::Reproducao::iniciar(f, self.cursor)) {
                Some(Ok(r)) => self.som = Some(r),
                Some(Err(e)) => self.aviso = Some(format!("Tocando sem som: {e}")),
                None => {}
            }
        }
        self.tocando = Some((Instant::now(), self.cursor));
        self.cursor_do_play = self.cursor;
    }

    /// Para o play e o som (esperando a saída de som fechar).
    fn parar_play(&mut self) {
        self.tocando = None;
        self.som = None;
    }

    fn avancar_play(&mut self, ctx: &egui::Context) {
        let Some((_, _)) = self.tocando else { return };
        // a pessoa levou o cursor para outro ponto durante o play: recomeça dali (com o som)
        if self.cursor != self.cursor_do_play {
            self.parar_play();
            self.alternar_play();
        }
        let Some((inicio, de)) = self.tocando else { return };
        let mut fim = self.duracao;
        if let Some(m) = &self.motion {
            // no motion o play toca só o trecho do clipe
            fim = m.mapa.fim_clipe();
        }
        let t = Tick(de.0 + regua::tick(inicio.elapsed().as_secs_f64()).0);
        if t >= fim {
            self.cursor = fim;
            self.parar_play();
        } else {
            self.cursor = t;
            self.cursor_do_play = t;
            ctx.request_repaint();
        }
    }
}

impl eframe::App for OzVideo {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.sincronizar_formatos();
        self.acompanhar_quadros(&ctx);
        self.cuidar_do_fechamento(&ctx);
        self.atalhos_de_arquivo(&ctx);
        let titulo = self.titulo();
        if titulo != self.titulo_atual {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(titulo.clone()));
            self.titulo_atual = titulo;
        }
        if self.tela == Tela::Cortes {
            egui::CentralPanel::no_frame().frame(egui::Frame::new().fill(FUNDO)).show(ui, |ui| self.tela_cortes(ui));
            if self.tela == Tela::Cortes {
                return;
            }
        }
        if self.tela == Tela::Encoder {
            egui::CentralPanel::no_frame().frame(egui::Frame::new().fill(FUNDO)).show(ui, |ui| self.tela_encoder(ui));
            return;
        }
        if self.tela == Tela::Entrada {
            egui::CentralPanel::no_frame().frame(egui::Frame::new().fill(FUNDO)).show(ui, |ui| self.tela_entrada_v2(ui));
            self.janela_salvar_antes(&ctx);
            self.janela_configuracoes(&ctx);
            return;
        }
        self.arquivos_soltos(&ctx);
        self.acompanhar_organizador(&ctx);
        self.atalhos_motion(&ctx);
        self.acompanhar_arraste_midia(&ctx);
        let janelas_fechadas = self.exportacao.is_none() && self.pendente.is_none() && self.legendas.is_none() && self.analise.is_none() && self.janela_config.is_none() && self.janela_preset.is_none();
        if janelas_fechadas {
            self.cuidar_da_roda(&ctx);
        }
        if janelas_fechadas && self.roda.is_none() {
            self.teclado(&ctx);
            self.atalhos_de_edicao(&ctx);
        }
        self.avancar_play(&ctx);
        self.atualizar_visor(&ctx);
        if let Some((inicio, n, ultimo, saida)) = &mut self.medicao {
            let quadro = self.quadro_mostrado;
            if quadro >= 0 && quadro != *ultimo {
                *n += 1;
                *ultimo = quadro;
            }
            if inicio.elapsed().as_secs_f64() >= 5.0 {
                let fps_mostrado = *n as f64 / inicio.elapsed().as_secs_f64();
                let modo = if self.previa.is_some() { "placa de vídeo" } else { "processador" };
                let _ = std::fs::write(saida.as_path(), format!("{modo}: {fps_mostrado:.1} quadros/s mostrados (vídeo a {:.0} fps)
", self.fps));
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                self.medicao = None;
                self.pode_fechar = true;
            }
        }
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
        egui::Panel::top("topo").exact_size(56.0).frame(moldura(FUNDO)).show(ui, |ui| self.topo(ui));
        // painéis em abas: o dock sai do app enquanto desenha (as abas usam o app inteiro)
        layout::fixar_ferramentas(&mut self.dock, trilho::LARGURA_TRILHO, trilho::ALTURA_TRILHO_DEITADO);
        let mut dock = std::mem::replace(&mut self.dock, egui_dock::DockState::new(Vec::new()));
        egui::CentralPanel::no_frame().frame(egui::Frame::new().fill(FUNDO).inner_margin(egui::Margin { left: 10, right: 10, top: 0, bottom: 10 })).show(ui, |ui| {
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
        if let Some((p, lado)) = self.mover_painel.take() {
            layout::levar_para_borda(&mut self.dock, p, lado);
        }
        if let Some(p) = self.fechar_painel.take() {
            layout::alternar(&mut self.dock, p);
        }
        self.guardar_layout(&ctx);
        self.janela_exportar(&ctx);
        self.janela_fila(&ctx);
        self.janela_legendas(&ctx);
        self.janela_analise(&ctx);
        self.janela_ia(&ctx);
        self.andar_seguir_rosto(&ctx);
        self.desenhar_roda(&ctx);
        self.janela_salvar_antes(&ctx);
        self.janela_configuracoes(&ctx);
        self.janela_salvar_preset(&ctx);
        self.janela_config_projeto(&ctx);
        self.janela_script(&ctx);
    }
}

#[cfg(test)]
#[path = "testes_tela.rs"]
mod testes_tela;

// ---------------------------------------------------------------------------------------------
// Partes da tela
// ---------------------------------------------------------------------------------------------

impl OzVideo {
    /// Topo como no protótipo: marca e menu à esquerda, o projeto no meio (nome, tamanho, FPS) e
    /// Analisar/Exportar à direita.
    fn topo(&mut self, ui: &mut Ui) {
        let area = ui.max_rect();
        ui.horizontal_centered(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            let (r, _) = ui.allocate_exact_size(vec2(24.0, 24.0), Sense::hover());
            ui.painter().rect_filled(r, 7.0, DESTAQUE);
            icones::marca(ui.painter(), Rect::from_center_size(r.center(), vec2(12.0, 12.0)), FUNDO);
            ui.label(egui::RichText::new("oz vídeo").font(tema::marca(15.0)));
            ui.add_space(10.0);
            self.menu_superior(ui);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                if botao_pilula(ui, "Exportar", true, None).on_hover_text("Ctrl+M").clicked() {
                    self.abrir_exportar();
                }
                self.botao_fila(ui);
                if self.motion.is_some() {
                    if botao_pilula(ui, "Voltar à timeline", false, None).clicked() {
                        self.fechar_motion();
                    }
                } else {
                    if botao_pilula(ui, "Analisar", false, Some(icone_analisar)).on_hover_text("Nota de áudio, falas vazias, ritmo e legendas, com correções").clicked() {
                        self.abrir_analise();
                    }
                    if botao_pilula(ui, "IA", false, None).on_hover_text("Roteiro → vídeo: cole o roteiro e o Claude monta as cenas").clicked() {
                        self.abrir_ia();
                    }
                }
            });
        });
        // o projeto no centro do topo
        let centro = Rect::from_center_size(area.center(), vec2(360.0, 32.0));
        let mut c = ui.new_child(egui::UiBuilder::new().max_rect(centro).layout(egui::Layout::left_to_right(egui::Align::Center)));
        self.pilula_do_projeto(&mut c, centro);
        let r = ui.max_rect();
        ui.painter().hline(r.x_range(), r.bottom(), Stroke::new(1.0, DIVISOR));
    }

    /// Nome do projeto · tamanho · FPS (com o motion aberto: projeto › motion).
    fn pilula_do_projeto(&mut self, ui: &mut Ui, r: Rect) {
        let marca = if projeto::tem_mudancas(&self.sessao) { " •" } else { "" };
        let detalhe = self.sessao.active_sequence().map(|q| format!("{}×{} · {} FPS", q.settings.width, q.settings.height, config_projeto::fps_texto(self.fps))).unwrap_or_default();
        let p = ui.painter();
        let (texto_a, texto_b) = match &self.motion {
            None => (format!("{}{marca}", self.nome_projeto), detalhe),
            Some(m) => (format!("{} ›  {}", self.nome_projeto, m.nome), "EDITANDO MOTION".to_string()),
        };
        let ga = p.layout_no_wrap(texto_a, tema::forte(12.0), TEXTO);
        let gb = p.layout_no_wrap(texto_b, tema::mono(10.5), ROTULO);
        let caixa = Rect::from_center_size(r.center(), vec2(ga.size().x + gb.size().x + 32.0, 28.0));
        // clicar na pílula abre as Configurações do projeto (tamanho, proporção, FPS)
        let clique = ui.interact(caixa, ui.id().with("pilula_projeto"), Sense::click());
        let rotulo_pilula = format!("{} {}", ga.text(), gb.text());
        clique.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &rotulo_pilula));
        let clique = clique.on_hover_text("Configurações do projeto: tamanho, proporção e quadros por segundo");
        let p = ui.painter();
        p.rect(caixa, 14.0, if clique.hovered() { SUPERFICIE } else { Color32::TRANSPARENT }, Stroke::new(1.0, DIVISOR), StrokeKind::Inside);
        if clique.clicked() && self.motion.is_none() {
            self.abrir_config_projeto();
        }
        let y = caixa.center().y;
        let xa = caixa.left() + 12.0;
        p.galley(Pos2::new(xa, y - ga.size().y / 2.0), ga.clone(), TEXTO);
        p.galley(Pos2::new(xa + ga.size().x + 10.0, y - gb.size().y / 2.0 + 0.5), gb, ROTULO);
    }

    fn painel_esquerdo(&mut self, ui: &mut Ui) {
        if let Some(m) = &self.motion {
            rotulo(ui, &format!("ELEMENTOS DO MOTION · {}", m.faixas.len()));
            ui.add_space(6.0);
            let mut escolhida = None;
            let mut renomear = false;
            let mut acao: Option<AcaoCamada> = None;
            let fontes: Vec<IconeCamada> = m.fonte.projeto().comp(m.fonte.comp()).map(|c| c.layers.iter().map(|l| icone_da_camada(&l.source)).collect()).unwrap_or_default();
            let chaves: Vec<(bool, bool, bool)> = m.fonte.projeto().comp(m.fonte.comp()).map(|c| c.layers.iter().map(|l| (l.switches.video, l.switches.solo, l.switches.locked)).collect()).unwrap_or_default();
            let sel = self.selecao();
            let modo = Self::modo_pelo_teclado(ui, true);
            let mut trocar: Option<(usize, selecao_motion::ChaveLinha)> = None;
            let mut modo_escolha = selecao_motion::ModoSel::Unico;
            for (i, f) in m.faixas.iter().enumerate() {
                let (vis, solo, trava) = chaves.get(i).copied().unwrap_or((true, false, false));
                let linha = selecao_motion::LinhaCamada { numero: i + 1, icone: fontes.get(i).copied().unwrap_or(IconeCamada::Forma), nome: &f.nome, escolhida: sel.contains(&i), principal: self.camada_sel == Some(i), visivel: vis, solo, travada: trava };
                let (r, chave) = selecao_motion::linha_camada_motion(ui, &linha);
                if let Some(k) = chave {
                    trocar = Some((i, k));
                }
                let r = r.on_hover_text("Clique escolhe · Ctrl soma · Shift pega o intervalo · dois cliques renomeiam · botão direito: ordem e apagar");
                r.context_menu(|ui| {
                    if ui.add(egui::Button::new("Trazer para frente").shortcut_text("Ctrl+]")).clicked() {
                        acao = Some(AcaoCamada::Subir(i));
                        ui.close();
                    }
                    if ui.add(egui::Button::new("Enviar para trás").shortcut_text("Ctrl+[")).clicked() {
                        acao = Some(AcaoCamada::Descer(i));
                        ui.close();
                    }
                    ui.separator();
                    if ui.add(egui::Button::new("Renomear").shortcut_text("F2")).clicked() {
                        escolhida = Some(i);
                        renomear = true;
                        ui.close();
                    }
                    if ui.add(egui::Button::new("Duplicar").shortcut_text("Ctrl+D")).clicked() {
                        acao = Some(AcaoCamada::Duplicar(i));
                        ui.close();
                    }
                    if ui.add(egui::Button::new(if sel.len() > 1 && sel.contains(&i) { "Apagar os escolhidos" } else { "Apagar elemento" }).shortcut_text("Del")).clicked() {
                        acao = Some(AcaoCamada::Apagar(i));
                        ui.close();
                    }
                });
                if (r.clicked() || r.double_clicked()) && trocar.is_none() {
                    escolhida = Some(i);
                    modo_escolha = if r.double_clicked() { selecao_motion::ModoSel::Unico } else { modo };
                }
                renomear |= r.double_clicked();
            }
            if let Some((i, k)) = trocar {
                self.editar_motion(true, move |p, c, _| {
                    let Some(mut cfg) = oz_ponte::camadas::ler(p, c, i) else { return false };
                    match k {
                        selecao_motion::ChaveLinha::Olho => cfg.visivel = !cfg.visivel,
                        selecao_motion::ChaveLinha::Solo => cfg.solo = !cfg.solo,
                        selecao_motion::ChaveLinha::Cadeado => cfg.travada = !cfg.travada,
                    }
                    oz_ponte::camadas::escrever(p, c, i, &cfg)
                });
            } else if let Some(i) = escolhida {
                self.selecionar_camada(i, modo_escolha);
            }
            if renomear {
                self.renomear_agora = true;
            }
            if let Some(a) = acao {
                self.acao_camada(a);
                return;
            }
            // ENTRADAS PRONTAS (2×2) para o elemento escolhido
            ui.add_space(10.0);
            let r = ui.available_rect_before_wrap();
            ui.painter().hline(r.x_range(), r.top(), Stroke::new(1.0, DIVISOR));
            ui.add_space(14.0);
            rotulo(ui, "ENTRADAS PRONTAS");
            ui.add_space(10.0);
            // botões com o desenho do movimento + nome (icones_motion)
            let entrada = icones_motion::grade(ui, &oz_ponte::criar::Entrada::TODAS, 3, 56.0, |e| e.nome(), |_| false, "Refaz o começo da animação do elemento escolhido; a saída continua igual", icones_motion::entrada);
            if let (Some(e), Some(i)) = (entrada, self.camada_sel) {
                self.editar_motion(true, move |p, c, _| oz_ponte::criar::aplicar_entrada(p, c, i, e));
            }
            return;
        }
        let no_cursor: Vec<Clipe> = self.trilhas.iter().flat_map(|t| &t.clipes).filter(|c| c.inicio <= self.cursor && self.cursor < c.fim).cloned().collect();
        rotulo(ui, &format!("CAMADAS · {}", no_cursor.len()));
        ui.add_space(8.0);
        if no_cursor.is_empty() {
            ui.label(egui::RichText::new("Nada neste ponto da timeline.").color(TEXTO_FRACO));
        }
        let mut alternar = None;
        for c in no_cursor {
            let (cor, tipo) = (self.cor_do_clipe(&c), self.tipo_do_clipe(&c));
            let (r, olho) = linha_camada(ui, cor, &c.nome, tipo, self.selecionado == Some(c.id), c.ativo);
            let r = r.on_hover_text("Dois cliques para renomear");
            if r.clicked() || r.double_clicked() {
                self.selecionado = Some(c.id);
            }
            if r.double_clicked() {
                self.renomear_agora = true;
            }
            if olho {
                alternar = Some(c.id);
            }
        }
        if let Some(id) = alternar {
            // o olho liga/desliga o clipe (e o par ligado, como no FilmCraft)
            let r = self.sessao.execute("clip.enable", json!({"clips": [id.0]})).map(|_| ()).map_err(|e| e.to_string());
            self.depois_de_editar(r);
        }
        ui.add_space(12.0);
        let r = ui.available_rect_before_wrap();
        ui.painter().hline(r.x_range(), r.top(), Stroke::new(1.0, DIVISOR));
        ui.add_space(14.0);
        self.presets_de_legenda(ui);
        ui.add_space(14.0);
        ui.label(egui::RichText::new("Arraste vídeos ou arquivos .ozmotion para cá para importar.").small().color(TEXTO_FRACO));
        if let Some(a) = &self.aviso {
            ui.add_space(8.0);
            ui.label(egui::RichText::new(a).small().color(Color32::from_rgb(0xE5, 0x8A, 0x6A)));
        }
    }

    fn painel_direito(&mut self, ui: &mut Ui) {
        if self.motion.is_some() {
            self.painel_motion_direito(ui);
            return;
        }
        self.garantir_correcao(ui.ctx());
        if let Some(tr) = self.tr_ui.selecionada.filter(|_| self.selecionado.is_none()) {
            rotulo(ui, "PROPRIEDADES");
            self.painel_transicao_escolhida(ui, tr);
            return;
        }
        rotulo(ui, "PROPRIEDADES");
        let Some(c) = self.selecionado.and_then(|id| self.clipe(id)).cloned() else {
            // nada escolhido: mostra o projeto (como o After mostra a composição)
            ui.add_space(6.0);
            ui.label(egui::RichText::new(&self.nome_projeto).font(tema::forte(15.0)));
            ui.add_space(8.0);
            if let Some(q) = self.sessao.active_sequence() {
                let fr = q.settings.frame_rate;
                egui::Grid::new("props-projeto").num_columns(2).spacing(vec2(12.0, 8.0)).show(ui, |ui| {
                    campo(ui, "Tamanho", &format!("{}×{}", q.settings.width, q.settings.height));
                    campo(ui, "Quadros", &format!("{:.2} fps", fr.num as f64 / fr.den.max(1) as f64).replace(".00", "").replace('.', ","));
                    campo(ui, "Duração", &regua::timecode(self.duracao, self.fps));
                    campo(ui, "Clipes", &self.trilhas.iter().map(|t| t.clipes.len()).sum::<usize>().to_string());
                });
            }
            ui.add_space(12.0);
            if ui.button("Configurações do projeto…").on_hover_text("Proporção, resolução e quadros por segundo").clicked() {
                self.abrir_config_projeto();
            }
            ui.add_space(14.0);
            ui.label(egui::RichText::new("Escolha um clipe na timeline para editar volume, cor, velocidade e animação.").small().color(TEXTO_FRACO));
            return;
        };
        let comecar = std::mem::take(&mut self.renomear_agora);
        if let Some(novo) = nome_editavel(ui, egui::Id::new(("nome-clipe", c.id.0)), &c.nome, comecar).filter(|n| !n.is_empty()) {
            match self.sessao.execute("clip.rename", json!({"clip": c.id.0, "name": novo})) {
                Ok(_) => self.recarregar(),
                Err(e) => self.aviso = Some(e.to_string()),
            }
        }
        ui.add_space(10.0);
        egui::Grid::new("props").num_columns(2).spacing(vec2(12.0, 8.0)).show(ui, |ui| {
            campo(ui, "Tipo", c.tipo.rotulo());
            campo(ui, "Início", &regua::timecode(c.inicio, self.fps));
            campo(ui, "Fim", &regua::timecode(c.fim, self.fps));
            campo(ui, "Duração", &regua::timecode(Tick(c.fim.0 - c.inicio.0), self.fps));
        });
        ui.add_space(6.0);
        self.inspetor_em_abas(ui, &c);
    }

    fn area_visor(&mut self, ui: &mut Ui) {
        let total = ui.available_rect_before_wrap();
        ui.painter().rect_filled(total, f32::from(RAIO_PAINEL), FUNDO_VISOR);
        // barra de cima: vídeo completo / só motion (ou os formatos)
        // visor estreito (em pé, numa coluna): os controles da direita descem para uma 2ª linha
        let estreito = total.width() < 640.0;
        let barra = Rect::from_min_size(total.min, vec2(total.width(), if estreito { 84.0 } else { 48.0 }));
        let linha1 = Rect::from_min_size(barra.min, vec2(barra.width(), 48.0));
        let linha2 = if estreito { Rect::from_min_max(Pos2::new(barra.left(), barra.top() + 40.0), barra.max) } else { linha1 };
        let transporte = Rect::from_min_max(Pos2::new(total.left(), total.bottom() - 52.0), total.max);
        let palco = Rect::from_min_max(Pos2::new(total.left(), barra.bottom()), Pos2::new(total.right(), transporte.top()));

        let mut b = ui.new_child(egui::UiBuilder::new().max_rect(linha1.shrink2(vec2(16.0, 8.0))).layout(egui::Layout::left_to_right(egui::Align::Center)));
        if self.motion.is_some() {
            let mut v = self.vista;
            segmentado(&mut b, &mut v, &[(Vista::VideoCompleto, "Vídeo completo"), (Vista::SoMotion, "Só motion")]);
            self.vista = v;
        } else {
            self.abas_de_formato(&mut b);
            let principal_aberta = self.sessao.state.active_sequence.is_some_and(|a| formatos::principal_de(&self.sessao, a).is_none());
            if principal_aberta && let Some(f) = self.formatos_derivados().into_iter().next() {
                b.add_space(12.0);
                if aba(&mut b, &format!("Janela {}", f.rotulo()), self.janela_formato).on_hover_text("Mostra onde o formato corta; arraste a janela para enquadrar").clicked() {
                    self.janela_formato = !self.janela_formato;
                }
                if self.janela_formato && self.motion.is_none() {
                    b.add_space(4.0);
                    self.botao_seguir_rosto(&mut b);
                }

            }
        }

        // onde termina o que está à esquerda (o lado direito não pode encostar nele)
        let fim_esquerda = if estreito { linha2.left() } else { b.min_rect().right() };
        // zoom e qualidade, à direita da barra do visor
        let mut d = ui.new_child(egui::UiBuilder::new().max_rect(linha2.shrink2(vec2(16.0, 8.0))).layout(egui::Layout::right_to_left(egui::Align::Center)));
        // com a janela do formato à mostra, o canto direito vira "Fora do quadro" (protótipo)
        let janela_visivel = self.janela_formato
            && self.motion.is_none()
            && self.sessao.state.active_sequence.is_some_and(|a| formatos::principal_de(&self.sessao, a).is_none())
            && !self.formatos_derivados().is_empty();
        if janela_visivel {
            let mut fq = self.fora_do_quadro;
            segmentado(&mut d, &mut fq, &[(ForaDoQuadro::Escurecer, "Escurecer"), (ForaDoQuadro::Ocultar, "Ocultar"), (ForaDoQuadro::Mostrar, "Mostrar")]);
            // o rótulo só cabe com o visor largo (com "Seguir rosto" a barra fica cheia)
            if d.min_rect().left() - fim_esquerda > 120.0 {
                d.label(egui::RichText::new("Fora do quadro").size(12.0).color(TEXTO_FRACO));
            }
            self.fora_do_quadro = fq;
        } else {
            self.seletores_do_visor(&mut d);
        }

        // com a janela do formato à mostra, o resultado do formato fica numa coluna à direita
        let palco = match self.formatos_derivados().into_iter().next().filter(|_| janela_visivel) {
            Some(f) => {
                let (fw, fh) = (f.tamanho.0 as f32, f.tamanho.1 as f32);
                let largura = ((palco.height() - 70.0) * fw / fh).min(palco.width() * 0.3).max(80.0);
                let coluna = Rect::from_min_max(Pos2::new(palco.right() - largura - 24.0, palco.top()), palco.max);
                self.resultado_do_formato(ui, coluna.shrink2(vec2(12.0, 0.0)), &f);
                Rect::from_min_max(palco.min, Pos2::new(coluna.left(), palco.bottom()))
            }
            None => palco,
        };
        let mut imagem: Option<Rect> = None;
        let fonte_imagem = match self.visor_gpu {
            Some((id, (w, h))) => Some((id, [w as usize, h as usize])),
            None => self.visor.as_ref().map(|t| (t.id(), t.size())),
        };
        // tamanho na tela pelo tamanho do vídeo (não da prévia: a qualidade não muda o zoom)
        let tamanho_video = self.sessao.active_sequence().map(|q| vec2(q.settings.width as f32, q.settings.height as f32));
        if let Some((id, [w, h])) = fonte_imagem {
            let base = tamanho_video.unwrap_or(vec2(w as f32, h as f32));
            let ajuste = (palco.width() / base.x).min(palco.height() / base.y) * 0.92;
            self.zoom_e_pan_do_visor(ui, palco, ajuste);
            let escala = self.zoom_visor.unwrap_or(ajuste);
            self.zoom_mostrado = escala;
            let r = Rect::from_center_size(palco.center() + self.pan_visor, base * escala);
            ui.painter_at(palco).image(id, r, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
            if self.area_segura {
                // ação (90%) e título (80%), como nas guias de TV
                for (f, a) in [(0.9, 90), (0.8, 60)] {
                    let g = Rect::from_center_size(r.center(), r.size() * f);
                    ui.painter_at(palco).rect_stroke(g, 0.0, Stroke::new(1.0, Color32::from_white_alpha(a)), StrokeKind::Middle);
                }
            }
            for a in self.guia_rede.areas() {
                let g = Rect::from_min_max(r.lerp_inside(vec2(a[0], a[1])), r.lerp_inside(vec2(a[2], a[3])));
                let p = ui.painter_at(palco);
                p.rect_filled(g, 0.0, Color32::from_black_alpha(110));
                p.rect_stroke(g, 0.0, Stroke::new(1.0, Color32::from_rgba_unmultiplied(246, 166, 35, 150)), StrokeKind::Inside);
            }
            if self.guia_rede != crate::guias_redes::Rede::Nenhuma {
                ui.painter_at(palco).text(r.left_top() + vec2(8.0, 6.0), egui::Align2::LEFT_TOP, format!("Guia {} (aproximada)", self.guia_rede.nome()), tema::mono(10.5), Color32::from_white_alpha(170));
            }
            self.aviso_qualidade_visor(ui, palco, r);
            imagem = Some(r);
        }
        if let Some(r) = imagem.filter(|_| seletor_cor::conta_gotas_ativo(ui.ctx())) {
            // conta-gotas ligado por um seletor de cor: o clique no visor pega a cor
            self.visor_tela = Some(r);
            self.conta_gotas_no_visor(ui, r);
        } else if let Some(r) = imagem.filter(|_| self.ferramenta == Ferramenta::SelecaoDireta && self.motion.is_none()) {
            self.visor_tela = Some(r);
            self.selecao_direta_no_visor(ui, r);
        } else if let Some(r) = imagem.filter(|_| self.ferramenta == Ferramenta::Recorte && self.motion.is_none()) {
            self.visor_tela = Some(r);
            self.recorte_no_visor(ui, r);
        } else if let Some(r) = imagem.filter(|_| self.ferramenta == Ferramenta::Caneta && self.motion.is_some()) {
            self.visor_tela = Some(r);
            self.caneta_no_visor(ui, r);
        } else if let Some(r) = imagem.filter(|_| self.ferramenta != Ferramenta::Mao) {
            if self.motion.is_none() {
                self.visor_tela = Some(r);
                if !self.janela_de_formato_no_visor(ui, r) {
                    self.alcas_no_visor(ui, r);
                }
            } else {
                self.visor_tela = Some(r);
                self.alcas_no_motion(ui, r);
                self.mascaras_no_visor(ui, r);
            }
        }

        self.transporte(ui, transporte);
    }

    fn timeline(&mut self, ui: &mut Ui) {
        let area = ui.available_rect_before_wrap();
        ui.painter().hline(area.x_range(), area.top(), Stroke::new(1.0, DIVISOR));
        // timeline estreita: as ferramentas descem para uma 2ª linha (nada se sobrepõe)
        let estreita = area.width() < 900.0;
        let cabecalho_todo = Rect::from_min_size(area.min, vec2(area.width(), if estreita { 74.0 } else { 40.0 }));
        let cabecalho = Rect::from_min_size(area.min, vec2(area.width(), 40.0));
        let corpo = Rect::from_min_max(Pos2::new(area.left(), cabecalho_todo.bottom()), area.max);
        // à esquerda: TIMELINE e o tempo do cursor; à direita: Ímã e Zoom (como no protótipo)
        let titulo = match &self.motion {
            None => "TIMELINE".to_string(),
            Some(m) => format!("TIMELINE DO MOTION · {}", m.nome.to_uppercase()),
        };
        let p0 = ui.painter();
        // estreita: sem o título (o tempo e o Ímã/Zoom precisam do espaço)
        let titulo = if estreita { String::new() } else { titulo };
        let g = p0.layout_no_wrap(titulo, tema::mono(10.5), ROTULO);
        let x = cabecalho.left() + 16.0;
        p0.galley(Pos2::new(x, cabecalho.center().y - g.size().y / 2.0), g.clone(), ROTULO);
        let agora = match &self.motion {
            Some(m) => Tick((self.cursor.0 - m.mapa.inicio_clipe.0).max(0)),
            None => self.cursor,
        };
        let tc = p0.text(Pos2::new(x + g.size().x + if estreita { 0.0 } else { 14.0 }, cabecalho.center().y), Align2::LEFT_CENTER, regua::timecode(agora, self.fps), tema::mono(12.0), TEXTO);
        // ferramentas da timeline, logo depois do tempo
        let ferr = if estreita {
            Rect::from_min_max(Pos2::new(cabecalho.left() + 12.0, cabecalho.bottom() - 4.0), Pos2::new(cabecalho.right() - 12.0, cabecalho_todo.bottom()))
        } else {
            Rect::from_min_max(Pos2::new(tc.right() + 18.0, cabecalho.top()), Pos2::new(cabecalho.right() - 540.0, cabecalho.bottom()))
        };
        if ferr.width() > 200.0 {
            let mut f = ui.new_child(egui::UiBuilder::new().max_rect(ferr).layout(egui::Layout::left_to_right(egui::Align::Center)));
            self.barra_de_ferramentas_timeline(&mut f);
        }
        let barra = Rect::from_min_max(Pos2::new(if estreita { tc.right() + 12.0 } else { cabecalho.right() - 520.0 }, cabecalho.top()), Pos2::new(cabecalho.right() - 16.0, cabecalho.bottom()));
        let mut b = ui.new_child(egui::UiBuilder::new().max_rect(barra).layout(egui::Layout::right_to_left(egui::Align::Center)));
        self.barra_zoom_timeline(&mut b);
        if !estreita {
            b.label(egui::RichText::new("Zoom").size(12.0).color(TEXTO_FRACO));
        }
        b.add_space(if estreita { 8.0 } else { 14.0 });
        let mut ima = self.ima;
        if chave(&mut b, &mut ima).on_hover_text("Ímã: clipes e keyframes grudam no cursor e nas bordas").changed() {
            self.ima = ima;
        }
        b.label(egui::RichText::new("Ímã").size(12.0).color(TEXTO_FRACO));
        ui.painter().hline(area.x_range(), cabecalho_todo.bottom(), Stroke::new(1.0, DIVISOR_FRACO));

        // a coluna dos nomes tem a largura escolhida na divisória; embaixo e à direita, as barras de rolagem
        self.largura_cabeca = rolagem_timeline::limitar_cabeca(self.largura_cabeca, corpo.width());
        let cabecas = Rect::from_min_max(corpo.min, Pos2::new(corpo.left() + self.largura_cabeca, corpo.bottom()));
        let pista = Rect::from_min_max(Pos2::new(cabecas.right(), corpo.top()), Pos2::new(corpo.right() - 16.0, corpo.bottom() - rolagem_timeline::BARRA - 2.0));
        let barra_h = Rect::from_min_max(Pos2::new(pista.left(), pista.bottom() + 1.0), Pos2::new(pista.right(), pista.bottom() + 1.0 + rolagem_timeline::BARRA));
        let barra_v = Rect::from_min_max(Pos2::new(pista.right() + 3.0, pista.top() + ALTURA_REGUA), Pos2::new(pista.right() + 3.0 + rolagem_timeline::BARRA, pista.bottom()));
        self.regua.x0 = pista.left();
        self.largura_pista = pista.width();
        // nos primeiros quadros os painéis ainda acham o tamanho: o encaixe acompanha
        let assentando = ui.ctx().cumulative_frame_nr() < 8 && self.regua.inicio_seg == 0.0;
        if (!self.regua_ajustada || assentando) && self.duracao > Tick::ZERO && self.motion.is_none() {
            self.regua.px_por_seg = (pista.width() / regua::seg(self.duracao).max(1.0) as f32).clamp(4.0, 2000.0);
            self.regua.inicio_seg = 0.0;
            self.regua_ajustada = true;
        }

        let resp = ui.interact(pista, ui.id().with("pista"), Sense::click_and_drag());
        // clicar ou arrastar aqui tira o foco de caixas de texto (o Ctrl+Z volta a ser da edição)
        if resp.drag_started() || resp.clicked() {
            soltar_foco(ui.ctx());
        }
        // zoom com Ctrl + roda; rolagem com a roda
        if resp.hovered() {
            let (rolagem, zoom, ponteiro, alt, shift) = ui.input(|i| (i.smooth_scroll_delta, i.zoom_delta(), i.pointer.hover_pos(), i.modifiers.alt, i.modifiers.shift));
            // com Shift o Windows manda a roda como horizontal: vale o maior dos dois
            let roda = if rolagem.y.abs() >= rolagem.x.abs() { rolagem.y } else { rolagem.x };
            // Ctrl + roda: o egui entrega como zoom (não como rolagem)
            if zoom != 1.0 {
                self.regua.zoom_em(ponteiro.map_or(pista.center().x, |p| p.x), zoom);
            } else if alt && roda != 0.0 {
                self.altura_trilha = (self.altura_trilha * (roda / 300.0).exp()).clamp(28.0, 110.0);
            } else if shift && roda != 0.0 {
                self.rolagem_trilhas -= roda;
            } else if rolagem.x != 0.0 || rolagem.y != 0.0 {
                let d = if rolagem.x != 0.0 { rolagem.x } else { rolagem.y };
                self.regua.inicio_seg -= f64::from(d / self.regua.px_por_seg);
            }
        }

        // `p` desenha só dentro da área de clipes; `cab` só na coluna dos nomes das trilhas
        // depois do zoom e da rolagem: nunca antes do 00:00; cabendo tudo, o 00:00 encosta na esquerda (BUG-0009)
        self.regua.limitar(regua::seg(self.duracao), pista.width());
        let p = ui.painter_at(pista);
        let cab = ui.painter_at(Rect::from_min_max(corpo.min, Pos2::new(pista.left(), corpo.bottom())));
        let linhas_h = ui.painter_at(corpo);
        let regua_r = Rect::from_min_size(pista.min, vec2(pista.width(), ALTURA_REGUA));
        self.desenhar_regua(&p, regua_r);
        let mut y = regua_r.bottom();

        let ponteiro = resp.interact_pointer_pos();
        let origem = ui.input(|i| i.pointer.press_origin());
        let tolerancia_ima = if self.ima { Tick(self.regua.tempo(self.regua.x0 + 8.0).0 - self.regua.tempo(self.regua.x0).0) } else { Tick::ZERO };

        match &self.motion {
            None => {
                // 1) onde cada trilha está na tela
                let mut linhas: Vec<(String, Rect)> = Vec::new();
                let altura = self.altura_trilha;
                let visivel = pista.bottom() - y;
                let total = altura * self.trilhas.len() as f32 + 8.0;
                self.trilhas_altura = (total, visivel);
                self.rolagem_trilhas = self.rolagem_trilhas.clamp(0.0, (total - visivel).max(0.0));
                y -= self.rolagem_trilhas;
                for tr in &self.trilhas {
                    linhas.push((tr.sigla.clone(), Rect::from_min_size(Pos2::new(pista.left(), y), vec2(pista.width(), altura))));
                    y += altura;
                }
                // 2) mouse
                if resp.drag_started() {
                    self.arraste = origem.map(|o| self.comecar_arraste(o, &linhas, regua_r));
                }
                if resp.dragged()
                    && let Some(pt) = ponteiro {
                        self.continuar_arraste(pt, &linhas, tolerancia_ima);
                    }
                if resp.drag_stopped() {
                    self.terminar_arraste();
                }
                if (resp.clicked() || resp.double_clicked())
                    && let Some(pt) = ponteiro {
                        self.clique_timeline(pt, &linhas, regua_r, resp.double_clicked(), tolerancia_ima);
                    }
                self.linhas_tela = linhas.clone();
                // o ponteiro mostra o que vai acontecer: aparar na borda, mover no meio, cortar com a navalha
                if let Some(pt) = resp.hover_pos()
                    && self.arraste.is_none()
                    && let Some((c, _)) = self.clipe_em(pt, &linhas)
                {
                    resp.clone().on_hover_text_at_pointer(&c.nome);
                }
                if let Some(pt) = resp.hover_pos() {
                    let icone = match (&self.arraste, self.clipe_em(pt, &linhas)) {
                        (Some(Arraste::Clipe { .. }), _) => Some(egui::CursorIcon::PointingHand),
                        (Some(Arraste::Borda { .. }), _) => Some(egui::CursorIcon::ResizeHorizontal),
                        (_, Some(_)) if self.ferramenta == Ferramenta::Navalha => Some(egui::CursorIcon::Crosshair),
                        (_, Some((c, _))) => {
                            let (xi, xf) = (self.regua.x(c.inicio), self.regua.x(c.fim));
                            let pega = PEGA_BORDA.min((xf - xi) / 4.0);
                            Some(if (pt.x - xi).abs() <= pega || (xf - pt.x).abs() <= pega { egui::CursorIcon::ResizeHorizontal } else { egui::CursorIcon::PointingHand })
                        }
                        _ => None,
                    };
                    if let Some(i) = icone {
                        ui.ctx().set_cursor_icon(i);
                    }
                }
                // 3) desenho
                self.transicoes_tela = self
                    .trilhas
                    .iter()
                    .zip(&linhas)
                    .flat_map(|(tr, (_, linha))| tr.transicoes.iter().map(move |(a, b)| (*a, *b, *linha)))
                    .map(|(a, b, linha)| Rect::from_x_y_ranges(self.regua.x(a)..=self.regua.x(b), (linha.top() + 6.0)..=(linha.bottom() - 6.0)))
                    .collect();
                // no arraste de um clipe, o áudio ligado e os do grupo andam junto já na prévia
                let (junto, delta_junto) = match &self.arraste {
                    Some(Arraste::Clipe { id, novo_inicio, .. }) => {
                        let mut v = self.companheiros(*id);
                        if self.escolhidos().len() > 1 && self.esta_selecionado(*id) {
                            v.extend(self.escolhidos());
                        }
                        (v, self.clipe(*id).map_or(0, |c| novo_inicio.0 - c.inicio.0))
                    }
                    _ => (Vec::new(), 0),
                };
                let mut acoes_trilhas: Vec<(String, trilhas_botoes::AcaoTrilha)> = Vec::new();
                for (tr, (sigla, linha)) in self.trilhas.iter().zip(&linhas) {
                    cab.text(Pos2::new(cabecas.left() + 12.0, linha.center().y), Align2::LEFT_CENTER, sigla, tema::mono(10.5), ROTULO);
                    let usado = if cabecas.y_range().contains(linha.center().y) { self.botoes_da_trilha(ui, Rect::from_x_y_ranges(cabecas.x_range(), linha.y_range()), sigla, &mut acoes_trilhas) } else { 0.0 };
                    let nome_tr = rolagem_timeline::caber(&cab, &self.nome_da_trilha(tr), egui::FontId::proportional(12.0), cabecas.width() - 46.0 - usado);
                    cab.text(Pos2::new(cabecas.left() + 38.0, linha.center().y), Align2::LEFT_CENTER, nome_tr, egui::FontId::proportional(12.0), TEXTO_2);
                    linhas_h.hline(corpo.x_range(), linha.top(), Stroke::new(1.0, DIVISOR_FRACO));
                    for c in &tr.clipes {
                        let (mut ini, mut fim, mut destino) = (c.inicio, c.fim, *linha);
                        let mut fantasma = false;
                        match &self.arraste {
                            Some(Arraste::Clipe { id, novo_inicio, trilha, .. }) if *id == c.id => {
                                fim = Tick(novo_inicio.0 + (c.fim.0 - c.inicio.0));
                                ini = *novo_inicio;
                                destino = linhas.iter().find(|(s, _)| s == trilha).map_or(*linha, |(_, r)| *r);
                                fantasma = true;
                            }
                            Some(Arraste::Clipe { .. }) if junto.contains(&c.id) && delta_junto != 0 => {
                                ini = Tick((c.inicio.0 + delta_junto).max(0));
                                fim = Tick(ini.0 + (c.fim.0 - c.inicio.0));
                                fantasma = true;
                            }
                            Some(Arraste::Borda { id, borda, nova, .. }) if *id == c.id => {
                                if *borda == edicao::Borda::Inicio {
                                    ini = *nova;
                                } else {
                                    fim = *nova;
                                }
                                fantasma = true;
                            }
                            _ => {}
                        }
                        if fantasma {
                            // onde o clipe estava, só o contorno
                            let r0 = Rect::from_x_y_ranges(self.regua.x(c.inicio)..=self.regua.x(c.fim), (linha.top() + 5.0)..=(linha.bottom() - 5.0));
                            p.rect_stroke(r0, 5.0, Stroke::new(1.0, BORDA_FORTE), StrokeKind::Inside);
                        }
                        let r = Rect::from_x_y_ranges(self.regua.x(ini)..=self.regua.x(fim), (destino.top() + 6.0)..=(destino.bottom() - 6.0));
                        // a onda acompanha o corte: no arraste da borda do começo, a mídia corre junto
                        let fonte_ini = regua::seg(c.corte_inicio) + regua::seg(Tick(ini.0 - c.inicio.0)) * c.velocidade;
                        let picos = (c.tipo == Tipo::Audio && r.width() > 2.0).then(|| self.ondas.pedir(&self.sessao, c.item, c.trilha_som, ui.ctx())).flatten();
                        if c.agrupado && r.width() > 4.0 {
                            p.hline((r.left() + 4.0)..=(r.right() - 4.0), r.bottom() - 2.0, Stroke::new(2.0, Color32::from_white_alpha(150)));
                        }
                        let tira = self.tira_do_clipe(ui.ctx(), c, r, fonte_ini);
                        let palavras = c.arquivo_motion.as_ref().and_then(|a| self.palavras_legenda.get(a));
                        let selecionado = self.esta_selecionado(c.id) || fantasma;
                        match palavras {
                            Some(pal) => pilulas_da_legenda(&p, r, &self.regua, ini, regua::seg(c.corte_inicio), pal, self.cursor, selecionado),
                            // vídeo com miniaturas: sem nome por cima (aparece ao parar o mouse)
                            None => desenhar_clipe(&p, r, self.cor_do_clipe(c), &if !tira.is_empty() { String::new() } else if c.abaixa_na_fala { format!("{} · abaixa sozinha na fala", c.nome) } else { c.nome.clone() }, selecionado, |p, r| {
                                tira_clipe::desenhar_tira(p, &tira);
                                if let Some(picos) = &picos {
                                    onda_do_clipe(p, r, &self.regua, ini, fonte_ini, c.velocidade, picos);
                                }
                            }),
                        }
                    }
                }
                self.aplicar_acoes_trilhas(acoes_trilhas);
                self.alcas_de_audio(ui, &p, &linhas);
                if let Some(Arraste::Caixa { de, ate }) = &self.arraste {
                    let r = Rect::from_two_pos(*de, *ate);
                    p.rect(r, 2.0, Color32::from_white_alpha(18), Stroke::new(1.0, Color32::from_white_alpha(140)), StrokeKind::Inside);
                }
                self.soltar_na_timeline(ui, &p, &linhas, pista, tolerancia_ima);
            }
            Some(m) => {
                // camadas que não cabem rolam na vertical (a altura total é a do quadro anterior)
                let visivel_m = pista.bottom() - y;
                self.rolagem_trilhas = self.rolagem_trilhas.clamp(0.0, (self.trilhas_altura.0 - visivel_m).max(0.0));
                y -= self.rolagem_trilhas;
                let y0_m = y;
                // fora do clipe o motion não aparece: área escurecida
                let ini = self.regua.x(m.mapa.inicio_clipe).max(pista.left());
                let fim = self.regua.x(m.mapa.fim_clipe()).min(pista.right());
                let mut linhas_camadas: Vec<Rect> = Vec::new();
                let (proj_m, comp_m, mapa_m) = (m.fonte.projeto(), m.fonte.comp(), m.mapa);
                let sel_m = self.selecao();
                let ponteiro = ui.ctx().pointer_hover_pos();
                let nomes_camadas: Vec<String> = m.faixas.iter().map(|f| f.nome.clone()).collect();
                let mut acoes_camadas: Vec<camadas_timeline::AcaoCamada> = Vec::new();
                for (i, f) in m.faixas.iter().enumerate() {
                    let linha = Rect::from_min_size(Pos2::new(pista.left(), y), vec2(pista.width(), 34.0));
                    linhas_camadas.push(linha);
                    let escolhida = self.sel_motion.contains(&i) && self.camada_sel.is_some_and(|p| self.sel_motion.contains(&p)) || self.camada_sel == Some(i);
                    if escolhida {
                        cab.rect_filled(Rect::from_x_y_ranges(cabecas.x_range(), linha.y_range()), 0.0, SUPERFICIE_2);
                    }
                    let largura_nome = if cabecas.width() >= 250.0 { cabecas.width() - 190.0 } else { cabecas.width() - 30.0 };
                    self.cabeca_da_camada(ui, Rect::from_x_y_ranges(cabecas.x_range(), linha.y_range()), i, &nomes_camadas, &mut acoes_camadas);
                    cab.text(Pos2::new(cabecas.left() + 20.0, linha.center().y), Align2::LEFT_CENTER, rolagem_timeline::caber(&cab, &f.nome, if escolhida { tema::forte(12.5) } else { egui::FontId::proportional(12.5) }, largura_nome), if escolhida { tema::forte(12.5) } else { egui::FontId::proportional(12.5) }, if escolhida { TEXTO } else { TEXTO_2 });
                    linhas_h.hline(corpo.x_range(), linha.top(), Stroke::new(1.0, DIVISOR_FRACO));
                    let (mut ini_b, mut fim_b) = (f.inicio, f.fim);
                    if let Some(Arraste::Barra { camada, modo, delta, .. }) = &self.arraste
                        && (*camada == i || (sel_m.contains(camada) && sel_m.contains(&i)))
                    {
                        match modo {
                            ModoBarra::Inicio => ini_b = Tick((ini_b.0 + delta.0).min(fim_b.0)),
                            ModoBarra::Fim => fim_b = Tick((fim_b.0 + delta.0).max(ini_b.0)),
                            ModoBarra::Mover => {
                                ini_b = Tick(ini_b.0 + delta.0);
                                fim_b = Tick(fim_b.0 + delta.0);
                            }
                        }
                    }
                    let r = Rect::from_x_y_ranges(self.regua.x(ini_b)..=self.regua.x(fim_b), (linha.top() + 7.0)..=(linha.bottom() - 7.0));
                    let na_selecao = sel_m.contains(&i);
                    p.rect(r, 5.0, if na_selecao { SELECIONADO } else { MOTION_BARRA }, Stroke::new(1.0, if na_selecao { TEXTO_FRACO } else { MOTION_BORDA }), StrokeKind::Inside);
                    if na_selecao {
                        // pegadores de aparar nas pontas
                        for x in [r.left() + 3.0, r.right() - 3.0] {
                            p.rect_filled(Rect::from_center_size(Pos2::new(x, r.center().y), vec2(3.0, r.height() - 8.0)), 1.0, TEXTO_FRACO);
                        }
                    }
                    if let Some(h) = ponteiro
                        && linha.contains(h)
                        && self.arraste.is_none()
                        && ((h.x - r.left()).abs() <= 6.0 || (h.x - r.right()).abs() <= 6.0)
                    {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
                    }
                    for k in &f.keyframes {
                        let mut t = *k;
                        let selecionado = self.keys_sel.contains(&(i, *k));
                        if let Some(Arraste::Keyframe { de, para, .. }) = &self.arraste
                            && selecionado
                        {
                            t = Tick(k.0 + para.0 - de.0);
                            p.circle_stroke(Pos2::new(self.regua.x(*k), linha.center().y), 4.0, Stroke::new(1.0, BORDA_FORTE));
                        }
                        losango(&p, Pos2::new(self.regua.x(t), linha.center().y), if selecionado { GUIA } else { DESTAQUE });
                    }
                    y += 34.0;
                    // a camada escolhida abre uma sub-linha por propriedade animada (protótipo)
                    if camadas_timeline::aberta(ui, i) {
                        y += self.linhas_abertas(ui, &p, &cab, &linhas_h, cabecas, pista, corpo.x_range(), y, i, &nomes_camadas, &mut acoes_camadas);
                    } else if escolhida {
                        for prop in Prop::TODAS {
                            let ks = propriedades::keys(proj_m, comp_m, i, prop, &mapa_m);
                            if ks.is_empty() {
                                continue;
                            }
                            let sub = Rect::from_min_size(Pos2::new(pista.left(), y), vec2(pista.width(), 28.0));
                            linhas_h.hline(corpo.x_range(), sub.top(), Stroke::new(1.0, DIVISOR_FRACO));
                            cab.text(Pos2::new(cabecas.left() + 32.0, sub.center().y), Align2::LEFT_CENTER, prop.nome(), egui::FontId::proportional(12.0), TEXTO_FRACO);
                            for k in ks {
                                losango_pequeno(&p, Pos2::new(self.regua.x(k), sub.center().y));
                            }
                            y += 28.0;
                        }
                    }
                }
                let camadas_tela = linhas_camadas.clone();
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
                self.trilhas_altura = (audio.bottom() + 8.0 - y0_m, visivel_m);

                let sombra = Color32::from_black_alpha(150);
                p.rect_filled(Rect::from_x_y_ranges(pista.left()..=ini, regua_r.bottom()..=y), 0.0, sombra);
                p.rect_filled(Rect::from_x_y_ranges(fim..=pista.right(), regua_r.bottom()..=y), 0.0, sombra);
                for x in [self.regua.x(m.mapa.inicio_clipe), self.regua.x(m.mapa.fim_clipe())] {
                    p.vline(x, regua_r.top()..=audio.bottom(), Stroke::new(1.0, COR_MOTION));
                }
                p.rect_stroke(referencia, 4.0, Stroke::new(1.5, COR_MOTION), StrokeKind::Outside);

                self.camadas_tela = camadas_tela;
                self.aplicar_acoes_camadas(ui, acoes_camadas);
                self.alcas_duracao_motion(ui, Rect::from_x_y_ranges(pista.x_range(), regua_r.top()..=pista.bottom()));
                if let Some(Arraste::Caixa { de, ate }) = &self.arraste {
                    let r = Rect::from_two_pos(*de, *ate);
                    p.rect(r, 2.0, Color32::from_white_alpha(18), Stroke::new(1.0, Color32::from_white_alpha(140)), StrokeKind::Inside);
                }
                // mouse: arrastar o losango move o keyframe; o resto move o cursor
                if resp.drag_started() {
                    let shift = ui.input(|i| i.modifiers.shift);
                    self.arraste = Some(match origem.and_then(|o| self.comecar_arraste_keyframe(o, &linhas_camadas)) {
                        Some(Arraste::Keyframe { camada, de, para, guia }) => {
                            // pegar um losango fora da seleção seleciona só ele (Shift soma)
                            if !self.keys_sel.contains(&(camada, de)) {
                                if !shift {
                                    self.keys_sel.clear();
                                }
                                self.keys_sel.push((camada, de));
                            }
                            Arraste::Keyframe { camada, de, para, guia }
                        }
                        Some(Arraste::Barra { camada, modo, de, delta }) => {
                            if !self.selecao().contains(&camada) {
                                self.selecionar_camada(camada, selecao_motion::ModoSel::Unico);
                            }
                            self.keys_sel.clear();
                            Arraste::Barra { camada, modo, de, delta }
                        }
                        _ => match origem {
                            Some(o) if o.y > regua_r.bottom() && linhas_camadas.iter().any(|r| o.y <= r.bottom()) => {
                                if !shift {
                                    self.keys_sel.clear();
                                }
                                Arraste::Caixa { de: o, ate: o }
                            }
                            _ => Arraste::Cursor,
                        },
                    });
                }
                if resp.dragged()
                    && let Some(pt) = ponteiro {
                        self.continuar_arraste(pt, &[], tolerancia_ima);
                    }
                if resp.drag_stopped() {
                    self.terminar_arraste();
                }
                if resp.clicked()
                    && let Some(pt) = ponteiro
                {
                    let shift = ui.input(|i| i.modifiers.shift);
                    match self.comecar_arraste_keyframe(pt, &linhas_camadas) {
                        Some(Arraste::Keyframe { camada, de, .. }) => {
                            if !shift {
                                self.keys_sel.clear();
                            }
                            if let Some(i) = self.keys_sel.iter().position(|k| *k == (camada, de)) {
                                self.keys_sel.remove(i);
                            } else {
                                self.keys_sel.push((camada, de));
                            }
                            self.camada_sel = Some(camada);
                        }
                        _ => {
                            if !shift {
                                self.keys_sel.clear();
                            }
                            self.cursor = Tick(self.regua.tempo(pt.x).0.clamp(0, self.duracao.0));
                            if let Some(i) = self.camadas_tela.iter().position(|r| r.y_range().contains(pt.y)) {
                                let modo = Self::modo_pelo_teclado(ui, true);
                                // Shift na timeline já soma keyframes: para camadas, Ctrl soma
                                let modo = if shift && modo == selecao_motion::ModoSel::Faixa { selecao_motion::ModoSel::Faixa } else { modo };
                                self.selecionar_camada(i, modo);
                            }
                        }
                    }
                }
            }
        }

        if let Some(m) = &self.motion
            && !self.trilhas.iter().flat_map(|t| &t.clipes).any(|c| c.id == m.clip) {
                self.fechar_motion();
            }

        // transições: faixa riscada por cima do corte (como no Premiere)
        if self.motion.is_none() {
            for r in &self.transicoes_tela {
                desenhar_transicao(&p, *r);
            }
            self.transicoes_na_timeline(ui, &p);
        }
        // trilhas roladas para cima passam por baixo da régua: ela é desenhada de novo por cima
        if self.rolagem_trilhas > 0.0 {
            p.rect_filled(regua_r, 0.0, PAINEL);
            self.desenhar_regua(&p, regua_r);
            ui.painter().rect_filled(Rect::from_min_max(Pos2::new(corpo.left(), regua_r.top()), Pos2::new(pista.left(), regua_r.bottom())), 0.0, PAINEL);
        }
        // guia do ímã
        if let Some(g) = self.arraste.as_ref().and_then(Arraste::guia) {
            p.vline(self.regua.x(g), regua_r.top()..=corpo.bottom(), Stroke::new(1.0, GUIA));
        }

        // cursor
        let x = self.regua.x(self.cursor);
        if pista.x_range().contains(x) {
            p.vline(x, regua_r.top()..=corpo.bottom(), Stroke::new(1.0, CURSOR));
            p.rect_filled(Rect::from_center_size(Pos2::new(x, regua_r.top() + 10.0), vec2(11.0, 14.0)), CornerRadius { nw: 3, ne: 3, sw: 6, se: 6 }, CURSOR);
        }
        // barras de rolagem e a divisória dos nomes (por cima da área de clipes: ganham o mouse)
        self.barra_tempo(ui, barra_h, pista.width());
        let (total, visivel) = self.trilhas_altura;
        self.barra_trilhas(ui, barra_v, total, visivel);
        self.roda_nas_cabecas(ui, cabecas);
        if self.motion.is_none() {
            self.marcadores_na_regua(ui, regua_r);
        }
        self.divisoria_cabeca(ui, corpo, cabecas.right());
        self.tela_rolagem = [barra_h, barra_v, Rect::from_x_y_ranges(cabecas.right()..=cabecas.right(), corpo.y_range())];
        self.menu_de_contexto(ui, Rect::from_min_max(Pos2::new(corpo.left(), regua_r.bottom()), corpo.max));
    }

    fn desenhar_regua(&self, p: &egui::Painter, r: Rect) {
        if let Some(m) = &self.motion {
            // quadro a quadro, do começo do motion (0f, 10f, 20f…), como no protótipo
            let px_quadro = self.regua.px_por_seg / self.fps as f32;
            let passo = [1, 2, 5, 10, 15, 30, 60, 120, 300].into_iter().find(|q| *q as f32 * px_quadro >= 56.0).unwrap_or(600) as i64;
            let ini = regua::seg(m.mapa.inicio_clipe);
            let primeiro = (((self.regua.inicio_seg - ini) * self.fps) / passo as f64).floor() as i64;
            let ultimo = (((self.regua.inicio_seg + f64::from(r.width() / self.regua.px_por_seg) - ini) * self.fps) / passo as f64).ceil() as i64;
            for k in primeiro..=ultimo {
                let q = k * passo;
                let x = self.regua.x(regua::tick(ini + q as f64 / self.fps));
                if !r.x_range().contains(x) {
                    continue;
                }
                // antes do começo do motion não há tempo: sem números negativos (anotação do dono)
                if q < 0 {
                    continue;
                }
                p.vline(x, (r.top() + 6.0)..=(r.top() + 19.0), Stroke::new(1.0, Color32::from_gray(0x2A)));
                p.text(Pos2::new(x + 4.0, r.top() + 6.0), Align2::LEFT_TOP, format!("{q}f"), tema::mono(10.0), ROTULO);
            }
            // fora do motion a régua fica escurecida, como as linhas
            let comeco = self.regua.x(m.mapa.inicio_clipe);
            if comeco > r.left() {
                p.rect_filled(Rect::from_x_y_ranges(r.left()..=comeco.min(r.right()), r.y_range()), 0.0, Color32::from_black_alpha(110));
            }
            let final_m = self.regua.x(m.mapa.fim_clipe());
            if final_m < r.right() {
                p.rect_filled(Rect::from_x_y_ranges(final_m.max(r.left())..=r.right(), r.y_range()), 0.0, Color32::from_black_alpha(110));
            }
            let a = self.regua.x(m.mapa.inicio_clipe).max(r.left());
            let b = self.regua.x(m.mapa.fim_clipe()).min(r.right());
            if b > a {
                p.rect_filled(Rect::from_x_y_ranges(a..=b, (r.top() + 1.0)..=(r.top() + 3.0)), 1.0, COR_MOTION);
            }
            return;
        }
        let passo = self.regua.passo_marcas();
        let primeiro = (self.regua.inicio_seg / passo).floor() as i64;
        let ultimo = ((self.regua.inicio_seg + f64::from(r.width() / self.regua.px_por_seg)) / passo).ceil() as i64;
        for i in primeiro.max(0)..=ultimo {
            let s = i as f64 * passo;
            let x = self.regua.x(regua::tick(s));
            if !r.x_range().contains(x) {
                continue;
            }
            p.vline(x, (r.top() + 6.0)..=(r.top() + 19.0), Stroke::new(1.0, Color32::from_gray(0x2A)));
            p.text(Pos2::new(x + 4.0, r.top() + 6.0), Align2::LEFT_TOP, regua::rotulo(s), tema::mono(10.0), ROTULO);
        }
        // marcadores (M): alfinete colorido na base da régua
        self.desenhar_marcadores(p, r);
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

/// Clipe na timeline; `dentro` desenha por cima do fundo e por baixo do nome (a onda do áudio).
fn desenhar_clipe(p: &egui::Painter, r: Rect, cor: Color32, nome: &str, selecionado: bool, dentro: impl FnOnce(&egui::Painter, Rect)) {
    if r.width() < 1.0 {
        return;
    }
    let (fundo, texto) = paleta_clipe(cor);
    let borda = if selecionado { Stroke::new(1.5, DESTAQUE) } else { Stroke::new(1.0, cor) };
    p.rect_filled(r, 6.0, fundo);
    dentro(&p.with_clip_rect(r.shrink(1.0).intersect(p.clip_rect())), r);
    p.rect_stroke(r, 6.0, borda, StrokeKind::Inside);
    if r.width() > 30.0 && !nome.is_empty() {
        let max = ((r.width() - 16.0) / 6.2) as usize;
        let galeria = p.layout_no_wrap(cortar(nome, max), egui::FontId::proportional(11.0), texto);
        // o nome fica numa faixa no alto do clipe; a onda e as alças ocupam o resto
        let pos = Pos2::new(r.left() + 8.0, r.top() + 2.0);
        // fundo do nome: legível em cima da onda
        p.rect_filled(Rect::from_min_size(pos - vec2(3.0, 0.0), galeria.size() + vec2(6.0, 0.0)), 3.0, fundo.gamma_multiply(0.9));
        p.galley(pos, galeria, texto);
    }
}

/// Onda de um clipe de áudio: em cada coluna de pixel, o pico do trecho da mídia que ela cobre
/// (`fonte_ini` = segundo da mídia no começo do clipe na tela).
fn onda_do_clipe(p: &egui::Painter, r: Rect, regua: &Regua, inicio: Tick, fonte_ini: f64, velocidade: f64, picos: &[f32]) {
    let cor = Color32::from_rgba_unmultiplied(0xB4, 0xB4, 0xBA, 150);
    let meio = r.center().y + 1.5;
    let altura = r.height() / 2.0 - 3.0;
    let por_seg = ondas::PONTOS_POR_SEG;
    let x0 = r.left().max(p.clip_rect().left());
    let x1 = r.right().min(p.clip_rect().right());
    let mut x = x0.floor();
    while x < x1 {
        let t = |x: f32| fonte_ini + (regua::seg(regua.tempo(x)) - regua::seg(inicio)) * velocidade;
        let a = (t(x) * por_seg).floor().max(0.0) as usize;
        let b = ((t(x + 1.0) * por_seg).ceil().max(0.0) as usize).max(a + 1).min(picos.len());
        if a < b {
            let pico = picos[a..b].iter().cloned().fold(0.0, f32::max);
            // em decibéis: de −48 dB (nada) a 0 dB (cheio), para som baixo também aparecer
            let db = 20.0 * pico.max(1e-6).log10();
            let h = (((db + 48.0) / 48.0).clamp(0.0, 1.0) * altura).max(0.5);
            p.vline(x + 0.5, (meio - h)..=(meio + h), Stroke::new(1.0, cor));
        }
        x += 1.0;
    }
}

/// Onda espelhada (para cima e para baixo do centro): em cada coluna de pixel, o pico do trecho
/// de tempo que ela cobre.
fn desenhar_onda(p: &egui::Painter, r: Rect, regua: &Regua, onda: &[f32], fim_video: f32) {
    let por_seg = f64::from(PONTOS_ONDA_POR_SEG);
    let cor = Color32::from_rgb(0x8A, 0x8A, 0x92);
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

/// Fundo do item escolhido (abas, segmentados, ferramenta): discreto, o texto é que fica branco.
const ESCOLHIDO: Color32 = Color32::from_rgb(0x2B, 0x2B, 0x2B);

fn aba(ui: &mut Ui, texto: &str, ativa: bool) -> egui::Response {
    let (fundo, cor) = if ativa { (ESCOLHIDO, Color32::WHITE) } else { (Color32::TRANSPARENT, TEXTO_FRACO) };
    let stroke = if ativa { Stroke::NONE } else { Stroke::new(1.0, DIVISOR) };
    ui.add(egui::Button::new(egui::RichText::new(texto).size(11.5).color(cor)).fill(fundo).stroke(stroke))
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
pub(crate) fn abrir_exemplo(s: &mut Session, cache: &std::path::Path) -> Result<(), String> {
    s.execute("file.openDemoProject", json!({})).map_err(|e| e.to_string())?;
    oz_motor::religar_motions(s);
    let p = effectcraft_engine::demo::demo_project();
    let comp = p.items.values().find(|i| i.name == "Lower Third" && p.comp(i.id).is_some()).map(|i| i.id).ok_or("demo sem tarja")?;
    let pasta = cache.join("exemplo");
    std::fs::create_dir_all(&pasta).map_err(|e| e.to_string())?;
    static CONTADOR: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let n = CONTADOR.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let arq = if n == 0 && !cfg!(test) { pasta.join("Tarja.ozmotion") } else { pasta.join(format!("Tarja-{}-{n}.ozmotion", std::process::id())) };
    std::fs::write(&arq, oz_ponte::escrever_arquivo(&p, comp)).map_err(|e| e.to_string())?;
    s.execute("graphics.newFromFile", json!({"path": arq.to_string_lossy(), "time": regua::tick(3.0).0})).map_err(|e| e.to_string())?;
    Ok(())
}

// ---------------------------------------------------------------------------------------------
// Edição com o mouse e o teclado
// ---------------------------------------------------------------------------------------------

/// Distância, em pixels, da borda de um clipe que conta como "pegar a borda" (aparar).
const PEGA_BORDA: f32 = 6.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ferramenta {
    Selecao,
    Navalha,
    /// Arrasta a imagem do visor (H).
    Mao,
    /// Recorta as bordas do clipe no visor.
    Recorte,
    /// Clique num motion no visor: abre o motion com o elemento clicado escolhido (A).
    SelecaoDireta,
    /// Desenha uma forma livre no motion aberto, ponto a ponto (P).
    Caneta,
}

/// O que está sendo arrastado agora. O comando só vai para o FilmCraft quando o mouse solta;
/// até lá a timeline só mostra a prévia.
enum Arraste {
    Cursor,
    Clipe { id: ClipId, desloc: Tick, novo_inicio: Tick, trilha: String, guia: Option<Tick> },
    Borda { id: ClipId, borda: edicao::Borda, original: Tick, nova: Tick, guia: Option<Tick> },
    Keyframe { camada: usize, de: Tick, para: Tick, guia: Option<Tick> },
    /// Caixa de seleção de keyframes (arrastar num espaço vazio da timeline do motion).
    Caixa { de: Pos2, ate: Pos2 },
    /// Barra de uma camada do motion: aparar o começo ou o fim, ou deslizar inteira.
    Barra { camada: usize, modo: ModoBarra, de: Tick, delta: Tick },
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ModoBarra {
    Inicio,
    Fim,
    Mover,
}

impl Arraste {
    fn guia(&self) -> Option<Tick> {
        match self {
            Arraste::Clipe { guia, .. } | Arraste::Borda { guia, .. } | Arraste::Keyframe { guia, .. } => *guia,
            Arraste::Cursor | Arraste::Caixa { .. } | Arraste::Barra { .. } => None,
        }
    }
}

impl OzVideo {
    /// Os clipes que andam junto com `id` quando ele é arrastado: o áudio/vídeo ligado e os do
    /// mesmo grupo.
    fn companheiros(&self, id: ClipId) -> Vec<ClipId> {
        let Some(q) = self.sessao.active_sequence() else { return Vec::new() };
        let Some((_, c)) = q.find_item(id) else { return Vec::new() };
        let (link, grupo) = (c.link, c.group);
        q.all_tracks()
            .flat_map(|t| t.items.iter())
            .filter(|i| i.id != id && ((link.is_some() && i.link == link) || (grupo.is_some() && i.group == grupo)))
            .map(|i| i.id)
            .collect()
    }

    /// Clipe (e trilha) sob um ponto da tela.
    fn clipe_em(&self, pt: Pos2, linhas: &[(String, Rect)]) -> Option<(Clipe, Rect)> {
        let (sigla, linha) = linhas.iter().find(|(_, r)| r.y_range().contains(pt.y))?;
        let tr = self.trilhas.iter().find(|t| &t.sigla == sigla)?;
        tr.clipes.iter().find(|c| (self.regua.x(c.inicio)..=self.regua.x(c.fim)).contains(&pt.x)).map(|c| (c.clone(), *linha))
    }

    /// Bordas de todos os clipes (menos `exceto`), o cursor e o começo do vídeo: os alvos do ímã.
    fn alvos_ima(&self, exceto: Option<ClipId>) -> Vec<Tick> {
        let mut v = vec![Tick::ZERO, self.cursor];
        v.extend(edicao::marcadores(&self.sessao).into_iter().map(|(t, _)| t));
        v.extend(self.alvos_batida());
        for c in self.trilhas.iter().flat_map(|t| &t.clipes).filter(|c| Some(c.id) != exceto) {
            v.push(c.inicio);
            v.push(c.fim);
        }
        v
    }

    fn comecar_arraste(&mut self, o: Pos2, linhas: &[(String, Rect)], regua_r: Rect) -> Arraste {
        if o.y <= regua_r.bottom() || self.ferramenta == Ferramenta::Navalha {
            return Arraste::Cursor;
        }
        let Some((c, _)) = self.clipe_em(o, linhas) else {
            // espaço vazio das trilhas: caixa de seleção (Shift/Ctrl somam ao que já está escolhido)
            if linhas.iter().any(|(_, r)| o.y <= r.bottom()) || o.y > regua_r.bottom() {
                let somar = self.ctx_ultimo.input(|i| i.modifiers.shift || i.modifiers.command);
                if !somar {
                    self.selecao.clear();
                    self.selecionado = None;
                }
                return Arraste::Caixa { de: o, ate: o };
            }
            return Arraste::Cursor;
        };
        // pegar um clipe que já está numa seleção de vários mantém a seleção (todos andam juntos)
        if self.escolhidos().len() > 1 && self.esta_selecionado(c.id) {
            self.selecionado = Some(c.id);
        } else {
            self.selecionar(c.id);
        }
        let (xi, xf) = (self.regua.x(c.inicio), self.regua.x(c.fim));
        // clipe curto na tela: o meio sempre move, para não virar só borda
        let pega = PEGA_BORDA.min((xf - xi) / 4.0);
        if (o.x - xi).abs() <= pega {
            return Arraste::Borda { id: c.id, borda: edicao::Borda::Inicio, original: c.inicio, nova: c.inicio, guia: None };
        }
        if (xf - o.x).abs() <= pega {
            return Arraste::Borda { id: c.id, borda: edicao::Borda::Fim, original: c.fim, nova: c.fim, guia: None };
        }
        let trilha = linhas.iter().find(|(_, r)| r.y_range().contains(o.y)).map(|(s, _)| s.clone()).unwrap_or_default();
        Arraste::Clipe { id: c.id, desloc: Tick(self.regua.tempo(o.x).0 - c.inicio.0), novo_inicio: c.inicio, trilha, guia: None }
    }

    fn comecar_arraste_keyframe(&self, o: Pos2, linhas: &[Rect]) -> Option<Arraste> {
        let m = self.motion.as_ref()?;
        let camada = linhas.iter().position(|r| r.y_range().contains(o.y))?;
        let f = m.faixas.get(camada)?;
        if let Some(k) = f.keyframes.iter().copied().find(|k| (self.regua.x(*k) - o.x).abs() <= 6.0) {
            return Some(Arraste::Keyframe { camada, de: k, para: k, guia: None });
        }
        // a barra da camada: pelas pontas apara, pelo meio desliza (como no After)
        let (x0, x1) = (self.regua.x(f.inicio), self.regua.x(f.fim));
        // só na altura da barra: a faixa fina em cima e embaixo dela começa a caixa de seleção
        let linha = linhas[camada];
        if o.x < x0 - 5.0 || o.x > x1 + 5.0 || o.y < linha.top() + 7.0 || o.y > linha.bottom() - 7.0 {
            return None;
        }
        let modo = if (o.x - x0).abs() <= 6.0 {
            ModoBarra::Inicio
        } else if (o.x - x1).abs() <= 6.0 {
            ModoBarra::Fim
        } else {
            ModoBarra::Mover
        };
        Some(Arraste::Barra { camada, modo, de: self.regua.tempo(o.x), delta: Tick(0) })
    }

    fn continuar_arraste(&mut self, pt: Pos2, linhas: &[(String, Rect)], tolerancia: Tick) {
        let t = self.regua.tempo(pt.x);
        let alvos_keyframe = self.alvos_keyframe();
        match self.arraste.take() {
            Some(Arraste::Cursor) | None => {
                self.cursor = Tick(t.0.clamp(0, self.duracao.0));
                self.arraste = Some(Arraste::Cursor);
            }
            Some(Arraste::Clipe { id, desloc, trilha, .. }) => {
                let dur = self.clipe(id).map_or(0, |c| c.fim.0 - c.inicio.0);
                let bruto = Tick((t.0 - desloc.0).max(0));
                let alvos = self.alvos_ima(Some(id));
                // gruda pelo começo; se o começo não grudar, tenta pelo fim
                let (ini, guia) = match edicao::imantar(bruto, &alvos, tolerancia) {
                    (i, Some(g)) => (i, Some(g)),
                    _ => match edicao::imantar(Tick(bruto.0 + dur), &alvos, tolerancia) {
                        (f, Some(g)) => (Tick((f.0 - dur).max(0)), Some(g)),
                        _ => (bruto, None),
                    },
                };
                // troca de trilha só entre trilhas do mesmo tipo (vídeo com vídeo, áudio com áudio)
                let sob = linhas.iter().find(|(_, r)| r.y_range().contains(pt.y)).map(|(s, _)| s.clone());
                let trilha = match sob {
                    Some(s) if s.chars().next() == trilha.chars().next() => s,
                    _ => trilha,
                };
                self.arraste = Some(Arraste::Clipe { id, desloc, novo_inicio: ini, trilha, guia });
            }
            Some(Arraste::Borda { id, borda, original, .. }) => {
                let (nova, guia) = edicao::imantar(Tick(t.0.max(0)), &self.alvos_ima(Some(id)), tolerancia);
                let c = self.clipe(id).cloned();
                // não deixa o clipe virar do avesso
                let nova = match (borda, c) {
                    (edicao::Borda::Inicio, Some(c)) => Tick(nova.0.min(c.fim.0 - regua::tick(1.0 / self.fps).0)),
                    (edicao::Borda::Fim, Some(c)) => Tick(nova.0.max(c.inicio.0 + regua::tick(1.0 / self.fps).0)),
                    _ => nova,
                };
                self.arraste = Some(Arraste::Borda { id, borda, original, nova, guia });
            }
            Some(Arraste::Keyframe { camada, de, .. }) => {
                let (para, guia) = edicao::imantar(t, &alvos_keyframe, tolerancia);
                self.arraste = Some(Arraste::Keyframe { camada, de, para, guia });
            }
            Some(Arraste::Caixa { de, .. }) => {
                self.arraste = Some(Arraste::Caixa { de, ate: pt });
            }
            Some(Arraste::Barra { camada, modo, de, .. }) => {
                // encaixa no quadro do vídeo
                let q = regua::tick(1.0 / self.fps).0.max(1);
                let d = ((t.0 - de.0) as f64 / q as f64).round() as i64 * q;
                self.arraste = Some(Arraste::Barra { camada, modo, de, delta: Tick(d) });
            }
        }
    }

    /// No motion, o keyframe gruda no cursor, no começo/fim do clipe e nos outros keyframes.
    fn alvos_keyframe(&self) -> Vec<Tick> {
        let Some(m) = &self.motion else { return Vec::new() };
        let mut v = vec![self.cursor, m.mapa.inicio_clipe, m.mapa.fim_clipe()];
        for f in &m.faixas {
            v.extend(f.keyframes.iter().copied());
        }
        v
    }

    fn terminar_arraste(&mut self) {
        let resultado = match self.arraste.take() {
            Some(Arraste::Clipe { id, novo_inicio, .. }) if self.escolhidos().len() > 1 && self.esta_selecionado(id) => {
                // seleção de vários: todos andam o mesmo tanto, cada um na sua trilha
                let delta = self.clipe(id).map_or(0, |c| novo_inicio.0 - c.inicio.0);
                let todos = self.escolhidos();
                edicao::mover_varios(&mut self.sessao, &todos, Tick(delta))
            }
            Some(Arraste::Clipe { id, novo_inicio, trilha, .. }) => {
                let c = self.clipe(id).cloned();
                let mesma_trilha = c.as_ref().and_then(|_| edicao::trilha_do_clipe(&self.sessao, id)).is_some_and(|t| t == trilha);
                if c.is_some_and(|c| c.inicio == novo_inicio) && mesma_trilha {
                    Ok(())
                } else {
                    edicao::mover(&mut self.sessao, id, novo_inicio, Some(&trilha))
                }
            }
            Some(Arraste::Borda { id, borda, original, nova, .. }) => edicao::aparar(&mut self.sessao, id, borda, Tick(nova.0 - original.0)),
            Some(Arraste::Keyframe { camada, de, para, .. }) => {
                let delta = para.0 - de.0;
                let mut grupo = self.keys_sel.clone();
                if !grupo.contains(&(camada, de)) {
                    grupo = vec![(camada, de)];
                }
                // andando para a direita, move primeiro os de trás (e vice-versa) para um não cair em cima do outro
                grupo.sort_by_key(|(_, t)| if delta > 0 { -t.0 } else { t.0 });
                let g = grupo.clone();
                self.editar_motion(true, move |projeto, comp, mapa| {
                    let mut n = 0;
                    for (c, t) in &g {
                        n += oz_ponte::timeline_motion::mover_keyframes(projeto, comp, *c, mapa, *t, Tick(t.0 + delta));
                    }
                    n > 0
                });
                self.keys_sel = grupo.into_iter().map(|(c, t)| (c, Tick(t.0 + delta))).collect();
                return;
            }
            Some(Arraste::Barra { camada, modo, delta, .. }) => {
                if delta.0 == 0 {
                    return;
                }
                let sel = self.selecao();
                let alvos = if sel.contains(&camada) { sel } else { vec![camada] };
                let faixas: Vec<(usize, Tick, Tick)> = alvos.iter().filter_map(|i| self.motion.as_ref().and_then(|m| m.faixas.get(*i)).map(|f| (*i, f.inicio, f.fim))).collect();
                self.editar_motion(true, move |p, c, mp| {
                    let mut ok = false;
                    for (i, ini, fim) in &faixas {
                        ok |= match modo {
                            ModoBarra::Inicio => oz_ponte::barras::aparar(p, c, *i, mp, Some(Tick(ini.0 + delta.0)), None),
                            ModoBarra::Fim => oz_ponte::barras::aparar(p, c, *i, mp, None, Some(Tick(fim.0 + delta.0))),
                            ModoBarra::Mover => oz_ponte::barras::deslizar(p, c, *i, delta).0 != 0,
                        };
                    }
                    ok
                });
                return;
            }
            Some(Arraste::Caixa { de, ate }) => {
                let r = Rect::from_two_pos(de, ate);
                if self.motion.is_none() {
                    self.selecionar_caixa(r, true);
                    return;
                }
                if let Some(m) = &self.motion {
                    for (i, linha) in self.camadas_tela.iter().enumerate() {
                        if !linha.y_range().intersects(r.y_range()) {
                            continue;
                        }
                        for k in m.faixas.get(i).map(|f| f.keyframes.as_slice()).unwrap_or(&[]) {
                            if r.x_range().contains(self.regua.x(*k)) && !self.keys_sel.contains(&(i, *k)) {
                                self.keys_sel.push((i, *k));
                            }
                        }
                    }
                }
                return;
            }
            Some(Arraste::Cursor) | None => return,
        };
        self.depois_de_editar(resultado);
    }

    fn clique_timeline(&mut self, pt: Pos2, linhas: &[(String, Rect)], regua_r: Rect, duplo: bool, tolerancia: Tick) {
        self.shift_no_clique = self.ctx_ultimo.input(|i| i.modifiers.shift);
        if pt.y <= regua_r.bottom() {
            let t = Tick(self.regua.tempo(pt.x).0.clamp(0, self.duracao.0));
            let marcas: Vec<Tick> = edicao::marcadores(&self.sessao).into_iter().map(|(m, _)| m).collect();
            self.cursor = edicao::imantar(t, &marcas, Tick(self.regua.tempo(self.regua.x0 + 6.0).0 - self.regua.tempo(self.regua.x0).0)).0;
            return;
        }
        let Some((c, _)) = self.clipe_em(pt, linhas) else {
            self.selecionado = None;
            self.selecao.clear();
            self.cursor = Tick(self.regua.tempo(pt.x).0.clamp(0, self.duracao.0));
            return;
        };
        if duplo {
            self.selecionar(c.id);
            if c.tipo == Tipo::Motion {
                self.abrir_motion(c.id);
            } else if matches!(self.sessao.project.item(c.item).map(|i| &i.kind), Some(filmcraft_project::ItemKind::Sequence(_))) {
                // o vídeo principal dentro de um formato: dois cliques abrem a principal
                self.abrir_formato(c.item);
            }
            return;
        }
        match self.ferramenta {
            Ferramenta::Selecao | Ferramenta::Mao | Ferramenta::Recorte | Ferramenta::SelecaoDireta | Ferramenta::Caneta => {
                if self.shift_no_clique || self.ctx_ultimo.input(|i| i.modifiers.command) {
                    // Shift/Ctrl + clique soma (ou tira) da seleção
                    let grupo = edicao::membros_do_grupo(&self.sessao, c.id);
                    if self.selecao.contains(&c.id) {
                        self.selecao.retain(|x| !grupo.contains(x));
                    } else {
                        for g in grupo {
                            if !self.selecao.contains(&g) {
                                self.selecao.push(g);
                            }
                        }
                    }
                    if let Some(s0) = self.selecionado
                        && !self.selecao.contains(&s0)
                    {
                        self.selecao.push(s0);
                    }
                    self.selecionado = Some(c.id);
                    let todos = self.selecao.clone();
                    let _ = edicao::selecionar(&mut self.sessao, &todos);
                } else {
                    self.selecionar(c.id);
                }
            }
            Ferramenta::Navalha => {
                // a navalha também gruda no cursor e nas bordas
                let (t, _) = edicao::imantar(self.regua.tempo(pt.x), &self.alvos_ima(Some(c.id)), tolerancia);
                let r = edicao::cortar(&mut self.sessao, t, Some(c.id));
                self.depois_de_editar(r);
            }
        }
    }

    fn selecionar(&mut self, id: ClipId) {
        self.selecionado = Some(id);
        // o grupo vem junto
        self.selecao = edicao::membros_do_grupo(&self.sessao, id);
        let _ = edicao::selecionar(&mut self.sessao, &[id]);
    }

    /// O clipe está escolhido (o principal, os do Shift + clique e o grupo).
    fn esta_selecionado(&self, id: ClipId) -> bool {
        self.selecionado == Some(id) || self.selecao.contains(&id)
    }

    /// Todos os escolhidos (sem repetir).
    fn escolhidos(&self) -> Vec<ClipId> {
        let mut v = self.selecao.clone();
        if let Some(s) = self.selecionado
            && !v.contains(&s)
        {
            v.push(s);
        }
        v
    }

    fn depois_de_editar(&mut self, r: edicao::Resultado) {
        match r {
            Ok(()) => self.aviso = None,
            Err(e) => self.aviso = Some(e),
        }
        self.recarregar();
        if self.selecionado.is_some_and(|id| self.clipe(id).is_none()) {
            self.selecionado = None;
        }
    }

    /// Muda o motion aberto: guarda a versão anterior para desfazer, grava o `.ozmotion` e pede ao
    /// FilmCraft para reabrir o arquivo (o visor e a exportação passam a mostrar a mudança).
    /// `passo_novo`: entra como um passo separado no Ctrl+Z (falso enquanto um mesmo gesto, como
    /// arrastar um número, continua mudando o valor).
    fn editar_motion(&mut self, passo_novo: bool, mudar: impl FnOnce(&mut EcProject, EcItemId, &MapaTempo) -> bool) {
        let Some(m) = &self.motion else { return };
        let mut projeto = m.fonte.projeto().clone();
        if !mudar(&mut projeto, m.fonte.comp(), &m.mapa) {
            return;
        }
        // sublinhado/tachado acompanham o texto (oz_ponte::estilos_texto)
        oz_ponte::estilos_texto::refazer_decoracoes(&mut projeto, m.fonte.comp());
        let nova = VersaoMotion { projeto, comp: m.fonte.comp(), legendas: m.legendas.clone() };
        self.trocar_versao_motion(passo_novo, nova);
    }

    /// Grava uma versão nova do motion aberto e guarda a anterior para o Ctrl+Z.
    fn trocar_versao_motion(&mut self, passo_novo: bool, nova: VersaoMotion) {
        let Some(m) = &self.motion else { return };
        let anterior = VersaoMotion { projeto: m.fonte.projeto().clone(), comp: m.fonte.comp(), legendas: m.legendas.clone() };
        if let Err(e) = self.gravar_motion(nova) {
            self.aviso = Some(e);
            return;
        }
        if passo_novo || self.desfazer_motion.is_empty() {
            self.desfazer_motion.push(anterior);
        }
    }

    fn gravar_motion(&mut self, v: VersaoMotion) -> Result<(), String> {
        let m = self.motion.as_mut().ok_or("nenhum motion aberto")?;
        let extras = v.legendas.as_ref().map(|d| json!({ oz_ponte::legendas::CHAVE_EXTRA: d }));
        std::fs::write(&m.arquivo, oz_ponte::escrever_arquivo_com(&v.projeto, v.comp, extras)).map_err(|e| format!("Não consegui gravar o motion: {e}"))?;
        let comp = v.comp;
        m.fonte = FonteMotion::new(&m.nome, std::sync::Arc::new(v.projeto), comp).map_err(|e| e.to_string())?;
        m.legendas = v.legendas;
        m.faixas = faixas(m.fonte.projeto(), comp, &m.mapa);
        if m.faixas.len() <= self.camada_sel.unwrap_or(0) {
            self.camada_sel = (!m.faixas.is_empty()).then_some(0);
        }
        self.sessao.media.remove(m.item);
        self.revisao_motion += 1;
        self.miniaturas.clear();
        self.ler_palavras_das_legendas();
        self.sincronizar_mescla_do_clipe();
        Ok(())
    }

    /// Ctrl+Z: dentro do motion desfaz a última mudança do motion; fora, o FilmCraft desfaz.
    fn desfazer(&mut self) {
        if self.motion.is_some() {
            if let Some(p) = self.desfazer_motion.pop()
                && let Err(e) = self.gravar_motion(p) {
                    self.aviso = Some(e);
                }
            return;
        }
        // a última mudança foi no Nível rápido (nada mudou na timeline depois): volta o arquivo
        if let Some((arq, antes, item, rev)) = self.desfazer_rapido.last().cloned()
            && rev == self.sessao.revision
        {
            self.desfazer_rapido.pop();
            match std::fs::write(&arq, antes) {
                Ok(()) => self.motion_mudou_no_disco(item),
                Err(e) => self.aviso = Some(format!("Não consegui voltar o motion: {e}")),
            }
            return;
        }
        let r = edicao::desfazer(&mut self.sessao);
        self.depois_de_editar(r);
    }

    fn refazer(&mut self) {
        if self.motion.is_none() {
            let r = edicao::refazer(&mut self.sessao);
            self.depois_de_editar(r);
        }
    }

    fn atalhos_de_edicao(&mut self, ctx: &egui::Context) {
        // texto sendo digitado em algum campo: atalhos de uma letra ficam desligados
        if ctx.egui_wants_keyboard_input() {
            return;
        }
        let (ctrl, shift) = ctx.input(|i| (i.modifiers.command, i.modifiers.shift));
        let tecla = |k: egui::Key| ctx.input(|i| i.key_pressed(k));
        // Ctrl+C / X / V chegam como eventos próprios no Windows (BUG-0011)
        // com um seletor de cor aberto, Ctrl+C / Ctrl+V copiam e colam a cor
        let (copiar, recortar, colar) = if seletor_cor::seletor_aberto(ctx) { (false, false, false) } else { copiar_colar::pedidos(ctx) };
        if ctrl && tecla(egui::Key::Z) {
            if shift { self.refazer() } else { self.desfazer() }
            return;
        }
        if ctrl && tecla(egui::Key::M) {
            self.abrir_exportar();
            return;
        }
        if ctrl && tecla(egui::Key::Y) {
            self.refazer();
            return;
        }
        if self.motion.is_some() {
            let apagar = tecla(egui::Key::Delete) || tecla(egui::Key::Backspace);
            if apagar && !self.keys_sel.is_empty() {
                let g = std::mem::take(&mut self.keys_sel);
                self.editar_motion(true, move |projeto, comp, mapa| g.iter().map(|(c, t)| oz_ponte::timeline_motion::apagar_keyframes(projeto, comp, *c, mapa, *t)).sum::<usize>() > 0);
            } else if apagar && !self.selecao().is_empty() {
                self.apagar_selecao();
            } else if copiar {
                self.copiar_motion();
            } else if recortar {
                self.recortar_motion();
            } else if colar {
                self.colar_motion();
            } else if ctrl && tecla(egui::Key::A) {
                self.selecionar_todas();
            } else if ctrl && tecla(egui::Key::D) {
                self.duplicar_selecao();
            } else if ctx.input(|i| i.modifiers.alt) && (tecla(egui::Key::OpenBracket) || tecla(egui::Key::CloseBracket)) {
                let comeco = tecla(egui::Key::OpenBracket);
                let (sel, t) = (self.selecao(), self.cursor);
                self.editar_motion(true, move |p, c, mp| {
                    let mut ok = false;
                    for i in &sel {
                        ok |= if comeco { oz_ponte::barras::aparar(p, c, *i, mp, Some(t), None) } else { oz_ponte::barras::aparar(p, c, *i, mp, None, Some(t)) };
                    }
                    ok
                });
            } else if ctrl && tecla(egui::Key::CloseBracket) && let Some(i) = self.camada_sel {
                self.acao_camada(AcaoCamada::Subir(i));
            } else if ctrl && tecla(egui::Key::OpenBracket) && let Some(i) = self.camada_sel {
                self.acao_camada(AcaoCamada::Descer(i));
            } else if !ctrl && tecla(egui::Key::T) {
                self.criar_texto();
            } else if !ctrl && tecla(egui::Key::P) {
                self.ferramenta = Ferramenta::Caneta;
                self.caneta.clear();
            } else if !ctrl && tecla(egui::Key::V) {
                self.ferramenta = Ferramenta::Selecao;
            }
            return;
        }
        // marcadores: M põe/tira no cursor, Shift+M vai para o próximo, Alt+M para o anterior
        let alt = ctx.input(|i| i.modifiers.alt);
        if !ctrl && tecla(egui::Key::M) {
            let marcas = edicao::marcadores(&self.sessao);
            if shift {
                if let Some((t, _)) = marcas.iter().find(|(t, _)| *t > self.cursor) {
                    self.cursor = *t;
                }
            } else if alt {
                if let Some((t, _)) = marcas.iter().rev().find(|(t, _)| *t < self.cursor) {
                    self.cursor = *t;
                }
            } else {
                self.marcador_no_cursor();
            }
            return;
        }
        // Ctrl+B (como no CapCut) ou Ctrl+K (como no Premiere): divide no cursor
        if ctrl && !ctx.input(|i| i.modifiers.shift) && (tecla(egui::Key::K) || tecla(egui::Key::B)) {
            let r = edicao::cortar(&mut self.sessao, self.cursor, self.selecionado);
            self.depois_de_editar(r);
            return;
        }
        if !ctrl && tecla(egui::Key::V) {
            self.ferramenta = Ferramenta::Selecao;
        }
        if !ctrl && tecla(egui::Key::C) {
            self.ferramenta = Ferramenta::Navalha;
        }
        if !ctrl && tecla(egui::Key::H) {
            self.ferramenta = Ferramenta::Mao;
        }
        if !ctrl && tecla(egui::Key::A) {
            self.ferramenta = Ferramenta::SelecaoDireta;
        }
        if !ctrl && tecla(egui::Key::P) {
            self.ferramenta = Ferramenta::Caneta;
            self.caneta.clear();
        }
        if !ctrl && tecla(egui::Key::T) {
            self.criar_texto();
            return;
        }
        // copiar, recortar, colar (no cursor) e duplicar (logo depois)
        if copiar || recortar || colar || (ctrl && tecla(egui::Key::D)) {
            let todos = self.escolhidos();
            if copiar && !todos.is_empty() {
                self.copiar_timeline(&todos);
            } else if recortar && !todos.is_empty() {
                self.selecao.clear();
                self.selecionado = None;
                let nomes: Vec<String> = todos.iter().filter_map(|id| self.clipe(*id).map(|c| c.nome.clone())).collect();
                let r = edicao::recortar(&mut self.sessao, &todos);
                if r.is_ok() {
                    self.marcar_area_de_transferencia(nomes.join("
"));
                }
                self.depois_de_editar(r);
            } else if colar {
                let r = edicao::colar(&mut self.sessao, self.cursor);
                self.depois_de_colar(r);
            } else if ctrl && tecla(egui::Key::D) && !todos.is_empty() {
                let r = edicao::duplicar(&mut self.sessao, &todos);
                self.depois_de_colar(r);
            }
            return;
        }
        if ctrl && tecla(egui::Key::G) {
            let todos = self.escolhidos();
            let r = if shift { edicao::desagrupar(&mut self.sessao, &todos) } else { edicao::agrupar(&mut self.sessao, &todos) };
            self.depois_de_editar(r);
            if let Some(id) = self.selecionado {
                self.selecionar(id);
            }
            return;
        }
        if (tecla(egui::Key::Delete) || tecla(egui::Key::Backspace)) && self.selecionado.is_none() && self.tr_ui.selecionada.is_some() {
            self.apagar_transicao_escolhida();
            return;
        }
        if (tecla(egui::Key::Delete) || tecla(egui::Key::Backspace))
            && self.selecionado.is_some() {
                let todos = self.escolhidos();
                self.selecao.clear();
                let r = edicao::apagar(&mut self.sessao, &todos, shift);
                self.depois_de_editar(r);
            }
    }
}

fn losango(p: &egui::Painter, c: Pos2, cor: Color32) {
    p.add(egui::Shape::convex_polygon(vec![c + vec2(0.0, -5.0), c + vec2(5.0, 0.0), c + vec2(0.0, 5.0), c + vec2(-5.0, 0.0)], cor, Stroke::NONE));
}

// ---------------------------------------------------------------------------------------------
// Painel de propriedades do motion e janela de exportar
// ---------------------------------------------------------------------------------------------

/// A janela de exportar, nas suas etapas.
/// Proporção escolhida na exportação: um formato que já existe, ou um novo (criado ao exportar).
#[derive(Clone, Copy, Debug, PartialEq)]
enum EscolhaFormato {
    Existente(filmcraft_project::ItemId),
    Novo(projeto::Formato),
}

/// O que a pessoa escolhe antes de exportar (estilo CapCut: o nome fica no topo e é editável).
#[derive(Clone, Debug)]
struct ConfigExport {
    nome: String,
    pasta: std::path::PathBuf,
    editando_nome: bool,
    placa: bool,
    tipo: exportar::TipoArquivo,
    resolucao: exportar::Resolucao,
    formato: EscolhaFormato,
    /// Resolução personalizada: mudar a largura acerta a altura (e vice-versa).
    manter_proporcao: bool,
    ajuste: exportar::Ajuste,
}

enum JanelaExport {
    Configurando(ConfigExport),
    Andando { job: u64 },
    Pronto { caminho: String, segundos: f64 },
    Falhou(String),
}

impl OzVideo {
    /// Painel da direita quando um motion está aberto: as propriedades da camada escolhida, no
    /// instante do cursor.
    fn painel_propriedades_motion(&mut self, ui: &mut Ui) {
        let Some(m) = &self.motion else { return };
        let Some(i) = self.camada_sel.filter(|i| *i < m.faixas.len()) else {
            ui.add_space(6.0);
            ui.label(egui::RichText::new("Escolha um elemento à esquerda ou na timeline.").color(TEXTO_FRACO));
            return;
        };
        let nome = m.faixas[i].nome.clone();
        let comecar = std::mem::take(&mut self.renomear_agora);
        if let Some(novo) = nome_editavel(ui, egui::Id::new(("nome-camada", i)), &nome, comecar) {
            self.editar_motion(true, move |p, c, _| oz_ponte::criar::renomear_camada(p, c, i, &novo));
        }
        let Some(m) = &self.motion else { return };
        if !m.mapa.visivel_em(self.cursor) {
            ui.add_space(8.0);
            ui.label(egui::RichText::new("O cursor está fora do trecho do motion. Leve o cursor para dentro da área roxa para editar.").small().color(TEXTO_FRACO));
            return;
        }
        ui.label(egui::RichText::new(format!("NO CURSOR · {}", regua::timecode(self.cursor, self.fps))).font(tema::mono(10.5)).color(ROTULO));
        ui.add_space(10.0);
        cartao(ui, |ui| self.painel_estilo_legenda(ui));
        cartao(ui, |ui| self.painel_texto(ui, i));
        cartao(ui, |ui| self.painel_animar_por_parte(ui, i));
        cartao(ui, |ui| self.painel_forma(ui, i));
        cartao(ui, |ui| self.painel_mascaras(ui, i));
        cartao(ui, |ui| self.painel_transformar_motion(ui, i));
        cartao(ui, |ui| self.painel_curva_motion(ui, i));
    }

    /// TRANSFORMAR do elemento escolhido: posição, escala, rotação e opacidade no cursor.
    fn painel_transformar_motion(&mut self, ui: &mut Ui, i: usize) {
        rotulo(ui, "TRANSFORMAR");
        ui.add_space(8.0);
        let Some(m) = &self.motion else { return };

        let (projeto, comp, mapa, t) = (m.fonte.projeto(), m.fonte.comp(), m.mapa, self.cursor);
        let estados: Vec<(Prop, propriedades::Estado)> = Prop::TODAS.iter().filter_map(|p| propriedades::ler(projeto, comp, i, *p, &mapa, t).map(|e| (*p, e))).collect();

        let lista: Vec<(Prop, Valor, bool, bool)> = estados.iter().map(|(p, e)| (*p, e.valor, e.animada, e.key_no_cursor)).collect();
        for (prop, acao) in grade_propriedades(ui, &lista) {
            let Some((_, e)) = estados.iter().find(|(p, _)| *p == prop) else { continue };
            match acao {
                AcaoProp::Nada => {}
                AcaoProp::Animar => {
                    let ligar = !e.animada;
                    self.editar_motion(true, move |p, c, mp| propriedades::animar(p, c, i, prop, mp, t, ligar));
                }
                AcaoProp::Key => self.editar_motion(true, move |p, c, mp| propriedades::alternar_key(p, c, i, prop, mp, t)),
                AcaoProp::Mudar(novo, passo_novo) => {
                    let outros: Vec<usize> = self.selecao().into_iter().filter(|j| *j != i).collect();
                    let antes = e.valor;
                    self.editar_motion(passo_novo, move |p, c, mp| {
                        let mut ok = propriedades::escrever(p, c, i, prop, mp, t, novo);
                        for j in &outros {
                            let valor = match (prop, antes, novo) {
                                // posição: os outros andam o mesmo tanto
                                (Prop::Posicao, Valor::XY(x0, y0), Valor::XY(x1, y1)) => match propriedades::ler(p, c, *j, prop, mp, t).map(|e| e.valor) {
                                    Some(Valor::XY(x, y)) => Valor::XY(x + x1 - x0, y + y1 - y0),
                                    _ => continue,
                                },
                                _ => novo,
                            };
                            ok |= propriedades::escrever(p, c, *j, prop, mp, t, valor);
                        }
                        ok
                    });
                }
            }
        }

    }

    /// A curva entre o keyframe no cursor e o próximo (ou a dica de como animar).
    fn painel_curva_motion(&mut self, ui: &mut Ui, i: usize) {
        let Some(m) = &self.motion else { return };
        let (projeto, comp, mapa, t) = (m.fonte.projeto(), m.fonte.comp(), m.mapa, self.cursor);
        let algum_key_no_cursor = Prop::TODAS.iter().any(|p| propriedades::ler(projeto, comp, i, *p, &mapa, t).is_some_and(|e| e.key_no_cursor));
        let tem_curva = oz_ponte::curva::ler(projeto, comp, i, &mapa, t).is_some();
        if algum_key_no_cursor || tem_curva {
            self.editor_de_curva(ui, i);
        } else {
            ui.label(egui::RichText::new("Clique no losango de uma propriedade para animar; com ela animada, mudar o valor cria um keyframe no cursor.").size(11.5).color(ROTULO));
        }
    }

    fn abrir_exportar(&mut self) {
        if matches!(self.exportacao, Some(JanelaExport::Andando { .. })) {
            return;
        }
        let nome = match &self.caminho {
            Some(_) => self.nome_projeto.clone(),
            None => std::path::Path::new(&exportar::caminho_padrao()).file_stem().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| "oz video".into()),
        };
        let (formato, lado) = match self.sessao.active_sequence() {
            Some(q) => (self.sessao.state.active_sequence.map(EscolhaFormato::Existente), q.settings.width.min(q.settings.height)),
            None => (None, 1080),
        };
        let resolucao = exportar::Resolucao::TODAS.into_iter().min_by_key(|r| r.lado_menor().abs_diff(lado)).unwrap_or(exportar::Resolucao::P1080);
        let Some(formato) = formato else { return };
        self.exportacao = Some(JanelaExport::Configurando(ConfigExport {
            nome,
            pasta: exportar::pasta_padrao(),
            editando_nome: false,
            placa: self.config.usa_gpu(),
            tipo: exportar::TipoArquivo::Mp4,
            resolucao,
            formato,
            manter_proporcao: true,
            ajuste: exportar::Ajuste::Encaixar,
        }));
    }

    fn janela_exportar(&mut self, ctx: &egui::Context) {
        let Some(estado) = self.exportacao.take() else { return };
        let mut fechar = false;
        let mut proximo: Option<JanelaExport> = None;
        let quadro = egui::Frame::new().fill(SUPERFICIE).stroke(Stroke::new(1.0, BORDA)).corner_radius(10).inner_margin(egui::Margin::same(18));
        egui::Modal::new(egui::Id::new("exportar")).frame(quadro).backdrop_color(Color32::from_black_alpha(170)).show(ctx, |ui| {
            ui.set_width(600.0);
            rotulo(ui, "EXPORTAR");
            ui.add_space(4.0);
            match &estado {
                JanelaExport::Configurando(cfg) => {
                    let mut cfg = cfg.clone();
                    // opções de proporção: as que existem e as que ainda dá para criar
                    let mut opcoes: Vec<(String, EscolhaFormato)> = Vec::new();
                    let mut existentes: Vec<formatos::InfoFormato> = self.principal().map(|p| formatos::formatos(&self.sessao).into_iter().filter(|f| f.seq == p).collect()).unwrap_or_default();
                    existentes.extend(self.formatos_derivados());
                    for f in projeto::Formato::TODOS {
                        let (w, h) = f.tamanho();
                        let rot = formatos::InfoFormato { seq: filmcraft_project::ItemId(0), nome: String::new(), tamanho: (w, h) }.rotulo();
                        match existentes.iter().find(|e| e.rotulo() == rot) {
                            Some(e) => opcoes.push((rot, EscolhaFormato::Existente(e.seq))),
                            None => opcoes.push((rot, EscolhaFormato::Novo(f))),
                        }
                    }
                    let tamanho_seq = match cfg.formato {
                        EscolhaFormato::Existente(id) => self.sessao.project.sequence(id).map(|q| (q.settings.width, q.settings.height)),
                        EscolhaFormato::Novo(f) => Some(f.tamanho()),
                    }
                    .unwrap_or((1920, 1080));
                    let (_, (fw, fh)) = cfg.resolucao.aplicar(tamanho_seq.0, tamanho_seq.1);

                    // título = nome do arquivo, clicável para renomear (como no CapCut)
                    if cfg.editando_nome {
                        let r = ui.add(egui::TextEdit::singleline(&mut cfg.nome).font(tema::forte(17.0)).desired_width(f32::INFINITY));
                        if !r.has_focus() && !r.lost_focus() {
                            r.request_focus();
                        }
                        if r.lost_focus() {
                            cfg.editando_nome = false;
                        }
                    } else {
                        ui.horizontal(|ui| {
                            let r = ui.add(egui::Label::new(egui::RichText::new(&cfg.nome).font(tema::forte(17.0))).sense(Sense::click())).on_hover_text("Clique para renomear");
                            if r.hovered() {
                                ui.ctx().set_cursor_icon(egui::CursorIcon::Text);
                            }
                            let l = ui.add(egui::Label::new(egui::RichText::new(format!(".{}", cfg.tipo.extensao())).font(tema::forte(17.0)).color(ROTULO)).sense(Sense::click()));
                            if r.clicked() || l.clicked() {
                                cfg.editando_nome = true;
                            }
                        });
                    }
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(cortar(&cfg.pasta.to_string_lossy(), 52)).small().color(TEXTO_FRACO));
                        if ui.small_button("Alterar pasta…").clicked()
                            && let Some(p) = rfd::FileDialog::new().set_title("Onde salvar o vídeo").set_directory(&cfg.pasta).pick_folder()
                        {
                            cfg.pasta = p;
                        }
                    });
                    ui.add_space(14.0);

                    rotulo(ui, "PROPORÇÃO");
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        for (rot, op) in &opcoes {
                            let texto = match op {
                                EscolhaFormato::Novo(f) => format!("{rot} · {}", f.uso()),
                                EscolhaFormato::Existente(_) => rot.clone(),
                            };
                            if aba(ui, &texto, cfg.formato == *op).on_hover_text(if matches!(op, EscolhaFormato::Novo(_)) { "Cria este formato com o mesmo conteúdo e exporta" } else { "Formato do projeto" }).clicked() {
                                cfg.formato = *op;
                            }
                        }
                    });
                    ui.add_space(10.0);
                    rotulo(ui, "ARQUIVO");
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        for t in exportar::TipoArquivo::TODOS {
                            if aba(ui, t.nome(), cfg.tipo == t).on_hover_text(t.dica()).clicked() {
                                cfg.tipo = t;
                            }
                        }
                    });
                    ui.add_space(10.0);
                    rotulo(ui, "RESOLUÇÃO");
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        for r in exportar::Resolucao::TODAS {
                            if aba(ui, r.nome(), cfg.resolucao == r).clicked() {
                                cfg.resolucao = r;
                            }
                        }
                        let personalizada = matches!(cfg.resolucao, exportar::Resolucao::Personalizada { .. });
                        if aba(ui, "Personalizada", personalizada).clicked() && !personalizada {
                            // começa do tamanho que estava escolhido
                            let (_, (l, a)) = cfg.resolucao.aplicar(tamanho_seq.0, tamanho_seq.1);
                            cfg.resolucao = exportar::Resolucao::Personalizada { largura: l, altura: a };
                        }
                    });
                    if let exportar::Resolucao::Personalizada { largura, altura } = cfg.resolucao {
                        let (mut l, mut a) = (largura, altura);
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            let rl = ui.add(egui::DragValue::new(&mut l).range(16..=7680).suffix(" px").speed(2.0));
                            ui.label(egui::RichText::new("×").color(TEXTO_FRACO));
                            let ra = ui.add(egui::DragValue::new(&mut a).range(16..=7680).suffix(" px").speed(2.0));
                            ui.add_space(8.0);
                            ui.checkbox(&mut cfg.manter_proporcao, "Manter proporção");
                            if cfg.manter_proporcao {
                                let prop = tamanho_seq.0 as f64 / tamanho_seq.1.max(1) as f64;
                                if rl.changed() {
                                    a = (l as f64 / prop).round() as u32;
                                } else if ra.changed() {
                                    l = (a as f64 * prop).round() as u32;
                                }
                            }
                        });
                        cfg.resolucao = exportar::Resolucao::Personalizada { largura: l, altura: a };
                        if cfg.resolucao.muda_proporcao(tamanho_seq.0, tamanho_seq.1) {
                            ui.add_space(6.0);
                            ui.horizontal(|ui| {
                                ui.label(egui::RichText::new("Proporção diferente do vídeo:").small().color(TEXTO_FRACO));
                                for aj in exportar::Ajuste::TODOS {
                                    if aba(ui, aj.nome(), cfg.ajuste == aj).clicked() {
                                        cfg.ajuste = aj;
                                    }
                                }
                            });
                        }
                    }
                    ui.add_space(12.0);
                    rotulo(ui, &format!("{fw}×{fh} · {:.0} FPS · {}", self.fps, cfg.tipo.nome()));
                    ui.add_space(8.0);
                    if cfg.tipo != exportar::TipoArquivo::Gif {
                        ui.checkbox(&mut cfg.placa, "Usar a placa de vídeo (bem mais rápido)");
                    }
                    ui.add_space(16.0);
                    ui.horizontal(|ui| {
                        if ui.button("Cancelar").clicked() {
                            fechar = true;
                        }
                        let botao = egui::Button::new(egui::RichText::new("Exportar").color(FUNDO)).fill(DESTAQUE);
                        if ui.add(botao).clicked() {
                            proximo = Some(self.comecar_exportacao(&cfg));
                        }
                        if ui.button("Pôr na fila").on_hover_text("Renderiza em segundo plano: você continua editando, abre outro projeto ou cria um novo").clicked() {
                            let p = self.pedido_exportacao(&cfg);
                            self.por_na_fila(ctx, p);
                            fechar = true;
                        }
                    });
                    if proximo.is_none() && !fechar {
                        proximo = Some(JanelaExport::Configurando(cfg));
                    }
                }
                JanelaExport::Andando { job } => {
                    match exportar::situacao(&self.sessao, *job) {
                        exportar::Situacao::Andando(f) => {
                            ui.add(egui::ProgressBar::new(f).show_percentage());
                            ui.add_space(12.0);
                            if ui.button("Cancelar exportação").clicked() {
                                exportar::cancelar(&mut self.sessao, *job);
                            }
                            ctx.request_repaint_after(std::time::Duration::from_millis(100));
                            proximo = Some(JanelaExport::Andando { job: *job });
                        }
                        exportar::Situacao::Pronto { caminho, segundos } => proximo = Some(JanelaExport::Pronto { caminho, segundos }),
                        exportar::Situacao::Falhou(e) => proximo = Some(JanelaExport::Falhou(e)),
                    }
                }
                JanelaExport::Pronto { caminho, segundos } => {
                    ui.label(format!("Pronto em {segundos:.1} s."));
                    ui.label(egui::RichText::new(caminho).font(tema::mono(11.0)).color(TEXTO_FRACO));
                    ui.add_space(14.0);
                    ui.horizontal(|ui| {
                        if ui.button("Mostrar na pasta").clicked() {
                            let _ = std::process::Command::new("explorer").arg(format!("/select,{caminho}")).spawn();
                        }
                        if ui.button("Fechar").clicked() {
                            fechar = true;
                        }
                    });
                    if !fechar {
                        proximo = Some(JanelaExport::Pronto { caminho: caminho.clone(), segundos: *segundos });
                    }
                }
                JanelaExport::Falhou(e) => {
                    ui.label(egui::RichText::new("A exportação não terminou.").color(Color32::from_rgb(0xE5, 0x8A, 0x6A)));
                    ui.label(egui::RichText::new(e).small().color(TEXTO_FRACO));
                    ui.add_space(14.0);
                    if ui.button("Fechar").clicked() {
                        fechar = true;
                    } else {
                        proximo = Some(JanelaExport::Falhou(e.clone()));
                    }
                }
            }
        });
        // Esc ou clique fora fecham a janela, menos durante a exportação
        let esc = ctx.input(|i| i.key_pressed(egui::Key::Escape));
        let renomeando = matches!(&proximo, Some(JanelaExport::Configurando(c)) if c.editando_nome);
        if esc && !renomeando && !matches!(proximo, Some(JanelaExport::Andando { .. })) {
            fechar = true;
        }
        self.exportacao = if fechar { None } else { proximo };
    }
}

/// Começo de um gesto num campo numérico: um passo novo no desfazer. Durante o arraste, as
/// mudanças entram no mesmo passo.
fn comeco_de_gesto(r: &egui::Response) -> bool {
    r.drag_started() || (r.changed() && !r.dragged())
}

// ---------------------------------------------------------------------------------------------
// Projeto: tela de entrada, novo, abrir, salvar, importar
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tela {
    Entrada,
    Editor,
    /// Cortes de um vídeo longo (ver `cortes_tela.rs`).
    Cortes,
    /// OZ Encoder: converter mídia (ver `encoder_tela.rs`).
    Encoder,
}

/// O que a pessoa está escolhendo na tela de entrada para o projeto novo.
struct EscolhaNovo {
    nome: String,
    formato: projeto::Formato,
    fps: f64,
    /// Tamanho do "Personalizado" (fica guardado ao trocar para outro formato e voltar).
    livre: (u32, u32),
}

impl Default for EscolhaNovo {
    fn default() -> Self {
        Self { nome: "Meu vídeo".into(), formato: projeto::Formato::Horizontal, fps: 30.0, livre: (1080, 1350) }
    }
}

/// Ação que espera a resposta "salvar as mudanças?".
#[derive(Clone, Debug, PartialEq)]
enum Pendente {
    Fechar,
    IrParaEntrada,
    Abrir(std::path::PathBuf),
}

impl OzVideo {
    /// Troca o projeto aberto e zera o estado da tela.
    fn trocar_sessao(&mut self, s: Session, caminho: Option<std::path::PathBuf>, nome: String) {
        self.sessao = s;
        self.ondas.limpar();
        aplicar_config_na_sessao(&mut self.sessao, &self.config);
        self.caminho = caminho;
        self.nome_projeto = nome;
        self.motion = None;
        self.camada_sel = None;
        self.selecionado = None;
        self.desfazer_motion.clear();
        self.arraste = None;
        self.parar_play();
        self.cursor = Tick::ZERO;
        self.regua_ajustada = false;
        self.aviso = None;
        self.tela = Tela::Editor;
        self.recarregar();
    }

    fn criar_projeto(&mut self) {
        let e = &self.escolha;
        match projeto::novo(&e.nome, e.formato, e.fps) {
            Ok(s) => {
                let nome = e.nome.clone();
                self.trocar_sessao(s, None, nome.clone());
                // o projeto já nasce numa pasta própria (Documentos/OZ Vídeo/<nome>): a mídia
                // importada vai sendo copiada para lá
                if !cfg!(test)
                    && let Some(c) = pasta_projeto::caminho_novo(&nome)
                    && let Some(d) = c.parent()
                    && std::fs::create_dir_all(d).is_ok()
                {
                    self.salvar_em(&c);
                }
            }
            Err(e) => self.aviso = Some(format!("Não consegui criar o projeto: {e}")),
        }
    }

    fn abrir_projeto(&mut self, caminho: &std::path::Path) {
        match projeto::abrir(caminho) {
            Ok(s) => {
                projeto::lembrar(caminho);
                let nome = caminho.file_stem().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                self.trocar_sessao(s, Some(caminho.to_path_buf()), nome);
                self.ritmo.resultado = crate::batidas_salvas::abrir(&self.sessao, caminho);
                self.organizar_midia();
            }
            Err(e) => self.aviso = Some(format!("Não consegui abrir {}: {e}", caminho.display())),
        }
    }

    fn abrir_exemplo_na_tela(&mut self) {
        let mut s = oz_motor::nova_sessao();
        let aviso = abrir_exemplo(&mut s, &self.config.pasta_cache()).err();
        self.trocar_sessao(s, None, "Exemplo".into());
        self.cursor = regua::tick(6.0);
        self.aviso = aviso;
    }

    fn dialogo_abrir(&mut self) {
        let escolhido = rfd::FileDialog::new().set_title("Abrir projeto").add_filter("Projeto OZ Vídeo", &[projeto::EXTENSAO]).pick_file();
        if let Some(p) = escolhido {
            self.pedir(Pendente::Abrir(p));
        }
    }

    /// Ctrl+S. Sem arquivo ainda, pergunta onde salvar.
    fn salvar(&mut self) -> bool {
        match self.caminho.clone() {
            Some(c) => self.salvar_em(&c),
            None => self.salvar_como(),
        }
    }

    fn salvar_como(&mut self) -> bool {
        let escolhido = rfd::FileDialog::new()
            .set_title("Salvar projeto")
            .set_file_name(format!("{}.{}", self.nome_projeto, projeto::EXTENSAO))
            .add_filter("Projeto OZ Vídeo", &[projeto::EXTENSAO])
            .save_file();
        match escolhido {
            Some(c) => self.salvar_em(&c),
            None => false,
        }
    }

    fn salvar_em(&mut self, caminho: &std::path::Path) -> bool {
        match projeto::salvar(&mut self.sessao, caminho) {
            Ok(final_) => {
                projeto::lembrar(&final_);
                if let Err(e) = crate::batidas_salvas::salvar(&self.sessao, &final_, self.ritmo.resultado.as_ref()) {
                    self.aviso = Some(e);
                }
                self.nome_projeto = final_.file_stem().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                self.caminho = Some(final_);
                self.aviso = None;
                self.organizar_midia();
                // os motions podem ter mudado de pasta: relê a timeline e o motion aberto
                let aberto = self.motion.as_ref().map(|m| m.clip);
                self.recarregar();
                if let Some(id) = aberto {
                    self.abrir_motion(id);
                }
                true
            }
            Err(e) => {
                self.aviso = Some(format!("Não consegui salvar: {e}"));
                false
            }
        }
    }

    /// Faz a ação, perguntando antes se há mudanças não salvas.
    fn pedir(&mut self, acao: Pendente) {
        if self.tela == Tela::Editor && projeto::tem_mudancas(&self.sessao) {
            self.pendente = Some(acao);
        } else {
            self.fazer(acao);
        }
    }

    fn fazer(&mut self, acao: Pendente) {
        match acao {
            Pendente::Fechar => {
                self.pode_fechar = true;
                self.ctx_fechar = true;
            }
            Pendente::IrParaEntrada => {
                // volta para o início: a miniatura do projeto fica com o quadro de agora
                if let Some(c) = &self.caminho {
                    miniatura_projeto::pedir(c);
                }
                self.tela = Tela::Entrada;
                self.motion = None;
            }
            Pendente::Abrir(p) => self.abrir_projeto(&p),
        }
    }

    fn janela_salvar_antes(&mut self, ctx: &egui::Context) {
        let Some(acao) = self.pendente.clone() else { return };
        let mut resposta: Option<u8> = None;
        let quadro = egui::Frame::new().fill(SUPERFICIE).stroke(Stroke::new(1.0, BORDA)).corner_radius(10).inner_margin(egui::Margin::same(18));
        egui::Modal::new(egui::Id::new("salvar-antes")).frame(quadro).backdrop_color(Color32::from_black_alpha(170)).show(ctx, |ui| {
            ui.set_width(420.0);
            ui.label(egui::RichText::new("Salvar as mudanças?").font(tema::forte(17.0)));
            ui.add_space(6.0);
            ui.label(egui::RichText::new(format!("O projeto \"{}\" tem mudanças que ainda não foram salvas.", self.nome_projeto)).color(TEXTO_FRACO));
            ui.add_space(16.0);
            ui.horizontal(|ui| {
                if ui.add(egui::Button::new(egui::RichText::new("Salvar").color(FUNDO)).fill(DESTAQUE)).clicked() {
                    resposta = Some(0);
                }
                if ui.button("Não salvar").clicked() {
                    resposta = Some(1);
                }
                if ui.button("Cancelar").clicked() {
                    resposta = Some(2);
                }
            });
        });
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            resposta = Some(2);
        }
        match resposta {
            Some(0) => {
                self.pendente = None;
                if self.salvar() {
                    self.fazer(acao);
                }
            }
            Some(1) => {
                self.pendente = None;
                self.fazer(acao);
            }
            Some(_) => self.pendente = None,
            None => {}
        }
    }

    /// Fechar a janela com mudanças não salvas pergunta antes.
    fn cuidar_do_fechamento(&mut self, ctx: &egui::Context) {
        if self.ctx_fechar {
            self.ctx_fechar = false;
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }
        if ctx.input(|i| i.viewport().close_requested()) && !self.pode_fechar && self.tela == Tela::Editor && projeto::tem_mudancas(&self.sessao) {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.pendente = Some(Pendente::Fechar);
        }
    }

    fn atalhos_de_arquivo(&mut self, ctx: &egui::Context) {
        if ctx.egui_wants_keyboard_input() || self.pendente.is_some() || self.exportacao.is_some() {
            return;
        }
        let (ctrl, shift) = ctx.input(|i| (i.modifiers.command, i.modifiers.shift));
        if !ctrl {
            return;
        }
        let tecla = |k: egui::Key| ctx.input(|i| i.key_pressed(k));
        if tecla(egui::Key::O) {
            self.dialogo_abrir();
        } else if self.tela == Tela::Editor && tecla(egui::Key::S) {
            if shift {
                self.salvar_como();
            } else {
                self.salvar();
            }
        } else if self.tela == Tela::Editor && tecla(egui::Key::I) {
            self.dialogo_importar();
        } else if self.tela == Tela::Editor && tecla(egui::Key::N) {
            self.pedir(Pendente::IrParaEntrada);
        } else if self.tela == Tela::Editor && tecla(egui::Key::J) {
            self.alternar_qualidade_atalho();
        } else if self.tela == Tela::Editor && shift && tecla(egui::Key::K) {
            self.abrir_script();
        } else if self.tela == Tela::Editor && tecla(egui::Key::W) {
            // Ctrl+W: fecha o projeto e volta para a tela inicial (pergunta se há mudanças)
            self.pedir(Pendente::IrParaEntrada);
        } else if tecla(egui::Key::Q) {
            // Ctrl+Q: fecha o app (o fechamento já pergunta se há mudanças)
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }

    /// Título da janela: nome do projeto, com "•" quando há mudanças não salvas.
    fn titulo(&self) -> String {
        match self.tela {
            Tela::Entrada => "oz vídeo".into(),
            Tela::Cortes => "Cortes — oz vídeo".into(),
            Tela::Encoder => "oz encoder".into(),
            Tela::Editor => format!("{}{} — oz vídeo", self.nome_projeto, if projeto::tem_mudancas(&self.sessao) { " •" } else { "" }),
        }
    }

    #[allow(dead_code)] // tela antiga; a de hoje é entrada_v2
    fn tela_entrada(&mut self, ui: &mut Ui) {
        let area = ui.max_rect();
        let largura = 760.0_f32.min(area.width() - 64.0);
        let caixa = Rect::from_center_size(Pos2::new(area.center().x, area.top() + area.height() / 2.0), vec2(largura, 560.0_f32.min(area.height() - 40.0)));
        let mut ui = ui.new_child(egui::UiBuilder::new().max_rect(caixa).layout(egui::Layout::top_down(egui::Align::Min)));
        let ui = &mut ui;

        ui.horizontal(|ui| {
            let (r, _) = ui.allocate_exact_size(vec2(40.0, 40.0), Sense::hover());
            ui.painter().rect_filled(r, 11.0, DESTAQUE);
            let c = r.center();
            ui.painter().add(egui::Shape::convex_polygon(vec![c + vec2(-4.0, -7.0), c + vec2(-4.0, 7.0), c + vec2(7.0, 0.0)], FUNDO, Stroke::NONE));
            ui.label(egui::RichText::new("oz vídeo").font(tema::forte(30.0)));
        });
        ui.add_space(28.0);

        rotulo(ui, "NOVO PROJETO");
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            for f in projeto::Formato::TODOS {
                if cartao_formato(ui, f, self.escolha.formato == f).clicked() {
                    self.escolha.formato = f;
                }
            }
            let livre = projeto::Formato::personalizado(self.escolha.livre.0, self.escolha.livre.1);
            let escolhido = matches!(self.escolha.formato, projeto::Formato::Personalizado(..));
            if cartao_formato(ui, livre, escolhido).clicked() {
                self.escolha.formato = livre;
            }
        });
        // personalizado: largura × altura e tamanhos comuns
        if matches!(self.escolha.formato, projeto::Formato::Personalizado(..)) {
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                let (mut w, mut h) = self.escolha.livre;
                ui.label(egui::RichText::new("Largura").color(TEXTO_FRACO));
                let a = ui.add(egui::DragValue::new(&mut w).range(16..=8192).speed(2.0).suffix(" px"));
                ui.label(egui::RichText::new("×").color(ROTULO));
                ui.label(egui::RichText::new("Altura").color(TEXTO_FRACO));
                let b = ui.add(egui::DragValue::new(&mut h).range(16..=8192).speed(2.0).suffix(" px"));
                if a.changed() || b.changed() {
                    self.escolha.livre = (w, h);
                }
                ui.add_space(12.0);
                for (nome, tam) in [("4:5 · 1080×1350", (1080, 1350)), ("21:9 · 2560×1080", (2560, 1080)), ("4K · 3840×2160", (3840, 2160)), ("2K vertical · 1440×2560", (1440, 2560))] {
                    if aba(ui, nome, self.escolha.livre == tam).clicked() {
                        self.escolha.livre = tam;
                    }
                }
                let f = projeto::Formato::personalizado(self.escolha.livre.0, self.escolha.livre.1);
                self.escolha.formato = f;
                self.escolha.livre = f.tamanho();
            });
        }
        ui.add_space(12.0);
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Nome").color(TEXTO_FRACO));
            ui.add(egui::TextEdit::singleline(&mut self.escolha.nome).desired_width(260.0));
            ui.add_space(12.0);
            for fps in [30.0, 60.0] {
                if aba(ui, &format!("{fps:.0} FPS"), self.escolha.fps == fps).clicked() {
                    self.escolha.fps = fps;
                }
            }
            ui.add_space(12.0);
            if ui.add(egui::Button::new(egui::RichText::new("Criar projeto").color(FUNDO).font(tema::forte(13.0))).fill(DESTAQUE)).clicked() {
                self.criar_projeto();
            }
        });
        ui.add_space(22.0);

        rotulo(ui, "CORTES");
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if botao_pilula(ui, "Achar cortes num vídeo longo", false, None).clicked() {
                self.abrir_cortes();
            }
            ui.label(egui::RichText::new("Podcast ou live: o app acha os melhores momentos e entrega em 9:16 com legenda.").color(TEXTO_FRACO));
        });
        ui.add_space(22.0);

        ui.horizontal(|ui| {
            rotulo(ui, "RECENTES");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("Configurações").clicked() {
                    self.abrir_configuracoes();
                }
                if ui.button("Abrir exemplo").clicked() {
                    self.abrir_exemplo_na_tela();
                }
                if ui.button("Abrir projeto…  Ctrl+O").clicked() {
                    self.dialogo_abrir();
                }
            });
        });
        ui.add_space(8.0);
        let recentes = projeto::recentes();
        if recentes.is_empty() {
            ui.label(egui::RichText::new("Nenhum projeto ainda. Crie um novo acima ou abra o exemplo.").color(TEXTO_FRACO));
        }
        for p in recentes.iter().take(6) {
            let nome = p.file_stem().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
            let pasta = p.parent().map(|d| d.to_string_lossy().to_string()).unwrap_or_default();
            if linha_lista(ui, DESTAQUE, &nome, &cortar(&pasta, 48), false).clicked() {
                self.abrir_projeto(p);
            }
        }
        if let Some(a) = &self.aviso {
            ui.add_space(10.0);
            ui.label(egui::RichText::new(a).small().color(Color32::from_rgb(0xE5, 0x8A, 0x6A)));
        }
    }
}

/// Cartão de formato na tela de entrada: o retângulo na proporção certa, nome e uso.
#[allow(dead_code)] // tela antiga; a de hoje é entrada_v2
fn cartao_formato(ui: &mut Ui, f: projeto::Formato, escolhido: bool) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(vec2(180.0, 150.0), Sense::click());
    let p = ui.painter();
    let (fundo, borda) = if escolhido { (SELECIONADO, Stroke::new(1.5, DESTAQUE)) } else if resp.hovered() { (SUPERFICIE, Stroke::new(1.0, BORDA_FORTE)) } else { (SUPERFICIE_2, Stroke::new(1.0, BORDA)) };
    p.rect(r, 14.0, fundo, borda, StrokeKind::Inside);
    let (w, h) = f.tamanho();
    let escala = 64.0 / w.max(h) as f32;
    let forma = Rect::from_center_size(Pos2::new(r.center().x, r.top() + 50.0), vec2(w as f32 * escala, h as f32 * escala));
    p.rect_stroke(forma, 4.0, Stroke::new(1.5, if escolhido { DESTAQUE } else { TEXTO_FRACO }), StrokeKind::Inside);
    p.text(Pos2::new(r.center().x, r.top() + 100.0), Align2::CENTER_CENTER, f.nome(), tema::forte(13.0), TEXTO);
    p.text(Pos2::new(r.center().x, r.top() + 120.0), Align2::CENTER_CENTER, format!("{w}×{h} · {}", f.uso()), egui::FontId::proportional(10.5), TEXTO_FRACO);
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, f.nome()));
    resp
}

// ---------------------------------------------------------------------------------------------
// Criar texto
// ---------------------------------------------------------------------------------------------

impl OzVideo {
    /// Pasta onde motions novos são criados: a do projeto salvo, ou uma provisória (ao salvar,
    /// eles são levados para a pasta do projeto).
    fn pasta_de_motions_novos(&self) -> std::path::PathBuf {
        match &self.caminho {
            Some(c) => projeto::pasta_motions(c),
            None => self.config.pasta_cache().join(format!("motions-{}", std::process::id())),
        }
    }

    /// Botão "Texto" (T): cria um motion de texto no cursor e abre ele para editar.
    fn criar_texto(&mut self) {
        // com um motion aberto, o texto entra nele (por cima), para montar tarjas e packs
        if self.motion.is_some() {
            self.editar_motion(true, |p, c, _| oz_ponte::criar::adicionar_texto(p, c, "Seu texto").is_some());
            self.camada_sel = Some(0);
            self.focar_texto = true;
            return;
        }
        let Some(seq) = self.sessao.active_sequence() else { return };
        let (w, h) = (seq.settings.width, seq.settings.height);
        let fps = (seq.settings.frame_rate.num, seq.settings.frame_rate.den);
        let (proj, comp) = oz_ponte::criar::motion_texto(w, h, fps, 3.0, "Seu texto");
        let pasta = self.pasta_de_motions_novos();
        let resultado = std::fs::create_dir_all(&pasta)
            .map_err(|e| e.to_string())
            .and_then(|_| {
                let arquivo = projeto::livre(&pasta.join("Texto.ozmotion"));
                std::fs::write(&arquivo, oz_ponte::escrever_arquivo(&proj, comp)).map_err(|e| e.to_string())?;
                self.sessao.execute("graphics.newFromFile", json!({"path": arquivo.to_string_lossy(), "time": self.cursor.0})).map_err(|e| e.to_string())
            });
        match resultado {
            Ok(r) => {
                self.recarregar();
                if let Some(clip) = r["clip"].as_u64().map(ClipId) {
                    self.selecionar(clip);
                    // o cursor um pouco depois da entrada, onde o texto já aparece inteiro
                    self.cursor = Tick(self.cursor.0 + regua::tick(0.5).0);
                    self.abrir_motion(clip);
                    self.focar_texto = true;
                }
            }
            Err(e) => self.aviso = Some(format!("Não consegui criar o texto: {e}")),
        }
    }

    /// Seção TEXTO do painel, quando a camada escolhida é de texto.
    fn painel_texto(&mut self, ui: &mut Ui, i: usize) {
        let Some(m) = &self.motion else { return };
        let Some(atual) = oz_ponte::criar::ler_texto(m.fonte.projeto(), m.fonte.comp(), i) else { return };
        rotulo(ui, "TEXTO");
        ui.add_space(4.0);
        let mut novo = atual.clone();
        let caixa = ui.add(egui::TextEdit::multiline(&mut novo.texto).desired_rows(2).desired_width(ui.available_width() - 2.0 * ui.spacing().button_padding.x));
        if self.focar_texto {
            caixa.request_focus();
            // já seleciona tudo, para a pessoa sair digitando por cima de "Seu texto"
            if let Some(mut estado) = egui::TextEdit::load_state(ui.ctx(), caixa.id) {
                let tudo = egui::text::CCursorRange::two(egui::text::CCursor::new(0), egui::text::CCursor::new(novo.texto.chars().count()));
                estado.cursor.set_char_range(Some(tudo));
                estado.store(ui.ctx(), caixa.id);
            }
            self.focar_texto = false;
        }
        if caixa.gained_focus() {
            self.gesto_texto = false;
        }
        let mut passo_novo = false;
        if caixa.changed() {
            // a digitação inteira (até sair da caixa) é um passo só no Ctrl+Z
            passo_novo = !self.gesto_texto;
            self.gesto_texto = true;
        }
        ui.add_space(6.0);
        let mut mudou_estilo = false;
        self.estilo_por_palavra(ui, i, &atual.texto);
        ui.add_space(4.0);
        rotulo(ui, "TEXTO INTEIRO");
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            let meia = (ui.available_width() - 10.0) / 2.0;
            campo_caixa(ui, "Tamanho", meia, |ui| {
                let t = ui.add(egui::DragValue::new(&mut novo.tamanho).speed(0.5).range(4.0..=800.0).clamp_existing_to_range(false).fixed_decimals(0).suffix(" px"));
                if t.changed() {
                    mudou_estilo = true;
                    passo_novo |= comeco_de_gesto(&t);
                }
            });
            campo_caixa(ui, "Espaçamento", meia, |ui| {
                let t = ui.add(egui::DragValue::new(&mut novo.espacamento).speed(1.0).range(-200.0..=1000.0).clamp_existing_to_range(false).fixed_decimals(0));
                if t.changed() {
                    mudou_estilo = true;
                    passo_novo |= comeco_de_gesto(&t);
                }
            });
        });
        ui.add_space(6.0);
        // fonte e estilo
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Fonte").color(TEXTO_FRACO));
            let lista = self.fontes.get();
            let largura_fonte = (ui.available_width() - 72.0 - 3.0 * ui.spacing().item_spacing.x - 20.0).max(70.0);
            egui::ComboBox::from_id_salt("fonte-texto").width(largura_fonte).selected_text(cortar(&novo.fonte, (largura_fonte / 7.5) as usize)).show_ui(ui, |ui| {
                ui.add(egui::TextEdit::singleline(&mut self.busca_fonte).hint_text("Buscar fonte…").desired_width(180.0));
                let Some(lista) = lista else {
                    ui.label(egui::RichText::new("Lendo as fontes do Windows…").small().color(TEXTO_FRACO));
                    return;
                };
                let busca = self.busca_fonte.to_lowercase();
                egui::ScrollArea::vertical().max_height(280.0).show(ui, |ui| {
                    for (familia, estilos) in lista.iter().filter(|(f, _)| busca.is_empty() || f.to_lowercase().contains(&busca)) {
                        if ui.selectable_label(familia.eq_ignore_ascii_case(&novo.fonte), familia).clicked() {
                            novo.fonte = familia.clone();
                            // mantém o estilo se a família tiver; senão Bold, Regular ou o primeiro
                            if !estilos.iter().any(|e| e.eq_ignore_ascii_case(&novo.estilo)) {
                                novo.estilo = ["Bold", "Regular"].iter().find(|e| estilos.iter().any(|x| x.eq_ignore_ascii_case(e))).map(|e| e.to_string()).or_else(|| estilos.first().cloned()).unwrap_or_else(|| "Regular".into());
                            }
                            mudou_estilo = true;
                            passo_novo = true;
                        }
                    }
                });
            });
            let estilos: Vec<String> = lista_estilos(self.fontes.get(), &novo.fonte);
            egui::ComboBox::from_id_salt("estilo-texto").width(72.0).selected_text(cortar(&novo.estilo, 10)).show_ui(ui, |ui| {
                for e in estilos {
                    if ui.selectable_label(e.eq_ignore_ascii_case(&novo.estilo), &e).clicked() {
                        novo.estilo = e;
                        mudou_estilo = true;
                        passo_novo = true;
                    }
                }
            });
        });
        ui.add_space(6.0);
        // alinhamento (ícones)
        ui.horizontal(|ui| {
            for (a, nome) in oz_ponte::criar::Alinhamento::TODOS.into_iter().zip(["Alinhar à esquerda", "Centralizar", "Alinhar à direita"]) {
                if botao_alinhar(ui, a, novo.alinhamento == a).on_hover_text(nome).clicked() && novo.alinhamento != a {
                    novo.alinhamento = a;
                    mudou_estilo = true;
                    passo_novo = true;
                }
            }
        });
        ui.add_space(4.0);
        // estilos (TT, Tt, sublinhado, tachado, itálico, sobrescrito, subscrito) do texto inteiro
        self.linha_estilos_texto(ui, i, None);
        ui.add_space(6.0);
        ui.add_space(4.0);
        rotulo(ui, "CORES");
        ui.add_space(6.0);
        let meia = (ui.available_width() - 10.0) / 2.0;
        let mut ligado = novo.contorno > 0.0;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            let (a, fa) = chip_cor(ui, "Texto", &mut novo.cor, None, meia);
            let (b, fb) = chip_cor(ui, "Contorno", &mut novo.cor_contorno, Some(&mut ligado), meia);
            if a || b {
                mudou_estilo = true;
                passo_novo |= fa || fb;
            }
        });
        if ligado != (novo.contorno > 0.0) {
            novo.contorno = if ligado { (novo.tamanho * 0.06).round().max(2.0) } else { 0.0 };
            mudou_estilo = true;
            passo_novo = true;
        }
        if ligado {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("Espessura do contorno").size(11.5).color(TEXTO_FRACO));
                let r = ui.add(egui::DragValue::new(&mut novo.contorno).speed(0.2).range(0.5..=200.0).clamp_existing_to_range(false).fixed_decimals(1).suffix(" px"));
                if r.changed() {
                    mudou_estilo = true;
                    passo_novo |= comeco_de_gesto(&r);
                }
            });
        }
        if caixa.changed() || mudou_estilo {
            self.editar_motion(passo_novo, move |p, c, _| oz_ponte::criar::escrever_texto(p, c, i, &novo));
        }
        // sombra (efeito Drop Shadow da camada)
        let sombra = self.motion.as_ref().and_then(|m| oz_ponte::criar::ler_sombra(m.fonte.projeto(), m.fonte.comp(), i));
        ui.add_space(8.0);
        let mut ligada = sombra.is_some();
        let mut nova = sombra.unwrap_or_default();
        let mut mudou_sombra = false;
        let mut passo_sombra = false;
        ui.horizontal(|ui| {
            let (a, fa) = chip_cor(ui, "Sombra", &mut nova.cor, Some(&mut ligada), meia);
            if a {
                mudou_sombra = true;
                passo_sombra |= fa;
            }
        });
        ui.add_space(4.0);
        if ligada && sombra.is_some() {
            // duas colunas: Opacidade | Distância / Suavidade | Direção
            egui::Grid::new("sombra-texto").num_columns(4).spacing([8.0, 4.0]).show(ui, |ui| {
                let campos = [
                    ("Opacidade", &mut nova.opacidade, 0.0..=100.0, " %"),
                    ("Distância", &mut nova.distancia, 0.0..=500.0, " px"),
                    ("Suavidade", &mut nova.suavidade, 0.0..=250.0, " px"),
                    ("Direção", &mut nova.direcao, -360.0..=360.0, "°"),
                ];
                for (k, (nome, valor, faixa, sufixo)) in campos.into_iter().enumerate() {
                    ui.label(egui::RichText::new(nome).small().color(TEXTO_FRACO));
                    let r = ui.add(egui::DragValue::new(valor).speed(0.5).range(faixa).clamp_existing_to_range(false).fixed_decimals(0).suffix(sufixo));
                    if r.changed() {
                        mudou_sombra = true;
                        passo_sombra |= comeco_de_gesto(&r);
                    }
                    if k % 2 == 1 {
                        ui.end_row();
                    }
                }
            });
        }
        if mudou_sombra {
            let valor = ligada.then_some(nova);
            self.editar_motion(passo_sombra, move |p, c, _| oz_ponte::criar::escrever_sombra(p, c, i, valor));
        }
        ui.add_space(14.0);
    }
}

/// O que a pessoa fez numa linha de propriedade do painel.
enum AcaoProp {
    Nada,
    /// Clicou no cronômetro (ANIMAR / ANIMADO).
    Animar,
    /// Clicou no losango (criar/apagar keyframe no cursor).
    Key,
    /// Mudou o valor; o `bool` diz se é o começo de um gesto (passo novo no desfazer).
    Mudar(Valor, bool),
}

impl OzVideo {
    /// Transformação de um clipe comum, no instante do cursor.
    fn painel_transformacao_clipe(&mut self, ui: &mut Ui, c: &Clipe) {
        if !(c.inicio <= self.cursor && self.cursor < c.fim) {
            ui.label(egui::RichText::new("Leve o cursor para dentro do clipe para mudar posição, escala, rotação e opacidade.").small().color(TEXTO_FRACO));
            return;
        }
        rotulo(ui, &format!("TRANSFORMAÇÃO · NO CURSOR {}", regua::timecode(self.cursor, self.fps)));
        ui.add_space(6.0);
        let t = self.cursor;
        let lista: Vec<(Prop, Valor, bool, bool)> = Prop::TODAS.iter().filter_map(|p| propriedades_clipe::ler(&self.sessao, c.id, *p, t).map(|e| (*p, e.valor, e.animada, e.key_no_cursor))).collect();
        for (prop, acao) in grade_propriedades(ui, &lista) {
            let r = match acao {
                AcaoProp::Nada => continue,
                AcaoProp::Animar => propriedades_clipe::animar(&mut self.sessao, c.id, prop, t),
                AcaoProp::Key => propriedades_clipe::alternar_key(&mut self.sessao, c.id, prop, t),
                AcaoProp::Mudar(v, comeco) => propriedades_clipe::escrever(&mut self.sessao, c.id, prop, t, v, comeco),
            };
            if let Err(e) = r {
                self.aviso = Some(e);
            }
            // o visor redesenha pela revisão da sessão; a timeline não muda
            self.visor_chave = None;
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Legendas automáticas
// ---------------------------------------------------------------------------------------------

/// Escolhas da janela de legendas.
struct EscolhaLegendas {
    modelo: &'static str,
    /// `None` = detectar.
    idioma: Option<&'static str>,
    estilo: oz_ponte::legendas::Estilo,
}

impl Default for EscolhaLegendas {
    fn default() -> Self {
        Self { modelo: "whisper-base", idioma: Some("pt"), estilo: Default::default() }
    }
}

enum JanelaLegendas {
    Escolhendo,
    Baixando(transcricao::Trabalho<()>),
    Transcrevendo(transcricao::Trabalho<Vec<(filmcraft_project::ItemId, filmcraft_project::transcript::Transcript)>>),
    Erro(String),
}

impl OzVideo {
    fn abrir_legendas(&mut self) {
        if self.legendas.is_none() {
            self.legendas = Some(JanelaLegendas::Escolhendo);
        }
    }

    /// A sequência já tem transcrição (dá para gerar legendas sem transcrever de novo).
    fn tem_transcricao(&mut self) -> bool {
        !transcricao::palavras(&mut self.sessao).is_empty()
    }

    fn comecar_transcricao(&mut self) -> JanelaLegendas {
        let t = match &self.transcritor_teste {
            Some(t) => Ok(t.clone()),
            None => transcricao::carregar(self.escolha_legendas.modelo),
        };
        match t.and_then(|t| transcricao::transcrever(&self.sessao, t, self.escolha_legendas.idioma.map(str::to_string))) {
            Ok(tr) => JanelaLegendas::Transcrevendo(tr),
            Err(e) => JanelaLegendas::Erro(e),
        }
    }

    /// Com as palavras prontas no projeto, cria o motion de legendas e põe na timeline.
    fn criar_legendas(&mut self) -> Result<usize, String> {
        let palavras = transcricao::palavras(&mut self.sessao);
        let seq = self.sessao.active_sequence().ok_or("sem sequência")?;
        let (w, h) = (seq.settings.width, seq.settings.height);
        let fps = (seq.settings.frame_rate.num, seq.settings.frame_rate.den);
        let estilo = self.escolha_legendas.estilo.clone();
        let (proj, comp, comeco) = oz_ponte::legendas::motion_legendas(w, h, fps, &palavras, &estilo).ok_or("Nenhuma fala encontrada no áudio.")?;
        let blocos = proj.comp(comp).map_or(0, |c| c.layers.len());
        let pasta = self.pasta_de_motions_novos();
        std::fs::create_dir_all(&pasta).map_err(|e| e.to_string())?;
        let arquivo = projeto::livre(&pasta.join("Legendas.ozmotion"));
        let dados = oz_ponte::legendas::DadosLegendas { palavras: palavras.clone(), estilo: estilo.clone() };
        let extras = json!({ oz_ponte::legendas::CHAVE_EXTRA: dados });
        std::fs::write(&arquivo, oz_ponte::escrever_arquivo_com(&proj, comp, Some(extras))).map_err(|e| e.to_string())?;
        let r = self.sessao.execute("graphics.newFromFile", json!({"path": arquivo.to_string_lossy(), "time": comeco.0})).map_err(|e| e.to_string())?;
        self.recarregar();
        if let Some(c) = r["clip"].as_u64().map(ClipId) {
            self.selecionar(c);
        }
        Ok(blocos)
    }

    fn janela_legendas(&mut self, ctx: &egui::Context) {
        let Some(estado) = self.legendas.take() else { return };
        let mut fechar = false;
        let mut proximo: Option<JanelaLegendas> = None;
        let quadro = egui::Frame::new().fill(SUPERFICIE).stroke(Stroke::new(1.0, BORDA)).corner_radius(10).inner_margin(egui::Margin::same(18));
        egui::Modal::new(egui::Id::new("legendas")).frame(quadro).backdrop_color(Color32::from_black_alpha(170)).show(ctx, |ui| {
            ui.set_width(540.0);
            // o trilho dos sliders precisa contrastar com o fundo da janela
            let v = ui.visuals_mut();
            v.widgets.inactive.bg_fill = BORDA_FORTE;
            v.slider_trailing_fill = true;
            v.selection.bg_fill = TEXTO_FRACO;
            ui.spacing_mut().slider_width = 220.0;
            ui.label(egui::RichText::new("Legendas automáticas").font(tema::forte(17.0)));
            ui.label(egui::RichText::new("Transcreve a fala no seu PC (nada vai para a internet) e cria legendas palavra por palavra, editáveis no motion.").small().color(TEXTO_FRACO));
            ui.add_space(14.0);
            match estado {
                JanelaLegendas::Escolhendo => {
                    let modelos = transcricao::modelos();
                    rotulo(ui, "PRECISÃO");
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        for m in &modelos {
                            let texto = format!("{}\n{}", m.nome, if m.baixado { "pronto".to_string() } else { format!("baixar {} MB", m.megabytes) });
                            if aba(ui, &texto, self.escolha_legendas.modelo == m.id).on_hover_text(m.descricao).clicked() {
                                self.escolha_legendas.modelo = m.id;
                            }
                        }
                    });
                    ui.add_space(10.0);
                    rotulo(ui, "IDIOMA DA FALA");
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        for (id, nome) in [(Some("pt"), "Português"), (Some("en"), "Inglês"), (Some("es"), "Espanhol"), (None, "Detectar")] {
                            if aba(ui, nome, self.escolha_legendas.idioma == id).clicked() {
                                self.escolha_legendas.idioma = id;
                            }
                        }
                    });
                    ui.add_space(12.0);
                    rotulo(ui, "ESTILO");
                    ui.add_space(4.0);
                    if let Some(novo) = galeria_presets(ui, &self.escolha_legendas.estilo, 3) {
                        self.escolha_legendas.estilo = novo;
                    }
                    let e = &mut self.escolha_legendas.estilo;
                    egui::CollapsingHeader::new(egui::RichText::new("Ajustar").color(TEXTO_FRACO)).id_salt("ajustar-legendas").show(ui, |ui| {
                    egui::Grid::new("estilo-legendas").num_columns(2).spacing(vec2(14.0, 8.0)).show(ui, |ui| {
                        ui.label(egui::RichText::new("Palavras por vez").color(TEXTO_FRACO));
                        ui.add(egui::Slider::new(&mut e.palavras_por_bloco, 1..=6));
                        ui.end_row();
                        ui.label(egui::RichText::new("Cores").color(TEXTO_FRACO));
                        ui.horizontal(|ui| {
                            seletor_cor::botao_cor(ui, &mut e.cor, true);
                            ui.label(egui::RichText::new("texto").small().color(TEXTO_FRACO));
                            ui.add_space(8.0);
                            seletor_cor::botao_cor(ui, &mut e.cor_destaque, true);
                            ui.label(egui::RichText::new("palavra falada").small().color(TEXTO_FRACO));
                        });
                        ui.end_row();
                        ui.label(egui::RichText::new("Tamanho").color(TEXTO_FRACO));
                        let mut pct = e.tamanho * 100.0;
                        if ui.add(egui::Slider::new(&mut pct, 3.0..=15.0).suffix("%")).changed() {
                            e.tamanho = pct / 100.0;
                        }
                        ui.end_row();
                        ui.label(egui::RichText::new("Altura").color(TEXTO_FRACO));
                        let mut alt = e.altura * 100.0;
                        if ui.add(egui::Slider::new(&mut alt, 10.0..=95.0).suffix("% (do topo)")).changed() {
                            e.altura = alt / 100.0;
                        }
                        ui.end_row();
                        ui.label("");
                        ui.horizontal(|ui| {
                            ui.checkbox(&mut e.maiusculas, "MAIÚSCULAS");
                            ui.checkbox(&mut e.contorno, "Contorno");
                        });
                        ui.end_row();
                        ui.label(egui::RichText::new("Palavra falada").color(TEXTO_FRACO));
                        let mut pct = e.escala_destaque * 100.0;
                        if ui.add(egui::Slider::new(&mut pct, 100.0..=150.0).suffix("% do tamanho")).changed() {
                            e.escala_destaque = pct / 100.0;
                        }
                        ui.end_row();
                    });
                    });
                    ui.add_space(16.0);
                    let modelo = modelos.iter().find(|m| m.id == self.escolha_legendas.modelo).cloned();
                    let pronto = self.transcritor_teste.is_some() || modelo.as_ref().is_some_and(|m| m.baixado);
                    let ja_tem = self.tem_transcricao();
                    ui.horizontal(|ui| {
                        if ui.button("Cancelar").clicked() {
                            fechar = true;
                        }
                        if ja_tem && ui.button("Usar a transcrição que já existe").clicked() {
                            proximo = Some(match self.criar_legendas() {
                                Ok(n) => {
                                    self.aviso = Some(format!("Legendas criadas: {n} blocos."));
                                    fechar = true;
                                    JanelaLegendas::Escolhendo
                                }
                                Err(e) => JanelaLegendas::Erro(e),
                            });
                        }
                        let rotulo_botao = if pronto { "Gerar legendas".to_string() } else { format!("Baixar modelo ({} MB) e gerar", modelo.as_ref().map_or(0, |m| m.megabytes)) };
                        if ui.add(egui::Button::new(egui::RichText::new(rotulo_botao).color(FUNDO)).fill(DESTAQUE)).clicked() {
                            proximo = Some(if pronto { self.comecar_transcricao() } else { JanelaLegendas::Baixando(transcricao::baixar(self.escolha_legendas.modelo)) });
                        }
                    });
                    if !pronto {
                        ui.add_space(6.0);
                        ui.label(egui::RichText::new("O modelo é baixado uma vez só, do repositório oficial da OpenAI (Hugging Face), e fica no seu PC.").small().color(TEXTO_FRACO));
                    }
                    if proximo.is_none() && !fechar {
                        proximo = Some(JanelaLegendas::Escolhendo);
                    }
                }
                JanelaLegendas::Baixando(t) => {
                    ui.label("Baixando o modelo…");
                    ui.add(egui::ProgressBar::new(t.fracao()).show_percentage());
                    ui.add_space(10.0);
                    if ui.button("Cancelar").clicked() {
                        t.cancelar.store(true, std::sync::atomic::Ordering::Relaxed);
                    }
                    ctx.request_repaint_after(std::time::Duration::from_millis(150));
                    proximo = Some(match t.resultado.try_recv() {
                        Ok(Ok(())) => self.comecar_transcricao(),
                        Ok(Err(e)) => JanelaLegendas::Erro(format!("O download não terminou: {e}")),
                        Err(_) => JanelaLegendas::Baixando(t),
                    });
                }
                JanelaLegendas::Transcrevendo(t) => {
                    ui.label("Ouvindo o áudio e escrevendo as falas…");
                    ui.add(egui::ProgressBar::new(t.fracao()).show_percentage());
                    ui.add_space(10.0);
                    if ui.button("Cancelar").clicked() {
                        t.cancelar.store(true, std::sync::atomic::Ordering::Relaxed);
                    }
                    ctx.request_repaint_after(std::time::Duration::from_millis(150));
                    proximo = Some(match t.resultado.try_recv() {
                        Ok(Ok(feitos)) => match transcricao::aplicar(&mut self.sessao, &feitos).and_then(|_| self.criar_legendas()) {
                            Ok(n) => {
                                self.aviso = Some(format!("Legendas criadas: {n} blocos."));
                                fechar = true;
                                JanelaLegendas::Escolhendo
                            }
                            Err(e) => JanelaLegendas::Erro(e),
                        },
                        Ok(Err(e)) => JanelaLegendas::Erro(format!("A transcrição não terminou: {e}")),
                        Err(_) => JanelaLegendas::Transcrevendo(t),
                    });
                }
                JanelaLegendas::Erro(e) => {
                    ui.label(egui::RichText::new(&e).color(Color32::from_rgb(0xE5, 0x8A, 0x6A)));
                    ui.add_space(12.0);
                    ui.horizontal(|ui| {
                        if ui.button("Voltar").clicked() {
                            proximo = Some(JanelaLegendas::Escolhendo);
                        }
                        if ui.button("Fechar").clicked() {
                            fechar = true;
                        }
                    });
                    if proximo.is_none() && !fechar {
                        proximo = Some(JanelaLegendas::Erro(e));
                    }
                }
            }
        });
        let ocupado = matches!(proximo, Some(JanelaLegendas::Baixando(_) | JanelaLegendas::Transcrevendo(_)));
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) && !ocupado {
            fechar = true;
        }
        self.legendas = if fechar { None } else { proximo };
    }
}

// ---------------------------------------------------------------------------------------------
// Alças no visor
// ---------------------------------------------------------------------------------------------

/// Distância (pixels de tela) em que um canto da caixa conta como "pegar a alça".
const PEGA_ALCA: f32 = 9.0;

enum ArrasteVisor {
    /// Mover: posição inicial do clipe e do ponteiro (pixels da sequência).
    Mover { clip: ClipId, pos0: [f64; 2], de: [f64; 2], primeiro: bool },
    /// Escala pelo canto: centro da caixa, onde o ponteiro começou e a escala inicial.
    Escala { clip: ClipId, centro: [f64; 2], de: [f64; 2], escala0: f64, primeiro: bool },
    /// Girar pela alça de cima: centro da caixa, onde o ponteiro começou e a rotação inicial.
    Girar { clip: ClipId, centro: [f64; 2], de: [f64; 2], rot0: f64, primeiro: bool },
}

/// A alça de girar (tela): acima do meio do lado de cima da caixa, para fora.
fn alca_de_girar(cantos: &[Pos2]) -> Option<Pos2> {
    let meio_cima = cantos[0] + (cantos[1] - cantos[0]) / 2.0;
    let centro = cantos.iter().fold(Pos2::ZERO, |a, k| a + k.to_vec2() / 4.0);
    let dir = meio_cima - centro;
    (dir.length() > 1.0).then(|| meio_cima + dir.normalized() * 24.0)
}

/// Desenha a alça de girar ligada ao meio do lado de cima.
fn desenhar_alca_de_girar(p: &egui::Painter, cantos: &[Pos2], cor: Color32) {
    if let Some(a) = alca_de_girar(cantos) {
        let meio_cima = cantos[0] + (cantos[1] - cantos[0]) / 2.0;
        p.line_segment([meio_cima, a], Stroke::new(1.0, cor));
        p.circle(a, 5.0, FUNDO, Stroke::new(1.5, cor));
    }
}

impl OzVideo {
    fn alcas_no_visor(&mut self, ui: &mut Ui, r: Rect) {
        self.visor_tela = Some(r);
        let Some(seq) = self.sessao.active_sequence() else { return };
        let (sw, sh) = (f64::from(seq.settings.width), f64::from(seq.settings.height));
        let para_tela = |p: [f64; 2]| Pos2::new(r.left() + (p[0] / sw) as f32 * r.width(), r.top() + (p[1] / sh) as f32 * r.height());
        let da_tela = |p: Pos2| [f64::from((p.x - r.left()) / r.width()) * sw, f64::from((p.y - r.top()) / r.height()) * sh];
        let caixas = alcas::caixas(&self.sessao, &self.trilhas, self.cursor);
        let selecionada = self.selecionado.and_then(|id| caixas.iter().find(|c| c.clip == id)).cloned();
        let canto_sob = |p: Pos2, c: &alcas::Caixa| c.cantos.iter().any(|k| para_tela(*k).distance(p) <= PEGA_ALCA);
        let girar_sob = |p: Pos2, c: &alcas::Caixa| alca_de_girar(&c.cantos.map(para_tela)).is_some_and(|a| a.distance(p) <= PEGA_ALCA);

        let resp = ui.interact(r.expand(PEGA_ALCA + 30.0), ui.id().with("visor-alcas"), Sense::click_and_drag());
        // clicar ou arrastar aqui tira o foco de caixas de texto (o Ctrl+Z volta a ser da edição)
        if resp.drag_started() || resp.clicked() {
            soltar_foco(ui.ctx());
        }
        let t = self.cursor;
        if let Some(p) = resp.hover_pos() {
            let icone = match (&self.arraste_visor, &selecionada) {
                (Some(ArrasteVisor::Escala { .. }), _) => Some(egui::CursorIcon::ResizeNwSe),
                (Some(ArrasteVisor::Mover { .. }), _) => Some(egui::CursorIcon::Move),
                (Some(ArrasteVisor::Girar { .. }), _) => Some(egui::CursorIcon::PointingHand),
                (_, Some(c)) if girar_sob(p, c) => Some(egui::CursorIcon::PointingHand),
                (_, Some(c)) if canto_sob(p, c) => Some(egui::CursorIcon::ResizeNwSe),
                _ => alcas::clipe_em(&caixas, da_tela(p)).map(|_| egui::CursorIcon::Move),
            };
            if let Some(i) = icone {
                ui.ctx().set_cursor_icon(i);
            }
        }
        if resp.clicked()
            && let Some(p) = resp.interact_pointer_pos()
        {
            match alcas::clipe_em(&caixas, da_tela(p)) {
                Some(id) => self.selecionar(id),
                None => self.selecionado = None,
            }
        }
        if resp.drag_started()
            && let Some(o) = ui.input(|i| i.pointer.press_origin())
        {
            let de = da_tela(o);
            self.arraste_visor = match &selecionada {
                Some(c) if girar_sob(o, c) => {
                    let rot0 = match propriedades_clipe::ler(&self.sessao, c.clip, Prop::Rotacao, t).map(|e| e.valor) {
                        Some(Valor::Um(v)) => v,
                        _ => 0.0,
                    };
                    Some(ArrasteVisor::Girar { clip: c.clip, centro: c.centro(), de, rot0, primeiro: true })
                }
                Some(c) if canto_sob(o, c) => {
                    let escala0 = match propriedades_clipe::ler(&self.sessao, c.clip, Prop::Escala, t).map(|e| e.valor) {
                        Some(Valor::Um(v)) => v,
                        _ => 100.0,
                    };
                    Some(ArrasteVisor::Escala { clip: c.clip, centro: c.centro(), de, escala0, primeiro: true })
                }
                _ => match alcas::clipe_em(&caixas, de) {
                    Some(id) => {
                        self.selecionar(id);
                        let pos0 = match propriedades_clipe::ler(&self.sessao, id, Prop::Posicao, t).map(|e| e.valor) {
                            Some(Valor::XY(x, y)) => [x, y],
                            _ => [sw / 2.0, sh / 2.0],
                        };
                        Some(ArrasteVisor::Mover { clip: id, pos0, de, primeiro: true })
                    }
                    None => None,
                },
            };
        }
        if resp.dragged()
            && let Some(p) = resp.interact_pointer_pos()
        {
            let agora = da_tela(p);
            let shift = ui.input(|i| i.modifiers.shift);
            let mudanca = match &mut self.arraste_visor {
                Some(ArrasteVisor::Mover { clip, pos0, de, primeiro }) => {
                    let novo = Valor::XY((pos0[0] + agora[0] - de[0]).round(), (pos0[1] + agora[1] - de[1]).round());
                    Some((*clip, Prop::Posicao, novo, std::mem::replace(primeiro, false)))
                }
                Some(ArrasteVisor::Escala { clip, centro, de, escala0, primeiro }) => {
                    let v = (*escala0 * alcas::fator_escala(*centro, *de, agora)).max(1.0);
                    Some((*clip, Prop::Escala, Valor::Um((v * 10.0).round() / 10.0), std::mem::replace(primeiro, false)))
                }
                Some(ArrasteVisor::Girar { clip, centro, de, rot0, primeiro }) => {
                    let v = alcas::angulo_girado(*rot0, alcas::giro(*centro, *de, agora), shift);
                    Some((*clip, Prop::Rotacao, Valor::Um(v), std::mem::replace(primeiro, false)))
                }
                None => None,
            };
            if let Some((clip, prop, valor, comeco)) = mudanca
                && let Err(e) = propriedades_clipe::escrever(&mut self.sessao, clip, prop, t, valor, comeco)
            {
                self.aviso = Some(e);
            }
        }
        if resp.drag_stopped() {
            self.arraste_visor = None;
        }

        // desenho: contorno fino ao passar por cima; caixa com alças no selecionado
        let p = ui.painter_at(r.expand(PEGA_ALCA + 30.0));
        if let Some(h) = resp.hover_pos().and_then(|h| caixas.iter().find(|c| c.contem(da_tela(h))))
            && Some(h.clip) != self.selecionado
        {
            let pts: Vec<Pos2> = h.cantos.iter().map(|k| para_tela(*k)).collect();
            p.add(egui::Shape::closed_line(pts, Stroke::new(1.0, Color32::from_white_alpha(120))));
        }
        let atual = self.selecionado.and_then(|id| alcas::caixas(&self.sessao, &self.trilhas, t).into_iter().find(|c| c.clip == id));
        if let Some(c) = atual {
            let pts: Vec<Pos2> = c.cantos.iter().map(|k| para_tela(*k)).collect();
            p.add(egui::Shape::closed_line(pts.clone(), Stroke::new(1.5, DESTAQUE)));
            desenhar_alca_de_girar(&p, &pts, DESTAQUE);
            for k in pts {
                p.rect(Rect::from_center_size(k, vec2(8.0, 8.0)), 1.5, DESTAQUE, Stroke::new(1.0, FUNDO), StrokeKind::Outside);
            }
            let m = para_tela(c.centro());
            p.line_segment([m - vec2(5.0, 0.0), m + vec2(5.0, 0.0)], Stroke::new(1.0, DESTAQUE));
            p.line_segment([m - vec2(0.0, 5.0), m + vec2(0.0, 5.0)], Stroke::new(1.0, DESTAQUE));
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Alças no visor dentro do motion (camadas: textos, legendas, formas)
// ---------------------------------------------------------------------------------------------


impl OzVideo {
    /// Pixels da composição do motion → tela, e o caminho de volta, para a vista atual.
    fn mapa_tela_motion(&self, r: Rect) -> Option<(filmcraft_geom::Affine, f64, f64)> {
        let m = self.motion.as_ref()?;
        let comp = m.fonte.projeto().comp(m.fonte.comp())?;
        let (cw, ch) = (f64::from(comp.width), f64::from(comp.height));
        // comp → "espaço da imagem do visor" (pixels da sequência ou da composição)
        let (para_img, iw, ih) = if self.vista == Vista::SoMotion {
            (filmcraft_geom::Affine::IDENTITY, cw, ch)
        } else {
            let (mat, _) = alcas::matriz_do_clipe(&self.sessao, m.clip, self.cursor)?;
            let seq = self.sessao.active_sequence()?;
            (mat, f64::from(seq.settings.width), f64::from(seq.settings.height))
        };
        // imagem → tela
        let escala = filmcraft_geom::Affine { a: f64::from(r.width()) / iw, b: 0.0, c: 0.0, d: f64::from(r.height()) / ih, e: f64::from(r.left()), f: f64::from(r.top()) };
        Some((escala.then_apply(&para_img), cw, ch))
    }

}

/// Tira o foco do teclado de qualquer campo (caixa de texto, número), para os atalhos de edição
/// (Ctrl+Z, Delete…) voltarem a valer.
fn soltar_foco(ctx: &egui::Context) {
    ctx.memory_mut(|m| {
        if let Some(id) = m.focused() {
            m.surrender_focus(id);
        }
    });
}

// ---------------------------------------------------------------------------------------------
// Presets de legenda
// ---------------------------------------------------------------------------------------------

/// Galeria de presets de legenda. Devolve o estilo escolhido quando a pessoa clica num cartão.
fn galeria_presets(ui: &mut Ui, atual: &oz_ponte::legendas::Estilo, colunas: usize) -> Option<oz_ponte::legendas::Estilo> {
    let mut escolhido = None;
    let largura = (ui.available_width() - 8.0 * (colunas as f32 - 1.0)) / colunas as f32;
    let presets = oz_ponte::legendas::presets();
    for linha in presets.chunks(colunas) {
        ui.horizontal(|ui| {
            for p in linha {
                if cartao_preset(ui, p, largura, &p.estilo == atual).clicked() {
                    escolhido = Some(p.estilo.clone());
                }
            }
        });
        ui.add_space(4.0);
    }
    escolhido
}

/// Um cartão: amostra "FALA GALERA" com a segunda palavra como a falada, e o nome do preset.
fn cartao_preset(ui: &mut Ui, p: &oz_ponte::legendas::Preset, largura: f32, escolhido: bool) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(vec2(largura, 54.0), Sense::click());
    let pintor = ui.painter();
    let (fundo, borda) = if escolhido { (SELECIONADO, Stroke::new(1.0, Color32::from_gray(0x8A))) } else if resp.hovered() { (SUPERFICIE, Stroke::new(1.0, BORDA_FORTE)) } else { (FUNDO, Stroke::new(1.0, DIVISOR)) };
    pintor.rect(r, 7.0, fundo, borda, StrokeKind::Inside);
    let e = &p.estilo;
    let cor = |c: [f32; 4]| Color32::from_rgba_unmultiplied((c[0] * 255.0) as u8, (c[1] * 255.0) as u8, (c[2] * 255.0) as u8, (c[3] * 255.0) as u8);
    let caixa = |t: &str| if e.maiusculas { t.to_uppercase() } else { t.to_string() };
    let tam = 14.0;
    let mut job = egui::text::LayoutJob::default();
    let mut add = |t: &str, c: Color32, s: f32| job.append(t, 0.0, egui::TextFormat { font_id: tema::forte(s), color: c, ..Default::default() });
    add(&caixa("fala "), cor(e.cor), tam);
    add(&caixa("galera"), cor(e.cor_destaque), tam * e.escala_destaque as f32);
    let galeria = ui.fonts_mut(|f| f.layout_job(job));
    let pos = Pos2::new(r.center().x - galeria.size().x / 2.0, r.top() + 12.0);
    if e.contorno {
        // um contorno simples: a mesma amostra em preto, deslocada em volta
        for d in [vec2(-1.0, 0.0), vec2(1.0, 0.0), vec2(0.0, -1.0), vec2(0.0, 1.0)] {
            pintor.galley_with_override_text_color(pos + d, galeria.clone(), Color32::BLACK);
        }
    }
    pintor.galley(pos, galeria, TEXTO);
    pintor.text(Pos2::new(r.center().x, r.bottom() - 13.0), Align2::CENTER_CENTER, p.nome, tema::mono(10.0), if escolhido { TEXTO } else { ROTULO });
    // com o mouse em cima, a legenda toca em loop numa dica ao lado, com o quadro inteiro: a
    // animação (o "Pop" crescendo, por exemplo) nunca sai cortada pelo cartão
    resp.on_hover_ui(|ui| previa_hover::previa_legenda_grande(ui, p))
}

impl OzVideo {
    /// Troca o estilo da legenda aberta: refaz as camadas a partir das palavras guardadas.
    fn trocar_estilo_legenda(&mut self, estilo: oz_ponte::legendas::Estilo) {
        let Some(m) = &self.motion else { return };
        let Some(dados) = &m.legendas else { return };
        let Some(comp) = m.fonte.projeto().comp(m.fonte.comp()) else { return };
        let (w, h, fps) = (comp.width, comp.height, (comp.frame_rate.num, comp.frame_rate.den));
        let palavras = dados.palavras.clone();
        let Some((projeto, comp, _)) = oz_ponte::legendas::motion_legendas(w, h, fps, &palavras, &estilo) else { return };
        self.trocar_versao_motion(true, VersaoMotion { projeto, comp, legendas: Some(oz_ponte::legendas::DadosLegendas { palavras, estilo }) });
    }

    /// Seção ESTILO DA LEGENDA no painel do motion (só em motions de legenda).
    fn painel_estilo_legenda(&mut self, ui: &mut Ui) {
        let Some(atual) = self.motion.as_ref().and_then(|m| m.legendas.as_ref()).map(|d| d.estilo.clone()) else { return };
        rotulo(ui, "ESTILO DA LEGENDA");
        ui.add_space(4.0);
        let mut novo = galeria_presets(ui, &atual, 2);
        let mut e = atual.clone();
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Palavras por vez").color(TEXTO_FRACO));
            if ui.add(egui::DragValue::new(&mut e.palavras_por_bloco).range(1..=8).clamp_existing_to_range(false)).changed() {
                novo = Some(e.clone());
            }
        });
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Cores").color(TEXTO_FRACO));
            let a = seletor_cor::botao_cor(ui, &mut e.cor, true);
            let b = seletor_cor::botao_cor(ui, &mut e.cor_destaque, true);
            if (a.changed() && !a.dragged()) || (b.changed() && !b.dragged()) || a.drag_stopped() || b.drag_stopped() {
                novo = Some(e.clone());
            }
        });
        ui.label(egui::RichText::new("Trocar o estilo refaz as legendas (ajustes feitos camada por camada se perdem; Ctrl+Z volta).").small().color(TEXTO_FRACO));
        if let Some(n) = novo
            && n != atual
        {
            self.trocar_estilo_legenda(n);
        }
        ui.add_space(14.0);
    }
}

// ---------------------------------------------------------------------------------------------
// Análise de qualidade
// ---------------------------------------------------------------------------------------------

enum EstadoAnalise {
    Parada,
    Medindo(std::sync::mpsc::Receiver<analise::Medicao>),
    Pronta(analise::Relatorio),
}

struct JanelaAnalise {
    destino: analise::Destino,
    estado: EstadoAnalise,
}

impl OzVideo {
    fn abrir_analise(&mut self) {
        if self.analise.is_none() {
            let destino = match self.sessao.active_sequence() {
                Some(q) if q.settings.height > q.settings.width => analise::Destino::Curto,
                _ => analise::Destino::Longo,
            };
            self.analise = Some(JanelaAnalise { destino, estado: EstadoAnalise::Parada });
            self.analisar();
        }
    }

    /// Começa a medição do áudio numa thread.
    fn analisar(&mut self) {
        let Some(j) = &mut self.analise else { return };
        let Some(fonte) = som::FonteSom::da_sessao(&self.sessao) else { return };
        let (dur, pausa) = (self.duracao, j.destino.pausa_max());
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(analise::medir(&fonte, dur, pausa));
        });
        j.estado = EstadoAnalise::Medindo(rx);
    }

    /// Trechos da timeline cobertos por motions de legenda.
    fn trechos_com_legenda(&self) -> Vec<(Tick, Tick)> {
        self.trilhas
            .iter()
            .flat_map(|t| &t.clipes)
            .filter(|c| {
                c.arquivo_motion
                    .as_ref()
                    .and_then(|a| std::fs::read(a).ok())
                    .and_then(|b| oz_ponte::ler_extras(&b))
                    .is_some_and(|e| e.get(oz_ponte::legendas::CHAVE_EXTRA).is_some())
            })
            .map(|c| (c.inicio, c.fim))
            .collect()
    }

    /// Blocos de legenda na tela e músicas, para a análise.
    fn extras_da_analise(&self) -> analise::Extras {
        let mut blocos = Vec::new();
        for c in self.trilhas.iter().flat_map(|t| &t.clipes) {
            let Some(dados) = c
                .arquivo_motion
                .as_ref()
                .and_then(|a| std::fs::read(a).ok())
                .and_then(|b| oz_ponte::ler_extras(&b))
                .and_then(|e| e.get(oz_ponte::legendas::CHAVE_EXTRA).cloned())
                .and_then(|d| serde_json::from_value::<oz_ponte::legendas::DadosLegendas>(d).ok())
            else {
                continue;
            };
            let Some(primeira) = dados.palavras.first().map(|p| p.inicio) else { continue };
            // a primeira palavra está no começo do clipe; cada bloco fica até o próximo começar
            let na_timeline = |t: i64| Tick(c.inicio.0 + t - primeira.0 - c.corte_inicio.0);
            // os mesmos blocos que o motion de legendas monta (tamanho, pausas e pontuação)
            let grupos = oz_ponte::legendas::blocos(&dados.palavras, dados.estilo.palavras_por_bloco);
            for (k, g) in grupos.iter().enumerate() {
                let fim = grupos.get(k + 1).map_or(g.palavras.last().map_or(0, |p| p.fim.0), |prox| prox.inicio().0);
                let (a, b) = (na_timeline(g.inicio().0), na_timeline(fim));
                if b > c.inicio && a < c.fim {
                    blocos.push((a.max(c.inicio), b.min(c.fim)));
                }
            }
        }
        let musicas = self.trilhas.iter().flat_map(|t| &t.clipes).filter(|c| self.cor_do_clipe(c) == COR_MUSICA).map(|c| (c.id, c.inicio, c.fim, c.abaixa_na_fala)).collect();
        analise::Extras { blocos_legenda: blocos, musicas }
    }

    fn clipes_de_audio(&self) -> Vec<ClipId> {
        self.trilhas.iter().filter(|t| t.sigla.starts_with('A')).flat_map(|t| t.clipes.iter().map(|c| c.id)).collect()
    }

    fn corrigir_problema(&mut self, c: &analise::Correcao) {
        if *c == analise::Correcao::GerarLegendas {
            self.analise = None;
            self.abrir_legendas();
            return;
        }
        let audio = self.clipes_de_audio();
        let r = analise::corrigir(&mut self.sessao, c, &audio);
        self.depois_de_editar(r);
        // a timeline mudou: mede de novo
        self.analisar();
    }

    /// Corta todos os silêncios de uma vez (do último para o primeiro, para os tempos não mudarem).
    fn cortar_todos_os_silencios(&mut self, problemas: &[analise::Problema]) {
        let mut cortes: Vec<(Tick, Tick)> = problemas
            .iter()
            .filter_map(|p| match p.correcao {
                Some(analise::Correcao::CortarTrecho(a, b)) => Some((a, b)),
                _ => None,
            })
            .collect();
        cortes.sort_by_key(|(a, _)| std::cmp::Reverse(a.0));
        for (a, b) in cortes {
            if let Err(e) = analise::corrigir(&mut self.sessao, &analise::Correcao::CortarTrecho(a, b), &[]) {
                self.aviso = Some(e);
                break;
            }
        }
        self.depois_de_editar(Ok(()));
        self.analisar();
    }

    fn janela_analise(&mut self, ctx: &egui::Context) {
        let Some(mut j) = self.analise.take() else { return };
        // chegou a medição: monta o relatório
        if let EstadoAnalise::Medindo(rx) = &j.estado {
            match rx.try_recv() {
                Ok(m) => {
                    let palavras = transcricao::palavras(&mut self.sessao);
                    let extras = self.extras_da_analise();
                    j.estado = EstadoAnalise::Pronta(analise::avaliar_completo(&m, &palavras, &self.trechos_com_legenda(), &extras, j.destino));
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => ctx.request_repaint_after(std::time::Duration::from_millis(100)),
                Err(_) => j.estado = EstadoAnalise::Parada,
            }
        }
        let mut fechar = false;
        let mut acao: Option<analise::Correcao> = None;
        let mut cortar_todos: Option<Vec<analise::Problema>> = None;
        let mut reanalisar = false;
        let mut ir: Option<Tick> = None;
        let quadro = egui::Frame::new().fill(SUPERFICIE).stroke(Stroke::new(1.0, BORDA)).corner_radius(10).inner_margin(egui::Margin::same(18));
        egui::Modal::new(egui::Id::new("analise")).frame(quadro).backdrop_color(Color32::from_black_alpha(170)).show(ctx, |ui| {
            ui.set_width(620.0);
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("Análise de qualidade").font(tema::forte(17.0)));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Fechar").clicked() {
                        fechar = true;
                    }
                });
            });
            ui.label(egui::RichText::new("Só o que dá para medir: áudio, falas vazias, ritmo, legendas e vícios de linguagem. Sem nota de viralidade.").small().color(TEXTO_FRACO));
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                rotulo(ui, "DESTINO");
                for d in [analise::Destino::Curto, analise::Destino::Longo] {
                    if aba(ui, d.nome(), j.destino == d).clicked() && j.destino != d {
                        j.destino = d;
                        reanalisar = true;
                    }
                }
            });
            ui.add_space(12.0);
            match &j.estado {
                EstadoAnalise::Parada => {
                    if ui.button("Analisar").clicked() {
                        reanalisar = true;
                    }
                }
                EstadoAnalise::Medindo(_) => {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label("Ouvindo o vídeo inteiro…");
                    });
                }
                EstadoAnalise::Pronta(rel) => {
                    ui.horizontal(|ui| {
                        for (cat, nota) in &rel.notas {
                            cartao_nota(ui, cat.nome(), *nota);
                        }
                    });
                    ui.add_space(12.0);
                    if rel.problemas.is_empty() {
                        ui.label(egui::RichText::new("Nada para corrigir.").color(TEXTO));
                    } else {
                        ui.horizontal(|ui| {
                            rotulo(ui, &format!("PROBLEMAS · {}", rel.problemas.len()));
                            // "cortar todos" por tipo: silêncios e vícios
                            let cortaveis = |cat: analise::Categoria| rel.problemas.iter().filter(|p| p.categoria == cat && matches!(p.correcao, Some(analise::Correcao::CortarTrecho(..)))).cloned().collect::<Vec<_>>();
                            let (silencios, vicios) = (cortaveis(analise::Categoria::FalasVazias), cortaveis(analise::Categoria::Vicios));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if vicios.len() > 1 && ui.button(format!("Cortar os {} vícios", vicios.len())).clicked() {
                                    cortar_todos = Some(vicios.clone());
                                }
                                if silencios.len() > 1 && ui.button(format!("Cortar os {} silêncios", silencios.len())).clicked() {
                                    cortar_todos = Some(silencios.clone());
                                }
                            });
                        });
                        ui.add_space(4.0);
                        // a altura acompanha a lista (até 300 px; mais que isso, rola)
                        let altura = (rel.problemas.len() as f32 * 34.0).min(300.0);
                        egui::ScrollArea::vertical().max_height(300.0).min_scrolled_height(altura).show(ui, |ui| {
                            for p in &rel.problemas {
                                ui.horizontal(|ui| {
                                    ui.label(egui::RichText::new(p.categoria.nome().to_uppercase()).font(tema::mono(10.0)).color(ROTULO));
                                    ui.label(egui::RichText::new(regua::rotulo(regua::seg(p.inicio))).font(tema::mono(11.0)).color(TEXTO_FRACO));
                                    ui.label(&p.texto);
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        if let Some(c) = &p.correcao {
                                            let nome = match c {
                                                analise::Correcao::CortarTrecho(..) => "Cortar",
                                                analise::Correcao::AjustarVolume(db) if *db > 0.0 => "Subir volume",
                                                analise::Correcao::AjustarVolume(_) => "Baixar volume",
                                                analise::Correcao::GerarLegendas => "Gerar legendas",
                                                analise::Correcao::AbaixarNaFala(_) => "Abaixar na fala",
                                            };
                                            if ui.button(nome).clicked() {
                                                acao = Some(c.clone());
                                            }
                                        }
                                        if ui.button("Ir").clicked() {
                                            ir = Some(p.inicio);
                                        }
                                    });
                                });
                            }
                        });
                    }
                }
            }
        });
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            fechar = true;
        }
        if let Some(t) = ir {
            self.cursor = t;
        }
        if fechar {
            return;
        }
        self.analise = Some(j);
        if reanalisar {
            self.analisar();
        }
        if let Some(c) = acao {
            self.corrigir_problema(&c);
        }
        if let Some(p) = cortar_todos {
            self.cortar_todos_os_silencios(&p);
        }
    }
}

/// Cartão de nota: o número grande, a categoria embaixo. Sem nota = "—" (nada para medir).
fn cartao_nota(ui: &mut Ui, nome: &str, nota: Option<u8>) {
    let (r, _) = ui.allocate_exact_size(vec2(112.0, 76.0), Sense::hover());
    let p = ui.painter();
    p.rect(r, 12.0, FUNDO, Stroke::new(1.0, BORDA), StrokeKind::Inside);
    let (texto, cor) = match nota {
        Some(n) if n >= 85 => (n.to_string(), TEXTO),
        Some(n) if n >= 60 => (n.to_string(), Color32::from_rgb(0xF5, 0xD9, 0x0A)),
        Some(n) => (n.to_string(), Color32::from_rgb(0xE5, 0x8A, 0x6A)),
        None => ("—".into(), ROTULO),
    };
    p.text(Pos2::new(r.center().x, r.top() + 30.0), Align2::CENTER_CENTER, texto, tema::forte(26.0), cor);
    p.text(Pos2::new(r.center().x, r.bottom() - 16.0), Align2::CENTER_CENTER, nome.to_uppercase(), tema::mono(10.0), ROTULO);
}

// ---------------------------------------------------------------------------------------------
// Roda de ferramentas
// ---------------------------------------------------------------------------------------------

/// Tecla que abre a roda (provisória: decisão do dono em aberto). Segura, aponta, solta.
const TECLA_RODA: egui::Key = egui::Key::Q;

#[derive(Clone, Copy, Debug, PartialEq)]
enum AcaoRoda {
    Ferramenta(Ferramenta),
    Texto,
    Legendas,
    CortarNoCursor,
    ApagarSelecionado,
    Desfazer,
    Analise,
    Curva(Suavizacao),
    Entrada(oz_ponte::criar::Entrada),
    VoltarTimeline,
    AlternarVista,
    KeyframeAqui,
}

struct Roda {
    centro: Pos2,
    itens: [Option<(&'static str, AcaoRoda)>; 8],
    /// Rótulo pequeno no centro (o contexto).
    contexto: &'static str,
}

impl OzVideo {
    /// As 8 posições mudam com o contexto: timeline, motion, ou keyframe no cursor (curvas).
    fn itens_da_roda(&self) -> ([Option<(&'static str, AcaoRoda)>; 8], &'static str) {
        let Some(m) = &self.motion else {
            return (
                [
                    Some(("Seleção", AcaoRoda::Ferramenta(Ferramenta::Selecao))),
                    Some(("Navalha", AcaoRoda::Ferramenta(Ferramenta::Navalha))),
                    Some(("Texto", AcaoRoda::Texto)),
                    Some(("Legendas", AcaoRoda::Legendas)),
                    Some(("Cortar aqui", AcaoRoda::CortarNoCursor)),
                    Some(("Apagar", AcaoRoda::ApagarSelecionado)),
                    Some(("Desfazer", AcaoRoda::Desfazer)),
                    Some(("Análise", AcaoRoda::Analise)),
                ],
                "TIMELINE",
            );
        };
        let key_no_cursor = self.camada_sel.is_some_and(|i| {
            Prop::TODAS.iter().any(|p| propriedades::ler(m.fonte.projeto(), m.fonte.comp(), i, *p, &m.mapa, self.cursor).is_some_and(|e| e.key_no_cursor))
        });
        if key_no_cursor {
            // curvas de animação, cada uma sempre no mesmo lugar
            return (
                [
                    Some(("Linear", AcaoRoda::Curva(Suavizacao::Linear))),
                    Some(("Ease in", AcaoRoda::Curva(Suavizacao::Entrada))),
                    Some(("Ease out", AcaoRoda::Curva(Suavizacao::Saida))),
                    Some(("Ease in-out", AcaoRoda::Curva(Suavizacao::EntradaESaida))),
                    Some(("Hold", AcaoRoda::Curva(Suavizacao::Hold))),
                    Some(("Voltar", AcaoRoda::VoltarTimeline)),
                    Some(("Desfazer", AcaoRoda::Desfazer)),
                    Some(("Vista", AcaoRoda::AlternarVista)),
                ],
                "CURVAS",
            );
        }
        use oz_ponte::criar::Entrada;
        (
            [
                Some(("Subir", AcaoRoda::Entrada(Entrada::Subir))),
                Some(("Escala", AcaoRoda::Entrada(Entrada::Escala))),
                Some(("Deslizar", AcaoRoda::Entrada(Entrada::Deslizar))),
                Some(("Aparecer", AcaoRoda::Entrada(Entrada::Aparecer))),
                Some(("Keyframe aqui", AcaoRoda::KeyframeAqui)),
                Some(("Voltar", AcaoRoda::VoltarTimeline)),
                Some(("Desfazer", AcaoRoda::Desfazer)),
                Some(("Vista", AcaoRoda::AlternarVista)),
            ],
            "MOTION",
        )
    }

    fn fazer_acao_da_roda(&mut self, a: AcaoRoda) {
        let t = self.cursor;
        match a {
            AcaoRoda::Ferramenta(f) => self.ferramenta = f,
            AcaoRoda::Texto => self.criar_texto(),
            AcaoRoda::Legendas => self.abrir_legendas(),
            AcaoRoda::CortarNoCursor => {
                let r = edicao::cortar(&mut self.sessao, t, self.selecionado);
                self.depois_de_editar(r);
            }
            AcaoRoda::ApagarSelecionado => {
                if let Some(id) = self.selecionado {
                    let r = edicao::apagar(&mut self.sessao, &[id], false);
                    self.depois_de_editar(r);
                }
            }
            AcaoRoda::Desfazer => self.desfazer(),
            AcaoRoda::Analise => self.abrir_analise(),
            AcaoRoda::Curva(s) => {
                if let Some(i) = self.camada_sel {
                    self.editar_motion(true, move |p, c, mp| propriedades::suavizar(p, c, i, mp, t, s) > 0);
                }
            }
            AcaoRoda::Entrada(e) => {
                if let Some(i) = self.camada_sel {
                    self.editar_motion(true, move |p, c, _| oz_ponte::criar::aplicar_entrada(p, c, i, e));
                }
            }
            AcaoRoda::VoltarTimeline => self.fechar_motion(),
            AcaoRoda::AlternarVista => {
                self.vista = if self.vista == Vista::SoMotion { Vista::VideoCompleto } else { Vista::SoMotion };
            }
            AcaoRoda::KeyframeAqui => {
                // keyframe de posição no cursor (liga o cronômetro se preciso)
                if let Some(i) = self.camada_sel {
                    self.editar_motion(true, move |p, c, mp| {
                        let animada = propriedades::ler(p, c, i, Prop::Posicao, mp, t).is_some_and(|e| e.animada);
                        if animada { propriedades::alternar_key(p, c, i, Prop::Posicao, mp, t) } else { propriedades::animar(p, c, i, Prop::Posicao, mp, t, true) }
                    });
                }
            }
        }
    }

    /// Segurar a tecla abre; soltar escolhe o que está apontado; Esc cancela.
    fn cuidar_da_roda(&mut self, ctx: &egui::Context) {
        if ctx.egui_wants_keyboard_input() && self.roda.is_none() {
            return;
        }
        let (apertou, segurando, ponteiro, esc, clicou) = ctx.input(|i| {
            (i.key_pressed(TECLA_RODA) && !i.modifiers.any(), i.key_down(TECLA_RODA), i.pointer.hover_pos(), i.key_pressed(egui::Key::Escape), i.pointer.primary_clicked())
        });
        // Shift + botão direito também abre a roda (fica aberta até clicar numa opção)
        let shift_direito = ctx.input(|i| i.pointer.secondary_clicked() && i.modifiers.shift);
        if self.roda.is_none() && shift_direito {
            let (itens, contexto) = self.itens_da_roda();
            let centro = ponteiro.unwrap_or_else(|| ctx.content_rect().center());
            self.roda = Some(Roda { centro, itens, contexto });
            self.roda_pelo_mouse = true;
            return;
        }
        if self.roda.is_none() && apertou {
            self.roda_pelo_mouse = false;
            let (itens, contexto) = self.itens_da_roda();
            let centro = ponteiro.unwrap_or_else(|| ctx.content_rect().center());
            self.roda = Some(Roda { centro, itens, contexto });
            return;
        }
        let Some(roda) = &self.roda else { return };
        let apontado = ponteiro.and_then(|p| roda::posicao([roda.centro.x, roda.centro.y], [p.x, p.y])).and_then(|i| roda.itens[i].map(|(_, a)| a));
        if esc {
            self.roda = None;
        } else if (!segurando && !self.roda_presa && !self.roda_pelo_mouse) || clicou {
            self.roda = None;
            if let Some(a) = apontado {
                self.fazer_acao_da_roda(a);
            }
        } else {
            ctx.request_repaint();
        }
    }

    /// Roda no visual do protótipo (tela 3): círculo escuro, 8 cartões com nome e direção e,
    /// no centro, o contexto e a ferramenta apontada.
    fn desenhar_roda(&self, ctx: &egui::Context) {
        let Some(roda) = &self.roda else { return };
        let p = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("roda")));
        let c = roda.centro;
        let ponteiro = ctx.input(|i| i.pointer.hover_pos());
        let apontado = ponteiro.and_then(|q| roda::posicao([c.x, c.y], [q.x, q.y]));
        const DIRECOES: [&str; 8] = ["N", "NE", "L", "SE", "S", "SO", "O", "NO"];
        p.circle(c, 188.0, Color32::from_rgba_unmultiplied(0x10, 0x10, 0x10, 240), Stroke::new(1.0, Color32::from_gray(0x2A)));
        for (i, item) in roda.itens.iter().enumerate() {
            let Some((nome, _)) = item else { continue };
            let [x, y] = roda::ponto_da_posicao([c.x, c.y], i, 132.0);
            let r = Rect::from_center_size(Pos2::new(x, y), vec2(118.0, 54.0));
            let ativo = apontado == Some(i);
            let (fundo, cor, sub) = if ativo { (DESTAQUE, FUNDO, Color32::from_gray(0x55)) } else { (Color32::from_gray(0x16), TEXTO, ROTULO) };
            p.rect(r, 14.0, fundo, Stroke::new(1.0, if ativo { DESTAQUE } else { Color32::from_gray(0x2A) }), StrokeKind::Inside);
            p.text(r.center() - vec2(0.0, 7.0), Align2::CENTER_CENTER, *nome, tema::forte(13.0), cor);
            p.text(r.center() + vec2(0.0, 12.0), Align2::CENTER_CENTER, DIRECOES[i], tema::mono(10.0), sub);
        }
        // centro: o contexto e o que está apontado
        p.circle(c, 56.0, Color32::from_gray(0x0B), Stroke::new(1.0, Color32::from_gray(0x2A)));
        p.text(c - vec2(0.0, 10.0), Align2::CENTER_CENTER, roda.contexto, tema::mono(9.0), ROTULO);
        let nome = apontado.and_then(|i| roda.itens.get(i).and_then(|x| x.as_ref())).map(|(n, _)| *n).unwrap_or("—");
        p.text(c + vec2(0.0, 9.0), Align2::CENTER_CENTER, nome, tema::forte(13.0), TEXTO);
    }
}

// ---------------------------------------------------------------------------------------------
// Formato duplo
// ---------------------------------------------------------------------------------------------

impl OzVideo {
    /// A sequência principal (o conteúdo): a aberta, ou a que está aninhada nela se a aberta for
    /// um formato derivado.
    fn principal(&self) -> Option<filmcraft_project::ItemId> {
        let ativa = self.sessao.state.active_sequence?;
        Some(formatos::principal_de(&self.sessao, ativa).unwrap_or(ativa))
    }

    /// Formatos derivados da principal (os que a contêm aninhada).
    fn formatos_derivados(&self) -> Vec<formatos::InfoFormato> {
        let Some(p) = self.principal() else { return Vec::new() };
        formatos::formatos(&self.sessao).into_iter().filter(|f| formatos::principal_de(&self.sessao, f.seq) == Some(p)).collect()
    }

    fn abrir_formato(&mut self, seq: filmcraft_project::ItemId) {
        self.fechar_motion();
        if let Err(e) = self.sessao.execute("sequence.open", json!({"item": seq.0})) {
            self.aviso = Some(e.to_string());
        }
        self.selecionado = None;
        self.regua_ajustada = false;
        self.recarregar();
    }

    fn criar_formato(&mut self, f: projeto::Formato) {
        let Some(p) = self.principal() else { return };
        match formatos::criar(&mut self.sessao, p, f) {
            Ok(_) => {
                self.janela_formato = true;
                self.recarregar();
            }
            Err(e) => self.aviso = Some(format!("Não consegui criar o formato: {e}")),
        }
    }

    /// Abas de formato no topo: principal + derivados, e "+" para criar.
    fn abas_de_formato(&mut self, ui: &mut Ui) {
        let Some(p) = self.principal() else { return };
        let ativa = self.sessao.state.active_sequence;
        let mut lista: Vec<formatos::InfoFormato> = formatos::formatos(&self.sessao).into_iter().filter(|f| f.seq == p).collect();
        lista.extend(self.formatos_derivados());
        let mut abrir = None;
        for f in &lista {
            // como no protótipo: "16:9 · principal", "9:16 · editando"
            let texto = if f.seq == p {
                format!("{} · principal", f.rotulo())
            } else if ativa == Some(f.seq) {
                format!("{} · editando", f.rotulo())
            } else {
                f.rotulo()
            };
            if aba(ui, &texto, ativa == Some(f.seq)).on_hover_text(&f.nome).clicked() && ativa != Some(f.seq) {
                abrir = Some(f.seq);
            }
        }
        let tem = |r: &str| lista.iter().any(|f| f.rotulo() == r);
        let mut criar = None;
        for (f, r) in [(projeto::Formato::Vertical, "9:16"), (projeto::Formato::Quadrado, "1:1")] {
            if !tem(r) && ui.button(format!("+ {r}")).on_hover_text("Cria este formato com o mesmo conteúdo (o que mudar na principal muda aqui)").clicked() {
                criar = Some(f);
            }
        }
        if let Some(s) = abrir {
            self.abrir_formato(s);
        }
        if let Some(f) = criar {
            self.criar_formato(f);
        }
    }

    /// Na principal: mostra a janela do primeiro formato derivado, escurece o que fica de fora e
    /// deixa arrastar a janela. Devolve `true` se cuidou do mouse (as alças ficam de fora).
    fn janela_de_formato_no_visor(&mut self, ui: &mut Ui, r: Rect) -> bool {
        if !self.janela_formato || self.motion.is_some() {
            return false;
        }
        let Some(ativa) = self.sessao.state.active_sequence else { return false };
        if formatos::principal_de(&self.sessao, ativa).is_some() {
            return false; // já está num formato derivado
        }
        let Some(f) = self.formatos_derivados().into_iter().next() else { return false };
        let Some(seq) = self.sessao.active_sequence() else { return false };
        let (sw, sh) = (f64::from(seq.settings.width), f64::from(seq.settings.height));
        let t = self.cursor;
        let Some([x0, y0, x1, y1]) = formatos::janela(&self.sessao, f.seq, t) else { return false };
        let tela = |x: f64, y: f64| Pos2::new(r.left() + (x / sw) as f32 * r.width(), r.top() + (y / sh) as f32 * r.height());
        let j = Rect::from_min_max(tela(x0, y0), tela(x1, y1));
        let p = ui.painter_at(r);
        // o que fica de fora do formato: escurecido, escondido ou à mostra
        let sombra = match self.fora_do_quadro {
            ForaDoQuadro::Escurecer => Color32::from_black_alpha(170),
            ForaDoQuadro::Ocultar => FUNDO_VISOR,
            ForaDoQuadro::Mostrar => Color32::TRANSPARENT,
        };
        p.rect_filled(Rect::from_min_max(r.min, Pos2::new(j.left(), r.bottom())), 0.0, sombra);
        p.rect_filled(Rect::from_min_max(Pos2::new(j.right(), r.top()), r.max), 0.0, sombra);
        p.rect_filled(Rect::from_min_max(Pos2::new(j.left(), r.top()), Pos2::new(j.right(), j.top())), 0.0, sombra);
        p.rect_filled(Rect::from_min_max(Pos2::new(j.left(), j.bottom()), Pos2::new(j.right(), r.bottom())), 0.0, sombra);
        p.rect_stroke(j, 0.0, Stroke::new(1.5, DESTAQUE), StrokeKind::Outside);
        // etiqueta "9:16 · 1080×1920" no canto, como no protótipo
        let etiqueta = format!("{} · {}×{}", f.rotulo(), f.tamanho.0, f.tamanho.1);
        let g = ui.fonts_mut(|fo| fo.layout_no_wrap(etiqueta, tema::mono(10.5), FUNDO));
        let caixa = Rect::from_min_size(j.left_top(), g.size() + vec2(14.0, 8.0));
        p.rect_filled(caixa, CornerRadius { nw: 0, ne: 0, sw: 0, se: 6 }, DESTAQUE);
        p.galley(caixa.min + vec2(7.0, 4.0), g, FUNDO);
        // avisos: o que fica cortado pelo formato neste ponto
        // recalcula só quando algo muda (lê os arquivos dos motions)
        let chave = (self.cursor.0, self.sessao.revision, self.revisao_motion, [x0, y0, x1, y1].map(|v| v.round() as i64));
        let avisos = match self.avisos_cache.borrow().as_ref() {
            Some((k, v)) if *k == chave => Some(v.clone()),
            _ => None,
        };
        let avisos = avisos.unwrap_or_else(|| {
            let v = self.avisos_de_formato([x0, y0, x1, y1]);
            *self.avisos_cache.borrow_mut() = Some((chave, v.clone()));
            v
        });
        // avisos em cartões (protótipo): bolinha âmbar, o que acontece e uma ação
        let mut ajustar: Option<ClipId> = None;
        let mut reposicionar: Option<ClipId> = None;
        for (k, a) in avisos.iter().take(3).enumerate() {
            let largura = (r.width() - 24.0).min(620.0);
            let caixa = Rect::from_center_size(Pos2::new(r.center().x, r.bottom() - 26.0 - k as f32 * 46.0), vec2(largura, 40.0));
            let pinta = ui.painter();
            pinta.rect(caixa, 12.0, SUPERFICIE, Stroke::new(1.0, BORDA), StrokeKind::Inside);
            pinta.circle_filled(caixa.left_center() + vec2(18.0, 0.0), 4.0, Color32::from_rgb(0xE8, 0xA8, 0x3A));
            let texto = if a.inteiro { format!("{} fica fora do {}.", a.texto, f.rotulo()) } else { format!("{} passa da janela do {}.", a.texto, f.rotulo()) };
            pinta.text(caixa.left_center() + vec2(32.0, 0.0), Align2::LEFT_CENTER, texto, egui::FontId::proportional(12.5), TEXTO);
            let rotulo_botao = if a.inteiro { format!("Reposicionar só no {}", f.rotulo()) } else { format!("Ajustar só no {}", f.rotulo()) };
            let gb = ui.fonts_mut(|fo| fo.layout_no_wrap(rotulo_botao, tema::forte(12.0), FUNDO));
            let b = Rect::from_min_max(caixa.right_center() + vec2(-gb.size().x - 32.0, -14.0), caixa.right_center() + vec2(-8.0, 14.0));
            let rb = ui.interact(b, ui.id().with(("aviso-formato", k)), Sense::click());
            rb.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, gb.text()));
            pinta.rect_filled(b, 14.0, if rb.hovered() { Color32::WHITE } else { DESTAQUE });
            pinta.galley(b.center() - gb.size() / 2.0, gb, FUNDO);
            if rb.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            let dica = if a.inteiro { "Traz para dentro do formato, só nele; a principal não muda" } else { "Refaz a legenda ou o texto para o formato (quebra as linhas), só nele; a principal não muda" };
            if rb.on_hover_text(dica).clicked() {
                if a.inteiro { reposicionar = Some(a.clip) } else { ajustar = Some(a.clip) }
            }
        }
        if let Some(id) = ajustar {
            let pasta = self.pasta_de_motions_novos();
            match formatos::ajustar_motion_no_formato(&mut self.sessao, f.seq, id, &pasta) {
                Ok(_) => {
                    self.recarregar();
                    self.aviso = Some(format!("Ajustado só no {} (Ctrl+Z desfaz). A principal não mudou.", f.rotulo()));
                }
                Err(e) => self.aviso = Some(format!("Não consegui ajustar: {e}")),
            }
        }
        if let Some(id) = reposicionar {
            let r = formatos::reposicionar_no_formato(&mut self.sessao, f.seq, id, t).map(|_| serde_json::Value::Null).map_err(|e| e.to_string());
            match r {
                Ok(_) => {
                    self.recarregar();
                    self.aviso = Some(format!("Reposicionado só no {} (Ctrl+Z desfaz). A principal não mudou.", f.rotulo()));
                }
                Err(e) => self.aviso = Some(format!("Não consegui reposicionar: {e}")),
            }
        }

        let resp = ui.interact(j, ui.id().with("janela-formato"), Sense::click_and_drag());
        if resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if resp.drag_started() {
            soltar_foco(ui.ctx());
            self.primeiro_passo_janela = true;
        }
        if resp.dragged() {
            let d = resp.drag_delta();
            let (dx, dy) = (f64::from(d.x / r.width()) * sw, f64::from(d.y / r.height()) * sh);
            let comeco = std::mem::replace(&mut self.primeiro_passo_janela, false);
            if let Err(e) = formatos::mover_janela(&mut self.sessao, f.seq, t, dx, dy, comeco) {
                self.aviso = Some(e);
            }
        }
        true
    }
}

impl OzVideo {
    /// Avisos do formato duplo: o que aparece no cursor e fica cortado pela janela do formato
    /// (por exemplo, uma tarja ou legenda passando da largura do 9:16).
    fn avisos_de_formato(&self, j: [f64; 4]) -> Vec<AvisoFormato> {
        let mut out = Vec::new();
        let t = self.cursor;
        let cortada = |cantos: &[[f64; 2]; 4]| {
            let (mut x0, mut y0, mut x1, mut y1) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
            for c in cantos {
                x0 = x0.min(c[0]);
                y0 = y0.min(c[1]);
                x1 = x1.max(c[0]);
                y1 = y1.max(c[1]);
            }
            let dentro = x0 >= j[0] - 1.0 && x1 <= j[2] + 1.0 && y0 >= j[1] - 1.0 && y1 <= j[3] + 1.0;
            let toca = x1 > j[0] && x0 < j[2] && y1 > j[1] && y0 < j[3];
            // o que cobre a janela de lado a lado (um vídeo de fundo) é cortado de propósito
            let fundo = x0 <= j[0] + 1.0 && x1 >= j[2] - 1.0;
            (toca && !dentro && !fundo, !dentro && !fundo)
        };
        let formato = self.formatos_derivados().into_iter().next().map(|f| f.seq);
        let seq = self.sessao.active_sequence();
        for tr in self.trilhas.iter().filter(|t| t.sigla.starts_with('V')) {
            for c in tr.clipes.iter().filter(|c| c.inicio <= t && t < c.fim) {
                match &c.arquivo_motion {
                    // motion: confere cada camada (o clipe em si ocupa o quadro todo, transparente)
                    // motion já ajustado só no formato: resolvido
                    Some(_) if formato.is_some_and(|f| formatos::tem_ajuste(&self.sessao, f, c.id)) => {}
                    Some(arquivo) => {
                        let Some((mat, _)) = alcas::matriz_do_clipe(&self.sessao, c.id, t) else { continue };
                        let Ok(bytes) = std::fs::read(arquivo) else { continue };
                        let Ok((proj, comp)) = oz_ponte::ler_arquivo(&bytes) else { continue };
                        let tm = effectcraft_time::Tick(t.0 - c.inicio.0 + c.corte_inicio.0);
                        for (i, cantos) in oz_ponte::timeline_motion::caixas_camadas(&proj, comp, tm) {
                            let m = cantos.map(|k| {
                                let v = mat.apply(filmcraft_geom::Vec2::new(k[0], k[1]));
                                [v.x, v.y]
                            });
                            if cortada(&m).0 {
                                let nome = proj.comp(comp).and_then(|cc| cc.layers.get(i)).map(|l| l.name.clone()).unwrap_or_default();
                                out.push(AvisoFormato { texto: format!("{} › {}", c.nome.trim_end_matches(".ozmotion"), nome), clip: c.id, inteiro: false });
                            }
                        }
                    }
                    None => {
                        // um vídeo inteiro fora (uma webcam no canto) também avisa; com ajuste só
                        // no formato, já está resolvido
                        let ajustado = formato.zip(seq.and_then(|q| q.find_item(c.id))).is_some_and(|(f, (_, it))| formatos::tem_ajuste(&self.sessao, f, it.id));
                        if !ajustado
                            && let Some(cx) = alcas::caixas(&self.sessao, &self.trilhas, t).into_iter().find(|k| k.clip == c.id)
                            && cortada(&cx.cantos).1
                        {
                            out.push(AvisoFormato { texto: c.nome.clone(), clip: c.id, inteiro: true });
                        }
                    }
                }
            }
        }
        out
    }
}

impl OzVideo {
    /// Gera o pacote para o After de um clipe de motion numa pasta escolhida pela pessoa.
    fn pacote_after(&mut self, c: &Clipe) {
        let Some(arquivo) = &c.arquivo_motion else { return };
        let Some(pasta) = rfd::FileDialog::new().set_title("Onde salvar o pacote para o After").pick_folder() else { return };
        match gerar_pacote_after(arquivo, &pasta, c.nome.trim_end_matches(".ozmotion")) {
            Ok(dir) => {
                self.aviso = Some(format!("Pacote para o After salvo em {}", dir.display()));
                let _ = std::process::Command::new("explorer").arg(&dir).spawn();
            }
            Err(e) => self.aviso = Some(format!("Não consegui gerar o pacote: {e}")),
        }
    }
}

/// Cria "<pasta>/<nome> (After)/" com <nome>.jsx, o relatório e uma cópia do .ozmotion.
fn gerar_pacote_after(arquivo: &str, pasta: &std::path::Path, nome: &str) -> Result<std::path::PathBuf, String> {
    let bytes = std::fs::read(arquivo).map_err(|e| e.to_string())?;
    let (proj, comp) = oz_ponte::ler_arquivo(&bytes).map_err(|e| e.to_string())?;
    let pacote = oz_ponte::after::gerar(&proj, comp);
    let dir = projeto::livre(&pasta.join(format!("{nome} (After)")));
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    std::fs::write(dir.join(format!("{nome}.jsx")), &pacote.jsx).map_err(|e| e.to_string())?;
    std::fs::write(dir.join("LEIA-ME.txt"), oz_ponte::after::relatorio(&pacote, nome)).map_err(|e| e.to_string())?;
    std::fs::write(dir.join(format!("{nome}.ozmotion")), &bytes).map_err(|e| e.to_string())?;
    Ok(dir)
}


impl OzVideo {
    /// Resolve as escolhas (cria o formato se for novo) e começa a exportar.
    fn comecar_exportacao(&mut self, cfg: &ConfigExport) -> JanelaExport {
        let pedido = match self.pedido_exportacao(cfg) {
            Ok(p) => p,
            Err(e) => return JanelaExport::Falhou(e),
        };
        match exportar::iniciar(&mut self.sessao, &pedido) {
            Ok(job) => JanelaExport::Andando { job },
            Err(e) => JanelaExport::Falhou(e),
        }
    }

    /// O pedido de exportação das escolhas da janela (cria o formato se for novo).
    fn pedido_exportacao(&mut self, cfg: &ConfigExport) -> Result<exportar::Pedido, String> {
        let seq = match cfg.formato {
            EscolhaFormato::Existente(id) => id,
            EscolhaFormato::Novo(f) => {
                let p = self.principal().ok_or("sem sequência")?;
                let id = formatos::criar(&mut self.sessao, p, f)?;
                self.recarregar();
                id
            }
        };
        let (w, h) = self.sessao.project.sequence(seq).map(|q| (q.settings.width, q.settings.height)).unwrap_or((1920, 1080));
        let (escala, tamanho) = cfg.resolucao.aplicar(w, h);
        let tamanho = matches!(cfg.resolucao, exportar::Resolucao::Personalizada { .. }).then_some(tamanho);
        let caminho = exportar::caminho_final(&cfg.pasta, &cfg.nome, cfg.tipo);
        let pedido = exportar::Pedido {
            caminho: caminho.to_string_lossy().to_string(),
            tipo: cfg.tipo,
            sequencia: Some(seq.0),
            placa_de_video: cfg.placa && cfg.tipo != exportar::TipoArquivo::Gif,
            trecho: None,
            escala,
            tamanho,
            ajuste: cfg.ajuste,
        };
        Ok(pedido)
    }
}

#[cfg(test)]
mod testes_pacote {
    #[test]
    fn pacote_tem_script_relatorio_e_copia() {
        let (p, comp) = oz_ponte::criar::motion_texto(1920, 1080, (30, 1), 3.0, "Oi");
        let base = std::env::temp_dir().join(format!("oz-video-pacote-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).unwrap();
        let arq = base.join("Texto.ozmotion");
        std::fs::write(&arq, oz_ponte::escrever_arquivo(&p, comp)).unwrap();
        let dir = super::gerar_pacote_after(&arq.to_string_lossy(), &base, "Texto").unwrap();
        assert!(dir.join("Texto.jsx").exists() && dir.join("LEIA-ME.txt").exists() && dir.join("Texto.ozmotion").exists());
        assert!(std::fs::read_to_string(dir.join("Texto.jsx")).unwrap().contains("addComp"));
        let _ = std::fs::remove_dir_all(base);
    }
}

// ---------------------------------------------------------------------------------------------
// Configurações
// ---------------------------------------------------------------------------------------------

#[derive(Clone)]
struct JanelaConfig {
    editando: configuracoes::Configuracoes,
    /// Tamanho atual do cache (medido ao abrir e depois de limpar).
    tamanho_cache: u64,
    mensagem: Option<(String, bool)>,
}

/// Leva as configurações para a sessão do FilmCraft: prévias de render na pasta de cache e, no
/// modo processador, a decodificação de vídeo também sai da placa.
fn aplicar_config_na_sessao(s: &mut Session, c: &configuracoes::Configuracoes) {
    let mut p = s.prefs.clone();
    p.media_cache.location = c.pasta_cache().to_string_lossy().to_string();
    p.playback.hardware_decoding = if c.usa_gpu() { "auto".into() } else { "off".into() };
    p.memory.frame_cache_mb = c.ram_mb;
    if p != s.prefs {
        let _ = s.set_prefs(p);
    }
}

impl OzVideo {
    /// Cria (ou desliga) a prévia de GPU conforme a configuração.
    fn religar_previa(&mut self) {
        self.visor_gpu = None;
        self.previa = None;
        if self.config.usa_gpu()
            && let Some(rs) = &self.render_state
        {
            self.previa = previa_gpu::PreviaGpu::nova(rs);
        }
        self.visor_chave = None;
    }

    /// Pastas do cache que não podem sair ao limpar (motions do projeto ainda não salvo).
    fn cache_em_uso(&self) -> Vec<std::path::PathBuf> {
        let mut v = Vec::new();
        if self.caminho.is_none() {
            v.push(self.pasta_de_motions_novos());
            v.push(self.config.pasta_cache().join("exemplo"));
        }
        v
    }

    fn abrir_configuracoes(&mut self) {
        let editando = self.config.clone();
        let tamanho_cache = configuracoes::tamanho_pasta(&editando.pasta_cache());
        self.janela_config = Some(JanelaConfig { editando, tamanho_cache, mensagem: None });
    }

    fn janela_configuracoes(&mut self, ctx: &egui::Context) {
        let Some(mut j) = self.janela_config.take() else { return };
        let mut fechar = false;
        let mut salvar = false;
        let quadro = egui::Frame::new().fill(SUPERFICIE).stroke(Stroke::new(1.0, BORDA)).corner_radius(10).inner_margin(egui::Margin::same(18));
        egui::Modal::new(egui::Id::new("configuracoes")).frame(quadro).backdrop_color(Color32::from_black_alpha(170)).show(ctx, |ui| {
            ui.set_width(560.0);
            rotulo(ui, "CONFIGURAÇÕES");
            ui.add_space(14.0);

            // pasta de cache
            rotulo(ui, "PASTA DE CACHE");
            ui.add_space(4.0);
            ui.label(egui::RichText::new("Prévias renderizadas, motions de projetos ainda não salvos e arquivos de trabalho. Num SSD com espaço o play fica mais rápido.").small().color(TEXTO_FRACO));
            ui.add_space(6.0);
            let pasta = j.editando.pasta_cache();
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(cortar(&pasta.to_string_lossy(), 62)).font(tema::mono(11.5)).color(TEXTO)).on_hover_text(pasta.to_string_lossy());
                if j.editando.pasta_cache.is_none() {
                    ui.label(egui::RichText::new("(padrão)").small().color(ROTULO));
                }
            });
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if ui.button("Escolher pasta…").clicked()
                    && let Some(p) = rfd::FileDialog::new().set_title("Pasta de cache do OZ Vídeo").set_directory(&pasta).pick_folder()
                {
                    match configuracoes::pasta_gravavel(&p) {
                        Ok(()) => {
                            j.tamanho_cache = configuracoes::tamanho_pasta(&p);
                            j.editando.pasta_cache = Some(p);
                            j.mensagem = None;
                        }
                        Err(e) => j.mensagem = Some((e, true)),
                    }
                }
                if j.editando.pasta_cache.is_some() && ui.button("Voltar ao padrão").clicked() {
                    j.editando.pasta_cache = None;
                    j.tamanho_cache = configuracoes::tamanho_pasta(&configuracoes::pasta_cache_padrao());
                }
                ui.add_space(8.0);
                ui.label(egui::RichText::new(format!("Ocupando {}", configuracoes::texto_tamanho(j.tamanho_cache))).small().color(TEXTO_FRACO));
                if j.tamanho_cache > 0 && ui.small_button("Limpar").on_hover_text("Apaga prévias e arquivos de trabalho (o projeto aberto não é afetado)").clicked() {
                    let liberado = configuracoes::limpar_cache(&pasta, &self.cache_em_uso());
                    j.tamanho_cache = configuracoes::tamanho_pasta(&pasta);
                    j.mensagem = Some((format!("{} liberados.", configuracoes::texto_tamanho(liberado)), false));
                }
            });
            ui.add_space(18.0);

            // memória
            rotulo(ui, "MEMÓRIA RAM");
            ui.add_space(4.0);
            let total = configuracoes::ram_total_mb();
            let max = configuracoes::ram_max_mb();
            ui.label(egui::RichText::new("Quanto o app guarda de quadros prontos. Mais memória = play e arraste do cursor mais fluidos em projetos longos.").small().color(TEXTO_FRACO));
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                let mut gb = j.editando.ram_mb as f32 / 1024.0;
                ui.spacing_mut().slider_width = 300.0;
                // trilho e preenchimento visíveis no tema escuro
                let v = ui.visuals_mut();
                v.slider_trailing_fill = true;
                v.selection.bg_fill = DESTAQUE;
                v.widgets.inactive.bg_fill = BORDA_FORTE;
                // o raio de pílula do tema empurra o preenchimento para além da bolinha
                v.widgets.inactive.corner_radius = egui::CornerRadius::same(3);
                v.widgets.inactive.fg_stroke = Stroke::new(1.0, TEXTO);
                v.widgets.hovered.bg_fill = TEXTO;
                v.widgets.active.bg_fill = TEXTO;
                let r = ui.add(egui::Slider::new(&mut gb, configuracoes::RAM_MIN_MB as f32 / 1024.0..=max as f32 / 1024.0).step_by(0.25).custom_formatter(|v, _| format!("{v:.2} GB").replace('.', ",")).custom_parser(|t| t.replace(',', ".").trim_end_matches("GB").trim().parse().ok()));
                if r.changed() {
                    j.editando.ram_mb = configuracoes::limitar_ram((gb * 1024.0).round() as u32);
                }
                if j.editando.ram_mb != configuracoes::RAM_PADRAO_MB && ui.small_button("Padrão").clicked() {
                    j.editando.ram_mb = configuracoes::RAM_PADRAO_MB;
                }
            });
            if let Some(t) = total {
                ui.label(egui::RichText::new(format!("Este computador tem {}. O máximo é metade, para o Windows e os vídeos abertos não ficarem sem memória.", configuracoes::texto_tamanho((t as u64) << 20))).small().color(ROTULO));
            }
            ui.add_space(18.0);

            // GPU ou CPU
            rotulo(ui, "RENDERIZAÇÃO");
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                for r in configuracoes::Render::TODOS {
                    if aba(ui, r.nome(), j.editando.render == r).clicked() {
                        j.editando.render = r;
                    }
                }
            });
            ui.add_space(4.0);
            let explica = match j.editando.render {
                configuracoes::Render::Gpu => "Prévia, decodificação e exportação pela placa de vídeo. Se a placa der erro, o app volta sozinho para o processador.",
                configuracoes::Render::Cpu => "Tudo pelo processador: mais lento, mas evita problemas de driver da placa de vídeo.",
            };
            ui.label(egui::RichText::new(explica).small().color(TEXTO_FRACO));
            ui.label(egui::RichText::new(format!("Placa de vídeo encontrada: {}", resumo_hardware(&self.hardware))).small().color(ROTULO));
            if self.render_state.is_none() && j.editando.usa_gpu() {
                ui.label(egui::RichText::new("Nenhuma placa de vídeo compatível encontrada: a prévia continua no processador.").small().color(ROTULO));
            }

            if let Some((m, erro)) = &j.mensagem {
                ui.add_space(12.0);
                ui.label(egui::RichText::new(m).small().color(if *erro { Color32::from_rgb(0xF2, 0x6D, 0x6D) } else { TEXTO_FRACO }));
            }
            ui.add_space(20.0);
            ui.horizontal(|ui| {
                let mudou = j.editando != self.config;
                if ui.add_enabled(mudou, egui::Button::new(egui::RichText::new("Salvar configurações").color(FUNDO)).fill(DESTAQUE)).clicked() {
                    salvar = true;
                }
                if ui.button(if mudou { "Cancelar" } else { "Fechar" }).clicked() {
                    fechar = true;
                }
            });
        });
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            fechar = true;
        }
        if salvar {
            self.aplicar_configuracoes(j.editando.clone());
            fechar = true;
        }
        if !fechar {
            self.janela_config = Some(j);
        }
    }

    fn aplicar_configuracoes(&mut self, nova: configuracoes::Configuracoes) {
        let antiga = std::mem::replace(&mut self.config, nova);
        if let Err(e) = self.config.salvar() {
            self.aviso = Some(format!("Não consegui salvar as configurações: {e}"));
        }
        aplicar_config_na_sessao(&mut self.sessao, &self.config);
        if antiga.render != self.config.render {
            self.religar_previa();
        }
        self.quadros.mudar_orcamento(self.config.bytes_cache_quadros());
    }
}

/// Lê as fontes instaladas numa thread (a primeira leitura percorre a pasta de fontes do Windows).
fn carregar_fontes() -> ListaFontes {
    let lista = std::sync::Arc::new(std::sync::OnceLock::new());
    let destino = lista.clone();
    std::thread::spawn(move || {
        let v: Vec<(String, Vec<String>)> = effectcraft_engine::text_families().into_iter().map(|f| {
            let estilos = effectcraft_engine::font_styles(&f);
            (f, estilos)
        }).collect();
        let _ = destino.set(v);
    });
    lista
}

/// Estilos da família (os de sempre enquanto a lista não chegou).
fn lista_estilos(lista: Option<&Vec<(String, Vec<String>)>>, familia: &str) -> Vec<String> {
    lista
        .and_then(|l| l.iter().find(|(f, _)| f.eq_ignore_ascii_case(familia)))
        .map(|(_, e)| e.clone())
        .filter(|e| !e.is_empty())
        .unwrap_or_else(|| ["Regular", "Medium", "SemiBold", "Bold", "Italic"].iter().map(|e| e.to_string()).collect())
}

/// Botão de alinhamento de texto: três linhas desenhadas (sem fonte de ícones).
fn botao_alinhar(ui: &mut Ui, a: oz_ponte::criar::Alinhamento, ativo: bool) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(vec2(24.0, 22.0), Sense::click());
    let fundo = if ativo { ESCOLHIDO } else if resp.hovered() { SELECIONADO } else { Color32::TRANSPARENT };
    ui.painter().rect_filled(r, 5.0, fundo);
    let cor = if ativo { Color32::WHITE } else { TEXTO_FRACO };
    let r = r.shrink2(vec2(6.0, 7.0));
    for (k, largura) in [1.0_f32, 0.6, 0.85].into_iter().enumerate() {
        let y = r.top() + k as f32 * r.height() / 2.0;
        let w = r.width() * largura;
        let x0 = match a {
            oz_ponte::criar::Alinhamento::Esquerda => r.left(),
            oz_ponte::criar::Alinhamento::Centro => r.center().x - w / 2.0,
            oz_ponte::criar::Alinhamento::Direita => r.right() - w,
        };
        ui.painter().hline(x0..=x0 + w, y, Stroke::new(1.2, cor));
    }
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, match a {
        oz_ponte::criar::Alinhamento::Esquerda => "Esquerda",
        oz_ponte::criar::Alinhamento::Centro => "Centro",
        oz_ponte::criar::Alinhamento::Direita => "Direita",
    }));
    resp
}

/// Fontes instaladas (família, estilos), preenchidas por uma thread.
type ListaFontes = std::sync::Arc<std::sync::OnceLock<Vec<(String, Vec<String>)>>>;

// ---------------------------------------------------------------------------------------------
// Packs de presets
// ---------------------------------------------------------------------------------------------

#[derive(Clone)]
struct JanelaPreset {
    /// O `.ozmotion` que vira preset.
    arquivo: String,
    nome: String,
    /// Pack escolhido (`None` = criar um novo com `novo_pack`).
    pack: Option<std::path::PathBuf>,
    novo_pack: String,
    erro: Option<String>,
}

impl OzVideo {
    fn recarregar_packs(&mut self) {
        packs::garantir_embutido(&self.raiz_packs);
        self.packs = packs::listar(&self.raiz_packs);
        // miniaturas das que faltam, numa thread
        let faltam: Vec<std::path::PathBuf> = self.packs.iter().flat_map(|p| &p.presets).map(|p| p.arquivo.clone()).filter(|a| !self.miniaturas_presets.contains_key(a)).collect();
        if faltam.is_empty() {
            return;
        }
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            for a in faltam {
                let Ok(bytes) = std::fs::read(&a) else { continue };
                let Ok(f) = oz_ponte::FonteMotion::from_bytes("preset", &bytes) else { continue };
                // um pouco depois da entrada, quando o texto já está inteiro
                let dur = f.projeto().comp(f.comp()).map(|c| c.duration.0).unwrap_or(0);
                let q = f.quadro(Tick((dur as f64 * 0.45) as i64), 0.2);
                if tx.send((a, visor::do_motion_sobre_xadrez(&q), enquadrar_conteudo(&q))).is_err() {
                    return;
                }
            }
        });
        self.miniaturas_presets_chegando = Some(rx);
    }

    fn painel_presets(&mut self, ui: &mut Ui) {
        if let Some(rx) = &self.miniaturas_presets_chegando {
            let mut acabou = false;
            loop {
                match rx.try_recv() {
                    Ok((a, img, uv)) => {
                        let tex = ui.ctx().load_texture(format!("preset-{}", a.display()), img, TextureOptions::LINEAR);
                        self.miniaturas_presets.insert(a, (tex, uv));
                    }
                    Err(std::sync::mpsc::TryRecvError::Empty) => break,
                    Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                        acabou = true;
                        break;
                    }
                }
            }
            if acabou {
                self.miniaturas_presets_chegando = None;
            } else {
                ui.ctx().request_repaint_after(std::time::Duration::from_millis(60));
            }
        }
        ui.label(egui::RichText::new("Clique para pôr no cursor ou arraste para a timeline.").small().color(TEXTO_FRACO));
        ui.add_space(8.0);
        let mut aplicar: Option<packs::Preset> = None;
        let mut pegar: Vec<(Rect, Rect, packs::Preset)> = Vec::new();
        let mut exportar_pack: Option<packs::Pack> = None;
        // embaixo ficam duas linhas de botões (pasta/atualizar e importar): a lista não passa delas
        let rodape = 2.0 * (ui.spacing().interact_size.y + ui.spacing().item_spacing.y) + 12.0;
        egui::ScrollArea::vertical().auto_shrink([false, false]).max_height(ui.available_height() - rodape).show(ui, |ui| {
            let filtro = self.aba_esquerda;
            for pack in self.packs.iter().filter(|p| esquerda_categorias::pack_na_aba(&p.nome, filtro)) {
                ui.horizontal(|ui| {
                    rotulo(ui, &format!("{} · {}", pack.nome.to_uppercase(), pack.presets.len()));
                    if !pack.embutido()
                        && !pack.presets.is_empty()
                        && ui.small_button("Exportar").on_hover_text("Um arquivo .ozpack para distribuir este pack").clicked()
                    {
                        exportar_pack = Some(pack.clone());
                    }
                });
                ui.add_space(4.0);
                if pack.presets.is_empty() {
                    ui.label(egui::RichText::new("Vazio. Abra um motion e use \"Salvar como preset\".").small().color(TEXTO_FRACO));
                }
                // dois por linha, no tamanho do painel (o cartão nunca sai cortado)
                let largura = ((ui.available_width() - ui.spacing().item_spacing.x) / 2.0).floor().max(60.0);
                for linha in pack.presets.chunks(2) {
                    ui.horizontal(|ui| {
                        for pr in linha {
                            let rc = cartao_pack(ui, &pr.nome, &pr.arquivo, self.miniaturas_presets.get(&pr.arquivo), largura);
                            pegar.push((rc.rect, ui.clip_rect(), pr.clone()));
                            if rc.clicked() {
                                aplicar = Some(pr.clone());
                            }
                        }
                    });
                    ui.add_space(4.0);
                }
                ui.add_space(10.0);
            }
        });
        ui.horizontal(|ui| {
            if ui.small_button("Abrir pasta dos packs").clicked() {
                let _ = std::fs::create_dir_all(&self.raiz_packs);
                let _ = std::process::Command::new("explorer").arg(&self.raiz_packs).spawn();
            }
            if ui.small_button("Atualizar").on_hover_text("Lê de novo a pasta (packs copiados de fora)").clicked() {
                self.recarregar_packs();
            }
        });
        if ui.small_button("Importar pack (.ozpack)…").clicked() {
            self.dialogo_importar_pack();
        }
        if let Some(pack) = exportar_pack
            && let Some(destino) = rfd::FileDialog::new()
                .set_title("Exportar pack")
                .set_file_name(format!("{}.{}", pack.nome, packs::EXTENSAO_PACK))
                .add_filter("Pack do OZ Vídeo", &[packs::EXTENSAO_PACK])
                .save_file()
        {
            self.aviso = Some(match packs::exportar(&pack, &destino) {
                Ok(()) => format!("Pack exportado: {}", destino.display()),
                Err(e) => e,
            });
        }
        // apertar num preset pega para arrastar até a timeline
        let apertou = ui.input(|i| if i.pointer.primary_pressed() { i.pointer.press_origin() } else { None });
        if let Some(o) = apertou
            && let Some((_, _, pr)) = pegar.into_iter().find(|(r, clip, _)| r.contains(o) && clip.contains(o))
        {
            self.soltar.pegando = Some((Carga::Preset(pr), o));
        }
        if let Some(pr) = aplicar {
            self.aplicar_preset(&pr);
        }
    }

    fn dialogo_importar_pack(&mut self) {
        if let Some(arq) = rfd::FileDialog::new().set_title("Importar pack").add_filter("Pack do OZ Vídeo", &[packs::EXTENSAO_PACK]).pick_file() {
            self.importar_pack(&arq);
        }
    }

    fn importar_pack(&mut self, arquivo: &std::path::Path) {
        match packs::importar(&self.raiz_packs, arquivo) {
            Ok(p) => {
                self.aviso = Some(format!("Pack \"{}\" instalado com {} presets.", p.nome, p.presets.len()));
                self.mostrar_aba(AbaEsquerda::Presets);
                self.recarregar_packs();
            }
            Err(e) => self.aviso = Some(e),
        }
    }

    /// Põe o preset no cursor (uma cópia na pasta de motions do projeto) e seleciona.
    fn aplicar_preset(&mut self, preset: &packs::Preset) {
        self.aplicar_preset_em(preset, self.cursor);
    }

    /// Põe o preset em `t` (no cursor ou onde foi solto na timeline).
    fn aplicar_preset_em(&mut self, preset: &packs::Preset, t: Tick) {
        let pasta = self.pasta_de_motions_novos();
        let tamanho = self.sessao.active_sequence().map(|q| (q.settings.width, q.settings.height));
        let r = packs::copia_para_projeto(preset, &pasta)
            .and_then(|arq| {
                // um preset feito em 16:9 num projeto 9:16 (ou 1:1) se ajeita ao quadro do projeto
                if let Some((w, h)) = tamanho {
                    packs::adaptar_ao_projeto(&arq, w, h)?;
                }
                Ok(arq)
            })
            .and_then(|arq| self.sessao.execute("graphics.newFromFile", json!({"path": arq.to_string_lossy(), "time": t.0})).map_err(|e| e.to_string()));
        match r {
            Ok(v) => {
                self.recarregar();
                if let Some(clip) = v["clip"].as_u64().map(ClipId) {
                    self.selecionar(clip);
                }
            }
            Err(e) => self.aviso = Some(format!("Não consegui pôr o preset: {e}")),
        }
    }

    fn abrir_salvar_preset(&mut self, arquivo: String, nome: String) {
        let pack = self.packs.iter().find(|p| !p.embutido()).map(|p| p.pasta.clone());
        let novo_pack = if pack.is_none() { "Meu pack".to_string() } else { String::new() };
        self.janela_preset = Some(JanelaPreset { arquivo, nome, pack, novo_pack, erro: None });
    }

    fn janela_salvar_preset(&mut self, ctx: &egui::Context) {
        let Some(mut j) = self.janela_preset.take() else { return };
        let (mut salvar, mut fechar) = (false, false);
        let quadro = egui::Frame::new().fill(SUPERFICIE).stroke(Stroke::new(1.0, BORDA)).corner_radius(10).inner_margin(egui::Margin::same(18));
        egui::Modal::new(egui::Id::new("salvar-preset")).frame(quadro).backdrop_color(Color32::from_black_alpha(170)).show(ctx, |ui| {
            ui.set_width(460.0);
            rotulo(ui, "SALVAR COMO PRESET");
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("Nome").color(TEXTO_FRACO));
                ui.add(egui::TextEdit::singleline(&mut j.nome).desired_width(320.0));
            });
            ui.add_space(12.0);
            rotulo(ui, "PACK");
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                for p in self.packs.iter().filter(|p| !p.embutido()) {
                    if aba(ui, &p.nome, j.pack.as_ref() == Some(&p.pasta)).clicked() {
                        j.pack = Some(p.pasta.clone());
                    }
                }
                if aba(ui, "+ Novo pack", j.pack.is_none()).clicked() {
                    j.pack = None;
                }
            });
            if j.pack.is_none() {
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("Nome do pack").color(TEXTO_FRACO));
                    ui.add(egui::TextEdit::singleline(&mut j.novo_pack).desired_width(260.0));
                });
            }
            if let Some(e) = &j.erro {
                ui.add_space(8.0);
                ui.label(egui::RichText::new(e).small().color(Color32::from_rgb(0xF2, 0x6D, 0x6D)));
            }
            ui.add_space(18.0);
            ui.horizontal(|ui| {
                let pode = !j.nome.trim().is_empty() && (j.pack.is_some() || !j.novo_pack.trim().is_empty());
                if ui.add_enabled(pode, egui::Button::new(egui::RichText::new("Salvar preset").color(FUNDO)).fill(DESTAQUE)).clicked() {
                    salvar = true;
                }
                if ui.button("Cancelar").clicked() {
                    fechar = true;
                }
            });
        });
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            fechar = true;
        }
        if salvar {
            let feito = match &j.pack {
                Some(p) => Ok(p.clone()),
                None => packs::criar_pack(&self.raiz_packs, &j.novo_pack, ""),
            }
            .and_then(|pack| packs::salvar_preset(&pack, &j.nome, std::path::Path::new(&j.arquivo)));
            match feito {
                Ok(_) => {
                    self.recarregar_packs();
                    self.aviso = Some(format!("Preset \"{}\" salvo. Ele aparece na aba Presets.", j.nome.trim()));
                    fechar = true;
                }
                Err(e) => j.erro = Some(e),
            }
        }
        if !fechar {
            self.janela_preset = Some(j);
        }
    }
}

/// Cartão de preset: miniatura (ou um quadro vazio enquanto ela é feita) e o nome.
/// O pedaço do quadro (0..1, na proporção do quadro) que enquadra o que não é transparente, com
/// folga, ampliando no máximo 2×. Sem nada visível, o quadro inteiro.
fn enquadrar_conteudo(q: &filmcraft_frame::VideoFrame) -> Rect {
    let filmcraft_frame::PixelData::RgbaF32(px) = &q.data else { return Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)) };
    let (w, h) = (q.width as usize, q.height as usize);
    let (mut x0, mut y0, mut x1, mut y1) = (w, h, 0, 0);
    for y in 0..h {
        for x in 0..w {
            if px[(y * w + x) * 4 + 3] > 0.05 {
                (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x), y1.max(y));
            }
        }
    }
    if x1 < x0 {
        return Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    }
    let (a, b) = (Pos2::new(x0 as f32 / w as f32, y0 as f32 / h as f32), Pos2::new((x1 + 1) as f32 / w as f32, (y1 + 1) as f32 / h as f32));
    // o mesmo lado nas duas direções mantém a proporção do quadro
    let lado = ((b.x - a.x).max(b.y - a.y) * 1.25).clamp(0.5, 1.0);
    let c = a + (b - a) / 2.0;
    let min = Pos2::new((c.x - lado / 2.0).clamp(0.0, 1.0 - lado), (c.y - lado / 2.0).clamp(0.0, 1.0 - lado));
    Rect::from_min_size(min, vec2(lado, lado))
}

fn cartao_pack(ui: &mut Ui, nome: &str, arquivo: &std::path::Path, mini: Option<&(TextureHandle, Rect)>, largura: f32) -> egui::Response {
    let alt_img = (largura * 63.0 / 112.0).round();
    let (r, resp) = ui.allocate_exact_size(vec2(largura, alt_img + 23.0), Sense::click_and_drag());
    let img = Rect::from_min_size(r.min, vec2(largura, alt_img));
    let borda = if resp.hovered() { DESTAQUE } else { BORDA };
    // parada (onde o preset tem conteúdo, ampliado); com o mouse em cima, toca em loop
    previa_hover::miniatura_preset(ui, img, arquivo, mini, resp.hovered());
    ui.painter().rect_stroke(img, 6.0, Stroke::new(1.0, borda), StrokeKind::Inside);
    ui.painter().text(Pos2::new(r.left() + 2.0, img.bottom() + 5.0), Align2::LEFT_TOP, cortar(nome, 17), egui::FontId::proportional(11.5), if resp.hovered() { TEXTO } else { TEXTO_FRACO });
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, nome));
    resp.on_hover_text(nome)
}

/// Nome que vira caixa de texto ao clicar (ou quando `comecar`). Devolve o nome novo ao confirmar
/// (Enter ou clicar fora); Esc cancela.
fn nome_editavel(ui: &mut Ui, id: egui::Id, nome: &str, comecar: bool) -> Option<String> {
    let editando: Option<String> = ui.data(|d| d.get_temp(id));
    match editando {
        None => {
            let r = ui.add(egui::Label::new(egui::RichText::new(nome).font(tema::forte(14.0))).sense(Sense::click())).on_hover_text("Clique para renomear (F2)");
            if r.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::Text);
            }
            if r.clicked() || comecar {
                ui.data_mut(|d| d.insert_temp(id, nome.to_string()));
                ui.data_mut(|d| d.insert_temp(id.with("focar"), true));
            }
            None
        }
        Some(mut texto) => {
            let r = ui.add(egui::TextEdit::singleline(&mut texto).font(tema::forte(14.0)).desired_width(f32::INFINITY));
            if ui.data_mut(|d| d.remove_temp::<bool>(id.with("focar"))).is_some() {
                r.request_focus();
                if let Some(mut estado) = egui::TextEdit::load_state(ui.ctx(), r.id) {
                    let tudo = egui::text::CCursorRange::two(egui::text::CCursor::new(0), egui::text::CCursor::new(texto.chars().count()));
                    estado.cursor.set_char_range(Some(tudo));
                    estado.store(ui.ctx(), r.id);
                }
            }
            let esc = ui.input(|i| i.key_pressed(egui::Key::Escape));
            if esc {
                ui.data_mut(|d| d.remove_temp::<String>(id));
                return None;
            }
            if r.lost_focus() {
                ui.data_mut(|d| d.remove_temp::<String>(id));
                let novo = texto.trim().to_string();
                return (novo != nome).then_some(novo);
            }
            ui.data_mut(|d| d.insert_temp(id, texto));
            None
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Zoom da timeline e do visor, qualidade da prévia
// ---------------------------------------------------------------------------------------------

impl OzVideo {
    /// Onde o zoom da timeline fica parado: no cursor, se ele está na tela; senão no meio.
    fn x_do_zoom(&self) -> f32 {
        let x = self.regua.x(self.cursor);
        if x >= self.regua.x0 && x <= self.regua.x0 + self.largura_pista { x } else { self.regua.x0 + self.largura_pista / 2.0 }
    }

    /// Controle de zoom da timeline (Ctrl + = / − / 0 também).
    fn barra_zoom_timeline(&mut self, ui: &mut Ui) {
        let (min, max) = (4.0_f32.ln(), 2000.0_f32.ln());
        let mut z = self.regua.px_por_seg.ln();
        ui.spacing_mut().slider_width = 120.0;
        let v = ui.visuals_mut();
        v.slider_trailing_fill = true;
        v.selection.bg_fill = Color32::from_rgb(0xBD, 0xBD, 0xBD);
        v.widgets.inactive.bg_fill = BORDA;
        v.widgets.inactive.corner_radius = egui::CornerRadius::same(2);
        v.widgets.inactive.fg_stroke = Stroke::new(1.0, TEXTO);
        v.widgets.hovered.bg_fill = TEXTO;
        v.widgets.active.bg_fill = TEXTO;
        ui.spacing_mut().slider_rail_height = 3.0;
        let r = ui.add(egui::Slider::new(&mut z, min..=max).show_value(false)).on_hover_text("Zoom da timeline · Ctrl + roda · Ctrl + 0 ajusta · dois cliques ajustam");
        if r.double_clicked() {
            self.regua_ajustada = false;
        } else if r.changed() {
            let x = self.x_do_zoom();
            self.regua.zoom_em(x, z.exp() / self.regua.px_por_seg);
        }
    }

    /// Ctrl + roda: zoom no ponteiro; botão do meio arrastando (ou roda sem Ctrl, com zoom):
    /// move a imagem. Duplo clique com o botão do meio volta a ajustar.
    fn zoom_e_pan_do_visor(&mut self, ui: &mut Ui, palco: Rect, ajuste: f32) {
        let (ponteiro, rolagem, zoom, meio_arrastando, delta, meio_duplo) = ui.input(|i| {
            (
                i.pointer.hover_pos(),
                i.smooth_scroll_delta,
                i.zoom_delta(),
                i.pointer.middle_down() || (self.ferramenta == Ferramenta::Mao && i.pointer.primary_down()),
                i.pointer.delta(),
                i.pointer.button_double_clicked(egui::PointerButton::Middle),
            )
        });
        let Some(pt) = ponteiro.filter(|p| palco.contains(*p)) else { return };
        // Ctrl + roda: o egui entrega como zoom (não como rolagem)
        if zoom != 1.0 {
            let atual = self.zoom_visor.unwrap_or(ajuste);
            let novo = (atual * zoom).clamp(ZOOM_VISOR_MIN, ZOOM_VISOR_MAX);
            // o ponto embaixo do ponteiro fica parado
            let centro = palco.center() + self.pan_visor;
            let d = pt - centro;
            self.pan_visor += d - d * (novo / atual);
            self.zoom_visor = Some(novo);
        } else if self.zoom_visor.is_some() && (rolagem.x != 0.0 || rolagem.y != 0.0) {
            self.pan_visor += rolagem;
        }
        if meio_arrastando {
            if self.zoom_visor.is_none() {
                self.zoom_visor = Some(ajuste);
            }
            self.pan_visor += delta;
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
        }
        if meio_duplo {
            self.zoom_visor = None;
            self.pan_visor = egui::Vec2::ZERO;
        }
    }

    /// Canto direito do visor: ÁREA SEGURA | PRÉVIA · … | AJUSTAR · 52% (texto mono, como no
    /// protótipo; cada um abre o seu menu).
    fn seletores_do_visor(&mut self, ui: &mut Ui) {
        ui.style_mut().visuals.button_frame = false;
        if let Some(m) = &self.motion {
            // QUADRO 18 / 60, como no protótipo (no tempo do motion)
            let q = |t: Tick| (regua::seg(t) * self.fps).round() as i64;
            let agora = q(Tick(self.cursor.0 - m.mapa.inicio_clipe.0)).max(0);
            let total = q(Tick(m.mapa.fim_clipe().0 - m.mapa.inicio_clipe.0));
            ui.label(egui::RichText::new(format!("QUADRO {agora} / {total}")).font(tema::mono(11.0)).color(ROTULO));
            ui.label(egui::RichText::new("|").font(tema::mono(11.0)).color(BORDA_FORTE));
        }
        ui.spacing_mut().button_padding = vec2(4.0, 2.0);
        let mono = |t: String, ligado: bool| egui::RichText::new(t).font(tema::mono(11.0)).color(if ligado { TEXTO } else { ROTULO });
        let pct = (self.zoom_mostrado * 100.0).round();
        let zoom = match self.zoom_visor {
            None => format!("AJUSTAR · {pct:.0}%"),
            Some(_) => format!("ZOOM · {pct:.0}%"),
        };
        ui.menu_button(mono(zoom, false), |ui| {
            if ui.selectable_label(self.zoom_visor.is_none(), "Ajustar").clicked() {
                self.zoom_visor = None;
                self.pan_visor = egui::Vec2::ZERO;
            }
            for z in [0.25_f32, 0.5, 1.0, 2.0, 4.0] {
                if ui.selectable_label(self.zoom_visor.is_some_and(|a| (a - z).abs() < 1e-3), format!("{:.0}%", z * 100.0)).clicked() {
                    self.zoom_visor = Some(z);
                    self.pan_visor = egui::Vec2::ZERO;
                }
            }
        })
        .response
        .on_hover_text("Zoom do visor · Ctrl + roda · botão do meio (ou a Mão) arrasta");
        ui.label(egui::RichText::new("|").font(tema::mono(11.0)).color(BORDA_FORTE));
        self.menu_qualidade_visor(ui);
        ui.label(egui::RichText::new("|").font(tema::mono(11.0)).color(BORDA_FORTE));
        if ui.add(egui::Button::new(mono("ÁREA SEGURA".into(), self.area_segura))).on_hover_text("Guias de área segura (90% e 80%)").clicked() {
            self.area_segura = !self.area_segura;
        }
        let atual = self.guia_rede;
        egui::ComboBox::from_id_salt("guia-rede").selected_text(mono(if atual == crate::guias_redes::Rede::Nenhuma { "REDES".into() } else { atual.nome().to_uppercase() }, atual != crate::guias_redes::Rede::Nenhuma)).width(90.0).show_ui(ui, |ui| {
            for r in crate::guias_redes::Rede::TODAS {
                ui.selectable_value(&mut self.guia_rede, r, r.nome());
            }
        })
        .response
        .on_hover_text("Mostra onde a interface do Reels, TikTok ou Shorts cobre o vídeo vertical");
    }
}

// ---------------------------------------------------------------------------------------------
// Painéis em abas
// ---------------------------------------------------------------------------------------------

struct Abas<'a> {
    app: &'a mut OzVideo,
    /// Estilo do tema (o dock desenha com raio reduzido; o conteúdo usa o do tema).
    tema: std::sync::Arc<egui::Style>,
}

impl egui_dock::TabViewer for Abas<'_> {
    type Tab = layout::Painel;

    fn id(&mut self, tab: &mut Self::Tab) -> egui::Id {
        egui::Id::new(("painel", *tab as u8))
    }

    fn title(&mut self, tab: &mut Self::Tab) -> egui::WidgetText {
        let nome = match tab {
            layout::Painel::Esquerda if self.app.motion.is_some() => "Elementos",
            layout::Painel::Esquerda => "Camadas · Mídia · Presets",
            layout::Painel::Visor => "Visor",
            layout::Painel::Propriedades => "Propriedades",
            layout::Painel::Timeline => "Timeline",
            layout::Painel::Ferramentas => "::",
        };
        egui::RichText::new(nome).size(11.5).into()
    }

    fn ui(&mut self, ui: &mut Ui, tab: &mut Self::Tab) {
        ui.set_style(self.tema.clone());
        let app = &mut *self.app;
        match tab {
            layout::Painel::Esquerda => {
                egui::Frame::new().inner_margin(egui::Margin { left: 12, right: 12, top: 14, bottom: 12 }).show(ui, |ui| {
                    ui.set_min_size(ui.available_size());
                    app.painel_da_esquerda(ui);
                });
            }
            layout::Painel::Visor => {
                ui.painter().rect_filled(ui.max_rect(), f32::from(RAIO_PAINEL), FUNDO_VISOR);
                app.area_visor(ui);
            }
            layout::Painel::Propriedades => {
                egui::Frame::new().inner_margin(egui::Margin { left: 16, right: 16, top: 14, bottom: 12 }).show(ui, |ui| {
                    ui.set_min_size(ui.available_size());
                    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| app.painel_direito(ui));
                });
            }
            layout::Painel::Timeline => app.timeline(ui),
            layout::Painel::Ferramentas => {
                ui.set_min_size(ui.available_size());
                app.trilho_ferramentas(ui);
            }
        }
    }

    fn context_menu(&mut self, ui: &mut Ui, tab: &mut Self::Tab, _path: egui_dock::NodePath) {
        ui.label(egui::RichText::new("Levar para a janela inteira").small().color(TEXTO_FRACO));
        for (lado, nome) in [(layout::Lado::Esquerda, "Lateral esquerda (altura toda)"), (layout::Lado::Direita, "Lateral direita (altura toda)"), (layout::Lado::Cima, "Em cima (largura toda)"), (layout::Lado::Baixo, "Embaixo (largura toda)")] {
            if ui.button(nome).clicked() {
                self.app.mover_painel = Some((*tab, lado));
                ui.close();
            }
        }
        ui.separator();
        if ui.button("Restaurar layout padrão").clicked() {
            self.app.restaurar_layout = true;
            ui.close();
        }
    }

    fn is_closeable(&self, _tab: &Self::Tab) -> bool {
        // painéis não fecham pela aba: mostrar e ocultar é pelo menu Janela
        false
    }

    fn allowed_in_windows(&self, _tab: &mut Self::Tab) -> bool {
        false
    }

    fn scroll_bars(&self, _tab: &Self::Tab) -> [bool; 2] {
        // cada painel cuida da própria rolagem (visor e timeline não rolam)
        [false, false]
    }
}

impl OzVideo {
    /// Mostra Camadas, Mídia ou Presets no painel da esquerda.
    fn mostrar_aba(&mut self, a: AbaEsquerda) {
        self.aba_esquerda = a;
        if let Some(caminho) = self.dock.find_tab(&layout::Painel::Esquerda) {
            let _ = self.dock.set_active_tab(caminho);
        }
    }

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

// ---------------------------------------------------------------------------------------------
// Menu superior e faixa de ferramentas
// ---------------------------------------------------------------------------------------------

/// Item de menu com o atalho à direita.
fn item(ui: &mut Ui, nome: &str, atalho: &str) -> bool {
    ui.add(egui::Button::new(nome).shortcut_text(atalho)).clicked()
}

fn item_se(ui: &mut Ui, pode: bool, nome: &str, atalho: &str) -> bool {
    ui.add_enabled(pode, egui::Button::new(nome).shortcut_text(atalho)).clicked()
}

impl OzVideo {
    /// Clipe de motion escolhido na timeline (para os itens de menu que pedem um).
    fn motion_escolhido(&self) -> Option<Clipe> {
        self.selecionado.and_then(|id| self.clipe(id)).filter(|c| c.tipo == Tipo::Motion).cloned()
    }

    /// Camada de texto escolhida no motion aberto.
    fn texto_escolhido(&self) -> Option<usize> {
        let m = self.motion.as_ref()?;
        let i = self.camada_sel?;
        oz_ponte::criar::ler_texto(m.fonte.projeto(), m.fonte.comp(), i).map(|_| i)
    }

    fn menu_superior(&mut self, ui: &mut Ui) {
        ui.scope(|ui| {
            ui.style_mut().visuals.override_text_color = Some(TEXTO_FRACO);
            ui.style_mut().spacing.button_padding = vec2(10.0, 6.0);
            ui.style_mut().spacing.item_spacing.x = 4.0;
            ui.style_mut().text_styles.insert(egui::TextStyle::Button, egui::FontId::proportional(13.0));
            self.menu_superior_itens(ui);
        });
    }

    fn menu_superior_itens(&mut self, ui: &mut Ui) {
        egui::MenuBar::new().ui(ui, |ui| {
            ui.menu_button("Arquivo", |ui| {
                ui.style_mut().visuals.override_text_color = Some(TEXTO);
                if item(ui, "Novo projeto…", "Ctrl+N") {
                    self.pedir(Pendente::IrParaEntrada);
                }
                if item(ui, "Abrir projeto…", "Ctrl+O") {
                    self.dialogo_abrir();
                }
                ui.separator();
                if item(ui, "Salvar", "Ctrl+S") {
                    self.salvar();
                }
                if item(ui, "Salvar como…", "Ctrl+Shift+S") {
                    self.salvar_como();
                }
                ui.separator();
                if item(ui, "Importar mídia…", "Ctrl+I") {
                    self.dialogo_importar();
                }
                if item(ui, "Importar pack (.ozpack)…", "") {
                    self.dialogo_importar_pack();
                }
                ui.separator();
                if item(ui, "Configurações do projeto…", "") {
                    self.abrir_config_projeto();
                }
                ui.separator();
                if item(ui, "Montar com IA (roteiro)…", "") {
                    self.abrir_ia();
                }
                ui.separator();
                if item(ui, "Exportar vídeo…", "Ctrl+M") {
                    self.abrir_exportar();
                }
                let motion = self.motion_escolhido();
                if item_se(ui, motion.is_some(), "Pacote para o After…", "") && let Some(c) = motion {
                    self.pacote_after(&c);
                }
                ui.separator();
                if item(ui, "Configurações…", "") {
                    self.abrir_configuracoes();
                }
                if item(ui, "Fechar projeto (tela inicial)", "Ctrl+W") {
                    self.pedir(Pendente::IrParaEntrada);
                }
                if item(ui, "Sair", "Ctrl+Q") {
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                }
            });
            ui.menu_button("Editar", |ui| {
                ui.style_mut().visuals.override_text_color = Some(TEXTO);
                if item(ui, "Script (pedir ao Claude)…", "Ctrl+Shift+K") {
                    self.abrir_script();
                }
                ui.separator();
                if item(ui, "Desfazer", "Ctrl+Z") {
                    self.desfazer();
                }
                if item(ui, "Refazer", "Ctrl+Shift+Z") {
                    self.refazer();
                }
                ui.separator();
                let na_timeline = self.motion.is_none();
                if item_se(ui, na_timeline, "Cortar no cursor", "Ctrl+K") {
                    let r = edicao::cortar(&mut self.sessao, self.cursor, self.selecionado);
                    self.depois_de_editar(r);
                }
                if item_se(ui, na_timeline && self.selecionado.is_some(), "Apagar", "Del") && let Some(id) = self.selecionado {
                    let r = edicao::apagar(&mut self.sessao, &[id], false);
                    self.depois_de_editar(r);
                }
                if item_se(ui, na_timeline && self.selecionado.is_some(), "Apagar e fechar o buraco", "Shift+Del") && let Some(id) = self.selecionado {
                    let r = edicao::apagar(&mut self.sessao, &[id], true);
                    self.depois_de_editar(r);
                }
                if item_se(ui, self.selecionado.is_some() || self.camada_sel.is_some(), "Renomear", "F2") {
                    self.renomear_agora = true;
                }
                ui.separator();
                let tem = na_timeline && !self.escolhidos().is_empty();
                if item_se(ui, tem, "Recortar", "Ctrl+X") {
                    let todos = self.escolhidos();
                    self.selecao.clear();
                    let r = edicao::recortar(&mut self.sessao, &todos);
                    self.depois_de_editar(r);
                }
                if item_se(ui, tem, "Copiar", "Ctrl+C") {
                    let todos = self.escolhidos();
                    self.copiar_timeline(&todos);
                }
                if item_se(ui, na_timeline, "Colar no cursor", "Ctrl+V") {
                    let r = edicao::colar(&mut self.sessao, self.cursor);
                    self.depois_de_colar(r);
                }
                if item_se(ui, tem, "Duplicar", "Ctrl+D") {
                    let todos = self.escolhidos();
                    let r = edicao::duplicar(&mut self.sessao, &todos);
                    self.depois_de_colar(r);
                }
                ui.separator();
                if item_se(ui, na_timeline && self.escolhidos().len() >= 2, "Agrupar", "Ctrl+G") {
                    let todos = self.escolhidos();
                    let r = edicao::agrupar(&mut self.sessao, &todos);
                    self.depois_de_editar(r);
                }
                if item_se(ui, na_timeline && self.selecionado.is_some(), "Desagrupar", "Ctrl+Shift+G") {
                    let todos = self.escolhidos();
                    let r = edicao::desagrupar(&mut self.sessao, &todos);
                    self.depois_de_editar(r);
                }
                ui.separator();
                if item(ui, "Ferramenta Seleção", "V") {
                    self.ferramenta = Ferramenta::Selecao;
                }
                if item(ui, "Ferramenta Navalha", "C") {
                    self.ferramenta = Ferramenta::Navalha;
                }
                if item(ui, "Ferramenta Mão", "H") {
                    self.ferramenta = Ferramenta::Mao;
                }
            });
            ui.menu_button("Texto", |ui| {
                ui.style_mut().visuals.override_text_color = Some(TEXTO);
                if item(ui, "Novo texto no cursor", "T") {
                    self.criar_texto();
                }
                if item(ui, "Legendas automáticas…", "") {
                    self.abrir_legendas();
                }
                ui.separator();
                if item(ui, "Nova forma: retângulo", "") {
                    self.criar_forma(oz_ponte::formas::TipoForma::Retangulo);
                }
                if item(ui, "Nova forma: elipse", "") {
                    self.criar_forma(oz_ponte::formas::TipoForma::Elipse);
                }
                ui.separator();
                let texto = self.texto_escolhido();
                ui.add_enabled_ui(texto.is_some(), |ui| {
                    ui.menu_button("Alinhar", |ui| {
                        for (a, nome) in oz_ponte::criar::Alinhamento::TODOS.into_iter().zip(["À esquerda", "Centro", "À direita"]) {
                            if ui.button(nome).clicked() && let Some(i) = texto {
                                self.editar_motion(true, move |p, c, _| {
                                    let Some(mut t) = oz_ponte::criar::ler_texto(p, c, i) else { return false };
                                    t.alinhamento = a;
                                    oz_ponte::criar::escrever_texto(p, c, i, &t)
                                });
                            }
                        }
                    });
                });
                if texto.is_none() {
                    ui.label(egui::RichText::new("Abra um motion e escolha um texto").small().color(TEXTO_FRACO));
                }
            });
            ui.menu_button("Efeitos", |ui| {
                ui.style_mut().visuals.override_text_color = Some(TEXTO);
                let texto = self.texto_escolhido();
                let tem_sombra = texto.zip(self.motion.as_ref()).is_some_and(|(i, m)| oz_ponte::criar::ler_sombra(m.fonte.projeto(), m.fonte.comp(), i).is_some());
                if item_se(ui, texto.is_some(), if tem_sombra { "Tirar sombra" } else { "Sombra" }, "") && let Some(i) = texto {
                    let nova = (!tem_sombra).then(oz_ponte::criar::Sombra::default);
                    self.editar_motion(true, move |p, c, _| oz_ponte::criar::escrever_sombra(p, c, i, nova));
                }
                ui.add_enabled_ui(texto.is_some(), |ui| {
                    ui.menu_button("Entrada", |ui| {
                        for e in oz_ponte::criar::Entrada::TODAS {
                            if ui.button(e.nome()).clicked() && let Some(i) = texto {
                                self.editar_motion(true, move |p, c, _| oz_ponte::criar::aplicar_entrada(p, c, i, e));
                            }
                        }
                    });
                });
                ui.separator();
                if item(ui, "Análise do vídeo…", "") {
                    self.abrir_analise();
                }
            });
            ui.menu_button("Presets", |ui| {
                ui.style_mut().visuals.override_text_color = Some(TEXTO);
                if item(ui, "Mostrar presets", "") {
                    self.mostrar_aba(AbaEsquerda::Presets);
                }
                let arquivo = self.motion.as_ref().map(|m| (m.arquivo.clone(), m.nome.clone())).or_else(|| {
                    self.motion_escolhido().and_then(|c| c.arquivo_motion.clone().map(|a| (a, c.nome.trim_end_matches(".ozmotion").to_string())))
                });
                if item_se(ui, arquivo.is_some(), "Salvar como preset…", "") && let Some((a, n)) = arquivo {
                    self.abrir_salvar_preset(a, n);
                }
                ui.separator();
                if item(ui, "Importar pack (.ozpack)…", "") {
                    self.dialogo_importar_pack();
                }
                if item(ui, "Abrir pasta dos packs", "") {
                    let _ = std::fs::create_dir_all(&self.raiz_packs);
                    let _ = std::process::Command::new("explorer").arg(&self.raiz_packs).spawn();
                }
            });
            ui.menu_button("Janela", |ui| {
                ui.style_mut().visuals.override_text_color = Some(TEXTO);
                ui.label(egui::RichText::new("Painéis").small().color(TEXTO_FRACO));
                for p in layout::Painel::TODOS {
                    let mut aberto = self.dock.find_tab(&p).is_some();
                    if p == layout::Painel::Visor {
                        continue;
                    }
                    if ui.checkbox(&mut aberto, p.nome()).clicked() {
                        layout::alternar(&mut self.dock, p);
                    }
                }
                ui.menu_button("Levar painel para a janela inteira", |ui| {
                    for p in layout::Painel::TODOS {
                        ui.menu_button(p.nome(), |ui| {
                            for (lado, nome) in [(layout::Lado::Esquerda, "Lateral esquerda (altura toda)"), (layout::Lado::Direita, "Lateral direita (altura toda)"), (layout::Lado::Cima, "Em cima (largura toda)"), (layout::Lado::Baixo, "Embaixo (largura toda)")] {
                                if ui.button(nome).clicked() {
                                    layout::levar_para_borda(&mut self.dock, p, lado);
                                    ui.close();
                                }
                            }
                        });
                    }
                });
                ui.separator();
                ui.label(egui::RichText::new("Espaços de trabalho").small().color(TEXTO_FRACO));
                for e in layout::ESPACOS {
                    if ui.button(e).clicked() {
                        self.dock = layout::espaco(e);
                        ui.close();
                    }
                }
                ui.separator();
                for (a, nome) in [(AbaEsquerda::Camadas, "Camadas"), (AbaEsquerda::Midia, "Mídia"), (AbaEsquerda::Presets, "Presets"), (AbaEsquerda::Transicoes, "Transições")] {
                    if ui.button(nome).clicked() {
                        if self.dock.find_tab(&layout::Painel::Esquerda).is_none() {
                            layout::alternar(&mut self.dock, layout::Painel::Esquerda);
                        }
                        self.mostrar_aba(a);
                    }
                }
                if ui.checkbox(&mut self.area_segura, "Área segura no visor").clicked() {
                    ui.close();
                }
                ui.separator();
                if item(ui, "Restaurar layout padrão", "") {
                    self.restaurar_layout = true;
                }
                ui.separator();
                if item(ui, "Aproximar a timeline", "Ctrl+=") {
                    let x = self.x_do_zoom();
                    self.regua.zoom_em(x, 1.4);
                }
                if item(ui, "Afastar a timeline", "Ctrl+−") {
                    let x = self.x_do_zoom();
                    self.regua.zoom_em(x, 1.0 / 1.4);
                }
                if item(ui, "Timeline inteira", "Ctrl+0") {
                    self.regua_ajustada = false;
                }
                if item(ui, "Visor: ajustar", "") {
                    self.zoom_visor = None;
                    self.pan_visor = egui::Vec2::ZERO;
                }
                if item(ui, "Visor: 100%", "") {
                    self.zoom_visor = Some(1.0);
                    self.pan_visor = egui::Vec2::ZERO;
                }
            });
            ui.menu_button("Ajuda", |ui| {
                ui.style_mut().visuals.override_text_color = Some(TEXTO);
                ui.label(egui::RichText::new("ATALHOS").font(tema::mono(10.0)).color(ROTULO));
                for (a, o) in [
                    ("Espaço", "Play / pausa"),
                    ("V / C", "Seleção / Navalha"),
                    ("T", "Novo texto"),
                    ("Q (segurar)", "Roda de ferramentas"),
                    ("Ctrl+K", "Cortar no cursor"),
                    ("F2", "Renomear"),
                    ("Ctrl + roda", "Zoom (timeline ou visor)"),
                    ("Alt + roda", "Altura das trilhas"),
                    ("Shift + roda", "Rolar as trilhas"),
                    ("Botão do meio", "Mover a imagem do visor"),
                ] {
                    ui.horizontal(|ui| {
                        ui.add_sized([110.0, 18.0], egui::Label::new(egui::RichText::new(a).font(tema::mono(11.0))));
                        ui.label(egui::RichText::new(o).color(TEXTO_FRACO));
                    });
                }
            });
        });
    }

}


// ---------------------------------------------------------------------------------------------
// Peças do protótipo: transporte, segmentado, Analisar, painel da esquerda
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
enum AbaEsquerda {
    Camadas,
    Midia,
    Texto,
    Presets,
    Looks,
    Transicoes,
    Legendas,
}

/// Controle segmentado (fundo escuro, a opção escolhida em branco), como no protótipo.
fn segmentado<T: Copy + PartialEq>(ui: &mut Ui, valor: &mut T, opcoes: &[(T, &str)]) -> bool {
    let fonte = egui::FontId::proportional(11.5);
    let larguras: Vec<f32> = opcoes.iter().map(|(_, n)| ui.painter().layout_no_wrap(n.to_string(), fonte.clone(), TEXTO).size().x + 18.0).collect();
    let total = larguras.iter().sum::<f32>() + 3.0 * (opcoes.len() as f32 + 1.0);
    let (r, _) = ui.allocate_exact_size(vec2(total, 26.0), Sense::hover());
    ui.painter().rect(r, 13.0, SUPERFICIE_2, Stroke::new(1.0, DIVISOR_FRACO), StrokeKind::Inside);
    let mut x = r.left() + 3.0;
    let mut mudou = false;
    for ((v, nome), w) in opcoes.iter().zip(larguras) {
        let b = Rect::from_min_size(Pos2::new(x, r.top() + 3.0), vec2(w, r.height() - 6.0));
        let resp = ui.interact(b, ui.id().with(("seg", *nome)), Sense::click());
        let ativo = *valor == *v;
        if ativo {
            ui.painter().rect_filled(b, 10.0, ESCOLHIDO);
        } else if resp.hovered() {
            ui.painter().rect_filled(b, 10.0, SELECIONADO);
        }
        ui.painter().text(b.center(), Align2::CENTER_CENTER, *nome, fonte.clone(), if ativo { Color32::WHITE } else { TEXTO_FRACO });
        if resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, *nome));
        if resp.clicked() && !ativo {
            *valor = *v;
            mudou = true;
        }
        x += w + 3.0;
    }
    mudou
}

/// Ícone de barras do "Analisar".
fn icone_analisar(p: &egui::Painter, c: Pos2, cor: Color32) {
    icones::analisar(p, Rect::from_center_size(c, vec2(12.0, 12.0)), cor);
}

/// Botão em pílula do topo: cheio (Exportar) ou contornado (Analisar), com ícone opcional.
fn botao_pilula(ui: &mut Ui, texto: &str, cheio: bool, icone: Option<fn(&egui::Painter, Pos2, Color32)>) -> egui::Response {
    let fonte = tema::forte(12.0);
    let (fundo, cor) = if cheio { (DESTAQUE, FUNDO) } else { (Color32::TRANSPARENT, TEXTO_2) };
    let g = ui.painter().layout_no_wrap(texto.to_string(), fonte, cor);
    let pad = if cheio { 14.0 } else { 11.0 };
    let extra = if icone.is_some() { 18.0 } else { 0.0 };
    let (r, resp) = ui.allocate_exact_size(vec2(g.size().x + pad * 2.0 + extra, 28.0), Sense::click());
    let fundo = if resp.hovered() && !cheio { SELECIONADO } else { fundo };
    ui.painter().rect(r, 14.0, fundo, if cheio { Stroke::NONE } else { Stroke::new(1.0, BORDA) }, StrokeKind::Inside);
    if let Some(f) = icone {
        f(ui.painter(), Pos2::new(r.left() + pad + 5.0, r.center().y), cor);
    }
    ui.painter().galley(Pos2::new(r.left() + pad + extra, r.center().y - g.size().y / 2.0), g, cor);
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, if texto == "Analisar" { "Análise" } else { texto }));
    resp
}

/// Botão redondo com triângulo (quadro anterior/próximo, play).
fn botao_redondo(ui: &mut Ui, tamanho: egui::Vec2, cheio: bool, desenho: impl FnOnce(&egui::Painter, Pos2, Color32), dica: &str) -> bool {
    let (r, resp) = ui.allocate_exact_size(tamanho, Sense::click());
    let (fundo, cor) = if cheio { (DESTAQUE, FUNDO) } else { (if resp.hovered() { SELECIONADO } else { SUPERFICIE }, TEXTO_2) };
    ui.painter().rect(r, r.height() / 2.0, fundo, if cheio { Stroke::NONE } else { Stroke::new(1.0, Color32::from_gray(0x22)) }, StrokeKind::Inside);
    desenho(ui.painter(), r.center(), cor);
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, dica));
    resp.on_hover_text(dica).clicked()
}

impl OzVideo {
    /// Tempo atual · ◀ ▶ ▶ · duração (como no protótipo).
    fn transporte(&mut self, ui: &mut Ui, r: Rect) {
        let c = r.center();
        // com o motion aberto, o tempo conta do começo do motion (como no protótipo)
        let (agora, dur) = match &self.motion {
            Some(m) => (Tick((self.cursor.0 - m.mapa.inicio_clipe.0).max(0)), Tick(m.mapa.fim_clipe().0 - m.mapa.inicio_clipe.0)),
            None => (self.cursor, self.duracao),
        };
        ui.painter().text(c - vec2(64.0, 0.0), Align2::RIGHT_CENTER, regua::timecode(agora, self.fps), tema::mono(11.5), TEXTO);
        // visor estreito (coluna em pé): só o tempo atual e os botões, nada sai da borda
        let estreito = r.width() < 430.0;
        if !estreito {
            ui.painter().text(c + vec2(64.0, 0.0), Align2::LEFT_CENTER, regua::timecode(dur, self.fps), tema::mono(11.5), ROTULO);
        }
        let botoes = Rect::from_center_size(c, vec2(96.0, 26.0));
        let mut t = ui.new_child(egui::UiBuilder::new().max_rect(botoes).layout(egui::Layout::left_to_right(egui::Align::Center)));
        t.spacing_mut().item_spacing.x = 6.0;
        let quadro = regua::tick(1.0 / self.fps);
        if botao_redondo(&mut t, vec2(26.0, 26.0), false, |p, c, cor| icones::voltar(p, Rect::from_center_size(c, vec2(10.0, 10.0)), cor), "Quadro anterior (←)") {
            self.cursor = Tick((self.cursor.0 - quadro.0).max(0));
        }
        let tocando = self.tocando.is_some();
        if botao_redondo(&mut t, vec2(32.0, 26.0), true, |p, c, cor| {
            if tocando {
                p.rect_filled(Rect::from_center_size(c - vec2(2.0, 0.0), vec2(2.0, 8.0)), 1.0, cor);
                p.rect_filled(Rect::from_center_size(c + vec2(2.0, 0.0), vec2(2.0, 8.0)), 1.0, cor);
            } else {
                icones::play(p, Rect::from_center_size(c, vec2(10.0, 10.0)), cor);
            }
        }, if tocando { "Pausa (Espaço)" } else { "Play (Espaço)" }) {
            self.alternar_play();
        }
        if botao_redondo(&mut t, vec2(26.0, 26.0), false, |p, c, cor| icones::avancar(p, Rect::from_center_size(c, vec2(10.0, 10.0)), cor), "Próximo quadro (→)") {
            self.cursor = Tick((self.cursor.0 + quadro.0).min(self.duracao.0));
        }
        if !estreito {
            self.botao_qualidade_transporte(ui, r);
        }
    }
}

impl OzVideo {
    /// Painel da esquerda: Camadas · Mídia · Presets (com o motion aberto, os elementos dele).
    fn painel_da_esquerda(&mut self, ui: &mut Ui) {
        if self.motion.is_some() {
            self.painel_motion_esquerdo(ui);
            return;
        }
        self.aba_esquerda = esquerda_categorias::barra(ui, self.aba_esquerda);
        ui.add_space(12.0);
        match self.aba_esquerda {
            AbaEsquerda::Camadas => {
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| self.painel_esquerdo(ui));
            }
            AbaEsquerda::Midia => self.painel_midia(ui),
            AbaEsquerda::Presets | AbaEsquerda::Texto | AbaEsquerda::Looks => self.painel_presets(ui),
            AbaEsquerda::Transicoes => self.painel_transicoes(ui),
            AbaEsquerda::Legendas => {
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| self.presets_de_legenda(ui));
            }
        }
    }

}

/// Segmentado ocupando a largura toda (Camadas · Mídia · Presets).
fn segmentado_largo<T: Copy + PartialEq>(ui: &mut Ui, valor: &mut T, opcoes: &[(T, &str)]) {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 28.0), Sense::hover());
    ui.painter().rect(r, 14.0, SUPERFICIE_2, Stroke::new(1.0, DIVISOR_FRACO), StrokeKind::Inside);
    let w = (r.width() - 6.0) / opcoes.len() as f32;
    for (k, (v, nome)) in opcoes.iter().enumerate() {
        let b = Rect::from_min_size(Pos2::new(r.left() + 3.0 + w * k as f32, r.top() + 3.0), vec2(w, r.height() - 6.0));
        let resp = ui.interact(b, ui.id().with(("segl", *nome)), Sense::click());
        let ativo = *valor == *v;
        let b = b.shrink2(vec2(1.0, 0.0));
        if ativo {
            ui.painter().rect_filled(b, 11.0, ESCOLHIDO);
        } else if resp.hovered() {
            ui.painter().rect_filled(b, 11.0, SELECIONADO);
        }
        ui.painter().text(b.center(), Align2::CENTER_CENTER, *nome, egui::FontId::proportional(11.5), if ativo { Color32::WHITE } else { TEXTO_FRACO });
        if resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, *nome));
        if resp.clicked() {
            *valor = *v;
        }
    }
}

/// Linha de camada do protótipo: cor, nome, tipo e o olho (mostrar/ocultar). Devolve a linha e
/// se o olho foi clicado.
fn linha_camada(ui: &mut Ui, cor: Color32, nome: &str, tipo: &str, selecionado: bool, ativo: bool) -> (egui::Response, bool) {
    let largura = ui.available_width();
    let (r, resp) = ui.allocate_exact_size(vec2(largura, 28.0), Sense::click());
    let olho_r = Rect::from_center_size(r.right_center() - vec2(15.0, 0.0), vec2(20.0, 20.0));
    let olho = ui.interact(olho_r, ui.id().with(("olho", nome, r.top() as i32)), Sense::click());
    let p = ui.painter();
    if selecionado {
        p.rect_filled(r, 6.0, SELECIONADO);
    } else if resp.hovered() {
        p.rect_filled(r, 6.0, SUPERFICIE);
    }
    let apagado = |c: Color32| if ativo { c } else { c.gamma_multiply(0.4) };
    p.rect_filled(Rect::from_center_size(r.left_center() + vec2(13.0, 0.0), vec2(7.0, 7.0)), 2.0, apagado(cor));
    let largura_tipo = p.layout_no_wrap(tipo.to_string(), tema::mono(10.0), ROTULO).size().x;
    let cabe = ((olho_r.left() - 10.0 - largura_tipo - (r.left() + 30.0)) / 6.6).max(4.0) as usize;
    p.text(r.left_center() + vec2(26.0, 0.0), Align2::LEFT_CENTER, cortar(nome, cabe), egui::FontId::proportional(12.0), apagado(if selecionado { Color32::WHITE } else { TEXTO_2 }));
    p.text(olho_r.left_center() - vec2(6.0, 0.0), Align2::RIGHT_CENTER, tipo, tema::mono(10.0), ROTULO);
    // olho do protótipo: aberto (ativo) ou riscado
    let cor_olho = if olho.hovered() { TEXTO } else { ROTULO };
    icones::olho(p, Rect::from_center_size(olho_r.center(), vec2(12.0, 12.0)), cor_olho, !ativo);
    olho.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, if ativo { "Ocultar" } else { "Mostrar" }));
    let clicou = olho.on_hover_text(if ativo { "Ocultar" } else { "Mostrar" }).clicked();
    (resp, clicou)
}

/// Chave liga/desliga (como a do Ímã no protótipo).
fn chave(ui: &mut Ui, ligado: &mut bool) -> egui::Response {
    let (r, mut resp) = ui.allocate_exact_size(vec2(24.0, 14.0), Sense::click());
    if resp.clicked() {
        *ligado = !*ligado;
        resp.mark_changed();
    }
    let t = ui.ctx().animate_bool_responsive(resp.id, *ligado);
    let fundo = if *ligado { DESTAQUE } else { BORDA_FORTE };
    ui.painter().rect_filled(r, 7.0, fundo);
    let x = egui::lerp((r.left() + 7.0)..=(r.right() - 7.0), t);
    ui.painter().circle_filled(Pos2::new(x, r.center().y), 5.0, if *ligado { FUNDO } else { TEXTO_FRACO });
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let l = *ligado;
    resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, l, "Ímã"));
    resp
}

impl OzVideo {
    /// Nome da trilha na timeline: o que ela tem (Legenda, Motion, Vídeo, Áudio).
    fn nome_da_trilha(&self, t: &Trilha) -> &'static str {
        let legenda = |c: &Clipe| c.arquivo_motion.as_ref().is_some_and(|a| self.palavras_legenda.contains_key(a));
        if t.sigla.starts_with('A') {
            "Áudio"
        } else if !t.clipes.is_empty() && t.clipes.iter().all(legenda) {
            "Legenda"
        } else if !t.clipes.is_empty() && t.clipes.iter().all(|c| c.tipo == Tipo::Motion) {
            "Motion"
        } else {
            "Vídeo"
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Legenda na timeline e Nível rápido (como no protótipo)
// ---------------------------------------------------------------------------------------------

/// Cor da legenda (dourada, como no protótipo).
const COR_LEGENDA: Color32 = Color32::from_rgb(0x9A, 0x9A, 0xA2);
/// Música (áudio sem imagem), verde como no protótipo.
const COR_MUSICA: Color32 = Color32::from_rgb(0x7E, 0x7E, 0x86);

/// Fundo e texto de um clipe pela cor da borda (valores do protótipo).
fn paleta_clipe(borda: Color32) -> (Color32, Color32) {
    // tons de cinza (protótipo v2): cada tipo num cinza um pouco diferente; o ícone da trilha diz o tipo
    match borda {
        c if c == COR_MOTION => (Color32::from_rgb(0x2C, 0x2C, 0x32), Color32::from_rgb(0xEC, 0xEC, 0xEE)),
        c if c == COR_VIDEO => (Color32::from_rgb(0x22, 0x22, 0x27), Color32::from_rgb(0xDA, 0xDA, 0xDE)),
        c if c == COR_AUDIO => (Color32::from_rgb(0x1C, 0x1C, 0x20), Color32::from_rgb(0xC8, 0xC8, 0xCE)),
        c if c == COR_MUSICA => (Color32::from_rgb(0x1E, 0x1E, 0x23), Color32::from_rgb(0xC8, 0xC8, 0xCE)),
        c if c == COR_LEGENDA => (Color32::from_rgb(0x2A, 0x2A, 0x30), Color32::from_rgb(0xE2, 0xE2, 0xE6)),
        c => (Color32::from_rgb(c.r() / 3, c.g() / 3, c.b() / 3), TEXTO),
    }
}

/// O motion de um clipe lido do disco (Nível rápido).
/// Um aviso do formato duplo: o que passa da janela (uma camada de motion) ou fica fora dela (um
/// vídeo inteiro, que dá para reposicionar só no formato).
#[derive(Clone, Debug, PartialEq)]
struct AvisoFormato {
    texto: String,
    clip: ClipId,
    inteiro: bool,
}

struct MotionRapido {
    clip: ClipId,
    revisao: u64,
    projeto: EcProject,
    comp: EcItemId,
    legendas: Option<oz_ponte::legendas::DadosLegendas>,
    /// Primeira camada de texto.
    texto: Option<usize>,
}

/// Uma pílula por palavra (a palavra sob o cursor em destaque).
#[allow(clippy::too_many_arguments)]
fn pilulas_da_legenda(p: &egui::Painter, r: Rect, regua: &Regua, inicio: Tick, corte: f64, palavras: &[(f64, f64, String)], cursor: Tick, selecionado: bool) {
    if selecionado {
        p.rect_stroke(r.expand(1.0), 6.0, Stroke::new(1.0, COR_LEGENDA.gamma_multiply(0.6)), StrokeKind::Outside);
    }
    let t0 = regua::seg(inicio) - corte;
    let agora = regua::seg(cursor);
    let fundo = Color32::from_rgb(0x4A, 0x3B, 0x1C);
    for (a, b, texto) in palavras {
        let (ta, tb) = (t0 + a, t0 + b);
        let x0 = regua.x(regua::tick(ta)).max(r.left());
        let x1 = regua.x(regua::tick(tb)).min(r.right()) - 2.0;
        if x1 - x0 < 2.0 {
            continue;
        }
        let pr = Rect::from_x_y_ranges(x0..=x1, (r.top() + 3.0)..=(r.bottom() - 3.0));
        let falando = agora >= ta && agora < tb;
        p.rect(pr, 5.0, fundo, Stroke::new(if falando { 1.5 } else { 1.0 }, if falando { Color32::WHITE } else { COR_LEGENDA }), StrokeKind::Inside);
        if pr.width() > 14.0 {
            let max = ((pr.width() - 4.0) / 6.0) as usize;
            p.text(pr.center(), Align2::CENTER_CENTER, cortar(&texto.to_uppercase(), max.max(1)), tema::mono(9.5), Color32::from_rgb(0xF3, 0xE2, 0xBC));
        }
    }
}

/// Campo do protótipo: rótulo pequeno em cima e o controle numa caixa.
fn campo_caixa<R>(ui: &mut Ui, rotulo_txt: &str, largura: f32, dentro: impl FnOnce(&mut Ui) -> R) -> R {
    ui.allocate_ui_with_layout(vec2(largura, 48.0), egui::Layout::top_down(egui::Align::Min), |ui| {
        ui.label(egui::RichText::new(rotulo_txt).size(11.0).color(ROTULO));
        egui::Frame::new().fill(SUPERFICIE_2).stroke(Stroke::new(1.0, DIVISOR)).corner_radius(6).inner_margin(egui::Margin::symmetric(8, 3)).show(ui, |ui| {
            ui.set_width(largura - 18.0);
            sem_moldura(ui);
            dentro(ui)
        })
        .inner
    })
    .inner
}

/// Um cartão do inspetor (protótipo v2): fundo um tom acima do painel, borda fina, cantos de 8 px
/// e respiro de 12 px. Se o conteúdo não desenhar nada, o cartão não aparece.
fn cartao(ui: &mut Ui, conteudo: impl FnOnce(&mut Ui)) {
    let fundo = ui.painter().add(egui::Shape::Noop);
    let inicio = ui.cursor().min;
    let largura = ui.available_width();
    let mut filho = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(inicio + vec2(12.0, 12.0), vec2(largura - 24.0, f32::INFINITY))).layout(egui::Layout::top_down(egui::Align::Min)));
    conteudo(&mut filho);
    let usado = filho.min_rect();
    if usado.height() < 0.5 {
        return;
    }
    let caixa = Rect::from_min_max(inicio, Pos2::new(inicio.x + largura, usado.bottom() + 12.0));
    ui.painter().set(fundo, egui::Shape::rect_filled(caixa, 8.0, SUPERFICIE));
    ui.painter().rect_stroke(caixa, 8.0, Stroke::new(1.0, DIVISOR), StrokeKind::Inside);
    // só avança o cursor: nenhum widget por cima do conteúdo (não rouba cliques)
    ui.advance_cursor_after_rect(caixa);
    ui.add_space(8.0);
}

/// Tira a moldura e o fundo dos controles dentro de uma caixa (o número aparece "solto" nela).
fn sem_moldura(ui: &mut Ui) {
    let w = &mut ui.style_mut().visuals.widgets;
    for e in [&mut w.inactive, &mut w.hovered, &mut w.active] {
        e.bg_stroke = Stroke::NONE;
        e.weak_bg_fill = Color32::TRANSPARENT;
        e.bg_fill = Color32::TRANSPARENT;
    }
}

/// Botão de cor com o seletor completo (HEXA, copiar/colar, conta-gotas): `app/seletor_cor.rs`.
fn chip_cor(ui: &mut Ui, nome: &str, cor: &mut [f32; 4], ligado: Option<&mut bool>, largura: f32) -> (bool, bool) {
    seletor_cor::chip_cor(ui, nome, cor, ligado, largura)
}

impl OzVideo {
    /// Lê as palavras de cada motion de legenda da timeline (uma vez por recarga).
    fn ler_palavras_das_legendas(&mut self) {
        let mut novo = HashMap::new();
        for c in self.trilhas.iter().flat_map(|t| &t.clipes) {
            let Some(a) = &c.arquivo_motion else { continue };
            if novo.contains_key(a) {
                continue;
            }
            let Some(dados) = std::fs::read(a).ok().and_then(|b| oz_ponte::ler_extras(&b)).and_then(|e| e.get(oz_ponte::legendas::CHAVE_EXTRA).cloned()).and_then(|d| serde_json::from_value::<oz_ponte::legendas::DadosLegendas>(d).ok()) else {
                continue;
            };
            let Some(primeira) = dados.palavras.first().map(|p| regua::seg(p.inicio)) else { continue };
            let lista = dados.palavras.iter().map(|p| (regua::seg(p.inicio) - primeira, regua::seg(p.fim) - primeira, p.texto.clone())).collect();
            novo.insert(a.clone(), lista);
        }
        self.palavras_legenda = novo;
    }

    /// O arquivo do motion mudou por fora do editor de motion: o FilmCraft relê e a tela também.
    fn motion_mudou_no_disco(&mut self, item: filmcraft_project::ItemId) {
        self.sessao.media.remove(item);
        self.revisao_motion += 1;
        self.miniaturas.clear();
        self.motion_rapido = None;
        self.visor_chave = None;
        self.ler_palavras_das_legendas();
    }

    /// Grava o motion do clipe mudado no Nível rápido (com Ctrl+Z).
    fn gravar_rapido(&mut self, c: &Clipe, projeto: EcProject, comp: EcItemId, legendas: Option<oz_ponte::legendas::DadosLegendas>, passo_novo: bool) {
        let Some(arq) = c.arquivo_motion.clone() else { return };
        let antes = std::fs::read(&arq).unwrap_or_default();
        let extras = legendas.as_ref().map(|d| json!({ oz_ponte::legendas::CHAVE_EXTRA: d }));
        if let Err(e) = std::fs::write(&arq, oz_ponte::escrever_arquivo_com(&projeto, comp, extras)) {
            self.aviso = Some(format!("Não consegui gravar o motion: {e}"));
            return;
        }
        let mesmo_gesto = !passo_novo && self.desfazer_rapido.last().is_some_and(|(a, ..)| *a == arq);
        if !mesmo_gesto {
            self.desfazer_rapido.push((arq, antes, c.item, self.sessao.revision));
        }
        self.motion_mudou_no_disco(c.item);
    }

    /// Nível rápido do protótipo: o essencial do motion sem abrir o editor (legenda: preset,
    /// cores e palavras por vez; texto: texto, fonte, tamanho, cores, sombra e entrada).
    fn nivel_rapido(&mut self, ui: &mut Ui, c: &Clipe) {
        let Some(arq) = c.arquivo_motion.clone() else { return };
        let fresco = self.motion_rapido.as_ref().is_some_and(|m| m.clip == c.id && m.revisao == self.revisao_motion);
        if !fresco {
            let bytes = std::fs::read(&arq).unwrap_or_default();
            let Ok((projeto, comp)) = oz_ponte::ler_arquivo(&bytes) else {
                ui.label(egui::RichText::new("Não consegui ler o motion.").color(TEXTO_FRACO));
                return;
            };
            let legendas = oz_ponte::ler_extras(&bytes).and_then(|e| e.get(oz_ponte::legendas::CHAVE_EXTRA).cloned()).and_then(|d| serde_json::from_value(d).ok());
            let n = projeto.comp(comp).map(|k| k.layers.len()).unwrap_or(0);
            let texto = (0..n).find(|i| oz_ponte::criar::ler_texto(&projeto, comp, *i).is_some());
            self.motion_rapido = Some(MotionRapido { clip: c.id, revisao: self.revisao_motion, projeto, comp, legendas, texto });
        }
        let Some(m) = &self.motion_rapido else { return };
        let largura = ui.available_width();
        let meia = (largura - 10.0) / 2.0;

        if let Some(dados) = &m.legendas {
            let atual = dados.estilo.clone();
            // o preset se escolhe no painel da esquerda (PRESETS DE LEGENDA); aqui só qual é
            let presets = oz_ponte::legendas::presets();
            let nome = match presets.iter().find(|p| p.estilo == atual) {
                Some(p) => p.nome.to_string(),
                None => presets.iter().find(|p| p.estilo.palavras_por_bloco == atual.palavras_por_bloco && p.estilo.escala_destaque == atual.escala_destaque).map(|p| format!("{} (editado)", p.nome)).unwrap_or_else(|| "Personalizado".into()),
            };
            ui.label(egui::RichText::new(format!("Preset: {nome}")).size(12.0).color(TEXTO_FRACO));
            ui.add_space(12.0);
            let mut novo: Option<oz_ponte::legendas::Estilo> = None;
            let mut e = atual.clone();
            rotulo(ui, "TEXTO");
            ui.add_space(6.0);
            let mut fim = false;
            ui.horizontal(|ui| {
                campo_caixa(ui, "Tamanho", 100.0, |ui| {
                    let mut pct = e.tamanho * 1000.0;
                    let r = ui.add(egui::DragValue::new(&mut pct).speed(0.5).range(20.0..=300.0).clamp_existing_to_range(false).fixed_decimals(0));
                    if r.changed() {
                        e.tamanho = pct / 1000.0;
                    }
                    fim |= r.drag_stopped() || (r.changed() && !r.dragged());
                });
                campo_caixa(ui, "Palavras por vez", largura - 110.0, |ui| {
                    if ui.add(egui::DragValue::new(&mut e.palavras_por_bloco).range(1..=8).clamp_existing_to_range(false)).changed() {
                        fim = true;
                    }
                });
            });
            ui.add_space(10.0);
            rotulo(ui, "CORES");
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                let (a, fa) = chip_cor(ui, "Texto", &mut e.cor, None, meia);
                let (b, fb) = chip_cor(ui, "Destaque", &mut e.cor_destaque, None, meia);
                fim |= (a && fa) || (b && fb) || fa || fb;
            });
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui.checkbox(&mut e.contorno, "Contorno").changed() {
                    fim = true;
                }
                ui.add_space(12.0);
                if ui.checkbox(&mut e.maiusculas, "Maiúsculas").changed() {
                    fim = true;
                }
            });
            ui.add_space(10.0);
            rotulo(ui, "ENTRADA DE CADA BLOCO");
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                for en in oz_ponte::legendas::EntradaLegenda::TODAS {
                    if aba(ui, en.nome(), e.entrada == en).clicked() && e.entrada != en {
                        e.entrada = en;
                        fim = true;
                    }
                }
            });
            if fim && e != atual {
                novo = Some(e);
            }
            if let Some(n) = novo.filter(|n| *n != atual) {
                let palavras = dados.palavras.clone();
                let Some(k) = m.projeto.comp(m.comp) else { return };
                let (w, h, fps) = (k.width, k.height, (k.frame_rate.num, k.frame_rate.den));
                if let Some((projeto, comp, _)) = oz_ponte::legendas::motion_legendas(w, h, fps, &palavras, &n) {
                    let c = c.clone();
                    self.gravar_rapido(&c, projeto, comp, Some(oz_ponte::legendas::DadosLegendas { palavras, estilo: n }), true);
                }
            }
            return;
        }

        let Some(i) = m.texto else {
            ui.label(egui::RichText::new("Este motion não tem texto. Use \"Abrir no motion\" para editar as camadas.").small().color(TEXTO_FRACO));
            let c = c.clone();
            self.controles_rapidos_extras(ui, &c);
            return;
        };
        let Some(atual) = oz_ponte::criar::ler_texto(&m.projeto, m.comp, i) else { return };
        let sombra_atual = oz_ponte::criar::ler_sombra(&m.projeto, m.comp, i);
        let mut t = atual.clone();
        let mut passo = false;
        let mut gravar = false;
        rotulo(ui, "TEXTO");
        ui.add_space(6.0);
        let caixa = ui.add(egui::TextEdit::multiline(&mut t.texto).desired_rows(1).desired_width(ui.available_width() - 2.0 * ui.spacing().button_padding.x));
        if caixa.gained_focus() {
            self.gesto_texto = false;
        }
        if caixa.changed() {
            gravar = true;
            // a digitação inteira (até sair da caixa) é um passo só no Ctrl+Z
            passo = !self.gesto_texto;
            self.gesto_texto = true;
        }
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            let fontes = self.fontes.get();
            campo_caixa(ui, "Fonte", largura - 96.0, |ui| {
                egui::ComboBox::from_id_salt("fonte-rapida").width(ui.available_width()).selected_text(&t.fonte).show_ui(ui, |ui| {
                    egui::ScrollArea::vertical().max_height(280.0).show(ui, |ui| {
                        for (familia, estilos) in fontes.into_iter().flatten() {
                            if ui.selectable_label(familia.eq_ignore_ascii_case(&t.fonte), familia).clicked() {
                                t.fonte = familia.clone();
                                if !estilos.iter().any(|e| e.eq_ignore_ascii_case(&t.estilo)) {
                                    t.estilo = estilos.iter().find(|e| e.eq_ignore_ascii_case("Bold")).or(estilos.first()).cloned().unwrap_or_else(|| "Regular".into());
                                }
                                gravar = true;
                                passo = true;
                            }
                        }
                    });
                });
            });
            campo_caixa(ui, "Tamanho", 86.0, |ui| {
                let r = ui.add(egui::DragValue::new(&mut t.tamanho).speed(0.5).range(4.0..=800.0).clamp_existing_to_range(false).fixed_decimals(0));
                if r.changed() {
                    gravar = true;
                    passo |= comeco_de_gesto(&r);
                }
            });
        });
        ui.add_space(10.0);
        rotulo(ui, "CORES");
        ui.add_space(6.0);
        let mut contorno_ligado = t.contorno > 0.0;
        let mut sombra = sombra_atual.unwrap_or_default();
        let mut sombra_ligada = sombra_atual.is_some();
        let mut mudou_sombra = false;
        ui.horizontal(|ui| {
            let (a, fa) = chip_cor(ui, "Texto", &mut t.cor, None, meia);
            let (b, fb) = chip_cor(ui, "Contorno", &mut t.cor_contorno, Some(&mut contorno_ligado), meia);
            if a || b {
                gravar = true;
                passo |= fa || fb;
            }
        });
        if contorno_ligado != (atual.contorno > 0.0) {
            t.contorno = if contorno_ligado { (t.tamanho * 0.06).round().max(2.0) } else { 0.0 };
            gravar = true;
            passo = true;
        }
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            let (s1, _) = chip_cor(ui, "Sombra", &mut sombra.cor, Some(&mut sombra_ligada), meia);
            mudou_sombra |= s1;
        });
        ui.add_space(12.0);
        self.mini_keyframes(ui, c, i);
        ui.add_space(10.0);
        rotulo(ui, "ENTRADA PRONTA");
        ui.add_space(6.0);
        let mut entrada = None;
        ui.horizontal_wrapped(|ui| {
            for e in oz_ponte::criar::Entrada::TODAS {
                if ui.button(e.nome()).clicked() {
                    entrada = Some(e);
                }
            }
        });
        let c = c.clone();
        if gravar || mudou_sombra || entrada.is_some() {
            let Some(m) = &self.motion_rapido else { return };
            let mut projeto = m.projeto.clone();
            let comp = m.comp;
            oz_ponte::criar::escrever_texto(&mut projeto, comp, i, &t);
            if mudou_sombra {
                oz_ponte::criar::escrever_sombra(&mut projeto, comp, i, sombra_ligada.then_some(sombra));
            }
            if let Some(e) = entrada {
                oz_ponte::criar::aplicar_entrada(&mut projeto, comp, i, e);
            }
            self.gravar_rapido(&c, projeto, comp, None, passo || mudou_sombra || entrada.is_some());
            return;
        }
        self.controles_rapidos_extras(ui, &c);
    }
}

impl OzVideo {
    /// Cor do clipe: legenda (dourada), música (verde, áudio sem imagem), motion, vídeo, áudio.
    fn cor_do_clipe(&self, c: &Clipe) -> Color32 {
        if c.arquivo_motion.as_ref().is_some_and(|a| self.palavras_legenda.contains_key(a)) {
            return COR_LEGENDA;
        }
        if c.tipo == Tipo::Audio && !self.sessao.project.source_streams(c.item).0 {
            return COR_MUSICA;
        }
        cor_tipo(c.tipo)
    }

    /// Tipo mostrado na lista de camadas (LEGENDA, MÚSICA, MOTION, VÍDEO, ÁUDIO).
    fn tipo_do_clipe(&self, c: &Clipe) -> &'static str {
        match self.cor_do_clipe(c) {
            x if x == COR_LEGENDA => "LEGENDA",
            x if x == COR_MUSICA => "MÚSICA",
            _ => c.tipo.rotulo(),
        }
    }
}

impl OzVideo {
    /// PRESETS DE LEGENDA (como no protótipo): 2×2, cada nome no seu estilo. Com uma legenda
    /// escolhida, troca o estilo dela; senão abre as legendas automáticas com o preset.
    fn presets_de_legenda(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            rotulo(ui, "PRESETS DE LEGENDA");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let r = ui.add(egui::Label::new(egui::RichText::new("Ver todos").size(12.0).color(TEXTO_FRACO)).sense(Sense::click()));
                if r.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                if r.on_hover_text("Legendas automáticas, com todos os presets").clicked() {
                    self.abrir_legendas();
                }
            });
        });
        ui.add_space(10.0);
        // a legenda escolhida na timeline (se houver) e o estilo dela
        let legenda = self.selecionado.and_then(|id| self.clipe(id)).filter(|c| c.arquivo_motion.as_ref().is_some_and(|a| self.palavras_legenda.contains_key(a))).cloned();
        let atual = legenda.as_ref().and_then(|c| c.arquivo_motion.as_ref()).and_then(|a| std::fs::read(a).ok()).and_then(|b| oz_ponte::ler_extras(&b)).and_then(|e| e.get(oz_ponte::legendas::CHAVE_EXTRA).cloned()).and_then(|d| serde_json::from_value::<oz_ponte::legendas::DadosLegendas>(d).ok());
        let presets = oz_ponte::legendas::presets();
        let largura = (ui.available_width() - 8.0) / 2.0;
        let mut escolhido = None;
        for linha in presets.iter().take(4).collect::<Vec<_>>().chunks(2) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                for pr in linha {
                    let ativo = atual.as_ref().is_some_and(|d| d.estilo == pr.estilo);
                    if cartao_legenda(ui, pr, largura, ativo).clicked() {
                        escolhido = Some(pr.estilo.clone());
                    }
                }
            });
            ui.add_space(8.0);
        }
        ui.label(egui::RichText::new("Todo preset é editável: cor, fonte, contorno e animação.").size(11.5).color(ROTULO));
        let Some(estilo) = escolhido else { return };
        match (legenda, atual) {
            (Some(c), Some(dados)) => {
                let Some(arq) = &c.arquivo_motion else { return };
                let Ok((projeto, comp)) = std::fs::read(arq).map_err(|e| e.to_string()).and_then(|b| oz_ponte::ler_arquivo(&b).map_err(|e| e.to_string())) else { return };
                let Some(k) = projeto.comp(comp) else { return };
                let (w, h, fps) = (k.width, k.height, (k.frame_rate.num, k.frame_rate.den));
                if let Some((projeto, comp, _)) = oz_ponte::legendas::motion_legendas(w, h, fps, &dados.palavras, &estilo) {
                    self.gravar_rapido(&c, projeto, comp, Some(oz_ponte::legendas::DadosLegendas { palavras: dados.palavras, estilo }), true);
                }
            }
            _ => {
                self.escolha_legendas.estilo = estilo;
                self.abrir_legendas();
            }
        }
    }
}

/// Cartão de preset de legenda do protótipo (64 px, nome no estilo do preset).
fn cartao_legenda(ui: &mut Ui, pr: &oz_ponte::legendas::Preset, largura: f32, ativo: bool) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(vec2(largura, 48.0), Sense::click());
    let borda = if ativo { Stroke::new(1.0, Color32::from_gray(0x8A)) } else if resp.hovered() { Stroke::new(1.0, BORDA_FORTE) } else { Stroke::new(1.0, DIVISOR) };
    ui.painter().rect(r, 8.0, SUPERFICIE_2, borda, StrokeKind::Inside);
    let (texto, fonte) = match pr.id {
        "classico" => ("IMPACTO".to_string(), tema::anton(14.0)),
        "pop" => ("Pop".to_string(), tema::forte(12.5)),
        "neon" => ("Neon".to_string(), tema::marca(11.5)),
        "uma-palavra" => ("Uma_".to_string(), tema::mono(12.0)),
        _ => (pr.nome.to_string(), tema::forte(12.5)),
    };
    ui.painter().text(r.center(), Align2::CENTER_CENTER, texto, fonte, if ativo { Color32::WHITE } else { TEXTO });
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, pr.nome));
    resp.on_hover_text(pr.nome)
}

// ---------------------------------------------------------------------------------------------
// Propriedades em caixas e curva de suavização (protótipo, tela 2)
// ---------------------------------------------------------------------------------------------

/// Losango de animação ao lado do nome: apagado = sem animação (clique liga), contornado = animado
/// (clique cria keyframe), cheio = keyframe no cursor (clique apaga). Botão direito: desligar.
fn losango_animar(ui: &mut Ui, nome: &str, animada: bool, key: bool) -> AcaoProp {
    let (r, resp) = ui.allocate_exact_size(vec2(16.0, 16.0), Sense::click());
    let c = r.center();
    let pts = vec![c + vec2(0.0, -5.0), c + vec2(5.0, 0.0), c + vec2(0.0, 5.0), c + vec2(-5.0, 0.0)];
    let cor = if !animada {
        if resp.hovered() { TEXTO_FRACO } else { Color32::from_gray(0x4A) }
    } else if resp.hovered() {
        Color32::WHITE
    } else {
        DESTAQUE
    };
    if key {
        ui.painter().add(egui::Shape::convex_polygon(pts, cor, Stroke::NONE));
    } else {
        ui.painter().add(egui::Shape::closed_line(pts, Stroke::new(1.2, cor)));
    }
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let dica = match (animada, key) {
        (false, _) => format!("Animar {nome}"),
        (true, false) => format!("Keyframe de {nome} no cursor"),
        (true, true) => format!("Apagar o keyframe de {nome}"),
    };
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &dica));
    let mut acao = AcaoProp::Nada;
    resp.context_menu(|ui| {
        if animada && ui.button(format!("Desligar a animação de {nome}")).clicked() {
            acao = AcaoProp::Animar;
            ui.close();
        }
    });
    if resp.on_hover_text(&dica).clicked() {
        acao = if animada { AcaoProp::Key } else { AcaoProp::Animar };
    }
    acao
}

/// X | Y, Escala | Rotação, Opacidade: caixas como no protótipo. Devolve as ações do quadro.
fn grade_propriedades(ui: &mut Ui, lista: &[(Prop, Valor, bool, bool)]) -> Vec<(Prop, AcaoProp)> {
    let mut acoes = Vec::new();
    let largura = ui.available_width();
    let meia = (largura - 10.0) / 2.0;
    let caixa = |ui: &mut Ui, rotulo_txt: &str, w: f32, losango: Option<(&str, bool, bool)>, valor: &mut f64, sufixo: &str, vel: f64, faixa: std::ops::RangeInclusive<f64>, casas: usize| -> (AcaoProp, bool, bool) {
        let mut acao = AcaoProp::Nada;
        let mut mudou = (false, false);
        ui.allocate_ui_with_layout(vec2(w, 46.0), egui::Layout::top_down(egui::Align::Min), |ui| {
            ui.set_width(w);
            ui.spacing_mut().item_spacing.y = 2.0;
            // a linha do rótulo tem altura fixa: com ou sem o losango, as caixas ficam alinhadas
            ui.allocate_ui_with_layout(vec2(w, 16.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                ui.set_height(16.0);
                ui.label(egui::RichText::new(rotulo_txt).size(11.0).color(ROTULO));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| match losango {
                    Some((nome, animada, key)) => acao = losango_animar(ui, nome, animada, key),
                    // mesma altura das caixas com losango
                    None => {
                        ui.allocate_exact_size(vec2(16.0, 16.0), Sense::hover());
                    }
                });
            });
            egui::Frame::new().fill(SUPERFICIE_2).stroke(Stroke::new(1.0, DIVISOR)).corner_radius(6).inner_margin(egui::Margin::symmetric(8, 3)).show(ui, |ui| {
                ui.set_width(w - 18.0);
                sem_moldura(ui);
                let r = ui.add(egui::DragValue::new(valor).speed(vel).range(faixa).clamp_existing_to_range(false).suffix(sufixo).fixed_decimals(casas).custom_formatter(move |v, _| if casas == 0 { format!("{v:.0}") } else { format!("{v:.1}") }));
                mudou = (r.changed(), comeco_de_gesto(&r));
            });
        });
        (acao, mudou.0, mudou.1)
    };
    let achar = |p: Prop| lista.iter().find(|(q, ..)| *q == p).copied();
    // posição: X | Y (o losango fica no X)
    if let Some((prop, Valor::XY(mut x, mut y), anim, key)) = achar(Prop::Posicao) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            let (a, m1, c1) = caixa(ui, "X", meia, Some(("posição", anim, key)), &mut x, "", 1.0, f64::MIN..=f64::MAX, 0);
            let (_, m2, c2) = caixa(ui, "Y", meia, None, &mut y, "", 1.0, f64::MIN..=f64::MAX, 0);
            if !matches!(a, AcaoProp::Nada) {
                acoes.push((prop, a));
            }
            if m1 || m2 {
                acoes.push((prop, AcaoProp::Mudar(Valor::XY(x, y), c1 || c2)));
            }
        });
    }
    let mut um = |ui: &mut Ui, prop: Prop, nome: &str, w: f32, sufixo: &str, faixa: std::ops::RangeInclusive<f64>| {
        if let Some((_, Valor::Um(mut v), anim, key)) = achar(prop) {
            let (a, m, c) = caixa(ui, nome, w, Some((&nome.to_lowercase(), anim, key)), &mut v, sufixo, 0.5, faixa, 1);
            if !matches!(a, AcaoProp::Nada) {
                acoes.push((prop, a));
            }
            if m {
                acoes.push((prop, AcaoProp::Mudar(Valor::Um(v), c)));
            }
        }
    };
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 10.0;
        um(ui, Prop::Escala, "Escala", meia, "%", -10_000.0..=10_000.0);
        um(ui, Prop::Rotacao, "Rotação", meia, "°", -36_000.0..=36_000.0);
    });
    ui.horizontal(|ui| {
        um(ui, Prop::Opacidade, "Opacidade", meia, "%", 0.0..=100.0);
    });
    acoes
}


#[derive(Clone, Copy)]
enum IconeCamada {
    Texto,
    Forma,
    Imagem,
    Grupo,
}

fn icone_da_camada(f: &effectcraft_project::LayerSource) -> IconeCamada {
    use effectcraft_project::LayerSource as L;
    match f {
        L::Text => IconeCamada::Texto,
        L::Footage { .. } => IconeCamada::Imagem,
        L::Comp { .. } | L::Null => IconeCamada::Grupo,
        _ => IconeCamada::Forma,
    }
}


/// Losango pequeno das sub-linhas de propriedade (só mostra; arrastar é na linha da camada).
fn losango_pequeno(p: &egui::Painter, c: Pos2) {
    let pts = vec![c + vec2(0.0, -4.5), c + vec2(4.5, 0.0), c + vec2(0.0, 4.5), c + vec2(-4.5, 0.0)];
    p.add(egui::Shape::convex_polygon(pts, TEXTO_2, Stroke::NONE));
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ForaDoQuadro {
    Escurecer,
    Ocultar,
    Mostrar,
}

/// "◇ Abrir no motion" do protótipo: pílula larga com o losango.
fn botao_abrir_motion(ui: &mut Ui) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 38.0), Sense::click());
    ui.painter().rect(r, 19.0, if resp.hovered() { SELECIONADO } else { SUPERFICIE }, Stroke::new(1.0, Color32::from_gray(0x2E)), StrokeKind::Inside);
    let g = ui.painter().layout_no_wrap("Abrir no motion".into(), egui::FontId::proportional(13.0), TEXTO);
    let largura = g.size().x + 22.0;
    let x0 = r.center().x - largura / 2.0;
    icones::losango(ui.painter(), Rect::from_center_size(Pos2::new(x0 + 7.0, r.center().y), vec2(14.0, 14.0)), TEXTO);
    ui.painter().galley(Pos2::new(x0 + 22.0, r.center().y - g.size().y / 2.0), g, TEXTO);
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, "Abrir no motion"));
    resp
}

/// Escolha de fonte (com busca) e estilo; devolve se mudou.
fn combo_fonte(ui: &mut Ui, id: &str, lista: Option<&Vec<(String, Vec<String>)>>, busca: &mut String, fonte: &mut String, estilo: &mut String) -> bool {
    let mut mudou = false;
    ui.horizontal(|ui| {
        egui::ComboBox::from_id_salt((id, "familia")).width(ui.available_width() - 96.0).selected_text(cortar(fonte, 20)).show_ui(ui, |ui| {
            ui.add(egui::TextEdit::singleline(busca).hint_text("Buscar fonte…").desired_width(180.0));
            let Some(lista) = lista else {
                ui.label(egui::RichText::new("Lendo as fontes do Windows…").small().color(TEXTO_FRACO));
                return;
            };
            let b = busca.to_lowercase();
            egui::ScrollArea::vertical().max_height(280.0).show(ui, |ui| {
                for (familia, estilos) in lista.iter().filter(|(f, _)| b.is_empty() || f.to_lowercase().contains(&b)) {
                    if ui.selectable_label(familia.eq_ignore_ascii_case(fonte), familia).clicked() {
                        *fonte = familia.clone();
                        if !estilos.iter().any(|e| e.eq_ignore_ascii_case(estilo)) {
                            *estilo = ["Bold", "Regular"].iter().find(|e| estilos.iter().any(|x| x.eq_ignore_ascii_case(e))).map(|e| e.to_string()).or_else(|| estilos.first().cloned()).unwrap_or_else(|| "Regular".into());
                        }
                        mudou = true;
                    }
                }
            });
        });
        egui::ComboBox::from_id_salt((id, "estilo")).width(80.0).selected_text(cortar(estilo, 10)).show_ui(ui, |ui| {
            for e in lista_estilos(lista, fonte) {
                if ui.selectable_label(e.eq_ignore_ascii_case(estilo), &e).clicked() {
                    *estilo = e;
                    mudou = true;
                }
            }
        });
    });
    mudou
}

impl OzVideo {
    /// PALAVRAS: escolher uma palavra e dar a ela fonte, estilo, tamanho, espaçamento e cor
    /// próprios (o resto do texto não muda).
    fn estilo_por_palavra(&mut self, ui: &mut Ui, i: usize, texto: &str) {
        let pal = oz_ponte::criar::palavras(texto);
        if pal.len() < 2 {
            self.palavra_sel = None;
            return;
        }
        if self.palavra_sel.is_some_and(|k| k >= pal.len()) {
            self.palavra_sel = None;
        }
        ui.add_space(8.0);
        rotulo(ui, "PALAVRAS");
        ui.add_space(6.0);
        let chars: Vec<char> = texto.chars().collect();
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
            if aba(ui, "Texto inteiro", self.palavra_sel.is_none()).clicked() {
                self.palavra_sel = None;
            }
            for (k, (a, b)) in pal.iter().enumerate() {
                let w: String = chars[*a..*b].iter().collect();
                if aba(ui, &cortar(&w, 14), self.palavra_sel == Some(k)).on_hover_text("Estilo só desta palavra").clicked() {
                    self.palavra_sel = Some(k);
                }
            }
        });
        let Some(k) = self.palavra_sel else {
            ui.add_space(6.0);
            return;
        };
        let (a, b) = pal[k];
        let Some(m) = &self.motion else { return };
        let Some(atual) = oz_ponte::criar::ler_estilo_trecho(m.fonte.projeto(), m.fonte.comp(), i, a, b) else { return };
        let mut e = atual.clone();
        let mut mudou = false;
        let mut passo = false;
        ui.add_space(10.0);
        egui::Frame::new().fill(SUPERFICIE_2).stroke(Stroke::new(1.0, BORDA)).corner_radius(12).inner_margin(egui::Margin::same(12)).show(ui, |ui| {
            let palavra: String = chars[a..b].iter().collect();
            ui.label(egui::RichText::new(format!("Só “{palavra}”")).font(tema::forte(12.5)));
            ui.add_space(6.0);
            let lista = self.fontes.get();
            if combo_fonte(ui, "fonte-palavra", lista, &mut self.busca_fonte, &mut e.fonte, &mut e.estilo) {
                mudou = true;
                passo = true;
            }
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                let w = (ui.available_width() - 8.0) / 2.0;
                campo_caixa(ui, "Tamanho", w, |ui| {
                    let r = ui.add(egui::DragValue::new(&mut e.tamanho).speed(0.5).range(4.0..=800.0).clamp_existing_to_range(false).fixed_decimals(0).suffix(" px"));
                    if r.changed() {
                        mudou = true;
                        passo |= comeco_de_gesto(&r);
                    }
                });
                campo_caixa(ui, "Espaçamento", w, |ui| {
                    let r = ui.add(egui::DragValue::new(&mut e.espacamento).speed(1.0).range(-200.0..=1000.0).clamp_existing_to_range(false).fixed_decimals(0));
                    if r.changed() {
                        mudou = true;
                        passo |= comeco_de_gesto(&r);
                    }
                });
            });
            ui.add_space(6.0);
            let largura = ui.available_width();
            let (c, fc) = chip_cor(ui, "Cor da palavra", &mut e.cor, None, largura);
            if c {
                mudou = true;
                passo |= fc;
            }
            ui.add_space(6.0);
            self.linha_estilos_texto(ui, i, Some((a, b)));
            ui.add_space(6.0);
            if ui.small_button("Voltar ao estilo do texto inteiro").clicked() {
                self.editar_motion(true, move |p, c, _| oz_ponte::criar::limpar_estilo_trecho(p, c, i, a, b));
            }
        });
        if mudou && e != atual {
            self.editar_motion(passo, move |p, c, _| oz_ponte::criar::escrever_estilo_trecho(p, c, i, a, b, &e));
        }
        ui.add_space(10.0);
    }
}

impl OzVideo {
    /// Ferramenta Forma: um motion com a forma no cursor, já aberto para editar.
    fn criar_forma(&mut self, tipo: oz_ponte::formas::TipoForma) {
        // com um motion aberto, a forma entra nele (por cima); Ctrl+] / Ctrl+[ mudam a ordem
        if self.motion.is_some() {
            self.editar_motion(true, move |p, c, _| oz_ponte::formas::adicionar_forma(p, c, tipo).is_some());
            self.camada_sel = Some(0);
            return;
        }
        let Some(seq) = self.sessao.active_sequence() else { return };
        let (w, h) = (seq.settings.width, seq.settings.height);
        let fps = (seq.settings.frame_rate.num, seq.settings.frame_rate.den);
        let (proj, comp) = oz_ponte::formas::motion_forma(w, h, fps, 3.0, tipo);
        let pasta = self.pasta_de_motions_novos();
        let resultado = std::fs::create_dir_all(&pasta).map_err(|e| e.to_string()).and_then(|_| {
            let arquivo = projeto::livre(&pasta.join(format!("{}.ozmotion", tipo.nome())));
            std::fs::write(&arquivo, oz_ponte::escrever_arquivo(&proj, comp)).map_err(|e| e.to_string())?;
            self.sessao.execute("graphics.newFromFile", json!({"path": arquivo.to_string_lossy(), "time": self.cursor.0})).map_err(|e| e.to_string())
        });
        match resultado {
            Ok(r) => {
                self.recarregar();
                if let Some(clip) = r["clip"].as_u64().map(ClipId) {
                    self.selecionar(clip);
                    self.cursor = Tick(self.cursor.0 + regua::tick(0.5).0);
                    self.abrir_motion(clip);
                }
            }
            Err(e) => self.aviso = Some(format!("Não consegui criar a forma: {e}")),
        }
    }

    /// FORMA: tamanho, cantos, preenchimento e contorno (camada de forma do motion).
    fn painel_forma(&mut self, ui: &mut Ui, i: usize) {
        let Some(m) = &self.motion else { return };
        let Some(atual) = oz_ponte::formas::ler_forma(m.fonte.projeto(), m.fonte.comp(), i) else { return };
        let mut f = atual.clone();
        let mut mudou = false;
        let mut passo = false;
        rotulo(ui, &format!("FORMA · {}", f.tipo.nome().to_uppercase()));
        ui.add_space(6.0);
        let meia = (ui.available_width() - 10.0) / 2.0;
        let desenho = f.tipo == oz_ponte::formas::TipoForma::Desenho;
        ui.add_enabled_ui(!desenho, |ui| ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            for (nome, v) in [("Largura", &mut f.largura), ("Altura", &mut f.altura)] {
                campo_caixa(ui, nome, meia, |ui| {
                    let r = ui.add(egui::DragValue::new(v).speed(1.0).range(1.0..=8000.0).clamp_existing_to_range(false).fixed_decimals(0).suffix(" px"));
                    if r.changed() {
                        mudou = true;
                        passo |= comeco_de_gesto(&r);
                    }
                });
            }
        }));
        if f.tipo == oz_ponte::formas::TipoForma::Retangulo {
            ui.horizontal(|ui| {
                campo_caixa(ui, "Cantos", meia, |ui| {
                    let r = ui.add(egui::DragValue::new(&mut f.arredondamento).speed(0.5).range(0.0..=2000.0).clamp_existing_to_range(false).fixed_decimals(0).suffix(" px"));
                    if r.changed() {
                        mudou = true;
                        passo |= comeco_de_gesto(&r);
                    }
                });
            });
        }
        ui.add_space(4.0);
        rotulo(ui, "CORES");
        ui.add_space(6.0);
        let mut ligado = f.contorno > 0.0;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            let (a, fa) = chip_cor(ui, "Preenchimento", &mut f.cor, None, meia);
            let (b, fb) = chip_cor(ui, "Contorno", &mut f.cor_contorno, Some(&mut ligado), meia);
            if a || b {
                mudou = true;
                passo |= fa || fb;
            }
        });
        if ligado != (f.contorno > 0.0) {
            f.contorno = if ligado { 4.0 } else { 0.0 };
            mudou = true;
            passo = true;
        }
        if ligado {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("Espessura do contorno").size(11.5).color(TEXTO_FRACO));
                let r = ui.add(egui::DragValue::new(&mut f.contorno).speed(0.2).range(0.5..=200.0).clamp_existing_to_range(false).fixed_decimals(1).suffix(" px"));
                if r.changed() {
                    mudou = true;
                    passo |= comeco_de_gesto(&r);
                }
            });
        }
        ui.add_space(14.0);
        if mudou && f != atual {
            self.editar_motion(passo, move |p, c, _| oz_ponte::formas::escrever_forma(p, c, i, &f));
        }
    }
}

/// Ações na lista de elementos do motion.
#[derive(Clone, Copy)]
enum AcaoCamada {
    Subir(usize),
    Descer(usize),
    Apagar(usize),
    Duplicar(usize),
}

impl OzVideo {
    fn acao_camada(&mut self, a: AcaoCamada) {
        let n = self.motion.as_ref().map(|m| m.faixas.len()).unwrap_or(0);
        match a {
            AcaoCamada::Subir(i) if i > 0 => {
                self.editar_motion(true, move |p, c, _| oz_ponte::criar::mover_camada(p, c, i, i - 1));
                self.camada_sel = Some(i - 1);
            }
            AcaoCamada::Descer(i) if i + 1 < n => {
                self.editar_motion(true, move |p, c, _| oz_ponte::criar::mover_camada(p, c, i, i + 1));
                self.camada_sel = Some(i + 1);
            }
            AcaoCamada::Duplicar(i) => {
                if !self.selecao().contains(&i) {
                    self.selecionar_camada(i, selecao_motion::ModoSel::Unico);
                }
                self.duplicar_selecao();
            }
            AcaoCamada::Apagar(i) if self.selecao().contains(&i) && self.selecao().len() > 1 => self.apagar_selecao(),
            AcaoCamada::Apagar(i) if n > 1 => {
                self.editar_motion(true, move |p, c, _| {
                    let ok = oz_ponte::criar::apagar_camada(p, c, i);
                    oz_ponte::camadas::limpar_referencias(p, c);
                    ok
                });
                self.camada_sel = Some(i.min(n - 2));
                self.keys_sel.clear();
            }
            AcaoCamada::Apagar(_) => self.aviso = Some("O motion precisa de pelo menos um elemento.".into()),
            _ => {}
        }
    }
}

impl OzVideo {
    /// MÚSICA: abaixar sozinha quando alguém fala (ducking), como no protótipo.
    fn painel_musica(&mut self, ui: &mut Ui, c: &Clipe) {
        rotulo(ui, "MÚSICA");
        ui.add_space(8.0);
        let mut ligado = c.abaixa_na_fala;
        let mut quanto = c.quanto_abaixa;
        let mut fazer = false;
        ui.horizontal(|ui| {
            if chave(ui, &mut ligado).on_hover_text("Abaixa o volume da música onde há fala nas outras trilhas").changed() {
                fazer = true;
            }
            ui.label(egui::RichText::new("Abaixa sozinha na fala").size(12.5));
        });
        if ligado {
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                campo_caixa(ui, "Quanto abaixa", 130.0, |ui| {
                    let r = ui.add(egui::DragValue::new(&mut quanto).speed(0.2).range(-40.0..=-1.0).clamp_existing_to_range(false).fixed_decimals(0).suffix(" dB"));
                    if r.drag_stopped() || (r.changed() && !r.dragged()) {
                        fazer = true;
                    }
                });
                ui.add_space(8.0);
                if ui.button("Recalcular").on_hover_text("Depois de mexer nas falas, refaz os pontos de volume").clicked() {
                    fazer = true;
                }
            });
        }
        if fazer {
            let r = edicao::abaixar_na_fala(&mut self.sessao, c.id, ligado, quanto);
            self.depois_de_editar(r);
        }
    }
}


/// Linha de pasta (seta, ícone de pasta, nome e quantos itens).
fn linha_pasta(ui: &mut Ui, nivel: usize, nome: &str, n: usize, aberta: bool) -> egui::Response {
    let largura = ui.available_width();
    let (r, resp) = ui.allocate_exact_size(vec2(largura, 32.0), Sense::click());
    let p = ui.painter();
    if resp.hovered() {
        p.rect_filled(r, 8.0, SUPERFICIE);
    }
    let x = r.left() + 8.0 + nivel as f32 * 14.0;
    let c = Pos2::new(x + 4.0, r.center().y);
    let seta = if aberta {
        vec![c + vec2(-4.0, -2.0), c + vec2(4.0, -2.0), c + vec2(0.0, 3.0)]
    } else {
        vec![c + vec2(-2.0, -4.0), c + vec2(-2.0, 4.0), c + vec2(3.0, 0.0)]
    };
    p.add(egui::Shape::convex_polygon(seta, ROTULO, Stroke::NONE));
    // pasta desenhada
    let f = Rect::from_min_size(Pos2::new(x + 14.0, r.center().y - 6.0), vec2(16.0, 12.0));
    p.rect_stroke(f, 2.0, Stroke::new(1.2, TEXTO_FRACO), StrokeKind::Middle);
    p.line_segment([f.left_top() + vec2(0.0, 0.0), f.left_top() + vec2(6.0, 0.0)], Stroke::new(2.0, TEXTO_FRACO));
    p.text(Pos2::new(x + 38.0, r.center().y), Align2::LEFT_CENTER, cortar(nome, 22), egui::FontId::proportional(12.5), TEXTO_2);
    p.text(r.right_center() - vec2(10.0, 0.0), Align2::RIGHT_CENTER, format!("{n}"), tema::mono(10.0), ROTULO);
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, nome));
    resp
}

impl OzVideo {
    /// RECORTE: esquerda, topo, direita e base (em %); a ferramenta Recorte faz o mesmo no visor.
    fn painel_recorte(&mut self, ui: &mut Ui, c: &Clipe) {
        let atual = propriedades_clipe::ler_recorte(&self.sessao, c.id).unwrap_or([0.0; 4]);
        rotulo(ui, "RECORTE");
        ui.add_space(6.0);
        let mut v = atual;
        let mut comeco = false;
        let mut mudou = false;
        let meia = (ui.available_width() - 10.0) / 2.0;
        for linha in [[(0, "Esquerda"), (2, "Direita")], [(1, "Topo"), (3, "Base")]] {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                for (k, nome) in linha {
                    campo_caixa(ui, nome, meia, |ui| {
                        let r = ui.add(egui::DragValue::new(&mut v[k]).speed(0.2).range(0.0..=100.0).fixed_decimals(1).suffix(" %"));
                        if r.changed() {
                            mudou = true;
                            comeco |= comeco_de_gesto(&r);
                        }
                    });
                }
            });
        }
        ui.horizontal(|ui| {
            if ui.small_button("Recortar no visor").on_hover_text("Ferramenta Recorte: arraste as bordas do clipe").clicked() {
                self.ferramenta = Ferramenta::Recorte;
            }
            if atual != [0.0; 4] && ui.small_button("Tirar recorte").clicked() {
                v = [0.0; 4];
                mudou = true;
                comeco = true;
            }
        });
        if mudou && v != atual {
            if let Err(e) = propriedades_clipe::escrever_recorte(&mut self.sessao, c.id, v, comeco) {
                self.aviso = Some(e);
            }
            self.visor_chave = None;
        }
    }

    /// Ferramenta Recorte no visor: alças no meio de cada borda do clipe escolhido.
    fn recorte_no_visor(&mut self, ui: &mut Ui, r: Rect) {
        let Some(seq) = self.sessao.active_sequence() else { return };
        let (sw, sh) = (f64::from(seq.settings.width), f64::from(seq.settings.height));
        let para_tela = |p: [f64; 2]| Pos2::new(r.left() + (p[0] / sw) as f32 * r.width(), r.top() + (p[1] / sh) as f32 * r.height());
        let da_tela = |p: Pos2| [f64::from((p.x - r.left()) / r.width()) * sw, f64::from((p.y - r.top()) / r.height()) * sh];
        let caixas = alcas::caixas(&self.sessao, &self.trilhas, self.cursor);
        let resp = ui.interact(r.expand(PEGA_ALCA), ui.id().with("visor-recorte"), Sense::click_and_drag());
        let escolhida = self.selecionado.and_then(|id| caixas.iter().find(|c| c.clip == id)).cloned();
        if resp.clicked()
            && let Some(p) = resp.interact_pointer_pos()
            && let Some(id) = alcas::clipe_em(&caixas, da_tela(p))
        {
            self.selecionar(id);
        }
        let Some(caixa) = escolhida.filter(|c| self.clipe(c.clip).is_some_and(|x| x.tipo == Tipo::Video)) else {
            ui.painter().text(r.center_top() + vec2(0.0, 14.0), Align2::CENTER_TOP, "Clique num vídeo para recortar", egui::FontId::proportional(12.5), TEXTO);
            return;
        };
        // a caixa na tela (sem rotação: os cantos opostos)
        let pts: Vec<Pos2> = caixa.cantos.iter().map(|k| para_tela(*k)).collect();
        let bx = Rect::from_points(&pts);
        let lados = propriedades_clipe::ler_recorte(&self.sessao, caixa.clip).unwrap_or([0.0; 4]);
        let cortado = Rect::from_min_max(
            Pos2::new(bx.left() + bx.width() * (lados[0] / 100.0) as f32, bx.top() + bx.height() * (lados[1] / 100.0) as f32),
            Pos2::new(bx.right() - bx.width() * (lados[2] / 100.0) as f32, bx.bottom() - bx.height() * (lados[3] / 100.0) as f32),
        );
        let p = ui.painter_at(r.expand(8.0));
        p.rect_stroke(bx, 0.0, Stroke::new(1.0, Color32::from_white_alpha(60)), StrokeKind::Middle);
        p.rect_stroke(cortado, 0.0, Stroke::new(1.5, DESTAQUE), StrokeKind::Middle);
        let alcas = [
            Rect::from_center_size(cortado.left_center(), vec2(6.0, 26.0)),
            Rect::from_center_size(cortado.center_top(), vec2(26.0, 6.0)),
            Rect::from_center_size(cortado.right_center(), vec2(6.0, 26.0)),
            Rect::from_center_size(cortado.center_bottom(), vec2(26.0, 6.0)),
        ];
        for a in &alcas {
            p.rect(*a, 2.0, DESTAQUE, Stroke::new(1.0, FUNDO), StrokeKind::Outside);
        }
        let perto = |pt: Pos2| alcas.iter().position(|a| a.expand(8.0).contains(pt));
        if let Some(pt) = resp.hover_pos()
            && let Some(k) = perto(pt).or(self.arraste_recorte.map(|a| a.0))
        {
            ui.ctx().set_cursor_icon(if k % 2 == 0 { egui::CursorIcon::ResizeHorizontal } else { egui::CursorIcon::ResizeVertical });
        }
        if resp.drag_started()
            && let Some(o) = ui.input(|i| i.pointer.press_origin())
            && let Some(k) = perto(o)
        {
            soltar_foco(ui.ctx());
            self.arraste_recorte = Some((k, lados, false));
        }
        if let (Some((k, inicio, feito)), Some(o), Some(agora)) = (self.arraste_recorte, ui.input(|i| i.pointer.press_origin()), resp.interact_pointer_pos())
            && resp.dragged()
        {
            let d = agora - o;
            let mut v = inicio;
            v[k] = match k {
                0 => inicio[0] + f64::from(d.x / bx.width()) * 100.0,
                1 => inicio[1] + f64::from(d.y / bx.height()) * 100.0,
                2 => inicio[2] - f64::from(d.x / bx.width()) * 100.0,
                _ => inicio[3] - f64::from(d.y / bx.height()) * 100.0,
            }
            .clamp(0.0, 95.0);
            if let Err(e) = propriedades_clipe::escrever_recorte(&mut self.sessao, caixa.clip, v, !feito) {
                self.aviso = Some(e);
            }
            self.arraste_recorte = Some((k, inicio, true));
            self.visor_chave = None;
        }
        if resp.drag_stopped() {
            self.arraste_recorte = None;
        }
    }
}

impl OzVideo {
    /// Depois de colar ou duplicar: o que entrou fica escolhido.
    fn depois_de_colar(&mut self, r: Result<Vec<ClipId>, String>) {
        match r {
            Ok(ids) => {
                self.depois_de_editar(Ok(()));
                if let Some(primeiro) = ids.first() {
                    self.selecionado = Some(*primeiro);
                    self.selecao = ids;
                }
            }
            Err(e) => self.depois_de_editar(Err(e)),
        }
    }
}

/// Transição na timeline: faixa clara riscada por cima do corte.
fn desenhar_transicao(p: &egui::Painter, r: Rect) {
    if r.width() < 2.0 {
        return;
    }
    p.rect_filled(r, 4.0, Color32::from_black_alpha(110));
    let cp = p.with_clip_rect(r.intersect(p.clip_rect()));
    let mut x = r.left() - r.height();
    while x < r.right() {
        cp.line_segment([Pos2::new(x, r.bottom()), Pos2::new(x + r.height(), r.top())], Stroke::new(1.0, Color32::from_white_alpha(90)));
        x += 5.0;
    }
    p.rect_stroke(r, 4.0, Stroke::new(1.0, Color32::from_white_alpha(170)), StrokeKind::Inside);
}

impl OzVideo {
    /// TRANSIÇÃO: na entrada e na saída do clipe (Dissolver, Preto, Branco, Desfoque…).
    fn painel_transicao(&mut self, ui: &mut Ui, c: &Clipe) {
        rotulo(ui, "TRANSIÇÃO");
        ui.add_space(6.0);
        let mut acao: Option<(bool, Option<&'static str>)> = None;
        for (entrada, nome) in [(true, "Entrada"), (false, "Saída")] {
            let atual = edicao::transicao_do_clipe(&self.sessao, c.id, entrada);
            let texto = atual
                .as_ref()
                .map(|(_, e, q)| format!("{} · {q}q", edicao::TRANSICOES.iter().find(|(id, _)| id == e).map_or(e.as_str(), |(_, n)| *n)))
                .unwrap_or_else(|| "Nenhuma".into());
            ui.horizontal(|ui| {
                ui.add_sized([60.0, 20.0], egui::Label::new(egui::RichText::new(nome).size(12.0).color(TEXTO_FRACO)));
                egui::ComboBox::from_id_salt(("transicao", entrada, c.id.0)).width(ui.available_width() - 4.0).selected_text(texto).show_ui(ui, |ui| {
                    if ui.selectable_label(atual.is_none(), "Nenhuma").clicked() {
                        acao = Some((entrada, None));
                    }
                    for (id, n) in edicao::TRANSICOES {
                        if ui.selectable_label(atual.as_ref().is_some_and(|(_, e, _)| e == id), n).clicked() {
                            acao = Some((entrada, Some(id)));
                        }
                    }
                });
            });
        }
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Duração das novas").size(11.5).color(TEXTO_FRACO));
            ui.add(egui::DragValue::new(&mut self.quadros_transicao).range(2..=240).suffix(" quadros"));
        });
        if let Some((entrada, efeito)) = acao {
            let r = match efeito {
                Some(e) => {
                    // mantém a duração que a transição já tinha
                    let q = edicao::transicao_do_clipe(&self.sessao, c.id, entrada).map_or(self.quadros_transicao, |t| t.2);
                    edicao::aplicar_transicao(&mut self.sessao, c.id, entrada, e, q)
                }
                None => edicao::tirar_transicao(&mut self.sessao, c.id, entrada),
            };
            self.depois_de_editar(r);
        }
    }
}

impl OzVideo {
    /// VOLUME do clipe de áudio (em dB).
    fn painel_volume(&mut self, ui: &mut Ui, c: &Clipe) {
        rotulo(ui, "VOLUME");
        ui.add_space(6.0);
        let atual = edicao::volume_do_clipe(&self.sessao, c.id);
        let mut v = atual;
        let mut soltar = false;
        ui.horizontal(|ui| {
            ui.spacing_mut().slider_width = (ui.available_width() - 90.0).max(80.0);
            let r = ui.add(egui::Slider::new(&mut v, -40.0..=12.0).step_by(0.5).suffix(" dB").show_value(true));
            soltar = r.drag_stopped() || (r.changed() && !r.dragged());
        });
        if soltar && (v - atual).abs() > 1e-9 {
            let r = edicao::volume(&mut self.sessao, c.id, v);
            self.depois_de_editar(r);
        }
        ui.add_space(8.0);
        let mut fade: Option<(bool, Option<f64>)> = None;
        let max_fade = (regua::seg(Tick(c.fim.0 - c.inicio.0)) / 2.0).clamp(0.5, 10.0);
        for (entrada, nome) in [(true, "Entrada suave (fade-in)"), (false, "Saída suave (fade-out)")] {
            let atual = edicao::fade_do_clipe(&self.sessao, c.id, entrada).unwrap_or(0.0);
            let mut v = atual;
            ui.label(egui::RichText::new(nome).size(12.0).color(TEXTO_FRACO));
            ui.horizontal(|ui| {
                ui.spacing_mut().slider_width = (ui.available_width() - 90.0).max(80.0);
                let r = ui.add(egui::Slider::new(&mut v, 0.0..=max_fade).step_by(0.1).suffix(" s").show_value(true));
                if (r.drag_stopped() || (r.changed() && !r.dragged())) && (v - atual).abs() > 0.01 {
                    fade = Some((entrada, (v >= 0.05).then_some(v)));
                }
            });
            ui.add_space(4.0);
        }
        ui.label(egui::RichText::new("Na timeline: arraste a linha branca do clipe para o volume e as bolinhas dos cantos para o fade. Dois cliques na linha voltam a 0 dB.").small().color(TEXTO_FRACO));
        if let Some((entrada, seg)) = fade {
            let r = edicao::fade_audio(&mut self.sessao, c.id, entrada, seg);
            self.depois_de_editar(r);
        }
    }

    /// VELOCIDADE: atalhos 0,5× / 1× / 1,5× / 2× e o valor exato.
    fn painel_velocidade(&mut self, ui: &mut Ui, c: &Clipe) {
        rotulo(ui, "VELOCIDADE");
        ui.add_space(6.0);
        let atual = c.velocidade * 100.0;
        let mut escolha: Option<f64> = None;
        ui.horizontal(|ui| {
            for (pct, nome) in [(50.0, "0,5×"), (100.0, "1×"), (150.0, "1,5×"), (200.0, "2×")] {
                if aba(ui, nome, (atual - pct).abs() < 0.5).clicked() {
                    escolha = Some(pct);
                }
            }
        });
        ui.horizontal(|ui| {
            let mut v = atual;
            let r = ui.add(egui::DragValue::new(&mut v).speed(1.0).range(5.0..=2000.0).suffix(" %").fixed_decimals(0));
            if r.drag_stopped() || (r.changed() && !r.dragged()) {
                escolha = Some(v);
            }
            ui.label(egui::RichText::new("o clipe muda de duração; o resto fica no lugar").size(11.0).color(ROTULO));
        });
        if let Some(p) = escolha.filter(|p| (p - atual).abs() > 0.01) {
            let r = edicao::velocidade(&mut self.sessao, c.id, p);
            self.depois_de_editar(r);
        }
    }
}

impl OzVideo {
    /// Seleção direta: o clique num motion abre o motion já com o elemento clicado escolhido.
    fn selecao_direta_no_visor(&mut self, ui: &mut Ui, r: Rect) {
        let Some(seq) = self.sessao.active_sequence() else { return };
        let (sw, sh) = (f64::from(seq.settings.width), f64::from(seq.settings.height));
        let da_tela = |p: Pos2| [f64::from((p.x - r.left()) / r.width()) * sw, f64::from((p.y - r.top()) / r.height()) * sh];
        let caixas = alcas::caixas(&self.sessao, &self.trilhas, self.cursor);
        let resp = ui.interact(r, ui.id().with("visor-selecao-direta"), Sense::click());
        if let Some(p) = resp.hover_pos() {
            let sob = alcas::clipe_em(&caixas, da_tela(p)).and_then(|id| self.clipe(id)).map(|c| c.tipo);
            ui.ctx().set_cursor_icon(if sob == Some(Tipo::Motion) { egui::CursorIcon::PointingHand } else { egui::CursorIcon::Default });
        }
        let Some(pt) = resp.clicked().then(|| resp.interact_pointer_pos()).flatten() else { return };
        let Some(id) = alcas::clipe_em(&caixas, da_tela(pt)) else { return };
        if self.clipe(id).map(|c| c.tipo) != Some(Tipo::Motion) {
            self.selecionar(id);
            return;
        }
        self.vista = Vista::VideoCompleto;
        self.abrir_motion(id);
        // o elemento do motion embaixo do clique
        let Some((mapa, _, _)) = self.mapa_tela_motion(r) else { return };
        let Some(inv) = mapa.inverse() else { return };
        let v = inv.apply(filmcraft_geom::Vec2::new(f64::from(pt.x), f64::from(pt.y)));
        let Some(m) = &self.motion else { return };
        let t = effectcraft_time::Tick(m.mapa.video_para_motion(self.cursor).0);
        let achado = oz_ponte::timeline_motion::caixas_camadas(m.fonte.projeto(), m.fonte.comp(), t)
            .into_iter()
            .map(|(i, cantos)| (i, alcas::Caixa { clip: m.clip, cantos }))
            .find(|(_, c)| c.contem([v.x, v.y]))
            .map(|(i, _)| i);
        if let Some(i) = achado {
            self.camada_sel = Some(i);
        }
    }
}

impl OzVideo {
    /// Caneta: cada clique é um ponto; clicar no primeiro fecha (forma preenchida), Enter termina
    /// aberta (linha), Esc cancela.
    fn caneta_no_visor(&mut self, ui: &mut Ui, r: Rect) {
        let Some((mapa, _, _)) = self.mapa_tela_motion(r) else { return };
        let Some(inv) = mapa.inverse() else { return };
        let para_tela = |p: [f64; 2]| {
            let v = mapa.apply(filmcraft_geom::Vec2::new(p[0], p[1]));
            Pos2::new(v.x as f32, v.y as f32)
        };
        let resp = ui.interact(r, ui.id().with("visor-caneta"), Sense::click());
        ui.ctx().set_cursor_icon(egui::CursorIcon::Crosshair);
        let pinta = ui.painter_at(r);
        let pontos: Vec<Pos2> = self.caneta.iter().map(|p| para_tela(*p)).collect();
        if let Some(ultimo) = pontos.last()
            && let Some(h) = resp.hover_pos()
        {
            pinta.line_segment([*ultimo, h], Stroke::new(1.0, Color32::from_white_alpha(120)));
        }
        if pontos.len() >= 2 {
            pinta.add(egui::Shape::line(pontos.clone(), Stroke::new(2.0, DESTAQUE)));
        }
        for (k, p) in pontos.iter().enumerate() {
            pinta.rect(Rect::from_center_size(*p, vec2(8.0, 8.0)), 1.0, if k == 0 { DESTAQUE } else { FUNDO }, Stroke::new(1.5, DESTAQUE), StrokeKind::Middle);
        }
        if pontos.is_empty() {
            pinta.text(r.center_top() + vec2(0.0, 14.0), Align2::CENTER_TOP, "Clique ponto a ponto · no primeiro ponto fecha · Enter termina · Esc cancela", egui::FontId::proportional(12.0), TEXTO);
        }
        let (enter, esc) = ui.input(|i| (i.key_pressed(egui::Key::Enter), i.key_pressed(egui::Key::Escape)));
        if esc {
            self.caneta.clear();
            return;
        }
        let mut terminar: Option<bool> = None;
        if enter && self.caneta.len() >= 2 {
            terminar = Some(false);
        }
        if resp.clicked()
            && let Some(pt) = resp.interact_pointer_pos()
        {
            soltar_foco(ui.ctx());
            if self.caneta.len() >= 3 && pontos[0].distance(pt) <= 10.0 {
                terminar = Some(true);
            } else {
                let v = inv.apply(filmcraft_geom::Vec2::new(f64::from(pt.x), f64::from(pt.y)));
                self.caneta.push([v.x, v.y]);
            }
        }
        if let Some(fechado) = terminar {
            let pts = std::mem::take(&mut self.caneta);
            if let Some(alvo) = mascaras_ui::tomar_alvo_caneta(ui.ctx()) {
                if pts.len() < 3 {
                    self.aviso = Some("A máscara precisa de pelo menos 3 pontos: clique mais pontos e feche no primeiro.".into());
                }
                let t = self.cursor;
                self.editar_motion(true, move |p, c, mp| oz_ponte::mascaras::adicionar_pontos_no_tempo(p, c, alvo, &pts, mp, t).is_some());
                self.ferramenta = Ferramenta::Selecao;
                return;
            }
            self.editar_motion(true, move |p, c, _| oz_ponte::formas::adicionar_desenho(p, c, &pts, fechado).is_some());
            self.camada_sel = Some(0);
            self.ferramenta = Ferramenta::Selecao;
        }
    }
}

impl OzVideo {
    /// ANIMAÇÃO do Nível rápido (como no protótipo): Escala, Opacidade e Posição Y com o valor no
    /// cursor e os keyframes numa trilha pequena. Clicar num keyframe leva o cursor até ele.
    fn mini_keyframes(&mut self, ui: &mut Ui, c: &Clipe, i: usize) {
        use oz_ponte::propriedades::{self as pr, Prop, Valor};
        let Some(m) = &self.motion_rapido else { return };
        let mapa = oz_ponte::timeline_motion::MapaTempo { inicio_clipe: c.inicio, corte_inicio: c.corte_inicio, duracao: Tick(c.fim.0 - c.inicio.0) };
        let t = Tick(self.cursor.0.clamp(c.inicio.0, (c.fim.0 - 1).max(c.inicio.0)));
        let linhas: Vec<(&str, String, Vec<Tick>)> = [(Prop::Escala, "Escala"), (Prop::Opacidade, "Opacidade"), (Prop::Posicao, "Posição Y")]
            .into_iter()
            .map(|(prop, nome)| {
                let valor = match pr::ler(&m.projeto, m.comp, i, prop, &mapa, t).map(|e| e.valor) {
                    Some(Valor::Um(v)) => format!("{v:.0}%"),
                    Some(Valor::XY(_, y)) => format!("{y:.0}"),
                    None => "—".into(),
                };
                (nome, valor, pr::keys(&m.projeto, m.comp, i, prop, &mapa))
            })
            .collect();
        // o trecho mostrado: do começo do clipe ao último keyframe (o clipe inteiro sem keyframes)
        let (de, ate) = match linhas.iter().flat_map(|l| l.2.iter().copied()).max() {
            Some(b) if b > c.inicio => (c.inicio, b),
            _ => (c.inicio, c.fim),
        };
        let quadro = |x: Tick| (regua::seg(Tick(x.0 - c.inicio.0)) * self.fps).round() as i64;
        ui.horizontal(|ui| {
            rotulo(ui, "ANIMAÇÃO");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                rotulo(ui, &format!("{}–{}f", quadro(de), quadro(ate)));
            });
        });
        ui.add_space(4.0);
        let span = (ate.0 - de.0).max(1) as f32;
        let mut ir: Option<Tick> = None;
        for (nome, valor, ks) in &linhas {
            let (linha, _) = ui.allocate_exact_size(vec2(ui.available_width(), 26.0), Sense::hover());
            let p = ui.painter_at(linha);
            p.text(linha.left_center(), Align2::LEFT_CENTER, *nome, egui::FontId::proportional(12.5), TEXTO);
            p.text(linha.left_center() + vec2(78.0, 0.0), Align2::LEFT_CENTER, valor, tema::mono(11.0), TEXTO_FRACO);
            let pista = Rect::from_min_max(Pos2::new(linha.left() + 128.0, linha.top() + 3.0), Pos2::new(linha.right() - 6.0, linha.bottom() - 3.0));
            p.rect_filled(pista, 4.0, SUPERFICIE_2);
            let interno = pista.shrink2(vec2(8.0, 0.0));
            let x_de = |k: Tick| interno.left() + interno.width() * ((k.0 - de.0) as f32 / span).clamp(0.0, 1.0);
            p.line_segment([Pos2::new(interno.left(), pista.center().y), Pos2::new(interno.right(), pista.center().y)], Stroke::new(1.0, Color32::from_white_alpha(18)));
            if self.cursor >= de && self.cursor <= ate {
                let x = x_de(self.cursor);
                p.line_segment([Pos2::new(x, pista.top() + 2.0), Pos2::new(x, pista.bottom() - 2.0)], Stroke::new(1.0, TEXTO_FRACO));
            }
            for (n, k) in ks.iter().enumerate() {
                let centro = Pos2::new(x_de(*k), pista.center().y);
                let r = ui.interact(Rect::from_center_size(centro, vec2(14.0, 18.0)), ui.id().with(("mini-key", *nome, n)), Sense::click());
                r.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, format!("Keyframe {nome} {}", n + 1)));
                losango(&p, centro, if r.hovered() || *k == self.cursor { DESTAQUE } else { TEXTO });
                if r.on_hover_text(format!("Quadro {} · clique para ir até ele", quadro(*k))).clicked() {
                    ir = Some(*k);
                }
            }
            if ks.is_empty() {
                p.text(interno.center(), Align2::CENTER_CENTER, "sem animação", egui::FontId::proportional(10.5), ROTULO);
            }
        }
        if let Some(k) = ir {
            self.parar_play();
            self.cursor = Tick(k.0.clamp(0, self.duracao.0));
        }
    }
}

impl OzVideo {
    /// RESULTADO 9:16 (protótipo): o formato derivado como vai sair, no instante do cursor.
    /// Montado nas threads do servidor de quadros em ¼ do tamanho; a tela não espera.
    fn resultado_do_formato(&mut self, ui: &mut Ui, coluna: Rect, f: &formatos::InfoFormato) {
        let p = ui.painter_at(coluna);
        p.text(coluna.left_top() + vec2(0.0, 14.0), Align2::LEFT_TOP, format!("RESULTADO {}", f.rotulo()), tema::mono(10.5), ROTULO);
        let (fw, fh) = (f.tamanho.0 as f32, f.tamanho.1 as f32);
        let caixa_max = Rect::from_min_max(coluna.left_top() + vec2(0.0, 36.0), coluna.right_bottom() - vec2(0.0, 30.0));
        let k = (caixa_max.width() / fw).min(caixa_max.height() / fh);
        let caixa = Rect::from_min_size(caixa_max.min, vec2(fw * k, fh * k));
        p.rect_filled(caixa, 8.0, FUNDO_VISOR);
        let revisao = self.sessao.revision.wrapping_add(self.revisao_motion << 32);
        let quadro = self.sessao.project.sequence(f.seq).map(|q| q.settings.frame_rate.frame_at(self.cursor)).unwrap_or(0);
        let chave = (f.seq, quadro, revisao);
        if self.resultado.as_ref().is_none_or(|(c, _)| *c != chave) {
            match self.quadros.imagem(&self.sessao, f.seq, self.cursor, 0.25, revisao, false) {
                Some((fk, img)) => {
                    let imagem = quadros::para_tela(&img);
                    match &mut self.resultado {
                        Some((_, t)) => t.set(imagem, TextureOptions::LINEAR),
                        None => self.resultado = Some((chave, ui.ctx().load_texture("resultado-formato", imagem, TextureOptions::LINEAR))),
                    }
                    // o pronto mais perto fica à mostra até chegar o pedido
                    let exato = fk.frame >= 0;
                    if let Some((c, _)) = &mut self.resultado {
                        *c = if exato { chave } else { (f.seq, -1, revisao) };
                    }
                    if !exato {
                        ui.ctx().request_repaint_after(std::time::Duration::from_millis(16));
                    }
                }
                None => ui.ctx().request_repaint_after(std::time::Duration::from_millis(16)),
            }
        }
        if let Some((_, t)) = &self.resultado {
            p.add(egui::Shape::image(t.id(), caixa, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE));
        }
        p.rect_stroke(caixa, 8.0, Stroke::new(1.0, BORDA), StrokeKind::Outside);
        p.text(caixa.left_bottom() + vec2(0.0, 10.0), Align2::LEFT_TOP, format!("{}×{} · como sai na exportação", f.tamanho.0, f.tamanho.1), egui::FontId::proportional(11.5), TEXTO_FRACO);
    }
}

impl OzVideo {
    /// COR do clipe de vídeo: exposição, contraste, saturação, temperatura e um visual pronto.
    fn painel_cor(&mut self, ui: &mut Ui, c: &Clipe) {
        self.acoes_de_cor(ui, c);
        self.painel_cor_completo(ui, c);
    }
}

impl OzVideo {
    /// VOZ: "Melhorar voz" de um clique e os ajustes um por um (Essential Sound do FilmCraft).
    fn painel_voz(&mut self, ui: &mut Ui, c: &Clipe) {
        let atual = edicao::voz_do_clipe(&self.sessao, c.id);
        let mut nova = atual.unwrap_or(edicao::Voz::NADA);
        let mut comeco = false;
        ui.horizontal(|ui| {
            rotulo(ui, "VOZ");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let ligada = atual.is_some_and(|v| v != edicao::Voz::NADA);
                if ligada {
                    if ui.small_button("Desligar").clicked() {
                        nova = edicao::Voz::NADA;
                        comeco = true;
                    }
                } else if aba(ui, "Melhorar voz", false).on_hover_text("Tira ruído, ronco e chiado, nivela e realça a fala").clicked() {
                    nova = edicao::Voz::MELHORAR;
                    comeco = true;
                }
            });
        });
        ui.add_space(6.0);
        let largura = (ui.available_width() - 130.0).max(60.0);
        for (nome, v, dica) in [
            ("Ruído de fundo", &mut nova.ruido, "Ventilador, ar-condicionado, chiado constante"),
            ("Zumbido", &mut nova.zumbido, "Zumbido da rede elétrica (60 Hz)"),
            ("Ronco grave", &mut nova.ronco, "Vento, batida na mesa, trânsito"),
            ("Chiado do S", &mut nova.chiado, "O \"sss\" ardido"),
            ("Nivelar", &mut nova.nivelar, "Partes baixas e altas da fala mais parecidas"),
            ("Realçar", &mut nova.realcar, "Mais presença na voz"),
        ] {
            ui.horizontal(|ui| {
                let mut ligado = v.is_some();
                // o nome numa coluna de largura fixa: os controles ficam alinhados
                let x0 = ui.cursor().left();
                let caixa = ui.checkbox(&mut ligado, egui::RichText::new(nome).size(12.0));
                ui.add_space((x0 + 124.0 - ui.cursor().left()).max(0.0));
                if caixa.on_hover_text(dica).changed() {
                    *v = ligado.then_some(5.0);
                    comeco = true;
                }
                if let Some(a) = v {
                    ui.spacing_mut().slider_width = largura - 40.0;
                    let r = ui.add(egui::Slider::new(a, 0.0..=10.0).step_by(0.5));
                    comeco |= comeco_de_gesto(&r);
                }
            });
        }
        if Some(nova) != atual && !(atual.is_none() && nova == edicao::Voz::NADA) {
            let r = edicao::tratar_voz(&mut self.sessao, c.id, &nova, comeco);
            self.depois_de_editar(r);
        }
    }
}

// ---------------------------------------------------------------------------------------------
// IA: roteiro → vídeo
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ModoIa {
    /// Chave da API: o app pede direto ao Claude.
    Chave,
    /// Conta grátis: copiar o pedido para o claude.ai e colar a resposta.
    Site,
}

enum EstadoIa {
    Parada,
    Pedindo(std::sync::mpsc::Receiver<Result<ia::Script, String>>),
    Erro(String),
    Feito(ia::Resumo),
}

struct JanelaIa {
    roteiro: String,
    /// Modelo escolhido (ver `estilos_ia`).
    estilo: &'static str,
    modo: ModoIa,
    /// Chave sendo digitada (a salva fica em disco, nunca na tela).
    chave_nova: String,
    tem_chave: bool,
    resposta: String,
    copiado: bool,
    estado: EstadoIa,
}

impl OzVideo {
    fn abrir_ia(&mut self) {
        if self.ia.is_none() {
            let tem_chave = ia::chave_salva().is_some();
            // sem chave, o caminho do site (funciona com a conta grátis)
            let modo = if tem_chave { ModoIa::Chave } else { ModoIa::Site };
            self.ia = Some(JanelaIa { estilo: "padrao", roteiro: String::new(), modo, chave_nova: String::new(), tem_chave, resposta: String::new(), copiado: false, estado: EstadoIa::Parada });
        }
    }

    fn formato_atual(&self) -> (u32, u32) {
        self.sessao.active_sequence().map_or((1920, 1080), |q| (q.settings.width, q.settings.height))
    }

    /// Executa o script na timeline e mostra o resumo.
    fn montar_script(&mut self, script: &ia::Script) -> EstadoIa {
        let pasta = self.pasta_de_motions_novos();
        match ia::montar(&mut self.sessao, script, &pasta) {
            Ok(r) => {
                self.recarregar();
                self.ler_palavras_das_legendas();
                EstadoIa::Feito(r)
            }
            Err(e) => EstadoIa::Erro(format!("Não consegui montar: {e}")),
        }
    }

    fn janela_ia(&mut self, ctx: &egui::Context) {
        let Some(mut j) = self.ia.take() else { return };
        // chegou a resposta da API
        if let EstadoIa::Pedindo(rx) = &j.estado {
            match rx.try_recv() {
                Ok(Ok(script)) => j.estado = self.montar_script(&script),
                Ok(Err(e)) => j.estado = EstadoIa::Erro(e),
                Err(std::sync::mpsc::TryRecvError::Empty) => ctx.request_repaint_after(std::time::Duration::from_millis(200)),
                Err(_) => j.estado = EstadoIa::Erro("O pedido parou no meio.".into()),
            }
        }
        let mut fechar = false;
        let mut pedir_api = false;
        let mut montar_resposta = false;
        let pedindo = matches!(j.estado, EstadoIa::Pedindo(_));
        let quadro = egui::Frame::new().fill(SUPERFICIE).stroke(Stroke::new(1.0, BORDA)).corner_radius(10).inner_margin(egui::Margin::same(18));
        egui::Modal::new(egui::Id::new("ia")).frame(quadro).backdrop_color(Color32::from_black_alpha(170)).show(ctx, |ui| {
            ui.set_width(640.0);
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("Roteiro → vídeo").font(tema::forte(17.0)));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.add_enabled(!pedindo, egui::Button::new("Fechar")).clicked() {
                        fechar = true;
                    }
                });
            });
            ui.label(egui::RichText::new("Cole o roteiro. O Claude monta as cenas com as mídias do projeto, os textos, tarjas, legenda e música. Tudo fica editável, e um Ctrl+Z desfaz a montagem.").small().color(TEXTO_FRACO));
            ui.add_space(10.0);
            rotulo(ui, "MODELO");
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
                for e in crate::estilos_ia::ESTILOS.iter() {
                    if aba(ui, e.nome, j.estilo == e.id).on_hover_text(e.dica).clicked() && !pedindo {
                        // campo vazio ou com o exemplo de outro modelo: põe o exemplo deste
                        let era_exemplo = j.roteiro.trim().is_empty() || crate::estilos_ia::ESTILOS.iter().any(|x| !x.exemplo.is_empty() && x.exemplo == j.roteiro);
                        j.estilo = e.id;
                        if era_exemplo {
                            j.roteiro = e.exemplo.to_string();
                        }
                    }
                }
            });
            ui.label(egui::RichText::new(crate::estilos_ia::estilo(j.estilo).dica).small().color(TEXTO_FRACO));
            ui.add_space(10.0);
            rotulo(ui, "ROTEIRO");
            ui.add_space(4.0);
            egui::ScrollArea::vertical().id_salt("roteiro-ia").max_height(170.0).show(ui, |ui| {
                ui.add_enabled(!pedindo, egui::TextEdit::multiline(&mut j.roteiro).desired_rows(7).desired_width(f32::INFINITY).hint_text("Ex.: Abertura com o título \"5 dicas de edição\". Eu falo da dica 1 com o vídeo Tela_1…"));
            });
            ui.add_space(10.0);
            let mut modo = j.modo;
            ui.add_enabled_ui(!pedindo, |ui| segmentado(ui, &mut modo, &[(ModoIa::Chave, "Com chave da API"), (ModoIa::Site, "Pelo site do Claude (grátis)")]));
            j.modo = modo;
            ui.add_space(10.0);
            let roteiro_ok = !j.roteiro.trim().is_empty();
            match j.modo {
                ModoIa::Chave => {
                    if j.tem_chave {
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("Chave salva neste computador.").size(12.0).color(TEXTO_FRACO));
                            if ui.add_enabled(!pedindo, egui::Button::new("Trocar")).clicked() {
                                ia::apagar_chave();
                                j.tem_chave = ia::chave_salva().is_some();
                            }
                        });
                    } else {
                        ui.label(egui::RichText::new("Chave da API do Claude (console.anthropic.com). Fica salva só neste computador; cada montagem custa alguns centavos na sua conta.").size(12.0).color(TEXTO_FRACO));
                        ui.horizontal(|ui| {
                            ui.add(egui::TextEdit::singleline(&mut j.chave_nova).password(true).desired_width(420.0).hint_text("sk-ant-…"));
                            if ui.add_enabled(!j.chave_nova.trim().is_empty(), egui::Button::new("Salvar")).clicked() {
                                match ia::salvar_chave(&j.chave_nova) {
                                    Ok(()) => {
                                        j.chave_nova.clear();
                                        j.tem_chave = true;
                                    }
                                    Err(e) => j.estado = EstadoIa::Erro(format!("Não consegui salvar a chave: {e}")),
                                }
                            }
                        });
                    }
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        if ui.add_enabled(roteiro_ok && j.tem_chave && !pedindo, egui::Button::new(egui::RichText::new("Montar com o Claude").strong())).clicked() {
                            pedir_api = true;
                        }
                        if pedindo {
                            ui.spinner();
                            ui.label(egui::RichText::new("O Claude está montando o roteiro… (pode levar um minuto)").size(12.0).color(TEXTO_FRACO));
                        }
                    });
                }
                ModoIa::Site => {
                    ui.label(egui::RichText::new("1. Copie o pedido (já vai com o roteiro e a lista das suas mídias) e cole numa conversa nova do claude.ai.").size(12.0).color(TEXTO_FRACO));
                    ui.horizontal(|ui| {
                        if ui.add_enabled(roteiro_ok, egui::Button::new("Copiar pedido")).clicked() {
                            let lista = ia::midias(&self.sessao);
                            ui.ctx().copy_text(ia::pedido_para_o_site(&crate::estilos_ia::com_estilo(j.estilo, &j.roteiro), &lista, self.formato_atual()));
                            j.copiado = true;
                        }
                        if ui.button("Abrir claude.ai").clicked() {
                            let _ = std::process::Command::new("cmd").args(["/C", "start", "", "https://claude.ai/new"]).spawn();
                        }
                        if j.copiado {
                            ui.label(egui::RichText::new("Copiado").size(12.0).color(COR_MUSICA));
                        }
                    });
                    ui.add_space(8.0);
                    ui.label(egui::RichText::new("2. Copie a resposta inteira do Claude e cole aqui.").size(12.0).color(TEXTO_FRACO));
                    egui::ScrollArea::vertical().id_salt("resposta-ia").max_height(110.0).show(ui, |ui| {
                        ui.add(egui::TextEdit::multiline(&mut j.resposta).desired_rows(4).desired_width(f32::INFINITY).font(tema::mono(11.0)).hint_text("{ \"cenas\": [ … ] }"));
                    });
                    ui.add_space(6.0);
                    if ui.add_enabled(!j.resposta.trim().is_empty(), egui::Button::new(egui::RichText::new("Montar").strong())).clicked() {
                        montar_resposta = true;
                    }
                }
            }
            ui.add_space(10.0);
            match &j.estado {
                EstadoIa::Erro(e) => {
                    ui.label(egui::RichText::new(e).color(Color32::from_rgb(0xE5, 0x8A, 0x6A)));
                }
                EstadoIa::Feito(r) => {
                    let mut t = format!("Montado: {} cenas ({:.0} s), {} textos", r.cenas, r.duracao, r.textos);
                    if r.legendas {
                        t.push_str(", legenda");
                    }
                    if r.musica {
                        t.push_str(", música");
                    }
                    t.push('.');
                    ui.label(egui::RichText::new(t).color(COR_MUSICA));
                    if !r.faltaram.is_empty() {
                        ui.label(egui::RichText::new(format!("Não achei no projeto: {} (essas cenas viraram cartões de texto).", r.faltaram.join(", "))).size(12.0).color(TEXTO_FRACO));
                    }
                }
                _ => {}
            }
        });
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) && !pedindo {
            fechar = true;
        }
        if fechar {
            return;
        }
        if pedir_api && let Some(chave) = ia::chave_salva() {
            let (roteiro, lista, formato) = (crate::estilos_ia::com_estilo(j.estilo, &j.roteiro), ia::midias(&self.sessao), self.formato_atual());
            let (tx, rx) = std::sync::mpsc::channel();
            std::thread::spawn(move || {
                let _ = tx.send(ia::pedir_ao_claude(&chave, &roteiro, &lista, formato));
            });
            j.estado = EstadoIa::Pedindo(rx);
        }
        if montar_resposta {
            j.estado = match ia::ler_script(&j.resposta) {
                Ok(script) => self.montar_script(&script),
                Err(e) => EstadoIa::Erro(e),
            };
        }
        self.ia = Some(j);
    }
}

// ---------------------------------------------------------------------------------------------
// Seguir rosto (crop 9:16)
// ---------------------------------------------------------------------------------------------

enum SeguirRosto {
    /// Baixando o detector (1,2 MB) na primeira vez.
    Baixando(filmcraft_project::ItemId, std::sync::mpsc::Receiver<Result<(), String>>),
    Analisando(filmcraft_project::ItemId, Box<rosto::Seguidor>),
}

impl OzVideo {
    fn botao_seguir_rosto(&mut self, ui: &mut Ui) {
        match &self.seguir {
            Some(SeguirRosto::Baixando(..)) => {
                ui.spinner();
                ui.label(egui::RichText::new("Baixando o detector de rosto…").size(12.0).color(TEXTO_FRACO));
            }
            Some(SeguirRosto::Analisando(_, a)) => {
                let pct = (a.fracao() * 100.0).round();
                if ui.small_button("Cancelar").clicked() {
                    self.seguir = None;
                }
                ui.label(egui::RichText::new(format!("Seguindo o rosto… {pct:.0}%")).size(12.0).color(TEXTO_FRACO));
            }
            None => {
                let dica = if rosto::modelo_baixado() {
                    "A janela do formato acompanha o rosto de quem aparece (analisa o vídeo inteiro; Ctrl+Z desfaz)".to_string()
                } else {
                    format!("A janela do formato acompanha o rosto de quem aparece. Na primeira vez baixa o detector de rosto ({} MB).", rosto::MB_MODELO)
                };
                if aba(ui, "Seguir rosto", false).on_hover_text(dica).clicked() {
                    self.comecar_seguir_rosto();
                }
            }
        }
    }

    fn comecar_seguir_rosto(&mut self) {
        let Some(f) = self.formatos_derivados().into_iter().next() else { return };
        if !rosto::modelo_baixado() {
            let (tx, rx) = std::sync::mpsc::channel();
            std::thread::spawn(move || {
                let _ = tx.send(rosto::baixar_modelo());
            });
            self.seguir = Some(SeguirRosto::Baixando(f.seq, rx));
            return;
        }
        match rosto::Seguidor::novo(&self.sessao, Tick::ZERO, self.duracao, 0.5) {
            Ok(a) => self.seguir = Some(SeguirRosto::Analisando(f.seq, Box::new(a))),
            Err(e) => self.aviso = Some(e),
        }
    }

    /// Anda a análise alguns quadros por vez (a tela não trava) e aplica no fim.
    fn andar_seguir_rosto(&mut self, ctx: &egui::Context) {
        let Some(estado) = self.seguir.take() else { return };
        match estado {
            SeguirRosto::Baixando(f, rx) => match rx.try_recv() {
                Ok(Ok(())) => self.comecar_seguir_rosto(),
                Ok(Err(e)) => self.aviso = Some(e),
                Err(std::sync::mpsc::TryRecvError::Empty) => {
                    self.seguir = Some(SeguirRosto::Baixando(f, rx));
                    ctx.request_repaint_after(std::time::Duration::from_millis(100));
                }
                Err(_) => self.aviso = Some("O download do detector parou no meio.".into()),
            },
            SeguirRosto::Analisando(f, mut a) => {
                // trocou de sequência no meio: para (a análise olha a principal)
                if formatos::principal_de(&self.sessao, self.sessao.state.active_sequence.unwrap_or(f)).is_some() {
                    self.aviso = Some("Seguir rosto parou: volte para a principal para analisar.".into());
                    return;
                }
                let inicio = std::time::Instant::now();
                // ~25 ms por quadro da tela: o resto fica para o próximo
                while !a.terminou() && inicio.elapsed() < std::time::Duration::from_millis(25) {
                    a.andar(&self.sessao, 1);
                }
                if !a.terminou() {
                    self.seguir = Some(SeguirRosto::Analisando(f, a));
                    ctx.request_repaint();
                    return;
                }
                if a.com_rosto() == 0 {
                    self.aviso = Some("Não achei rosto no vídeo (o detector procura rostos de frente).".into());
                    return;
                }
                let r = formatos::seguir_caminho(&mut self.sessao, f, &a.resultado());
                match r {
                    Ok(n) => {
                        self.recarregar();
                        self.aviso = Some(format!("A janela agora segue o rosto ({n} pontos). Ctrl+Z desfaz; arrastar a janela ajusta um ponto."));
                    }
                    Err(e) => self.aviso = Some(format!("Não consegui animar a janela: {e}")),
                }
            }
        }
    }
}

impl OzVideo {
    /// Depois de cada mudança no projeto, as cópias dos formatos acompanham a principal (sem
    /// passo novo no desfazer: o passo da edição já guarda o projeto sincronizado).
    fn sincronizar_formatos(&mut self) {
        if self.sessao.revision == self.rev_formatos {
            return;
        }
        if formatos::sincronizar(&mut self.sessao) {
            // com um formato aberto, a timeline mostra as cópias: relê
            if self.sessao.state.active_sequence.is_some_and(|a| formatos::principal_de(&self.sessao, a).is_some()) {
                self.recarregar();
            }
        }
        self.rev_formatos = self.sessao.revision;
    }
}
