//! Formato duplo: um projeto, vários formatos, cada um ajustável.
//!
//! A sequência principal (por exemplo 16:9) é o conteúdo. Cada formato extra (9:16, 1:1) é uma
//! sequência com uma **cópia sincronizada** de cada clipe da principal, na mesma trilha e no
//! mesmo tempo. A cópia aparece onde o original aparece dentro da **janela** do formato (o
//! pedaço da principal que o formato mostra; pode andar no tempo, como no "Seguir rosto").
//!
//! Depois de cada edição na principal o app sincroniza os formatos ([`sincronizar`]): cortou,
//! moveu, apagou ou mudou o efeito de um clipe, a cópia acompanha. A sincronização troca o
//! projeto atual no lugar, sem criar passo no desfazer: cada passo do histórico guarda o projeto
//! inteiro já sincronizado, então Ctrl+Z e Ctrl+Y voltam principal e formatos juntos.
//!
//! O que é **só do formato** fica: a posição e o tamanho de uma cópia mexidos à mão no formato
//! (ou pelo "Reposicionar só no 9:16") e o motion refeito para o formato ("Ajustar só no 9:16",
//! que quebra a legenda para a tela em pé). O vínculo de cada cópia com o original e esses
//! ajustes ficam nos metadados da sequência do formato (vão junto no arquivo do projeto).

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;

use filmcraft_engine::Session;
use filmcraft_project::{ClipId, ItemId, ItemKind, Keyframe, Param, ParamValue, Project, Sequence, Track, TrackId, TrackItem, TrackKind, TransitionId};
use filmcraft_time::Tick;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::projeto::Formato;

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

/// Chave dos dados do formato nos metadados da sequência.
pub const CHAVE: &str = "oz.formato";

/// Uma cópia de um clipe da principal no formato.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Copia {
    pub clipe: u64,
    /// Posição/tamanho mexidos só no formato: a sincronização não refaz.
    pub transformacao_propria: bool,
    /// Motion refeito só para o formato ("Ajustar só no 9:16"): a cópia mostra outro item.
    pub midia_propria: bool,
    /// O Motion que a sincronização escreveu da última vez (se mudou, foi a pessoa).
    pub ultimo: String,
}

/// Os dados de um formato (nos metadados da sequência dele).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Dados {
    pub principal: u64,
    /// Pixels do formato por pixel da principal.
    pub escala: f64,
    /// Centro da janela (pixels da principal) no tempo da principal: (tick, x, y). Um ponto só =
    /// janela parada.
    pub janela: Vec<(i64, f64, f64)>,
    /// Clipe da principal → cópia.
    pub copias: BTreeMap<u64, Copia>,
    /// Transição da principal → transição da cópia.
    pub transicoes: BTreeMap<u64, u64>,
}

impl Dados {
    /// Centro da janela no instante `t` (entre dois pontos, em linha reta).
    pub fn centro(&self, t: Tick) -> [f64; 2] {
        let k = &self.janela;
        match k.iter().position(|(kt, ..)| *kt > t.0) {
            None => k.last().map_or([0.0, 0.0], |(_, x, y)| [*x, *y]),
            Some(0) => [k[0].1, k[0].2],
            Some(i) => {
                let (a, b) = (k[i - 1], k[i]);
                let f = (t.0 - a.0) as f64 / (b.0 - a.0).max(1) as f64;
                [a.1 + (b.1 - a.1) * f, a.2 + (b.2 - a.2) * f]
            }
        }
    }
}

fn ler_dados(p: &Project, formato: ItemId) -> Option<Dados> {
    p.item(formato)?.metadata.get(CHAVE).and_then(|t| serde_json::from_str(t).ok())
}

fn gravar_dados(p: &mut Project, formato: ItemId, d: &Dados) {
    if let Some(i) = p.item_mut(formato) {
        i.metadata.insert(CHAVE.into(), serde_json::to_string(d).unwrap_or_default());
    }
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

/// A principal de um formato derivado (`None` = a sequência não é um formato derivado).
pub fn principal_de(s: &Session, formato: ItemId) -> Option<ItemId> {
    ler_dados(&s.project, formato).map(|d| ItemId(d.principal)).or_else(|| aninhado_antigo(&s.project, formato).map(|(_, p)| p))
}

/// Formato do jeito antigo (a principal inteira aninhada): o clipe e a principal.
fn aninhado_antigo(p: &Project, formato: ItemId) -> Option<(ClipId, ItemId)> {
    let q = p.sequence(formato)?;
    q.video_tracks.iter().flat_map(|t| &t.items).find(|c| matches!(p.item(c.item).map(|i| &i.kind), Some(ItemKind::Sequence(_)))).map(|c| (c.id, c.item))
}

fn tamanho(p: &Project, seq: ItemId) -> Option<(f64, f64)> {
    p.sequence(seq).map(|q| (f64::from(q.settings.width), f64::from(q.settings.height)))
}

/// Cria um formato a partir da sequência principal (já sincronizado) e volta para a principal.
/// Um passo só no desfazer.
pub fn criar(s: &mut Session, principal: ItemId, formato: Formato) -> Result<ItemId, String> {
    let (pw, ph) = tamanho(&s.project, principal).ok_or("sem sequência principal")?;
    let q = s.project.sequence(principal).ok_or("sem sequência principal")?;
    let fps = q.settings.frame_rate.num as f64 / q.settings.frame_rate.den.max(1) as f64;
    let nome_principal = s.project.item(principal).map(|i| i.name.clone()).unwrap_or_default();
    let (w, h) = formato.tamanho();
    let rotulo = InfoFormato { seq: principal, nome: String::new(), tamanho: (w, h) }.rotulo();
    let r = s.edit_group(&format!("Novo formato {rotulo}"), |s| {
        let r = s.execute("file.newSequence", json!({"name": format!("{nome_principal} {rotulo}"), "width": w, "height": h, "fps": fps, "video": 1, "audio": 1}))?;
        let nova = r["item"].as_u64().or_else(|| r["sequence"].as_u64()).map(ItemId).or(s.state.active_sequence).ok_or_else(|| filmcraft_engine::EngineError::Other("a sequência nova não abriu".into()))?;
        // a janela começa no meio, do tamanho que preenche o quadro novo
        let d = Dados { principal: principal.0, escala: (f64::from(w) / pw).max(f64::from(h) / ph), janela: vec![(0, pw / 2.0, ph / 2.0)], ..Default::default() };
        s.edit("Novo formato", |p, _| {
            gravar_dados(p, nova, &d);
            Ok(())
        })?;
        s.execute("sequence.open", json!({"item": principal.0}))?;
        Ok(nova)
    });
    let nova = r.map_err(|e| e.to_string())?;
    sincronizar(s);
    Ok(nova)
}

/// A janela do formato dentro do quadro da principal, em pixels da principal:
/// `[x0, y0, x1, y1]` no instante `t` (tempo da principal = tempo do formato).
pub fn janela(s: &Session, formato: ItemId, t: Tick) -> Option<[f64; 4]> {
    let d = ler_dados(&s.project, formato)?;
    let (fw, fh) = tamanho(&s.project, formato)?;
    let (pw, ph) = tamanho(&s.project, ItemId(d.principal))?;
    let [cx, cy] = centro_limitado(&d, t, (pw, ph), (fw, fh));
    let (jw, jh) = (fw / d.escala, fh / d.escala);
    Some([cx - jw / 2.0, cy - jh / 2.0, cx + jw / 2.0, cy + jh / 2.0])
}

/// O centro da janela sem deixar a janela sair da principal (quando cabe).
fn centro_limitado(d: &Dados, t: Tick, principal: (f64, f64), formato: (f64, f64)) -> [f64; 2] {
    let [cx, cy] = d.centro(t);
    let (jw, jh) = (formato.0 / d.escala, formato.1 / d.escala);
    let limita = |c: f64, j: f64, total: f64| if j >= total { total / 2.0 } else { c.clamp(j / 2.0, total - j / 2.0) };
    [limita(cx, jw, principal.0), limita(cy, jh, principal.1)]
}

/// Move a janela do formato em `dx`, `dy` pixels da principal (no instante `t`; com a janela
/// animada, mexe só o ponto de `t`). Um arraste (`comeco` no primeiro passo) é um passo no desfazer.
pub fn mover_janela(s: &mut Session, formato: ItemId, t: Tick, dx: f64, dy: f64, comeco: bool) -> Result<(), String> {
    let mut d = ler_dados(&s.project, formato).ok_or("o formato não tem a janela")?;
    if d.janela.len() <= 1 {
        let (x, y) = d.janela.first().map_or((0.0, 0.0), |(_, x, y)| (*x, *y));
        d.janela = vec![(0, x + dx, y + dy)];
    } else {
        let [x, y] = d.centro(t);
        match d.janela.iter().position(|(kt, ..)| *kt == t.0) {
            Some(i) => d.janela[i] = (t.0, x + dx, y + dy),
            None => {
                d.janela.push((t.0, x + dx, y + dy));
                d.janela.sort_by_key(|k| k.0);
            }
        }
    }
    let gravar = |p: &mut Project, _: &mut filmcraft_engine::EditorState| {
        gravar_dados(p, formato, &d);
        Ok(())
    };
    // o arraste inteiro é um passo: o primeiro abre o passo, os seguintes se juntam a ele
    if comeco {
        s.history.merge_key = None;
    }
    let r = s.edit_merged("Mover a janela do formato", "janela-formato", gravar);
    r.map_err(|e| e.to_string())?;
    sincronizar(s);
    Ok(())
}

/// Anima a janela para o centro dela passar pelos `pontos` (pixels da principal, no tempo da
/// principal). Troca a animação que houver; um passo no desfazer. Devolve quantos pontos ficaram.
pub fn seguir_caminho(s: &mut Session, formato: ItemId, pontos: &[(Tick, [f64; 2])]) -> Result<usize, String> {
    if pontos.is_empty() {
        return Ok(0);
    }
    let mut d = ler_dados(&s.project, formato).ok_or("o formato não tem a janela")?;
    d.janela = pontos.iter().map(|(t, c)| (t.0, c[0], c[1])).collect();
    s.edit("Seguir o rosto", |p, _| {
        gravar_dados(p, formato, &d);
        Ok(())
    })
    .map_err(|e| e.to_string())?;
    sincronizar(s);
    Ok(pontos.len())
}

/// Clipes da principal que têm ajuste só neste formato.
#[cfg(test)]
pub fn ajustes_do_formato(s: &Session, formato: ItemId) -> Vec<ClipId> {
    ler_dados(&s.project, formato).map(|d| d.copias.iter().filter(|(_, c)| c.transformacao_propria || c.midia_propria).map(|(o, _)| ClipId(*o)).collect()).unwrap_or_default()
}

/// O clipe da principal já tem um ajuste só neste formato.
pub fn tem_ajuste(s: &Session, formato: ItemId, clip: ClipId) -> bool {
    ler_dados(&s.project, formato).and_then(|d| d.copias.get(&clip.0).cloned()).is_some_and(|c| c.transformacao_propria || c.midia_propria)
}

/// A cópia de um clipe da principal no formato.
#[cfg(test)]
pub fn copia_de(s: &Session, formato: ItemId, clip: ClipId) -> Option<ClipId> {
    ler_dados(&s.project, formato)?.copias.get(&clip.0).map(|c| ClipId(c.clipe))
}

/// "Reposicionar só no 9:16": a cópia de um clipe que fica fora da janela vem para dentro do
/// quadro do formato (reduzida se não couber, folga de 4%), só no formato. Um passo no desfazer.
pub fn reposicionar_no_formato(s: &mut Session, formato: ItemId, clip: ClipId, t: Tick) -> Result<ClipId, String> {
    sincronizar(s);
    let mut d = ler_dados(&s.project, formato).ok_or("o formato não tem a janela")?;
    let copia = d.copias.get(&clip.0).map(|c| ClipId(c.clipe)).ok_or("o clipe não tem cópia no formato")?;
    let (fw, fh) = tamanho(&s.project, formato).ok_or("sem formato")?;
    let q = s.project.sequence(formato).ok_or("sem formato")?;
    let (_, c) = q.find_item(copia).ok_or("cópia não encontrada")?;
    let src = s.source(c.item).ok_or("sem mídia")?;
    let v = src.info().video.clone().ok_or("o clipe não tem imagem")?;
    let mt = c.effect_time_at(t);
    let m = filmcraft_engine::render::motion_matrix(q, c, (v.width, v.height), filmcraft_engine::render::source_par(&s.project, c.item), mt);
    let cantos = [(0.0, 0.0), (f64::from(v.width), 0.0), (f64::from(v.width), f64::from(v.height)), (0.0, f64::from(v.height))].map(|(x, y)| m.apply(filmcraft_geom::Vec2::new(x, y)));
    let (bx0, bx1) = cantos.iter().fold((f64::MAX, f64::MIN), |(a, b), p| (a.min(p.x), b.max(p.x)));
    let (by0, by1) = cantos.iter().fold((f64::MAX, f64::MIN), |(a, b), p| (a.min(p.y), b.max(p.y)));
    let folga = fw.min(fh) * 0.04;
    let caber = ((fw - 2.0 * folga) / (bx1 - bx0)).min((fh - 2.0 * folga) / (by1 - by0)).min(1.0);
    let centro = [(bx0 + bx1) / 2.0, (by0 + by1) / 2.0];
    let (nw, nh) = ((bx1 - bx0) * caber, (by1 - by0) * caber);
    let novo = [centro[0].clamp(folga + nw / 2.0, fw - folga - nw / 2.0), centro[1].clamp(folga + nh / 2.0, fh - folga - nh / 2.0)];
    let motion = c.effect("motion").cloned();
    let pos = motion.as_ref().map(|m| m.vec2_at("position", mt)).filter(|p| !p.x.is_nan()).unwrap_or(filmcraft_geom::Vec2::new(fw / 2.0, fh / 2.0));
    let rotulo = InfoFormato { seq: formato, nome: String::new(), tamanho: (fw as u32, fh as u32) }.rotulo();
    s.edit(&format!("Reposicionar só no {rotulo}"), |p, _| {
        let Some(c) = p.sequence_mut(formato).and_then(|q| q.find_item_mut(copia)).map(|(_, c)| c) else { return Ok(()) };
        if let Some(m) = c.effects.iter_mut().find(|e| e.effect == "motion") {
            // o centro da caixa vai para `novo`; a escala diminui em volta da posição
            let nova_pos = [novo[0] + (pos.x - centro[0]) * caber, novo[1] + (pos.y - centro[1]) * caber];
            m.params.insert("position".into(), Param::new(ParamValue::Vec2(filmcraft_geom::Vec2::new(nova_pos[0].round(), nova_pos[1].round()))));
            for nome in ["scale", "scale_width"] {
                if let Some(pr) = m.params.get_mut(nome) {
                    let v = pr.f64_at(mt) * caber;
                    *pr = Param::new(ParamValue::Float((v * 100.0).round() / 100.0));
                }
            }
        }
        if let Some(e) = d.copias.get_mut(&clip.0) {
            e.transformacao_propria = true;
        }
        gravar_dados(p, formato, &d);
        Ok(())
    })
    .map_err(|e| e.to_string())?;
    sincronizar(s);
    Ok(copia)
}

/// "Ajustar só no 9:16": refaz o motion do clipe para o tamanho do formato (a legenda quebra as
/// linhas para a tela em pé, um texto se reacomoda) e a cópia passa a mostrar esse motion novo,
/// só no formato. O arquivo novo vai para `pasta`. Um passo no desfazer.
pub fn ajustar_motion_no_formato(s: &mut Session, formato: ItemId, clip: ClipId, pasta: &std::path::Path) -> Result<ClipId, String> {
    sincronizar(s);
    let d = ler_dados(&s.project, formato).ok_or("o formato não tem a janela")?;
    let copia = d.copias.get(&clip.0).map(|c| ClipId(c.clipe)).ok_or("o clipe não tem cópia no formato")?;
    let (fw, fh) = tamanho(&s.project, formato).ok_or("sem formato")?;
    let principal = ItemId(d.principal);
    let item = s.project.sequence(principal).and_then(|q| q.find_item(clip)).map(|(_, c)| c.item).ok_or("clipe não encontrado")?;
    let arquivo = match s.project.item(item).map(|i| &i.kind) {
        Some(ItemKind::Media(filmcraft_project::MediaClip { media: filmcraft_project::MediaRef::File { path }, .. })) => path.clone(),
        _ => return Err("só dá para ajustar motions (legendas, textos, tarjas)".into()),
    };
    let bytes = std::fs::read(&arquivo).map_err(|e| format!("Não consegui ler o motion: {e}"))?;
    let (w, h) = (fw as u32, fh as u32);
    let rotulo = InfoFormato { seq: formato, nome: String::new(), tamanho: (w, h) }.rotulo();
    let extras = oz_ponte::ler_extras(&bytes);
    let legenda = extras.as_ref().and_then(|e| e.get(oz_ponte::legendas::CHAVE_EXTRA).cloned()).and_then(|v| serde_json::from_value::<oz_ponte::legendas::DadosLegendas>(v).ok());
    let conteudo = match legenda {
        // legenda: refeita no tamanho do formato; em pé, no máximo 2 palavras por vez
        Some(mut dl) => {
            let (proj, comp) = oz_ponte::ler_arquivo(&bytes).map_err(|e| e.to_string())?;
            let fps = proj.comp(comp).map(|c| (c.frame_rate.num, c.frame_rate.den)).unwrap_or((30, 1));
            if h > w {
                dl.estilo.palavras_por_bloco = dl.estilo.palavras_por_bloco.min(2);
            }
            // o mesmo tamanho na tela que a legenda tinha no formato antes do ajuste (o recorte
            // ampliava pela escala do formato); o tamanho é fração do lado menor do vídeo
            let (pw, ph) = tamanho(&s.project, principal).unwrap_or((fw, fh));
            dl.estilo.tamanho *= d.escala * pw.min(ph) / fw.min(fh);
            let (proj, comp, _) = oz_ponte::legendas::motion_legendas(w, h, fps, &dl.palavras, &dl.estilo).ok_or("legenda vazia")?;
            oz_ponte::escrever_arquivo_com(&proj, comp, Some(json!({ oz_ponte::legendas::CHAVE_EXTRA: dl })))
        }
        // outro motion: o mesmo, reacomodado no quadro do formato
        None => {
            let (mut proj, comp) = oz_ponte::ler_arquivo(&bytes).map_err(|e| e.to_string())?;
            oz_ponte::adaptar::adaptar(&mut proj, comp, w, h);
            oz_ponte::escrever_arquivo_com(&proj, comp, extras)
        }
    };
    std::fs::create_dir_all(pasta).map_err(|e| e.to_string())?;
    let nome = std::path::Path::new(&arquivo).file_stem().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| "motion".into());
    let novo_arq = crate::projeto::livre(&pasta.join(format!("{nome} {}.ozmotion", rotulo.replace(':', "x"))));
    std::fs::write(&novo_arq, conteudo).map_err(|e| e.to_string())?;
    let mut d = d;
    let r = s.edit_group(&format!("Ajustar só no {rotulo}"), |s| {
        let r = s.execute("file.import", json!({"paths": [novo_arq.to_string_lossy()]}))?;
        let novo = r["items"].as_array().and_then(|a| a.first()).and_then(serde_json::Value::as_u64).map(ItemId).ok_or_else(|| filmcraft_engine::EngineError::Other("o motion novo não entrou no projeto".into()))?;
        s.edit("Ajustar só no formato", |p, _| {
            if let Some(c) = p.sequence_mut(formato).and_then(|q| q.find_item_mut(copia)).map(|(_, c)| c) {
                c.item = novo;
                c.scale_to_frame = false;
                // o motion novo já tem o tamanho do formato: no meio, sem escala
                if let Some(m) = c.effects.iter_mut().find(|e| e.effect == "motion") {
                    m.params.insert("position".into(), Param::new(ParamValue::Vec2(filmcraft_geom::Vec2::new(fw / 2.0, fh / 2.0))));
                    m.params.insert("scale".into(), Param::new(ParamValue::Float(100.0)));
                    m.params.remove("scale_width");
                    // a âncora do motion antigo era o meio dele; sem ela, vale o meio do novo
                    m.params.remove("anchor");
                }
            }
            if let Some(e) = d.copias.get_mut(&clip.0) {
                e.midia_propria = true;
                e.transformacao_propria = true;
            }
            gravar_dados(p, formato, &d);
            Ok(())
        })
    });
    r.map_err(|e| e.to_string())?;
    sincronizar(s);
    Ok(copia)
}

// ---------------------------------------------------------------------------------------------
// Sincronização
// ---------------------------------------------------------------------------------------------

/// Sincroniza todos os formatos com as principais deles, trocando o projeto atual no lugar (sem
/// passo novo no desfazer). Converte formatos do jeito antigo. Devolve `true` se mudou algo.
pub fn sincronizar(s: &mut Session) -> bool {
    let tem_formato = s.project.items.values().any(|i| matches!(i.kind, ItemKind::Sequence(_)) && (i.metadata.contains_key(CHAVE) || aninhado_antigo(&s.project, i.id).is_some()));
    if !tem_formato {
        return false;
    }
    // tamanho da imagem de cada mídia (o "ajustar ao quadro" depende dela)
    let mut tamanhos: HashMap<ItemId, (u32, u32)> = HashMap::new();
    let usados: HashSet<ItemId> = s.project.items.values().filter_map(|i| i.as_sequence()).flat_map(|q| q.video_tracks.iter().flat_map(|t| t.items.iter().map(|c| c.item))).collect();
    for i in usados {
        if let Some(v) = s.source(i).and_then(|src| src.info().video.clone()) {
            tamanhos.insert(i, (v.width, v.height));
        }
    }
    let mut p = (*s.project).clone();
    if !sincronizar_projeto(&mut p, &tamanhos) {
        return false;
    }
    s.project = Arc::new(p);
    s.bump_view();
    true
}

/// A parte pura da sincronização (sem a sessão).
pub fn sincronizar_projeto(p: &mut Project, tamanhos: &HashMap<ItemId, (u32, u32)>) -> bool {
    let mut mudou = converter_antigos(p);
    let ids: Vec<ItemId> = p.items.values().filter(|i| i.metadata.contains_key(CHAVE)).map(|i| i.id).collect();
    for f in ids {
        let Some(mut d) = ler_dados(p, f) else { continue };
        let antes = d.clone();
        let Some(nova) = construir(p, f, &mut d, tamanhos) else { continue };
        if p.sequence(f) != Some(&nova) || d != antes {
            if let Some(q) = p.sequence_mut(f) {
                *q = nova;
            }
            gravar_dados(p, f, &d);
            mudou = true;
        }
    }
    mudou
}

/// Formatos do jeito antigo (principal aninhada): viram formatos sincronizados com a mesma janela.
fn converter_antigos(p: &mut Project) -> bool {
    let antigos: Vec<(ItemId, ClipId, ItemId)> = p.items.values().filter(|i| !i.metadata.contains_key(CHAVE)).filter_map(|i| aninhado_antigo(p, i.id).map(|(c, pr)| (i.id, c, pr))).collect();
    for (f, clip, principal) in &antigos {
        let (Some((pw, ph)), Some((fw, fh))) = (tamanho(p, *principal), tamanho(p, *f)) else { continue };
        let Some(q) = p.sequence(*f) else { continue };
        let Some((_, c)) = q.find_item(*clip) else { continue };
        let m = c.effect("motion");
        let k = m.map_or(1.0, |m| m.f64_at("scale", Tick::ZERO) / 100.0).max(0.01);
        // centro da janela = âncora + (meio do formato - posição) / k
        let centro = |pos: filmcraft_geom::Vec2| {
            let (px, py) = if pos.x.is_nan() { (fw / 2.0, fh / 2.0) } else { (pos.x, pos.y) };
            (pw / 2.0 + (fw / 2.0 - px) / k, ph / 2.0 + (fh / 2.0 - py) / k)
        };
        let janela: Vec<(i64, f64, f64)> = match m.and_then(|m| m.param("position")).filter(|pr| pr.is_animated()) {
            Some(pr) => pr.keyframes.iter().filter_map(|kf| kf.value.as_vec2().map(|v| (kf.time.0, centro(v)))).map(|(t, (x, y))| (t, x, y)).collect(),
            None => {
                let (x, y) = centro(m.map_or(filmcraft_geom::Vec2::new(f64::NAN, f64::NAN), |m| m.vec2_at("position", Tick::ZERO)));
                vec![(0, x, y)]
            }
        };
        let d = Dados { principal: principal.0, escala: k, janela, ..Default::default() };
        // tira a principal aninhada (imagem e som) e as cópias "só no" antigas
        if let Some(q) = p.sequence_mut(*f) {
            for t in q.video_tracks.iter_mut().chain(q.audio_tracks.iter_mut()) {
                t.items.retain(|c| c.item != *principal && !c.name.contains(" · só no "));
                t.transitions.clear();
            }
        }
        gravar_dados(p, *f, &d);
    }
    !antigos.is_empty()
}

fn motion_json(c: &TrackItem) -> String {
    c.effect("motion").and_then(|m| serde_json::to_string(m).ok()).unwrap_or_default()
}

/// Monta a sequência do formato a partir da principal. `None` se não deu (a principal sumiu ou
/// ficaria inválida).
fn construir(p: &mut Project, formato: ItemId, d: &mut Dados, tamanhos: &HashMap<ItemId, (u32, u32)>) -> Option<Sequence> {
    let principal = p.sequence(ItemId(d.principal))?.clone();
    let mut f = p.sequence(formato)?.clone();
    let tam_p = (f64::from(principal.settings.width), f64::from(principal.settings.height));
    let tam_f = (f64::from(f.settings.width), f64::from(f.settings.height));
    if d.escala <= 0.0 || d.janela.is_empty() {
        return None;
    }
    let mut prox = p.next_id;
    let mut aloca = || {
        let id = prox;
        prox += 1;
        id
    };
    // tira as cópias antigas (voltam abaixo); o que sobra é só do formato
    let de_copia: HashMap<u64, u64> = d.copias.iter().map(|(o, c)| (c.clipe, *o)).collect();
    let mut antigas: HashMap<u64, TrackItem> = HashMap::new();
    for t in f.video_tracks.iter_mut().chain(f.audio_tracks.iter_mut()) {
        let mut ficam = Vec::new();
        for c in t.items.drain(..) {
            match de_copia.get(&c.id.0) {
                Some(o) => {
                    antigas.insert(*o, c);
                }
                None => ficam.push(c),
            }
        }
        t.items = ficam;
        t.transitions.retain(|tr| !tr.from.is_some_and(|c| de_copia.contains_key(&c.0)) && !tr.to.is_some_and(|c| de_copia.contains_key(&c.0)));
    }
    let mut copias = BTreeMap::new();
    let mut transicoes = BTreeMap::new();
    for tipo in [TrackKind::Video, TrackKind::Audio] {
        let pt = principal.tracks(tipo);
        // as mesmas trilhas (a i-ésima do formato espelha a i-ésima da principal)
        while f.tracks(tipo).len() < pt.len() {
            let mut t = pt[f.tracks(tipo).len()].clone();
            t.id = TrackId(aloca());
            t.items.clear();
            t.transitions.clear();
            f.tracks_mut(tipo).push(t);
        }
        for (i, tp) in pt.iter().enumerate() {
            let tf = &mut f.tracks_mut(tipo)[i];
            let (id, itens, trans) = (tf.id, std::mem::take(&mut tf.items), std::mem::take(&mut tf.transitions));
            *tf = Track { id, items: itens, transitions: trans, ..tp.clone() };
            let mut extras = std::mem::take(&mut tf.items);
            for o in &tp.items {
                let mut e: Copia = d.copias.get(&o.id.0).cloned().unwrap_or_default();
                let antiga = antigas.remove(&o.id.0);
                e.clipe = if antiga.is_some() && e.clipe != 0 { e.clipe } else { aloca() };
                if let Some(a) = &antiga
                    && !e.ultimo.is_empty()
                    && motion_json(a) != e.ultimo
                {
                    e.transformacao_propria = true;
                }
                let mut c = o.clone();
                c.id = ClipId(e.clipe);
                match &antiga {
                    Some(a) if e.midia_propria => {
                        c.item = a.item;
                        c.graphic = a.graphic.clone();
                    }
                    _ => e.midia_propria = false,
                }
                match &antiga {
                    Some(a) if e.transformacao_propria => {
                        c.scale_to_frame = a.scale_to_frame;
                        if let (Some(m), Some(ma)) = (c.effects.iter_mut().find(|x| x.effect == "motion"), a.effect("motion")) {
                            *m = ma.clone();
                        }
                    }
                    _ => {
                        e.transformacao_propria = false;
                        if tipo == TrackKind::Video {
                            derivar(&mut c, o, d, tam_p, tam_f, tamanhos.get(&o.item).copied());
                        }
                    }
                }
                e.ultimo = motion_json(&c);
                tf.items.push(c);
                copias.insert(o.id.0, e);
            }
            // o que é só do formato e bate com uma cópia vai para uma trilha nova, por cima
            let mut deslocados = Vec::new();
            for x in extras.drain(..) {
                if tf.items.iter().any(|c| c.start < x.end() && x.start < c.end()) {
                    deslocados.push(x);
                } else {
                    tf.items.push(x);
                }
            }
            tf.items.sort_by_key(|c| c.start);
            // as transições, ligando as cópias no lugar dos originais
            let copia_de = |c: Option<ClipId>| -> Result<Option<ClipId>, ()> {
                match c {
                    None => Ok(None),
                    Some(c) => copias.get(&c.0).map(|e: &Copia| Some(ClipId(e.clipe))).ok_or(()),
                }
            };
            for tr in &tp.transitions {
                let (Ok(de), Ok(para)) = (copia_de(tr.from), copia_de(tr.to)) else { continue };
                let id = match d.transicoes.get(&tr.id.0) {
                    Some(id) => *id,
                    None => aloca(),
                };
                transicoes.insert(tr.id.0, id);
                tf.transitions.push(filmcraft_project::Transition { id: TransitionId(id), from: de, to: para, ..tr.clone() });
            }
            tf.transitions.sort_by_key(|t| t.start);
            if !deslocados.is_empty() {
                let mut t = Track { id: TrackId(aloca()), items: deslocados, transitions: Vec::new(), ..tp.clone() };
                t.items.sort_by_key(|c| c.start);
                f.tracks_mut(tipo).push(t);
            }
        }
    }
    f.caption_tracks = principal.caption_tracks.clone();
    f.markers = principal.markers.clone();
    f.master_volume_db = principal.master_volume_db;
    f.master_effects = principal.master_effects.clone();
    f.check().ok()?;
    p.next_id = prox;
    d.copias = copias;
    d.transicoes = transicoes;
    Some(f)
}

/// O Motion da cópia: onde o original aparece dentro da janela, no quadro do formato.
/// v_formato = (v_principal - centro da janela)·k + meio do formato.
fn derivar(c: &mut TrackItem, original: &TrackItem, d: &Dados, tam_p: (f64, f64), tam_f: (f64, f64), src: Option<(u32, u32)>) {
    let k = d.escala;
    let fit = match (original.scale_to_frame, src) {
        (true, Some((w, h))) => (tam_p.0 / f64::from(w.max(1))).min(tam_p.1 / f64::from(h.max(1))),
        _ => 1.0,
    };
    c.scale_to_frame = false;
    let Some(mo) = original.effect("motion").cloned() else { return };
    let Some(m) = c.effects.iter_mut().find(|x| x.effect == "motion") else { return };
    let centro = |t_seq: Tick| centro_limitado(d, t_seq, tam_p, tam_f);
    let meio = filmcraft_geom::Vec2::new(tam_f.0 / 2.0, tam_f.1 / 2.0);
    let resolve = |v: filmcraft_geom::Vec2| if v.x.is_nan() { filmcraft_geom::Vec2::new(tam_p.0 / 2.0, tam_p.1 / 2.0) } else { v };
    // tempo do efeito (o das keyframes) → tempo da timeline
    let na_timeline = |mt: Tick| -> Tick {
        let sp = if original.speed.abs() > 1e-9 { original.speed } else { 1.0 };
        Tick(original.start.0 + ((mt.0 - original.source_in.0) as f64 / sp) as i64)
    };
    let converte = |pos: filmcraft_geom::Vec2, t_seq: Tick| {
        let [cx, cy] = centro(t_seq);
        let p = resolve(pos);
        filmcraft_geom::Vec2::new((p.x - cx) * k + meio.x, (p.y - cy) * k + meio.y)
    };
    let pos_param = mo.param("position").cloned();
    let janela_animada = d.janela.len() > 1;
    let posicao = match (&pos_param, janela_animada) {
        (Some(pr), false) if pr.is_animated() => {
            let mut n = pr.clone();
            for kf in &mut n.keyframes {
                if let Some(v) = kf.value.as_vec2() {
                    kf.value = ParamValue::Vec2(converte(v, na_timeline(kf.time)));
                }
            }
            if let Some(v) = n.value.as_vec2() {
                n.value = ParamValue::Vec2(converte(v, original.start));
            }
            n
        }
        (_, false) => Param::new(ParamValue::Vec2(converte(mo.vec2_at("position", original.effect_time_at(original.start)), original.start))),
        (_, true) => {
            // janela andando: keyframes nos pontos da janela e do original dentro do clipe
            let (a, b) = (original.start, original.end());
            let mut tempos: Vec<Tick> = d.janela.iter().map(|(t, ..)| Tick(*t)).filter(|t| *t > a && *t < b).collect();
            if let Some(pr) = &pos_param {
                tempos.extend(pr.keyframes.iter().map(|kf| na_timeline(kf.time)).filter(|t| *t > a && *t < b));
            }
            tempos.push(a);
            tempos.push(Tick((b.0 - 1).max(a.0)));
            tempos.sort();
            tempos.dedup();
            let chaves: Vec<Keyframe> = tempos
                .iter()
                .map(|t| {
                    let mt = original.effect_time_at(*t);
                    Keyframe::new(mt, ParamValue::Vec2(converte(mo.vec2_at("position", mt), *t)))
                })
                .collect();
            let mut n = Param::new(chaves.first().map_or(ParamValue::Vec2(meio), |kf| kf.value.clone()));
            if chaves.len() > 1 {
                n.keyframes = chaves;
            }
            n
        }
    };
    m.params.insert("position".into(), posicao);
    for nome in ["scale", "scale_width"] {
        let base = mo.f64_at(nome, original.effect_time_at(original.start));
        let mut pr = mo.param(nome).cloned().unwrap_or_else(|| Param::new(ParamValue::Float(base)));
        pr.map_values(|v| match v {
            ParamValue::Float(x) => ParamValue::Float(x * fit * k),
            outro => outro,
        });
        m.params.insert(nome.into(), pr);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::propriedades_clipe;
    use crate::regua::tick;
    use oz_ponte::propriedades::{Prop, Valor};

    fn demo() -> (Session, ItemId) {
        let mut s = oz_motor::nova_sessao();
        s.execute("file.openDemoProject", json!({})).unwrap();
        let p = s.state.active_sequence.unwrap();
        (s, p)
    }

    fn quantos(s: &Session, seq: ItemId) -> usize {
        s.project.sequence(seq).unwrap().all_tracks().map(|t| t.items.len()).sum()
    }

    #[test]
    fn criar_9_16_copia_todos_os_clipes_e_volta_para_a_principal() {
        let (mut s, principal) = demo();
        let n = s.history.undo.len();
        let v = criar(&mut s, principal, Formato::Vertical).unwrap();
        assert_eq!(s.state.active_sequence, Some(principal), "volta para a principal");
        assert_eq!(s.history.undo.len(), n + 1, "um passo só");
        assert_eq!(principal_de(&s, v), Some(principal));
        assert_eq!(quantos(&s, v), quantos(&s, principal), "uma cópia por clipe");
        assert!(formatos(&s).iter().any(|f| f.seq == v && f.rotulo() == "9:16"));
        assert!(!sincronizar(&mut s), "já sincronizado: nada muda");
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

    /// O formato mostra o mesmo que a janela da principal (a conta das cópias está certa).
    #[test]
    fn o_formato_mostra_o_que_esta_dentro_da_janela() {
        let (mut s, principal) = demo();
        let v = criar(&mut s, principal, Formato::Vertical).unwrap();
        mover_janela(&mut s, v, tick(1.0), -250.0, 0.0, true).unwrap();
        let t = tick(1.0);
        // principal na escala em que a janela tem o tamanho do formato a 0,25
        let k = 1080.0 / 607.5;
        let (img_p, _) = s.try_render_program_with_offline_at((0.25 * k) as f32, t).unwrap();
        s.execute("sequence.open", json!({"item": v.0})).unwrap();
        let (img_f, _) = s.try_render_program_with_offline_at(0.25, t).unwrap();
        s.execute("sequence.open", json!({"item": principal.0})).unwrap();
        let [x0, ..] = janela(&s, v, t).unwrap();
        let ox = (x0 * img_p.w as f64 / 1920.0).round() as usize;
        let mut dif = 0.0f64;
        let mut n = 0usize;
        for y in (10..img_f.h - 10).step_by(7) {
            for x in (10..img_f.w - 10).step_by(7) {
                let a = &img_f.px[(y * img_f.w + x) * 4..][..3];
                let b = &img_p.px[(y * img_p.w + (x + ox).min(img_p.w - 1)) * 4..][..3];
                dif += a.iter().zip(b).map(|(a, b)| f64::from((a - b).abs())).sum::<f64>();
                n += 3;
            }
        }
        let media = dif / n as f64;
        assert!(media < 0.03, "diferença média {media}");
    }

    #[test]
    fn editar_a_principal_muda_o_formato_e_desfazer_volta_os_dois() {
        let (mut s, principal) = demo();
        let v = criar(&mut s, principal, Formato::Vertical).unwrap();
        let antes = quantos(&s, v);
        let t = tick(1.0);
        let ids: Vec<u64> = s.active_sequence().unwrap().video_tracks.iter().flat_map(|t| t.items.iter()).filter(|c| c.start <= t && t < c.end()).map(|c| c.id.0).collect();
        s.execute("edit.clear", json!({"clips": ids})).unwrap();
        assert!(sincronizar(&mut s));
        assert_eq!(quantos(&s, v), quantos(&s, principal), "a cópia some junto");
        assert!(quantos(&s, v) < antes);
        s.execute("edit.undo", json!({})).unwrap();
        assert!(!sincronizar(&mut s), "o passo guardado já estava sincronizado");
        assert_eq!(quantos(&s, v), antes, "Ctrl+Z volta o formato junto");
    }

    #[test]
    fn ajuste_feito_no_formato_fica_e_o_resto_continua_sincronizado() {
        let (mut s, principal) = demo();
        let v = criar(&mut s, principal, Formato::Vertical).unwrap();
        let t = tick(6.5);
        let q = s.active_sequence().unwrap();
        let pip = q.video_tracks.iter().skip(1).flat_map(|tr| &tr.items).find(|c| c.start <= t && t < c.end()).map(|c| c.id).expect("clipe em V2");
        let copia = copia_de(&s, v, pip).unwrap();
        // mexe na cópia dentro do formato
        s.execute("sequence.open", json!({"item": v.0})).unwrap();
        propriedades_clipe::escrever(&mut s, copia, Prop::Posicao, t, Valor::XY(300.0, 400.0), true).unwrap();
        s.execute("sequence.open", json!({"item": principal.0})).unwrap();
        sincronizar(&mut s);
        assert!(tem_ajuste(&s, v, pip), "virou ajuste só do formato");
        // muda o original na principal (posição e duração)
        propriedades_clipe::escrever(&mut s, pip, Prop::Posicao, t, Valor::XY(1700.0, 200.0), true).unwrap();
        crate::edicao::aparar(&mut s, pip, crate::edicao::Borda::Fim, Tick(-tick(1.0).0)).unwrap();
        sincronizar(&mut s);
        let (_, c) = s.project.sequence(v).unwrap().find_item(copia).unwrap();
        let pos = c.effect("motion").unwrap().vec2_at("position", c.effect_time_at(t));
        assert_eq!((pos.x, pos.y), (300.0, 400.0), "a posição do formato ficou");
        let o = s.active_sequence().unwrap().find_item(pip).unwrap().1.clone();
        assert_eq!((c.start, c.duration), (o.start, o.duration), "o tempo continua sincronizado");
    }

    #[test]
    fn reposicionar_so_no_formato_traz_o_pip_para_dentro_do_quadro() {
        let (mut s, principal) = demo();
        let v = criar(&mut s, principal, Formato::Vertical).unwrap();
        let t = tick(6.5);
        let q = s.active_sequence().unwrap();
        let pip = q.video_tracks.iter().skip(1).flat_map(|tr| &tr.items).find(|c| c.start <= t && t < c.end()).map(|c| c.id).expect("clipe em V2");
        propriedades_clipe::escrever(&mut s, pip, Prop::Escala, t, Valor::Um(30.0), true).unwrap();
        propriedades_clipe::escrever(&mut s, pip, Prop::Posicao, t, Valor::XY(1700.0, 200.0), true).unwrap();
        sincronizar(&mut s);
        let n = s.history.undo.len();
        let copia = reposicionar_no_formato(&mut s, v, pip, t).unwrap();
        assert_eq!(s.history.undo.len(), n + 1);
        assert!(tem_ajuste(&s, v, pip));
        let fq = s.project.sequence(v).unwrap();
        let (_, c) = fq.find_item(copia).unwrap();
        let vi = s.source(c.item).unwrap().info().video.clone().unwrap();
        let m = filmcraft_engine::render::motion_matrix(fq, c, (vi.width, vi.height), filmcraft_engine::render::source_par(&s.project, c.item), c.effect_time_at(t));
        for (x, y) in [(0.0, 0.0), (f64::from(vi.width), f64::from(vi.height))] {
            let p = m.apply(filmcraft_geom::Vec2::new(x, y));
            assert!(p.x >= -1.0 && p.x <= 1081.0 && p.y >= -1.0 && p.y <= 1921.0, "dentro do 1080×1920: {p:?}");
        }
        s.execute("edit.undo", json!({})).unwrap();
        assert!(!tem_ajuste(&s, v, pip), "desfazer tira o ajuste");
    }

    #[test]
    fn ajustar_a_legenda_so_no_9_16_refaz_em_pe() {
        let (mut s, principal) = demo();
        let pasta = std::env::temp_dir().join(format!("oz-video-formato-{}", std::process::id()));
        std::fs::create_dir_all(&pasta).unwrap();
        let falas = [("Essa", 1.0, 1.3), ("foi", 1.35, 1.6), ("a", 1.65, 1.7), ("melhor", 1.75, 2.1), ("jogada", 2.15, 2.6)];
        let palavras: Vec<oz_ponte::legendas::Palavra> = falas.iter().map(|(t, a, b)| oz_ponte::legendas::Palavra { texto: (*t).into(), inicio: tick(*a), fim: tick(*b) }).collect();
        let estilo = oz_ponte::legendas::Estilo { palavras_por_bloco: 5, ..Default::default() };
        let (proj, comp, comeco) = oz_ponte::legendas::motion_legendas(1920, 1080, (24, 1), &palavras, &estilo).unwrap();
        let arq = pasta.join("Legendas.ozmotion");
        std::fs::write(&arq, oz_ponte::escrever_arquivo_com(&proj, comp, Some(json!({ oz_ponte::legendas::CHAVE_EXTRA: oz_ponte::legendas::DadosLegendas { palavras, estilo } })))).unwrap();
        let r = s.execute("graphics.newFromFile", json!({"path": arq.to_string_lossy(), "time": comeco.0})).unwrap();
        let legenda = ClipId(r["clip"].as_u64().unwrap());
        let v = criar(&mut s, principal, Formato::Vertical).unwrap();
        let copia = ajustar_motion_no_formato(&mut s, v, legenda, &pasta).unwrap();
        let fq = s.project.sequence(v).unwrap();
        let (_, c) = fq.find_item(copia).unwrap();
        let orig = s.active_sequence().unwrap().find_item(legenda).unwrap().1.item;
        assert_ne!(c.item, orig, "a cópia mostra o motion novo");
        let ItemKind::Media(filmcraft_project::MediaClip { media: filmcraft_project::MediaRef::File { path }, .. }) = &s.project.item(c.item).unwrap().kind else { panic!() };
        let (p2, c2) = oz_ponte::ler_arquivo(&std::fs::read(path).unwrap()).unwrap();
        let comp2 = p2.comp(c2).unwrap();
        assert_eq!((comp2.width, comp2.height), (1080, 1920));
        assert!(comp2.layers.len() >= 3, "em pé, blocos de no máximo 2 palavras: {}", comp2.layers.len());
        let m = filmcraft_engine::render::motion_matrix(fq, c, (1080, 1920), None, c.effect_time_at(c.start));
        let (o, f) = (m.apply(filmcraft_geom::Vec2::new(0.0, 0.0)), m.apply(filmcraft_geom::Vec2::new(1080.0, 1920.0)));
        assert!(o.x.abs() < 1.0 && o.y.abs() < 1.0 && (f.x - 1080.0).abs() < 1.0 && (f.y - 1920.0).abs() < 1.0, "o motion novo cobre o quadro: {o:?} {f:?}");
        // mexer na legenda da principal não desfaz o ajuste do formato
        crate::edicao::mover(&mut s, legenda, tick(1.5), None).unwrap();
        sincronizar(&mut s);
        let (_, c) = s.project.sequence(v).unwrap().find_item(copia).unwrap();
        assert_ne!(c.item, orig);
        assert_eq!(c.start, s.active_sequence().unwrap().find_item(legenda).unwrap().1.start, "o tempo segue a principal");
        let _ = std::fs::remove_dir_all(pasta);
    }

    #[test]
    fn formato_antigo_aninhado_vira_sincronizado_com_a_mesma_janela() {
        let (mut s, principal) = demo();
        // como os formatos eram criados antes (a principal inteira aninhada, janela deslocada)
        s.execute("file.newSequence", json!({"name": "Antigo 9:16", "width": 1080, "height": 1920, "fps": 24, "video": 1, "audio": 1})).unwrap();
        let v = s.state.active_sequence.unwrap();
        s.execute("sequence.nestSequences", json!({"on": true})).unwrap();
        s.execute("timeline.place", json!({"item": principal.0, "track": "V1", "audioTrack": "A1", "time": 0, "insert": false})).unwrap();
        let clip = aninhado_antigo(&s.project, v).unwrap().0;
        let k = 1920.0 / 1080.0;
        propriedades_clipe::escrever(&mut s, clip, Prop::Escala, Tick::ZERO, Valor::Um(k * 100.0), true).unwrap();
        propriedades_clipe::escrever(&mut s, clip, Prop::Posicao, Tick::ZERO, Valor::XY(540.0 + 200.0 * k, 960.0), true).unwrap();
        s.execute("sequence.open", json!({"item": principal.0})).unwrap();
        assert_eq!(principal_de(&s, v), Some(principal));
        assert!(sincronizar(&mut s));
        assert!(aninhado_antigo(&s.project, v).is_none(), "a principal aninhada saiu");
        assert_eq!(quantos(&s, v), quantos(&s, principal));
        let [x0, _, x1, _] = janela(&s, v, Tick::ZERO).unwrap();
        assert!(((x0 + x1) / 2.0 - 760.0).abs() < 2.0, "janela 200 px à esquerda do meio: {}", (x0 + x1) / 2.0);
    }

    #[test]
    fn seguir_caminho_anima_a_janela() {
        let (mut s, principal) = demo();
        let v = criar(&mut s, principal, Formato::Vertical).unwrap();
        seguir_caminho(&mut s, v, &[(tick(0.0), [400.0, 540.0]), (tick(4.0), [1500.0, 540.0])]).unwrap();
        let c = |s: &Session, t: f64| {
            let [a, _, b, _] = janela(s, v, tick(t)).unwrap();
            (a + b) / 2.0
        };
        assert!((c(&s, 0.0) - 400.0).abs() < 1.0 && (c(&s, 2.0) - 950.0).abs() < 1.0 && (c(&s, 4.0) - 1500.0).abs() < 1.0);
    }
}
