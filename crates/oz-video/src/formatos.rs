//! Formato duplo: um projeto, vários formatos.
//!
//! A sequência principal (por exemplo 16:9) é o conteúdo. Cada formato extra (9:16, 1:1) é uma
//! sequência que contém a principal inteira como um clipe aninhado ("nest"), com a escala que
//! preenche a altura. Editar a principal muda todos os formatos (conteúdo compartilhado); a
//! posição desse clipe aninhado é a "janela" do formato e pode ser animada para seguir a ação.

use filmcraft_engine::Session;
use filmcraft_project::{ClipId, ItemId, ItemKind};
use filmcraft_time::Tick;
use oz_ponte::propriedades::{Prop, Valor};
use serde_json::json;

use crate::projeto::Formato;
use crate::propriedades_clipe;

#[derive(Clone, Debug, PartialEq)]
pub struct InfoFormato {
    pub seq: ItemId,
    pub nome: String,
    pub tamanho: (u32, u32),
}

impl InfoFormato {
    /// "16:9", "9:16", "1:1" ou "L×A".
    pub fn rotulo(&self) -> String {
        match self.tamanho {
            (w, h) if w * 9 == h * 16 => "16:9".into(),
            (w, h) if w * 16 == h * 9 => "9:16".into(),
            (w, h) if w == h => "1:1".into(),
            (w, h) if w * 5 == h * 4 => "4:5".into(),
            (w, h) => format!("{w}×{h}"),
        }
    }
}

fn exec(s: &mut Session, cmd: &str, p: serde_json::Value) -> Result<serde_json::Value, String> {
    s.execute(cmd, p).map_err(|e| e.to_string())
}

/// As sequências do projeto (cada uma é um formato), na ordem de criação.
pub fn formatos(s: &Session) -> Vec<InfoFormato> {
    let mut v: Vec<InfoFormato> = s
        .project
        .items
        .values()
        .filter_map(|i| match &i.kind {
            ItemKind::Sequence(q) => Some(InfoFormato { seq: i.id, nome: i.name.clone(), tamanho: (q.settings.width, q.settings.height) }),
            _ => None,
        })
        .collect();
    v.sort_by_key(|f| f.seq.0);
    v
}

/// O clipe aninhado (a principal dentro do formato) e a sequência principal.
pub fn clipe_aninhado(s: &Session, formato: ItemId) -> Option<(ClipId, ItemId)> {
    let q = s.project.sequence(formato)?;
    q.video_tracks.iter().flat_map(|t| &t.items).find(|c| matches!(s.project.item(c.item).map(|i| &i.kind), Some(ItemKind::Sequence(_)))).map(|c| (c.id, c.item))
}

/// Cria um formato a partir da sequência principal e volta para a principal.
pub fn criar(s: &mut Session, principal: ItemId, formato: Formato) -> Result<ItemId, String> {
    let q = s.project.sequence(principal).ok_or("sem sequência principal")?;
    let (pw, ph) = (f64::from(q.settings.width), f64::from(q.settings.height));
    let fps = q.settings.frame_rate.num as f64 / q.settings.frame_rate.den.max(1) as f64;
    let nome_principal = s.project.item(principal).map(|i| i.name.clone()).unwrap_or_default();
    let (w, h) = formato.tamanho();
    let rotulo = InfoFormato { seq: principal, nome: String::new(), tamanho: (w, h) }.rotulo();
    let r = exec(s, "file.newSequence", json!({"name": format!("{nome_principal} {rotulo}"), "width": w, "height": h, "fps": fps, "video": 1, "audio": 1}))?;
    let nova = r["item"].as_u64().or_else(|| r["sequence"].as_u64()).map(ItemId).or(s.state.active_sequence).ok_or("a sequência nova não abriu")?;
    exec(s, "sequence.nestSequences", json!({"on": true}))?;
    exec(s, "timeline.place", json!({"item": principal.0, "track": "V1", "audioTrack": "A1", "time": 0, "insert": false}))?;
    // preenche o quadro novo (o lado que sobrar fica de fora: é a janela)
    let escala = (f64::from(w) / pw).max(f64::from(h) / ph) * 100.0;
    if let Some((clip, _)) = clipe_aninhado(s, nova) {
        propriedades_clipe::escrever(s, clip, Prop::Escala, Tick::ZERO, Valor::Um((escala * 100.0).round() / 100.0), true)?;
    }
    exec(s, "sequence.open", json!({"item": principal.0}))?;
    Ok(nova)
}

/// Executa `f` com o formato aberto (os comandos de clipe agem na sequência aberta) e volta.
fn no_formato<T>(s: &mut Session, formato: ItemId, f: impl FnOnce(&mut Session) -> Result<T, String>) -> Result<T, String> {
    let antes = s.state.active_sequence;
    exec(s, "sequence.open", json!({"item": formato.0}))?;
    let r = f(s);
    if let Some(a) = antes {
        exec(s, "sequence.open", json!({"item": a.0}))?;
    }
    r
}

/// A janela do formato dentro do quadro da principal, em pixels da principal:
/// `[x0, y0, x1, y1]` no instante `t` (tempo da principal = tempo do formato). Lê direto dos dados
/// do clipe aninhado, sem abrir o formato (é chamada a cada quadro).
pub fn janela(s: &Session, formato: ItemId, t: Tick) -> Option<[f64; 4]> {
    let (clip, principal) = clipe_aninhado(s, formato)?;
    let (pw, ph) = s.project.sequence(principal).map(|q| (f64::from(q.settings.width), f64::from(q.settings.height)))?;
    let q = s.project.sequence(formato)?;
    let (fw, fh) = (f64::from(q.settings.width), f64::from(q.settings.height));
    let (_, item) = q.find_item(clip)?;
    let mt = item.source_time_at(t);
    let m = item.effect("motion")?;
    let pos = m.vec2_at("position", mt);
    let (px, py) = if pos.x.is_nan() { (fw / 2.0, fh / 2.0) } else { (pos.x, pos.y) };
    let k = (m.f64_at("scale", mt) / 100.0).max(0.01);
    // ponto do formato v = k * (p - âncora) + pos  →  p = âncora + (v - pos) / k
    let (ax, ay) = (pw / 2.0, ph / 2.0);
    Some([ax + (0.0 - px) / k, ay + (0.0 - py) / k, ax + (fw - px) / k, ay + (fh - py) / k])
}

/// Move a janela do formato em `dx`, `dy` pixels da principal (no instante `t`; vira keyframe se a
/// posição estiver animada). `comeco` = primeiro passo de um arraste.
pub fn mover_janela(s: &mut Session, formato: ItemId, t: Tick, dx: f64, dy: f64, comeco: bool) -> Result<(), String> {
    let (clip, _) = clipe_aninhado(s, formato).ok_or("o formato não tem o vídeo principal")?;
    no_formato(s, formato, |s| {
        let Some(Valor::Um(e)) = propriedades_clipe::ler(s, clip, Prop::Escala, t).map(|e| e.valor) else { return Err("sem escala".into()) };
        let Some(Valor::XY(px, py)) = propriedades_clipe::ler(s, clip, Prop::Posicao, t).map(|e| e.valor) else { return Err("sem posição".into()) };
        let k = e / 100.0;
        // a janela anda para um lado = o vídeo anda para o outro
        propriedades_clipe::escrever(s, clip, Prop::Posicao, t, Valor::XY((px - dx * k).round(), (py - dy * k).round()), comeco)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::regua::tick;

    fn demo() -> (Session, ItemId) {
        let mut s = oz_motor::nova_sessao();
        s.execute("file.openDemoProject", json!({})).unwrap();
        let p = s.state.active_sequence.unwrap();
        (s, p)
    }

    #[test]
    fn criar_9_16_aninha_a_principal_e_volta_para_ela() {
        let (mut s, principal) = demo();
        let v = criar(&mut s, principal, Formato::Vertical).unwrap();
        assert_eq!(s.state.active_sequence, Some(principal), "volta para a principal");
        let f = formatos(&s);
        assert!(f.iter().any(|f| f.seq == v && f.rotulo() == "9:16"), "{f:?}");
        assert!(clipe_aninhado(&s, v).is_some_and(|(_, p)| p == principal));
    }

    #[test]
    fn janela_9_16_comeca_no_centro_e_anda_com_o_arraste() {
        let (mut s, principal) = demo();
        let v = criar(&mut s, principal, Formato::Vertical).unwrap();
        let t = tick(2.0);
        let [x0, y0, x1, y1] = janela(&s, v, t).unwrap();
        assert!((x1 - x0 - 607.5).abs() < 2.0, "largura 9:16 dentro de 1920×1080: {}", x1 - x0);
        assert!((y1 - y0 - 1080.0).abs() < 2.0 && y0.abs() < 2.0, "altura inteira");
        assert!(((x0 + x1) / 2.0 - 960.0).abs() < 2.0, "centralizada");
        mover_janela(&mut s, v, t, 300.0, 0.0, true).unwrap();
        let [a0, _, _, _] = janela(&s, v, t).unwrap();
        assert!((a0 - x0 - 300.0).abs() < 2.0, "andou 300 px: {x0} -> {a0}");
        assert_eq!(s.state.active_sequence, Some(principal));
    }

    #[test]
    fn editar_a_principal_aparece_no_formato() {
        let (mut s, principal) = demo();
        let v = criar(&mut s, principal, Formato::Vertical).unwrap();
        let t = tick(1.0);
        let quadro = |s: &mut Session| {
            no_formato(s, v, |s| Ok(s.try_render_program_with_offline_at(0.1, t).unwrap().0.px)).unwrap()
        };
        let antes = quadro(&mut s);
        assert!(antes.iter().any(|p| *p > 0.01), "o formato mostra o vídeo");
        // apaga o que está na principal nesse ponto: o formato muda junto
        let ids: Vec<u64> = s.active_sequence().unwrap().video_tracks.iter().flat_map(|t| t.items.iter()).filter(|c| c.start <= t && t < c.end()).map(|c| c.id.0).collect();
        s.execute("edit.clear", json!({"clips": ids})).unwrap();
        assert_ne!(quadro(&mut s), antes, "conteúdo compartilhado");
    }
}
