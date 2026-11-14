//! Prévias animadas ao passar o mouse: no catálogo de efeitos (o efeito aplicado num "oz" grande)
//! e nos cartões de preset (o preset tocando em loop, voltando à miniatura parada ao sair).
//!
//! Os quadros são feitos numa thread só (fora da tela), em baixa resolução e poucos quadros, e
//! ficam guardados por efeito/preset. Enquanto não ficam prontos, a dica mostra "gerando…".

use std::collections::{HashMap, VecDeque};
use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex, OnceLock};

use egui::{Align2, Color32, ColorImage, Pos2, Rect, TextureHandle, TextureOptions, Ui, vec2};
use filmcraft_frame::{PixelData, VideoFrame};
use oz_ponte::efeitos::Info;

use crate::tema::{self, *};

/// Tamanho da prévia da dica de efeito.
pub const LARGURA_EFEITO: u32 = 220;
pub const ALTURA_EFEITO: u32 = 124;
/// Quadros por loop e velocidade.
pub const QUADROS: usize = 12;
pub const FPS: f64 = 12.0;
/// Quadros do loop de um preset (espalhados pela duração dele).
pub const QUADROS_PRESET: usize = 16;
/// Limite de animações guardadas (cada uma tem ~1–2 MB).
const MAXIMO_GUARDADAS: usize = 48;

/// Uma animação pronta: os quadros e o pedaço do quadro a mostrar (0..1).
pub struct Animacao {
    pub quadros: Vec<ColorImage>,
    pub uv: Rect,
}

#[derive(Clone)]
enum Pedido {
    Efeito(&'static str),
    Preset(PathBuf),
    Legenda(oz_ponte::legendas::Estilo),
}

enum Estado {
    Gerando,
    Pronto(Arc<Animacao>),
    Falhou,
}

#[derive(Default)]
struct Fila {
    pedidos: VecDeque<(String, Pedido)>,
    estados: HashMap<String, Estado>,
    tela: Option<egui::Context>,
}

fn fila() -> &'static (Mutex<Fila>, Condvar) {
    static F: OnceLock<(Mutex<Fila>, Condvar)> = OnceLock::new();
    static THREAD: std::sync::Once = std::sync::Once::new();
    let f = F.get_or_init(|| (Mutex::new(Fila::default()), Condvar::new()));
    THREAD.call_once(|| {
        let _ = std::thread::Builder::new().name("oz-previa-hover".into()).spawn(move || trabalhar(f));
    });
    f
}

/// A thread que gera: pega o pedido mais recente (o que está sob o mouse agora).
fn trabalhar(fila: &'static (Mutex<Fila>, Condvar)) {
    let (m, cv) = fila;
    loop {
        let (chave, pedido) = {
            let mut f = m.lock().unwrap_or_else(|e| e.into_inner());
            loop {
                if let Some(p) = f.pedidos.pop_back() {
                    break p;
                }
                f = cv.wait(f).unwrap_or_else(|e| e.into_inner());
            }
        };
        let feito = gerar(&pedido);
        let mut f = m.lock().unwrap_or_else(|e| e.into_inner());
        if f.estados.len() > MAXIMO_GUARDADAS {
            f.estados.retain(|_, e| matches!(e, Estado::Gerando));
        }
        f.estados.insert(chave, feito.map_or(Estado::Falhou, |a| Estado::Pronto(Arc::new(a))));
        if let Some(c) = &f.tela {
            c.request_repaint();
        }
    }
}

fn gerar(p: &Pedido) -> Option<Animacao> {
    let inteiro = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    match p {
        Pedido::Efeito(id) => quadros_efeito(id).map(|quadros| Animacao { quadros, uv: inteiro }),
        Pedido::Preset(arq) => {
            let bytes = std::fs::read(arq).ok()?;
            let f = oz_ponte::FonteMotion::from_bytes("preset", &bytes).ok()?;
            let qs = oz_ponte::amostra::quadros_motion(&f, QUADROS_PRESET, 0.2);
            // mesmo enquadramento da miniatura parada (quadro de 45%)
            let uv = qs.get(QUADROS_PRESET * 45 / 100).map(super::enquadrar_conteudo).unwrap_or(inteiro);
            Some(Animacao { quadros: qs.iter().map(crate::visor::do_motion_sobre_xadrez).collect(), uv })
        }
        Pedido::Legenda(e) => quadros_legenda(e).map(|quadros| Animacao { quadros, uv: inteiro }),
    }
}

/// Efeitos sem prévia útil (áudio, controles, utilitários técnicos): a dica fica só no texto.
pub fn tem_previa(inf: &Info) -> bool {
    !matches!(inf.categoria, "Áudio" | "Controles de expressão" | "Utilitário" | "Vídeo imersivo" | "Canal 3D")
}

/// Fundo da amostra: degradê da OZ (grafite → âmbar escuro), em linear.
fn fundo(x: usize, y: usize, w: usize, h: usize) -> [f32; 3] {
    let t = (x as f32 / w.max(1) as f32 * 0.7 + y as f32 / h.max(1) as f32 * 0.3).clamp(0.0, 1.0);
    let a = [0.010, 0.010, 0.013];
    let b = [0.32, 0.12, 0.012];
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

/// Um quadro do motion (linear pré-multiplicado) sobre o degradê, já em sRGB para a tela.
pub fn sobre_degrade(f: &VideoFrame) -> ColorImage {
    let (w, h) = (f.width as usize, f.height as usize);
    let PixelData::RgbaF32(px) = &f.data else { return ColorImage::filled([w.max(1), h.max(1)], Color32::BLACK) };
    let mut out = Vec::with_capacity(w * h * 4);
    for y in 0..h {
        for x in 0..w {
            let i = (y * w + x) * 4;
            let a = px[i + 3].clamp(0.0, 1.0);
            let bg = fundo(x, y, w, h);
            for c in 0..3 {
                let v = (px[i + c] + bg[c] * (1.0 - a)).clamp(0.0, 1.0);
                out.push((filmcraft_color::linear_to_srgb(v) * 255.0).round() as u8);
            }
            out.push(255);
        }
    }
    ColorImage::from_rgba_unmultiplied([w, h], &out)
}

/// Os quadros da prévia de um efeito (para a dica e os testes).
pub fn quadros_efeito(id: &str) -> Option<Vec<ColorImage>> {
    let qs = oz_ponte::amostra::quadros_efeito(id, QUADROS, LARGURA_EFEITO, ALTURA_EFEITO)?;
    Some(qs.iter().map(sobre_degrade).collect())
}

/// Os quadros de um preset de legenda: "fala galera, bora pro vídeo" com o estilo.
pub fn quadros_legenda(e: &oz_ponte::legendas::Estilo) -> Option<Vec<ColorImage>> {
    let seg = |s: f64| filmcraft_time::Tick((s * effectcraft_time::TICKS_PER_SECOND as f64) as i64);
    let palavras: Vec<oz_ponte::legendas::Palavra> = ["fala", "galera", "bora", "pro", "vídeo"]
        .iter()
        .enumerate()
        .map(|(k, t)| oz_ponte::legendas::Palavra { texto: t.to_string(), inicio: seg(k as f64 * 0.4), fim: seg(k as f64 * 0.4 + 0.38) })
        .collect();
    let (p, comp, _) = oz_ponte::legendas::motion_legendas(320, 180, (12, 1), &palavras, e)?;
    let f = oz_ponte::FonteMotion::new("legenda", Arc::new(p), comp).ok()?;
    Some(oz_ponte::amostra::quadros_motion(&f, QUADROS_PRESET, 1.0).iter().map(sobre_degrade).collect())
}

/// Texturas já enviadas para a placa de vídeo, por chave (guardadas no contexto da tela).
type Texturas = Arc<Mutex<HashMap<String, Arc<Vec<TextureHandle>>>>>;

/// O que mostrar agora para a chave: os quadros (pede a geração se ainda não pediu).
enum Mostrar {
    Gerando,
    Nada,
    Quadros(Arc<Vec<TextureHandle>>, Rect),
}

fn pedir(ctx: &egui::Context, chave: String, pedido: Pedido) -> Mostrar {
    let texs: Texturas = ctx.data_mut(|d| d.get_temp_mut_or_default::<Texturas>(egui::Id::new("oz-previa-hover")).clone());
    let (m, cv) = fila();
    let mut f = m.lock().unwrap_or_else(|e| e.into_inner());
    f.tela = Some(ctx.clone());
    match f.estados.get(&chave) {
        Some(Estado::Pronto(a)) => {
            let a = a.clone();
            drop(f);
            let mut t = texs.lock().unwrap_or_else(|e| e.into_inner());
            if t.len() > MAXIMO_GUARDADAS {
                t.clear();
            }
            let v = t
                .entry(chave.clone())
                .or_insert_with(|| Arc::new(a.quadros.iter().enumerate().map(|(k, q)| ctx.load_texture(format!("hover-{chave}-{k}"), q.clone(), TextureOptions::LINEAR)).collect()))
                .clone();
            Mostrar::Quadros(v, a.uv)
        }
        Some(Estado::Falhou) => Mostrar::Nada,
        Some(Estado::Gerando) => {
            // ainda na fila: sobe para a frente (o mouse está aqui agora)
            if let Some(k) = f.pedidos.iter().position(|(c, _)| *c == chave) {
                let p = f.pedidos.remove(k).expect("posição válida");
                f.pedidos.push_back(p);
            }
            Mostrar::Gerando
        }
        None => {
            f.estados.insert(chave.clone(), Estado::Gerando);
            f.pedidos.push_back((chave, pedido));
            // só os 4 mais recentes: passar o mouse por uma lista não enfileira tudo
            while f.pedidos.len() > 4 {
                if let Some((c, _)) = f.pedidos.pop_front() {
                    f.estados.remove(&c);
                }
            }
            cv.notify_one();
            Mostrar::Gerando
        }
    }
}

fn quadro_agora(ctx: &egui::Context, n: usize) -> usize {
    ctx.request_repaint_after(std::time::Duration::from_secs_f64(1.0 / FPS));
    ((ctx.input(|i| i.time) * FPS) as usize) % n.max(1)
}

/// A prévia animada no topo da dica de um efeito (nada para efeitos sem prévia útil).
pub fn previa_efeito(ui: &mut Ui, inf: &Info) {
    if !tem_previa(inf) {
        return;
    }
    let tam = vec2(LARGURA_EFEITO as f32, ALTURA_EFEITO as f32);
    let (r, _) = ui.allocate_exact_size(tam, egui::Sense::hover());
    match pedir(ui.ctx(), format!("fx:{}", inf.id), Pedido::Efeito(inf.id)) {
        Mostrar::Quadros(q, uv) if !q.is_empty() => {
            let k = quadro_agora(ui.ctx(), q.len());
            ui.painter().image(q[k].id(), r, uv, Color32::WHITE);
        }
        Mostrar::Nada => {
            ui.painter().rect_filled(r, 6.0, SUPERFICIE);
            ui.painter().text(r.center(), Align2::CENTER_CENTER, "sem prévia", tema::mono(10.0), ROTULO);
        }
        _ => {
            ui.painter().rect_filled(r, 6.0, SUPERFICIE);
            ui.painter().text(r.center(), Align2::CENTER_CENTER, "gerando…", tema::mono(10.0), ROTULO);
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(80));
        }
    }
    ui.add_space(6.0);
}

/// Desenha a miniatura de um cartão de preset: parada normalmente; com o mouse em cima, toca o
/// preset em loop (enquanto gera, fica a parada). Devolve se desenhou a animação.
pub fn miniatura_preset(ui: &Ui, img: Rect, arquivo: &std::path::Path, parada: Option<&(TextureHandle, Rect)>, em_cima: bool) {
    if em_cima
        && let Mostrar::Quadros(q, uv) = pedir(ui.ctx(), format!("preset:{}", arquivo.display()), Pedido::Preset(arquivo.to_path_buf()))
        && !q.is_empty()
    {
        let k = quadro_agora(ui.ctx(), q.len());
        ui.painter().image(q[k].id(), img, uv, Color32::WHITE);
        return;
    }
    match parada {
        Some((t, uv)) => {
            ui.painter().image(t.id(), img, *uv, Color32::WHITE);
        }
        None => {
            ui.painter().rect_filled(img, 6.0, SUPERFICIE);
        }
    }
    if em_cima {
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(80));
    }
}

/// Tamanho da prévia grande de legenda (na dica ao lado do cartão): o quadro inteiro, para a
/// animação nunca sair cortada (o "Pop" cresce além da faixa do cartão).
pub const LARGURA_LEGENDA: f32 = 288.0;
pub const ALTURA_LEGENDA: f32 = 162.0;

/// A legenda tocando em loop numa dica flutuante, com o quadro inteiro (16:9) e o nome.
pub fn previa_legenda_grande(ui: &mut Ui, p: &oz_ponte::legendas::Preset) {
    let (r, _) = ui.allocate_exact_size(vec2(LARGURA_LEGENDA, ALTURA_LEGENDA), egui::Sense::hover());
    match pedir(ui.ctx(), format!("legenda:{}", p.id), Pedido::Legenda(p.estilo.clone())) {
        Mostrar::Quadros(q, uv) if !q.is_empty() => {
            let k = quadro_agora(ui.ctx(), q.len());
            ui.painter().image(q[k].id(), r, uv, Color32::WHITE);
        }
        Mostrar::Nada => {
            ui.painter().rect_filled(r, 6.0, SUPERFICIE);
            ui.painter().text(r.center(), Align2::CENTER_CENTER, "sem prévia", tema::mono(10.0), ROTULO);
        }
        _ => {
            ui.painter().rect_filled(r, 6.0, SUPERFICIE);
            ui.painter().text(r.center(), Align2::CENTER_CENTER, "gerando…", tema::mono(10.0), ROTULO);
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(80));
        }
    }
    ui.add_space(6.0);
    ui.label(egui::RichText::new(p.nome).font(tema::mono(10.5)).color(TEXTO));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id_de(nome: &str) -> &'static str {
        oz_ponte::efeitos::catalogo().into_iter().find(|i| i.nome_after == nome).map(|i| i.id).expect("efeito existe")
    }

    #[test]
    fn previa_de_efeito_visivel_gera_quadros_diferentes() {
        for nome in ["Gaussian Blur", "Glow"] {
            let q = quadros_efeito(id_de(nome)).expect("gera");
            assert_eq!(q.len(), QUADROS, "{nome}");
            assert_eq!(q[0].size, [LARGURA_EFEITO as usize, ALTURA_EFEITO as usize]);
            let diferentes = q.iter().skip(1).filter(|o| o.pixels != q[0].pixels).count();
            assert!(diferentes > 0, "{nome}: a animação muda ao longo do loop");
        }
    }

    #[test]
    fn efeitos_de_audio_nao_tem_previa() {
        let cat = oz_ponte::efeitos::catalogo();
        assert!(cat.iter().filter(|i| i.categoria == "Áudio").all(|i| !tem_previa(i)));
        assert!(cat.iter().any(|i| i.nome_after == "Gaussian Blur" && tem_previa(i)));
    }

    #[test]
    fn previa_de_preset_de_legenda_anima() {
        let p = oz_ponte::legendas::presets().into_iter().next().expect("há presets");
        let q = quadros_legenda(&p.estilo).expect("gera");
        assert_eq!(q.len(), QUADROS_PRESET);
        assert!(q.iter().any(|o| o.pixels != q[0].pixels), "as palavras trocam ao longo do loop");
    }

    #[test]
    fn previa_de_preset_de_pack_anima() {
        // um motion de texto salvo como arquivo, como um preset do pack
        let (p, comp) = oz_ponte::criar::motion_texto(320, 180, (12, 1), 2.0, "oz");
        let arq = std::env::temp_dir().join(format!("oz-hover-preset-{}.ozmotion", std::process::id()));
        std::fs::write(&arq, oz_ponte::escrever_arquivo(&p, comp)).unwrap();
        let a = gerar(&Pedido::Preset(arq.clone())).expect("gera");
        let _ = std::fs::remove_file(arq);
        assert_eq!(a.quadros.len(), QUADROS_PRESET);
        assert!(a.quadros.iter().any(|o| o.pixels != a.quadros[0].pixels), "o texto entra e sai");
    }
}
