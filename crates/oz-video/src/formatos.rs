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

/// Sufixo do nome das cópias feitas por "Reposicionar só no formato".
pub const SO_NO_FORMATO: &str = " · só no ";

/// Clipes do formato que são ajustes só dele (cópias por cima da principal): (clipe, mídia, início).
pub fn ajustes_do_formato(s: &Session, formato: ItemId) -> Vec<(ClipId, ItemId, Tick)> {
    let Some(q) = s.project.sequence(formato) else { return Vec::new() };
    q.video_tracks.iter().flat_map(|t| &t.items).filter(|c| c.name.contains(SO_NO_FORMATO)).map(|c| (c.id, c.item, c.start)).collect()
}

/// O clipe da principal já tem um ajuste só neste formato.
pub fn tem_ajuste(s: &Session, formato: ItemId, principal: &filmcraft_project::TrackItem) -> bool {
    ajustes_do_formato(s, formato).iter().any(|(_, item, inicio)| *item == principal.item && *inicio == principal.start)
}

/// "Reposicionar só no 9:16": um clipe da principal que fica fora da janela do formato ganha, só
/// no formato, uma cópia por cima, trazida para dentro da janela (e reduzida se não couber). O
/// original continua fora da janela, então não aparece em dobro. Um passo só no desfazer. Precisa
/// da principal aberta; devolve o clipe novo (no formato).
pub fn reposicionar_no_formato(s: &mut Session, formato: ItemId, clip: ClipId, t: Tick) -> Result<ClipId, String> {
    let seq = s.active_sequence().ok_or("sem sequência aberta")?;
    let c = seq.find_item(clip).ok_or("clipe não encontrado")?.1.clone();
    let [x0, y0, x1, y1] = janela(s, formato, t).ok_or("o formato não tem a janela")?;
    let fw = s.project.sequence(formato).map(|q| f64::from(q.settings.width)).ok_or("sem formato")?;
    // a caixa do clipe na principal
    let src = s.source(c.item).ok_or("sem mídia")?;
    let v = src.info().video.clone().ok_or("o clipe não tem imagem")?;
    let (w, h) = (f64::from(v.width), f64::from(v.height));
    let m = filmcraft_engine::render::motion_matrix(seq, &c, (v.width, v.height), filmcraft_engine::render::source_par(&s.project, c.item), c.source_time_at(t));
    let cantos = [(0.0, 0.0), (w, 0.0), (w, h), (0.0, h)].map(|(x, y)| m.apply(filmcraft_geom::Vec2::new(x, y)));
    let (bx0, bx1) = cantos.iter().fold((f64::MAX, f64::MIN), |(a, b), p| (a.min(p.x), b.max(p.x)));
    let (by0, by1) = cantos.iter().fold((f64::MAX, f64::MIN), |(a, b), p| (a.min(p.y), b.max(p.y)));
    let (bw, bh) = (bx1 - bx0, by1 - by0);
    let (jw, jh) = (x1 - x0, y1 - y0);
    // cabe com folga de 4% da janela; o centro vai para o ponto mais perto dentro dela
    let folga = jw * 0.04;
    let caber = ((jw - 2.0 * folga) / bw).min((jh - 2.0 * folga) / bh).min(1.0);
    let (nw, nh) = (bw * caber, bh * caber);
    let centro = [(bx0 + bx1) / 2.0, (by0 + by1) / 2.0];
    let novo = [centro[0].clamp(x0 + folga + nw / 2.0, x1 - folga - nw / 2.0), centro[1].clamp(y0 + folga + nh / 2.0, y1 - folga - nh / 2.0)];
    // da principal para o formato: v = (p - canto da janela) * k
    let k = fw / jw;
    let Some(Valor::XY(px, py)) = propriedades_clipe::ler(s, clip, Prop::Posicao, t).map(|e| e.valor) else { return Err("sem posição".into()) };
    let Some(Valor::Um(escala)) = propriedades_clipe::ler(s, clip, Prop::Escala, t).map(|e| e.valor) else { return Err("sem escala".into()) };
    let pos = [(novo[0] - x0) * k + (px - centro[0]) * k * caber, (novo[1] - y0) * k + (py - centro[1]) * k * caber];
    let escala_nova = escala * k * caber;
    let rotulo = formatos(s).into_iter().find(|f| f.seq == formato).map(|f| f.rotulo()).unwrap_or_default();
    let nome = format!("{}{SO_NO_FORMATO}{rotulo}", c.name);
    let principal = s.state.active_sequence.ok_or("sem principal")?;
    let r = s.edit_group(&format!("Reposicionar só no {rotulo}"), |s| {
        s.execute("sequence.open", json!({"item": formato.0}))?;
        let dur = ((c.duration.0 as f64) * c.speed).round() as i64;
        let r = s.execute("timeline.place", json!({"item": c.item.0, "track": "new", "time": c.start.0, "sourceIn": c.source_in.0, "duration": dur, "audio": false, "insert": false}))?;
        let novo = r["clips"].as_array().and_then(|a| a.first()).and_then(serde_json::Value::as_u64).map(ClipId);
        if let Some(n) = novo {
            if (c.speed - 1.0).abs() > 1e-9 {
                s.execute("clip.speedDuration", json!({"clips": [n.0], "speed": c.speed * 100.0, "reverse": c.reverse, "ripple": false}))?;
            }
            s.execute("clip.rename", json!({"clip": n.0, "name": nome}))?;
            s.execute("effects.setParam", json!({"clip": n.0, "effect": "motion", "param": "position", "value": [pos[0].round(), pos[1].round()], "time": c.source_in.0, "begin": true, "merge": false, "mask": null}))?;
            s.execute("effects.setParam", json!({"clip": n.0, "effect": "motion", "param": "scale", "value": (escala_nova * 100.0).round() / 100.0, "time": c.source_in.0, "begin": true, "merge": false, "mask": null}))?;
        }
        s.execute("sequence.open", json!({"item": principal.0}))?;
        Ok(novo)
    });
    if s.state.active_sequence != Some(principal) {
        let _ = s.execute("sequence.open", json!({"item": principal.0}));
    }
    r.map_err(|e| e.to_string())?.ok_or_else(|| "a cópia não foi criada".into())
}

/// Anima a janela do formato para o centro dela passar pelos `pontos` (pixels da principal, no
/// tempo da principal), sem sair do quadro. Troca a animação que houver. Um passo só no desfazer;
/// devolve quantos keyframes ficaram.
pub fn seguir_caminho(s: &mut Session, formato: ItemId, pontos: &[(Tick, [f64; 2])]) -> Result<usize, String> {
    let Some(&(t0, _)) = pontos.first() else { return Ok(0) };
    let (clip, principal) = clipe_aninhado(s, formato).ok_or("o formato não tem o vídeo principal")?;
    let (pw, ph) = s.project.sequence(principal).map(|q| (f64::from(q.settings.width), f64::from(q.settings.height))).ok_or("sem principal")?;
    let (fw, fh) = s.project.sequence(formato).map(|q| (f64::from(q.settings.width), f64::from(q.settings.height))).ok_or("sem formato")?;
    let [x0, y0, x1, y1] = janela(s, formato, t0).ok_or("sem janela")?;
    let (jw, jh) = (x1 - x0, y1 - y0);
    let k = fw / jw;
    let (ax, ay) = (pw / 2.0, ph / 2.0);
    // centro da janela -> posição do clipe aninhado: p = meio do formato - (centro - âncora)·k
    let posicao = |c: [f64; 2]| {
        let cx = c[0].clamp(jw / 2.0, (pw - jw / 2.0).max(jw / 2.0));
        let cy = c[1].clamp(jh / 2.0, (ph - jh / 2.0).max(jh / 2.0));
        Valor::XY((fw / 2.0 - (cx - ax) * k).round(), (fh / 2.0 - (cy - ay) * k).round())
    };
    let r = s.edit_group("Seguir o rosto", |s| {
        let e = |e: String| filmcraft_engine::EngineError::Other(e);
        s.execute("sequence.open", json!({"item": formato.0}))?;
        // começa do zero: desliga a animação que existir e liga de novo no primeiro ponto
        if propriedades_clipe::ler(s, clip, Prop::Posicao, t0).is_some_and(|st| st.animada) {
            propriedades_clipe::animar(s, clip, Prop::Posicao, t0).map_err(e)?;
        }
        propriedades_clipe::escrever(s, clip, Prop::Posicao, t0, posicao(pontos[0].1), true).map_err(e)?;
        propriedades_clipe::animar(s, clip, Prop::Posicao, t0).map_err(e)?;
        for (t, c) in pontos {
            propriedades_clipe::escrever(s, clip, Prop::Posicao, *t, posicao(*c), true).map_err(e)?;
        }
        s.execute("sequence.open", json!({"item": principal.0}))?;
        Ok(())
    });
    if s.state.active_sequence != Some(principal) {
        let _ = s.execute("sequence.open", json!({"item": principal.0}));
    }
    r.map_err(|e| e.to_string())?;
    Ok(pontos.len())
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

    #[test]
    fn reposicionar_so_no_formato_traz_o_pip_para_dentro_da_janela() {
        let (mut s, principal) = demo();
        let v = criar(&mut s, principal, Formato::Vertical).unwrap();
        // o vídeo de cima (V2) num canto, menor: fica fora da janela 9:16 do centro
        let t = tick(6.5);
        let q = s.active_sequence().unwrap();
        let pip = q.video_tracks.iter().skip(1).flat_map(|tr| &tr.items).find(|c| c.start <= t && t < c.end()).map(|c| c.id).expect("clipe em V2");
        propriedades_clipe::escrever(&mut s, pip, Prop::Escala, t, Valor::Um(30.0), true).unwrap();
        propriedades_clipe::escrever(&mut s, pip, Prop::Posicao, t, Valor::XY(1700.0, 200.0), true).unwrap();
        let n_antes = s.history.undo.len();
        let novo = reposicionar_no_formato(&mut s, v, pip, t).unwrap();
        assert_eq!(s.state.active_sequence, Some(principal), "volta para a principal");
        assert_eq!(s.history.undo.len(), n_antes + 1, "um passo só no desfazer");
        let item_pip = s.active_sequence().unwrap().find_item(pip).unwrap().1.clone();
        assert!(tem_ajuste(&s, v, &item_pip));
        // a cópia está inteira dentro do quadro 9:16, no tamanho que teria no formato
        let fq = s.project.sequence(v).unwrap();
        let (_, c) = fq.find_item(novo).unwrap();
        assert!(c.name.ends_with(" · só no 9:16"), "{}", c.name);
        let vi = s.source(c.item).unwrap().info().video.clone().unwrap();
        let m = filmcraft_engine::render::motion_matrix(fq, c, (vi.width, vi.height), filmcraft_engine::render::source_par(&s.project, c.item), c.source_time_at(t));
        let a = m.apply(filmcraft_geom::Vec2::new(0.0, 0.0));
        let b = m.apply(filmcraft_geom::Vec2::new(f64::from(vi.width), f64::from(vi.height)));
        for p in [a, b] {
            assert!(p.x >= -1.0 && p.x <= 1081.0 && p.y >= -1.0 && p.y <= 1921.0, "dentro do 1080×1920: {p:?}");
        }
        let qm = s.active_sequence().unwrap();
        let (_, ci) = qm.find_item(pip).unwrap();
        let mp = filmcraft_engine::render::motion_matrix(qm, ci, (vi.width, vi.height), filmcraft_engine::render::source_par(&s.project, ci.item), ci.source_time_at(t));
        let larg_principal = mp.apply(filmcraft_geom::Vec2::new(f64::from(vi.width), 0.0)).x - mp.apply(filmcraft_geom::Vec2::new(0.0, 0.0)).x;
        let k = 1080.0 / 607.5;
        // o mesmo tamanho que teria no formato, reduzido só se não couber (folga de 4% dos lados)
        let esperado = (larg_principal * k).min(1080.0 * 0.92);
        assert!(((b.x - a.x) - esperado).abs() < 3.0, "{} contra {esperado}", b.x - a.x);
        // desfazer tira a cópia
        s.execute("edit.undo", json!({})).unwrap();
        assert!(ajustes_do_formato(&s, v).is_empty());
    }
}
