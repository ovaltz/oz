//! Edição na timeline principal, sempre pelos comandos do FilmCraft: assim todo passo entra no
//! histórico (desfazer/refazer) e clipes ligados (vídeo + áudio do mesmo arquivo) andam juntos.
//! Sem interface, para poder ser testado sozinho.

use filmcraft_engine::Session;
use filmcraft_project::ClipId;
use filmcraft_time::Tick;
use serde_json::json;

pub type Resultado = Result<(), String>;

fn exec(s: &mut Session, cmd: &str, p: serde_json::Value) -> Resultado {
    s.execute(cmd, p).map(|_| ()).map_err(|e| e.to_string())
}

/// Seleciona clipes também do lado do FilmCraft (alguns comandos agem "na seleção").
pub fn selecionar(s: &mut Session, clipes: &[ClipId]) -> Resultado {
    let ids: Vec<u64> = clipes.iter().map(|c| c.0).collect();
    exec(s, "timeline.select", json!({"clips": ids, "add": false, "toggle": false}))
}

/// Move um clipe para começar em `inicio`, opcionalmente para outra trilha ("V2", "A1"…).
/// Os clipes ligados a ele vão junto.
pub fn mover(s: &mut Session, clipe: ClipId, inicio: Tick, trilha: Option<&str>) -> Resultado {
    // o FilmCraft sempre pede a trilha de destino, mesmo quando ela não muda
    let trilha = match trilha {
        Some(t) => t.to_string(),
        None => trilha_do_clipe(s, clipe).ok_or("clipe não encontrado")?,
    };
    // o grupo anda junto (mesmo deslocamento, cada um na sua trilha), num passo só
    let antes = s.active_sequence().and_then(|q| q.find_item(clipe)).map(|(_, i)| i.start).ok_or("clipe não encontrado")?;
    let delta = inicio.0.max(0) - antes.0;
    let mut moves = vec![json!({"clip": clipe.0, "time": inicio.0.max(0), "track": trilha})];
    for outro in membros_do_grupo(s, clipe).into_iter().filter(|c| *c != clipe) {
        let (Some(t), Some(ini)) = (trilha_do_clipe(s, outro), s.active_sequence().and_then(|q| q.find_item(outro)).map(|(_, i)| i.start)) else { continue };
        moves.push(json!({"clip": outro.0, "time": (ini.0 + delta).max(0), "track": t}));
    }
    exec(s, "timeline.move", json!({"moves": moves, "insert": false, "linked": true}))
}

/// Os clipes do mesmo grupo (o próprio clipe incluído; sem grupo, só ele).
pub fn membros_do_grupo(s: &Session, clipe: ClipId) -> Vec<ClipId> {
    let Some(q) = s.active_sequence() else { return vec![clipe] };
    let Some(g) = q.find_item(clipe).and_then(|(_, i)| i.group) else { return vec![clipe] };
    q.all_tracks().flat_map(|t| t.items.iter()).filter(|i| i.group == Some(g)).map(|i| i.id).collect()
}

/// Agrupa os clipes (precisa de dois ou mais).
pub fn agrupar(s: &mut Session, clipes: &[ClipId]) -> Resultado {
    if clipes.len() < 2 {
        return Err("Escolha dois ou mais clipes (Shift + clique) para agrupar.".into());
    }
    selecionar(s, clipes)?;
    exec(s, "clip.group", json!({}))
}

/// Desfaz o grupo dos clipes (e de quem está no mesmo grupo).
pub fn desagrupar(s: &mut Session, clipes: &[ClipId]) -> Resultado {
    let mut todos: Vec<ClipId> = clipes.iter().flat_map(|c| membros_do_grupo(s, *c)).collect();
    todos.sort();
    todos.dedup();
    selecionar(s, &todos)?;
    exec(s, "clip.ungroup", json!({}))
}

/// Sigla da trilha em que o clipe está ("V1", "A2"…).
pub fn trilha_do_clipe(s: &Session, clipe: ClipId) -> Option<String> {
    let seq = s.active_sequence()?;
    crate::modelo::trilhas(&s.project, seq).into_iter().find(|t| t.clipes.iter().any(|c| c.id == clipe)).map(|t| t.sigla)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Borda {
    Inicio,
    Fim,
}

/// Puxa a borda de um clipe: `delta` positivo empurra para a direita.
pub fn aparar(s: &mut Session, clipe: ClipId, borda: Borda, delta: Tick) -> Resultado {
    if delta.0 == 0 {
        return Ok(());
    }
    if borda == Borda::Fim
        && let Some(r) = esticar_motion_do_clipe(s, clipe, delta)
    {
        return r;
    }
    if borda == Borda::Inicio
        && let Some(r) = esticar_motion_pelo_comeco(s, clipe, delta)
    {
        return r;
    }
    let edge = if borda == Borda::Inicio { "in" } else { "out" };
    exec(s, "timeline.trim", json!({"clip": clipe.0, "edge": edge, "mode": "regular", "delta": delta.0}))
}

/// Puxar o fim de um clipe de motion além da duração do motion (ou encolher um que vai até o
/// fim): o motion inteiro ganha a duração nova, com a saída no fim novo e a entrada no lugar
/// (`oz_ponte::barras::esticar_motion`). Grava numa cópia do arquivo e troca a mídia do item
/// (`media.replaceFootage`, que relê a duração), para o Ctrl+Z voltar ao arquivo antigo.
/// `None` quando não é o caso (aí é o aparar normal).
fn esticar_motion_do_clipe(s: &mut Session, clipe: ClipId, delta: Tick) -> Option<Resultado> {
    let q = s.active_sequence()?;
    let (_, c) = q.find_item(clipe)?;
    let (item, src_in, dur, speed) = (c.item, c.source_in, c.duration, c.speed.abs().max(0.01));
    let arq = crate::modelo::caminho_motion(&s.project, item)?;
    let media_dur = s.project.item(item)?.duration();
    let fim_media = src_in.0 + (dur.0 as f64 * speed) as i64;
    let novo_fim = src_in.0 + ((dur.0 + delta.0).max(1) as f64 * speed) as i64;
    let quadro = crate::regua::tick(1.0 / 30.0).0;
    let encostado = (media_dur.0 - fim_media).abs() <= quadro;
    if novo_fim <= media_dur.0 && !(encostado && delta.0 < 0) {
        return None;
    }
    let bytes = std::fs::read(&arq).ok()?;
    let (mut p, comp) = oz_ponte::ler_arquivo(&bytes).ok()?;
    let extras = oz_ponte::ler_extras(&bytes);
    let ficou = oz_ponte::barras::esticar_motion(&mut p, comp, Tick(novo_fim))?;
    if (ficou.0 - media_dur.0).abs() < quadro / 2 {
        return None;
    }
    let novo = crate::projeto::livre(std::path::Path::new(&arq));
    if let Err(e) = std::fs::write(&novo, oz_ponte::escrever_arquivo_com(&p, comp, extras)) {
        return Some(Err(format!("Não consegui gravar o motion esticado: {e}")));
    }
    if let Err(e) = exec(s, "media.replaceFootage", json!({"item": item.0, "path": novo.to_string_lossy()})) {
        return Some(Err(e));
    }
    // o clipe vai até onde o motion vai agora (encolher pode ter parado antes, para a saída caber)
    let alvo = ((ficou.0 - src_in.0) as f64 / speed) as i64;
    let d = (dur.0 + delta.0).min(alvo) - dur.0;
    if d == 0 {
        return Some(Ok(()));
    }
    Some(exec(s, "timeline.trim", json!({"clip": clipe.0, "edge": "out", "mode": "regular", "delta": d})))
}

/// Puxar o COMEÇO de um clipe de motion para antes do começo do motion: o motion ganha o tempo
/// que faltou (a entrada fica no começo novo, a saída no fim), o clipe começa antes e termina no
/// mesmo lugar. Um passo só no Ctrl+Z. `None` quando não é o caso (aparar normal).
fn esticar_motion_pelo_comeco(s: &mut Session, clipe: ClipId, delta: Tick) -> Option<Resultado> {
    if delta.0 >= 0 {
        return None;
    }
    let q = s.active_sequence()?;
    let (_, c) = q.find_item(clipe)?;
    let (item, src_in, dur, inicio, speed) = (c.item, c.source_in, c.duration, c.start, c.speed.abs().max(0.01));
    let arq = crate::modelo::caminho_motion(&s.project, item)?;
    let falta = -(src_in.0 + (delta.0 as f64 * speed) as i64);
    if falta <= 0 {
        return None;
    }
    let novo_inicio = Tick((inicio.0 + delta.0).max(0));
    let delta = Tick(novo_inicio.0 - inicio.0);
    if delta.0 == 0 {
        return Some(Ok(()));
    }
    // o resto da timeline antes do clipe precisa estar livre
    let trilha = q.find_item(clipe).map(|(t, _)| t)?;
    let ocupado = q.track(trilha).is_some_and(|t| t.items.iter().any(|i| i.id != clipe && i.end() > novo_inicio && i.start < inicio));
    if ocupado {
        return Some(Err("Tem outro clipe encostado antes: afaste-o para esticar o motion pelo começo.".into()));
    }
    let media_dur = s.project.item(item)?.duration();
    let bytes = std::fs::read(&arq).ok()?;
    let (mut p, comp) = oz_ponte::ler_arquivo(&bytes).ok()?;
    let extras = oz_ponte::ler_extras(&bytes);
    let falta = -(src_in.0 + (delta.0 as f64 * speed) as i64);
    let ficou = oz_ponte::barras::esticar_motion(&mut p, comp, Tick(media_dur.0 + falta))?;
    let novo = crate::projeto::livre(std::path::Path::new(&arq));
    if let Err(e) = std::fs::write(&novo, oz_ponte::escrever_arquivo_com(&p, comp, extras)) {
        return Some(Err(format!("Não consegui gravar o motion esticado: {e}")));
    }
    let ganho = ((ficou.0 - media_dur.0) as f64 / speed) as i64;
    let trilha_sigla = trilha_do_clipe(s, clipe);
    Some(
        s.edit_group("Esticar motion", |s| {
            s.execute("media.replaceFootage", json!({"item": item.0, "path": novo.to_string_lossy()}))?;
            // o clipe vai para o começo novo e cresce o que o motion ganhou: o fim fica no lugar
            let t = trilha_sigla.clone().unwrap_or_default();
            s.execute("timeline.move", json!({"moves": [{"clip": clipe.0, "time": novo_inicio.0, "track": t}], "insert": false, "linked": true}))?;
            s.execute("timeline.trim", json!({"clip": clipe.0, "edge": "out", "mode": "regular", "delta": ganho.min(-delta.0)}))?;
            Ok(())
        })
        .map_err(|e| {
            // nada mudou na timeline: o motion novo não serve para nada
            let _ = std::fs::remove_file(&novo);
            e.to_string()
        })
        .map(|_| {
            let _ = dur;
        }),
    )
}

/// Navalha: corta em `t`. Com um clipe, só ele (e os ligados); sem, todas as trilhas.
pub fn cortar(s: &mut Session, t: Tick, clipe: Option<ClipId>) -> Resultado {
    match clipe {
        Some(c) => exec(s, "timeline.razor", json!({"time": t.0, "clip": c.0})),
        None => exec(s, "sequence.addEditAllTracks", json!({"time": t.0})),
    }
}

/// Apaga clipes. Com `fechar_buraco`, o que vem depois encosta (ripple delete).
pub fn apagar(s: &mut Session, clipes: &[ClipId], fechar_buraco: bool) -> Resultado {
    let ids: Vec<u64> = clipes.iter().map(|c| c.0).collect();
    exec(s, if fechar_buraco { "edit.rippleDelete" } else { "edit.clear" }, json!({"clips": ids}))
}

pub fn desfazer(s: &mut Session) -> Resultado {
    exec(s, "edit.undo", json!({}))
}

pub fn refazer(s: &mut Session) -> Resultado {
    exec(s, "edit.redo", json!({}))
}

/// Ímã: se `t` estiver perto (até `tolerancia`) de algum alvo (cursor, bordas de outros clipes,
/// começo do vídeo), gruda nele. Devolve o tempo final e o alvo usado, para desenhar a guia.
pub fn imantar(t: Tick, alvos: &[Tick], tolerancia: Tick) -> (Tick, Option<Tick>) {
    alvos
        .iter()
        .map(|a| (*a, (a.0 - t.0).abs()))
        .filter(|(_, d)| *d <= tolerancia.0)
        .min_by_key(|(_, d)| *d)
        .map_or((t, None), |(a, _)| (a, Some(a)))
}

/// Importa um arquivo e põe no cursor, como a pessoa espera: vídeo com som entra com a imagem e o
/// som ligados (imagem acima do que já está ali, som na primeira trilha de áudio livre); só áudio
/// vai para uma trilha de áudio; imagem e `.ozmotion` viram camada por cima. Trilhas novas são
/// criadas quando não há lugar. Devolve `{"clip": <id da imagem ou do som>}`.
pub fn importar(s: &mut Session, caminho: &str, t: Tick) -> Result<serde_json::Value, String> {
    use filmcraft_project::ItemId;
    if caminho.to_ascii_lowercase().ends_with(".ozmotion") {
        return s.execute("graphics.newFromFile", json!({"path": caminho, "time": t.0})).map_err(|e| e.to_string());
    }
    let r = s.execute("file.import", json!({"paths": [caminho]})).map_err(|e| e.to_string())?;
    let item = r["items"].as_array().and_then(|a| a.first()).and_then(|v| v.as_u64()).map(ItemId).ok_or_else(|| {
        r["errors"].as_array().and_then(|e| e.first()).and_then(|v| v.as_str()).unwrap_or("o arquivo não pôde ser lido").to_string()
    })?;
    let (imagem, som) = s.project.source_streams(item);
    if imagem && !som {
        // imagem parada ou vídeo mudo: camada por cima, no tamanho da própria imagem
        let _ = s.execute("project.delete", json!({"items": [item.0]}));
        return s.execute("graphics.newFromFile", json!({"path": caminho, "time": t.0})).map_err(|e| e.to_string());
    }
    colocar_item(s, item, t)
}

/// Só traz o arquivo para o painel Mídia, sem pôr na timeline (como no Premiere, CapCut e After:
/// para a timeline a mídia vai quando a pessoa arrasta ou dá dois cliques). Devolve o item.
pub fn importar_para_midia(s: &mut Session, caminho: &str) -> Result<filmcraft_project::ItemId, String> {
    let r = s.execute("file.import", json!({"paths": [caminho]})).map_err(|e| e.to_string())?;
    r["items"].as_array().and_then(|a| a.first()).and_then(|v| v.as_u64()).map(filmcraft_project::ItemId).ok_or_else(|| {
        r["errors"].as_array().and_then(|e| e.first()).and_then(|v| v.as_str()).unwrap_or("o arquivo não pôde ser lido").to_string()
    })
}

/// Põe um item da Mídia em `t`, de preferência na trilha `sigla` ("V2", "A1"…), que é onde a
/// pessoa soltou o arraste. A trilha só vale se for do tipo certo (imagem em trilha de vídeo, só
/// som em trilha de áudio) e estiver livre nesse trecho; senão vai para a primeira trilha do tipo
/// livre (ou uma nova). O som de um vídeo vai para a primeira trilha de áudio livre.
pub fn colocar_item_em(s: &mut Session, item: filmcraft_project::ItemId, t: Tick, sigla: Option<&str>) -> Result<serde_json::Value, String> {
    let t = Tick(t.0.max(0));
    let (imagem, _) = s.project.source_streams(item);
    let dur = s.project.item(item).map(|i| i.duration()).unwrap_or(Tick::ZERO);
    let fim = Tick(t.0.saturating_add(dur.0.max(1)));
    let q = s.active_sequence().ok_or("sem sequência")?;
    let ocupada = |tr: &filmcraft_project::Track| tr.items.iter().any(|i| i.start < fim && i.start + i.duration > t);
    let pedida = |letra: char, trilhas: &[filmcraft_project::Track]| -> Option<serde_json::Value> {
        let sg = sigla?;
        let mut c = sg.chars();
        if c.next()?.to_ascii_uppercase() != letra {
            return None;
        }
        let n: usize = c.as_str().parse().ok()?;
        let tr = trilhas.get(n.checked_sub(1)?)?;
        (!ocupada(tr)).then(|| json!(tr.id.0))
    };
    let livre = |trilhas: &[filmcraft_project::Track]| trilhas.iter().find(|tr| !ocupada(tr)).map(|tr| json!(tr.id.0)).unwrap_or(json!("new"));
    let trilha_v = pedida('V', &q.video_tracks).unwrap_or_else(|| livre(&q.video_tracks));
    let trilha_a = if imagem { livre(&q.audio_tracks) } else { pedida('A', &q.audio_tracks).unwrap_or_else(|| livre(&q.audio_tracks)) };
    let mut p = json!({"item": item.0, "time": t.0, "audioTrack": trilha_a});
    if imagem {
        p["track"] = trilha_v;
    } else {
        p["video"] = json!(false);
    }
    let r = s.execute("timeline.place", p).map_err(|e| e.to_string())?;
    let clip = r["clips"].as_array().and_then(|c| c.first()).cloned().unwrap_or(serde_json::Value::Null);
    Ok(json!({"clip": clip, "clips": r["clips"]}))
}

/// Move vários clipes juntos, cada um na sua trilha, `delta` para a direita (negativo: esquerda),
/// num passo só do Ctrl+Z. Nenhum passa do começo do vídeo.
pub fn mover_varios(s: &mut Session, clipes: &[ClipId], delta: Tick) -> Resultado {
    let Some(q) = s.active_sequence() else { return Err("sem sequência".into()) };
    let mut todos: Vec<ClipId> = clipes.to_vec();
    todos.sort();
    todos.dedup();
    let inicios: Vec<(ClipId, Tick)> = todos.iter().filter_map(|c| q.find_item(*c).map(|(_, i)| (*c, i.start))).collect();
    if inicios.is_empty() || delta.0 == 0 {
        return Ok(());
    }
    // o grupo inteiro para no começo do vídeo (ninguém fica em tempo negativo)
    let menor = inicios.iter().map(|(_, t)| t.0).min().unwrap_or(0);
    let delta = delta.0.max(-menor);
    let mut moves = Vec::new();
    for (c, ini) in inicios {
        let Some(tr) = trilha_do_clipe(s, c) else { continue };
        moves.push(json!({"clip": c.0, "time": ini.0 + delta, "track": tr}));
    }
    exec(s, "timeline.move", json!({"moves": moves, "insert": false, "linked": true}))
}

/// Põe no cursor um item que já está no projeto (aba Mídia): imagem e som ligados, a imagem
/// acima do que já aparece no trecho e o som na primeira trilha de áudio livre.
pub fn colocar_item(s: &mut Session, item: filmcraft_project::ItemId, t: Tick) -> Result<serde_json::Value, String> {
    let (imagem, _) = s.project.source_streams(item);
    let dur = s.project.item(item).map(|i| i.duration()).unwrap_or(Tick::ZERO);
    let (fim, q) = (Tick(t.0.saturating_add(dur.0)), s.active_sequence().ok_or("sem sequência")?);
    let ocupada = |tr: &filmcraft_project::Track| tr.items.iter().any(|i| i.start < fim && i.start + i.duration > t);
    // imagem: a primeira trilha acima de tudo que já aparece nesse trecho
    let trilha_v = match q.video_tracks.iter().rposition(ocupada) {
        Some(k) => q.video_tracks.get(k + 1),
        None => q.video_tracks.first(),
    }
    .map(|tr| json!(tr.id.0))
    .unwrap_or(json!("new"));
    let trilha_a = q.audio_tracks.iter().find(|tr| !ocupada(tr)).map(|tr| json!(tr.id.0)).unwrap_or(json!("new"));
    let mut p = json!({"item": item.0, "time": t.0, "audioTrack": trilha_a});
    if imagem {
        p["track"] = trilha_v;
    } else {
        p["video"] = json!(false);
    }
    let r = s.execute("timeline.place", p).map_err(|e| e.to_string())?;
    let clip = r["clips"].as_array().and_then(|c| c.first()).cloned().unwrap_or(serde_json::Value::Null);
    Ok(json!({"clip": clip, "clips": r["clips"]}))
}

/// Música que abaixa sozinha na fala: a música vira "Music" no Essential Sound, abaixa sob
/// qualquer outro som sem tipo ou de fala, e os keyframes de volume são gerados pelo FilmCraft.
/// Desligar deixa o volume reto de novo.
pub fn abaixar_na_fala(s: &mut Session, musica: ClipId, ligar: bool, quanto_db: f64) -> Resultado {
    let e = |e: filmcraft_engine::EngineError| e.to_string();
    let tipo = s.active_sequence().and_then(|q| q.find_item(musica)).and_then(|(_, it)| it.essential.as_ref().map(|x| x.kind));
    if tipo != Some(filmcraft_project::essential::AudioType::Music) {
        s.execute("essentialSound.setType", json!({"clips": [musica.0], "type": "music"})).map_err(e)?;
    }
    if !ligar {
        return desligar_abaixar(s, musica);
    }
    s.execute(
        "essentialSound.set",
        json!({"clips": [musica.0], "values": {"ducking.enabled": true, "ducking.againstUntyped": true, "ducking.reduceDb": quanto_db.min(-1.0), "ducking.fadeS": 0.5}}),
    )
    .map_err(e)?;
    s.execute("essentialSound.generateDucking", json!({"clips": [musica.0]})).map_err(e)?;
    Ok(())
}

/// Volta o volume da música ao de antes do ducking e desliga. O volume de antes: o maior
/// keyframe quando eles variam; quando são todos iguais (abaixou o tempo todo), esse valor menos
/// a redução que estava ligada; sem keyframes, nada tinha abaixado.
fn desligar_abaixar(s: &mut Session, musica: ClipId) -> Resultado {
    let e = |e: filmcraft_engine::EngineError| e.to_string();
    let Some((_, it)) = s.active_sequence().and_then(|q| q.find_item(musica)) else { return Ok(()) };
    let reducao = it.essential.as_ref().filter(|x| x.ducking.enabled).map_or(0.0, |x| x.ducking.reduce_db);
    let nivel = it.effect("volume").and_then(|ef| ef.param("level")).cloned();
    s.execute("essentialSound.set", json!({"clips": [musica.0], "key": "ducking.enabled", "value": false})).map_err(e)?;
    let Some(nivel) = nivel.filter(|n| n.is_animated()) else { return Ok(()) };
    let vals: Vec<f64> = nivel.keyframes.iter().filter_map(|k| k.value.as_f64()).collect();
    let (min, max) = vals.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| (a.min(*v), b.max(*v)));
    let base = if max - min > 0.01 { max } else { max - reducao };
    // tira a animação do volume e põe o valor de antes
    s.execute("effects.toggleAnimation", json!({"clip": musica.0, "effect": "volume", "param": "level", "mask": null})).map_err(e)?;
    s.execute("effects.setParam", json!({"clip": musica.0, "effect": "volume", "param": "level", "value": base, "begin": true, "merge": true, "mask": null})).map_err(e)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modelo::{self, Clipe, Tipo};
    use crate::regua::tick;

    fn demo() -> Session {
        let mut s = oz_motor::nova_sessao();
        s.execute("file.openDemoProject", json!({})).unwrap();
        s
    }

    fn clipes(s: &Session) -> Vec<(String, Clipe)> {
        let seq = s.active_sequence().unwrap();
        modelo::trilhas(&s.project, seq).into_iter().flat_map(|t| t.clipes.into_iter().map(move |c| (t.sigla.clone(), c))).collect()
    }

    fn achar(s: &Session, id: ClipId) -> Option<(String, Clipe)> {
        clipes(s).into_iter().find(|(_, c)| c.id == id)
    }

    /// Um clipe de vídeo da V2 (sozinho na trilha, então há espaço para mexer).
    fn clipe_v2(s: &Session) -> Clipe {
        clipes(s).into_iter().find(|(t, c)| t == "V2" && c.tipo == Tipo::Video).unwrap().1
    }

    #[test]
    fn mover_muda_o_inicio_e_desfazer_volta() {
        let mut s = demo();
        let c = clipe_v2(&s);
        let novo = Tick(c.inicio.0 + tick(2.0).0);
        mover(&mut s, c.id, novo, None).unwrap();
        assert_eq!(achar(&s, c.id).unwrap().1.inicio, novo);
        desfazer(&mut s).unwrap();
        assert_eq!(achar(&s, c.id).unwrap().1.inicio, c.inicio);
        refazer(&mut s).unwrap();
        assert_eq!(achar(&s, c.id).unwrap().1.inicio, novo);
    }

    /// Um item de mídia do exemplo que tem imagem (vídeo).
    fn item_video(s: &Session) -> filmcraft_project::ItemId {
        let mut v: Vec<_> = s.project.items.iter().filter(|(_, i)| matches!(i.kind, filmcraft_project::ItemKind::Media(_))).map(|(id, _)| *id).collect();
        v.sort();
        v.into_iter().find(|id| s.project.source_streams(*id).0).expect("o exemplo tem vídeo")
    }

    #[test]
    fn colocar_item_em_usa_a_trilha_e_o_tempo_onde_soltou() {
        let mut s = demo();
        let item = item_video(&s);
        // bem depois de tudo, na V3: trilha livre e do tipo certo
        let fim = clipes(&s).iter().map(|(_, c)| c.fim.0).max().unwrap();
        let t = Tick(fim + tick(5.0).0);
        let r = colocar_item_em(&mut s, item, t, Some("V3")).unwrap();
        let id = ClipId(r["clip"].as_u64().unwrap());
        let (tr, c) = achar(&s, id).unwrap();
        assert_eq!(tr, "V3");
        assert!((c.inicio.0 - t.0).abs() <= tick(1.0 / 23.0).0, "no tempo pedido (encaixado no quadro)");
        desfazer(&mut s).unwrap();
        assert!(achar(&s, id).is_none(), "Ctrl+Z tira");
    }

    #[test]
    fn colocar_item_em_trilha_de_audio_vai_para_a_de_video() {
        let mut s = demo();
        let item = item_video(&s);
        let fim = clipes(&s).iter().map(|(_, c)| c.fim.0).max().unwrap();
        let t = Tick(fim + tick(5.0).0);
        let r = colocar_item_em(&mut s, item, t, Some("A1")).unwrap();
        let id = ClipId(r["clip"].as_u64().unwrap());
        assert!(achar(&s, id).unwrap().0.starts_with('V'), "imagem não entra em trilha de áudio");
    }

    #[test]
    fn mover_varios_anda_todos_juntos_num_passo() {
        let mut s = demo();
        let todos = clipes(&s);
        let a = todos.iter().find(|(t, _)| t == "V2").unwrap().1.clone();
        let b = todos.iter().find(|(t, c)| t == "V1" && c.id != a.id).unwrap().1.clone();
        mover_varios(&mut s, &[a.id, b.id], tick(30.0)).unwrap();
        let (a2, b2) = (achar(&s, a.id).unwrap(), achar(&s, b.id).unwrap());
        assert_eq!(a2.1.inicio.0 - a.inicio.0, tick(30.0).0);
        assert_eq!(b2.1.inicio.0 - b.inicio.0, tick(30.0).0);
        assert_eq!((a2.0.as_str(), b2.0.as_str()), ("V2", "V1"), "cada um fica na sua trilha");
        desfazer(&mut s).unwrap();
        assert_eq!(achar(&s, a.id).unwrap().1.inicio, a.inicio, "um Ctrl+Z volta tudo");
        assert_eq!(achar(&s, b.id).unwrap().1.inicio, b.inicio);
    }

    /// BUG-0010: o clipe de motion não esticava além da duração do motion.
    #[test]
    fn esticar_clipe_de_motion_estica_o_motion() {
        let mut s = oz_motor::nova_sessao();
        s.execute("file.newSequence", json!({"name": "T", "width": 1920, "height": 1080, "fps": 30, "video": 2, "audio": 1})).unwrap();
        let pasta = std::env::temp_dir().join(format!("oz-esticar-{}", std::process::id()));
        std::fs::create_dir_all(&pasta).unwrap();
        let arq = pasta.join("Forma.ozmotion");
        let (mut p, comp) = oz_ponte::formas::motion_forma(1920, 1080, (30, 1), 3.0, oz_ponte::formas::TipoForma::Retangulo);
        let m = oz_ponte::timeline_motion::MapaTempo { inicio_clipe: Tick(0), corte_inicio: Tick(0), duracao: tick(3.0) };
        let saida_antes = *oz_ponte::propriedades::keys(&p, comp, 0, oz_ponte::propriedades::Prop::Opacidade, &m).iter().chain(oz_ponte::propriedades::keys(&p, comp, 0, oz_ponte::propriedades::Prop::Escala, &m).iter()).max().unwrap_or(&Tick(0));
        let _ = &mut p;
        std::fs::write(&arq, oz_ponte::escrever_arquivo(&p, comp)).unwrap();
        let r = s.execute("graphics.newFromFile", json!({"path": arq.to_string_lossy(), "time": 0})).unwrap();
        let id = ClipId(r["clip"].as_u64().unwrap());
        let c = achar(&s, id).unwrap().1;
        assert!((c.fim.0 - c.inicio.0 - tick(3.0).0).abs() <= tick(0.04).0, "começa com 3 s");
        aparar(&mut s, id, Borda::Fim, tick(5.0)).unwrap();
        let c = achar(&s, id).unwrap().1;
        assert!((c.fim.0 - c.inicio.0 - tick(8.0).0).abs() <= tick(0.04).0, "o clipe fica com 8 s: {}", crate::regua::seg(Tick(c.fim.0 - c.inicio.0)));
        // o arquivo novo tem 8 s e a saída foi para o fim
        let novo = crate::modelo::caminho_motion(&s.project, c.item).unwrap();
        let (p2, comp2) = oz_ponte::ler_arquivo(&std::fs::read(&novo).unwrap()).unwrap();
        assert!((p2.comp(comp2).unwrap().duration.0 - tick(8.0).0).abs() <= tick(0.04).0);
        if saida_antes.0 > tick(1.5).0 {
            let m8 = oz_ponte::timeline_motion::MapaTempo { duracao: tick(8.0), ..m };
            let saida = *oz_ponte::propriedades::keys(&p2, comp2, 0, oz_ponte::propriedades::Prop::Opacidade, &m8).iter().chain(oz_ponte::propriedades::keys(&p2, comp2, 0, oz_ponte::propriedades::Prop::Escala, &m8).iter()).max().unwrap();
            assert!((saida.0 - saida_antes.0 - tick(5.0).0).abs() <= tick(0.04).0, "a saída acontece no fim novo");
        }
        desfazer(&mut s).unwrap();
        desfazer(&mut s).unwrap();
        let c = achar(&s, id).unwrap().1;
        assert!((c.fim.0 - c.inicio.0 - tick(3.0).0).abs() <= tick(0.04).0, "Ctrl+Z volta");
    }

    #[test]
    fn esticar_motion_pelo_comeco_mantem_o_fim() {
        let mut s = oz_motor::nova_sessao();
        s.execute("file.newSequence", json!({"name": "T", "width": 1920, "height": 1080, "fps": 30, "video": 2, "audio": 1})).unwrap();
        let pasta = std::env::temp_dir().join(format!("oz-esticar-comeco-{}", std::process::id()));
        std::fs::create_dir_all(&pasta).unwrap();
        let arq = pasta.join("Forma.ozmotion");
        let (p, comp) = oz_ponte::formas::motion_forma(1920, 1080, (30, 1), 3.0, oz_ponte::formas::TipoForma::Retangulo);
        std::fs::write(&arq, oz_ponte::escrever_arquivo(&p, comp)).unwrap();
        let r = s.execute("graphics.newFromFile", json!({"path": arq.to_string_lossy(), "time": tick(5.0).0})).unwrap();
        let id = ClipId(r["clip"].as_u64().unwrap());
        let antes = achar(&s, id).unwrap().1;
        aparar(&mut s, id, Borda::Inicio, Tick(-tick(2.0).0)).unwrap();
        let c = achar(&s, id).unwrap().1;
        assert!((c.inicio.0 - tick(3.0).0).abs() <= tick(0.04).0, "começa 2 s antes: {}", crate::regua::seg(c.inicio));
        assert!((c.fim.0 - antes.fim.0).abs() <= tick(0.04).0, "o fim fica no lugar");
        desfazer(&mut s).unwrap();
        let c = achar(&s, id).unwrap().1;
        assert_eq!((c.inicio, c.fim), (antes.inicio, antes.fim), "um Ctrl+Z volta tudo");
    }

    #[test]
    fn mover_para_outra_trilha() {
        let mut s = demo();
        let c = clipe_v2(&s);
        mover(&mut s, c.id, c.inicio, Some("V3")).unwrap();
        assert_eq!(achar(&s, c.id).unwrap().0, "V3");
    }

    #[test]
    fn aparar_encurta_pelo_fim_e_pelo_comeco() {
        let mut s = demo();
        let c = clipe_v2(&s);
        aparar(&mut s, c.id, Borda::Fim, Tick(-tick(0.5).0)).unwrap();
        let d = achar(&s, c.id).unwrap().1;
        assert_eq!(d.inicio, c.inicio);
        assert!((d.fim.0 - (c.fim.0 - tick(0.5).0)).abs() < tick(0.05).0, "{:?} -> {:?}", c.fim, d.fim);
        aparar(&mut s, c.id, Borda::Inicio, tick(0.5)).unwrap();
        let e = achar(&s, c.id).unwrap().1;
        assert!((e.inicio.0 - (c.inicio.0 + tick(0.5).0)).abs() < tick(0.05).0);
        assert_eq!(e.fim, d.fim, "aparar o começo não mexe no fim");
    }

    #[test]
    fn navalha_divide_o_clipe_em_dois() {
        let mut s = demo();
        let c = clipe_v2(&s);
        let meio = Tick((c.inicio.0 + c.fim.0) / 2);
        let antes = clipes(&s).iter().filter(|(t, _)| t == "V2").count();
        cortar(&mut s, meio, Some(c.id)).unwrap();
        let v2: Vec<Clipe> = clipes(&s).into_iter().filter(|(t, _)| t == "V2").map(|(_, c)| c).collect();
        assert_eq!(v2.len(), antes + 1);
        assert!(v2.iter().any(|c| c.fim.0.abs_diff(meio.0) < tick(0.05).0 as u64));
    }

    #[test]
    fn apagar_tira_o_clipe() {
        let mut s = demo();
        let c = clipe_v2(&s);
        apagar(&mut s, &[c.id], false).unwrap();
        assert!(achar(&s, c.id).is_none());
        desfazer(&mut s).unwrap();
        assert!(achar(&s, c.id).is_some());
    }

    #[test]
    fn ima_gruda_no_alvo_mais_perto() {
        let alvos = [tick(5.0), tick(5.3)];
        assert_eq!(imantar(tick(5.25), &alvos, tick(0.1)), (tick(5.3), Some(tick(5.3))));
        assert_eq!(imantar(tick(5.6), &alvos, tick(0.1)), (tick(5.6), None));
    }
}

/// Copia os clipes (com o áudio ligado) para a área de transferência do FilmCraft.
pub fn copiar(s: &mut Session, clipes: &[ClipId]) -> Resultado {
    selecionar(s, clipes)?;
    exec(s, "edit.copy", json!({}))
}

/// Recorta (copia e tira da timeline).
pub fn recortar(s: &mut Session, clipes: &[ClipId]) -> Resultado {
    selecionar(s, clipes)?;
    exec(s, "edit.cut", json!({}))
}

/// Cola no instante `t` (nas mesmas trilhas de onde veio). Devolve os clipes colados.
pub fn colar(s: &mut Session, t: Tick) -> Result<Vec<ClipId>, String> {
    s.set_playhead(t);
    exec(s, "edit.paste", json!({}))?;
    Ok(s.state.selection.clone())
}

/// Duplica logo depois do último dos clipes. Devolve as cópias.
/// Cola nos clipes os efeitos e ajustes do clipe copiado (Copiar): posição/escala, opacidade,
/// velocidade, volume, cor e os efeitos aplicados ("Colar atributos" do Premiere).
pub fn colar_efeitos(s: &mut Session, clipes: &[ClipId]) -> Resultado {
    if clipes.is_empty() {
        return Ok(());
    }
    exec(s, "edit.pasteAttributes", json!({"clips": clipes.iter().map(|c| c.0).collect::<Vec<_>>()}))
}

pub fn duplicar(s: &mut Session, clipes: &[ClipId]) -> Result<Vec<ClipId>, String> {
    let fim = s.active_sequence().map(|q| clipes.iter().filter_map(|c| q.find_item(*c)).map(|(_, i)| i.end()).max().unwrap_or_default()).unwrap_or_default();
    copiar(s, clipes)?;
    // o colar mantém a distância entre os clipes copiados: o primeiro entra no fim do último
    colar(s, fim)
}

/// Quantos clipes da timeline mostram o mesmo arquivo (motion usado em vários lugares).
pub fn usos_do_item(s: &Session, item: filmcraft_project::ItemId) -> usize {
    s.active_sequence().map(|q| q.video_tracks.iter().flat_map(|t| &t.items).filter(|i| i.item == item).count()).unwrap_or(0)
}

#[cfg(test)]
mod tests_copiar {
    use super::*;

    #[test]
    fn copiar_colar_e_duplicar() {
        let mut s = oz_motor::nova_sessao();
        s.execute("file.openDemoProject", json!({})).unwrap();
        let q = s.active_sequence().unwrap();
        let v2 = q.video_tracks[1].items[0].clone();
        let n0 = q.video_tracks[1].items.len();
        let t = Tick(v2.end().0 + Tick(filmcraft_time::TICKS_PER_SECOND * 3).0);
        copiar(&mut s, &[v2.id]).unwrap();
        let colados = colar(&mut s, t).unwrap();
        assert!(!colados.is_empty());
        let q = s.active_sequence().unwrap();
        assert_eq!(q.video_tracks[1].items.len(), n0 + 1, "colou na mesma trilha");
        let novo = q.find_item(colados[0]).unwrap().1;
        let quadro = filmcraft_time::TICKS_PER_SECOND / 23;
        assert!((novo.start.0 - t.0).abs() <= quadro, "no cursor (encaixado no quadro)");
        assert_eq!(novo.item, v2.item, "mesma mídia");
        // duplicar: logo depois
        let dup = duplicar(&mut s, &[v2.id]).unwrap();
        let q = s.active_sequence().unwrap();
        assert!((q.find_item(dup[0]).unwrap().1.start.0 - v2.end().0).abs() <= quadro, "logo depois");
        assert!(usos_do_item(&s, v2.item) >= 3);
        // recortar tira da timeline
        recortar(&mut s, &[dup[0]]).unwrap();
        assert!(s.active_sequence().unwrap().find_item(dup[0]).is_none());
    }
}

/// Transições oferecidas (id no FilmCraft, nome no OZ). As mais usadas em vídeo curto.
pub const TRANSICOES: [(&str, &str); 15] = [
    ("cross_dissolve", "Dissolver"),
    ("dip_to_black", "Preto"),
    ("dip_to_white", "Branco"),
    ("blur_dissolve", "Desfoque"),
    ("push", "Empurrar"),
    ("slide", "Deslizar"),
    ("film_dissolve", "Filme"),
    ("cross_zoom", "Zoom"),
    ("spin_3d", "Giro"),
    ("iris_round", "Íris"),
    ("linear_wipe", "Cortina"),
    ("directional_blur_transition", "Desfoque de movimento"),
    ("whip", "Chicote"),
    ("flash", "Clarão"),
    ("glitch", "Glitch"),
];

/// Nome na tela de uma transição do FilmCraft.
pub fn nome_transicao(efeito: &str) -> &str {
    TRANSICOES.iter().find(|(id, _)| *id == efeito).map_or(efeito, |(_, n)| *n)
}

/// Um corte entre dois clipes de vídeo encostados na mesma trilha.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Corte {
    pub trilha: usize,
    pub antes: ClipId,
    pub depois: ClipId,
    pub tempo: Tick,
}

/// Os cortes das trilhas de vídeo (índice da trilha no FilmCraft: 0 = V1).
pub fn cortes(s: &Session) -> Vec<Corte> {
    let Some(q) = s.active_sequence() else { return Vec::new() };
    let mut v = Vec::new();
    for (i, t) in q.video_tracks.iter().enumerate() {
        for par in t.items.windows(2) {
            if par[0].end() == par[1].start {
                v.push(Corte { trilha: i, antes: par[0].id, depois: par[1].id, tempo: par[1].start });
            }
        }
    }
    v
}

/// O corte mais perto de `t` numa trilha (`None` = qualquer trilha), até `raio` de distância.
pub fn corte_perto(s: &Session, trilha: Option<usize>, t: Tick, raio: Tick) -> Option<Corte> {
    cortes(s).into_iter().filter(|c| trilha.is_none_or(|i| i == c.trilha)).filter(|c| (c.tempo.0 - t.0).abs() <= raio.0).min_by_key(|c| (c.tempo.0 - t.0).abs())
}

/// Aplica a transição no corte: saída do clipe de antes + entrada do de depois, centrada no corte.
pub fn aplicar_no_corte(s: &mut Session, corte: &Corte, efeito: &str, quadros: i64) -> Resultado {
    let antiga = transicao_do_clipe(s, corte.antes, false).map(|t| t.0);
    let quadros = quadros.clamp(2, 240);
    s.edit_group("Transição", |s| {
        if let Some(id) = antiga {
            s.execute("sequence.removeTransition", json!({"transitions": [id.0]}))?;
        }
        if let Some(id) = transicao_do_clipe(s, corte.depois, true).map(|t| t.0) {
            s.execute("sequence.removeTransition", json!({"transitions": [id.0]}))?;
        }
        s.execute("sequence.applyVideoTransition", json!({"clip": corte.depois.0, "edge": "in", "effect": efeito, "frames": quadros}))?;
        Ok(())
    })
    .map_err(|e| e.to_string())
}

/// Uma transição pelo id: (efeito, duração em quadros, início, fim, de, para).
pub fn transicao_por_id(s: &Session, id: filmcraft_project::TransitionId) -> Option<(String, i64, Tick, Tick, Option<ClipId>, Option<ClipId>)> {
    let q = s.active_sequence()?;
    let taxa = q.settings.frame_rate;
    q.all_tracks().flat_map(|t| t.transitions.iter()).find(|tr| tr.id == id).map(|tr| {
        let quadros = (tr.duration.0 as f64 / taxa.frame_duration().0.max(1) as f64).round() as i64;
        (tr.effect.effect.clone(), quadros, tr.start, tr.end(), tr.from, tr.to)
    })
}

/// Todas as transições de vídeo: (id, início, fim, índice da trilha de vídeo).
pub fn transicoes_video(s: &Session) -> Vec<(filmcraft_project::TransitionId, Tick, Tick, usize)> {
    let Some(q) = s.active_sequence() else { return Vec::new() };
    q.video_tracks.iter().enumerate().flat_map(|(i, t)| t.transitions.iter().map(move |tr| (tr.id, tr.start, tr.end(), i))).collect()
}

pub fn tirar_transicao_id(s: &mut Session, id: filmcraft_project::TransitionId) -> Resultado {
    exec(s, "sequence.removeTransition", json!({"transitions": [id.0]}))
}

/// Troca o tipo ou a duração de uma transição (mantém o lugar).
pub fn mudar_transicao(s: &mut Session, id: filmcraft_project::TransitionId, efeito: &str, quadros: i64) -> Resultado {
    let Some((_, _, _, _, de, para)) = transicao_por_id(s, id) else { return Ok(()) };
    match (de, para) {
        (Some(a), Some(b)) => {
            let corte = Corte { trilha: 0, antes: a, depois: b, tempo: Tick::ZERO };
            aplicar_no_corte(s, &corte, efeito, quadros)
        }
        (None, Some(b)) => aplicar_transicao(s, b, true, efeito, quadros),
        (Some(a), None) => aplicar_transicao(s, a, false, efeito, quadros),
        _ => Ok(()),
    }
}

/// A transição na entrada (`entrada`) ou na saída do clipe: (id, efeito, duração em quadros).
pub fn transicao_do_clipe(s: &Session, clipe: ClipId, entrada: bool) -> Option<(filmcraft_project::TransitionId, String, i64)> {
    let q = s.active_sequence()?;
    let taxa = q.settings.frame_rate;
    q.all_tracks().flat_map(|t| t.transitions.iter()).find(|tr| if entrada { tr.to == Some(clipe) } else { tr.from == Some(clipe) }).map(|tr| {
        let quadros = (tr.duration.0 as f64 / taxa.frame_duration().0.max(1) as f64).round() as i64;
        (tr.id, tr.effect.effect.clone(), quadros)
    })
}

/// Põe (ou troca) a transição na borda do clipe. `quadros` = duração.
pub fn aplicar_transicao(s: &mut Session, clipe: ClipId, entrada: bool, efeito: &str, quadros: i64) -> Resultado {
    let antiga = transicao_do_clipe(s, clipe, entrada).map(|t| t.0);
    let quadros = quadros.clamp(2, 240);
    s.edit_group("Transição", |s| {
        if let Some(id) = antiga {
            s.execute("sequence.removeTransition", json!({"transitions": [id.0]}))?;
        }
        s.execute("sequence.applyVideoTransition", json!({"clip": clipe.0, "edge": if entrada { "in" } else { "out" }, "effect": efeito, "frames": quadros}))?;
        Ok(())
    })
    .map_err(|e| e.to_string())
}

pub fn tirar_transicao(s: &mut Session, clipe: ClipId, entrada: bool) -> Resultado {
    let Some((id, ..)) = transicao_do_clipe(s, clipe, entrada) else { return Ok(()) };
    exec(s, "sequence.removeTransition", json!({"transitions": [id.0]}))
}

/// Volume do silêncio no começo/fim do fade (dB).
const SILENCIO_DB: f64 = -96.0;

/// Os keyframes do volume do clipe: (tempo no clipe, dB), e a duração do clipe.
fn keys_de_volume(s: &Session, clipe: ClipId) -> Option<(Vec<(i64, f64)>, i64, f64)> {
    let (_, it) = s.active_sequence()?.find_item(clipe)?;
    let dur = (it.end() - it.start).0;
    let p = it.effect("volume").and_then(|e| e.params.get("level"));
    // keyframes ficam no tempo da mídia (a partir do source_in): convertidos para o tempo do clipe
    let vel = if it.speed.abs() > 1e-9 { it.speed.abs() } else { 1.0 };
    let ks = p.map(|p| p.keyframes.iter().map(|k| (((k.time.0 - it.source_in.0) as f64 / vel).round() as i64, k.value.as_f64().unwrap_or(0.0))).collect()).unwrap_or_default();
    let estatico = p.map_or(0.0, |p| p.value.as_f64().unwrap_or(0.0));
    Some((ks, dur, estatico))
}

/// Os fades de rampa (entrada, saída) em ticks, se os keyframes forem só os do fade; `None` se
/// o volume tiver outra animação (abaixar na fala, keyframes à mão).
fn rampas(ks: &[(i64, f64)], dur: i64) -> Option<(i64, i64, f64)> {
    if ks.is_empty() {
        return Some((0, 0, f64::NAN));
    }
    let silencio = |v: f64| v <= SILENCIO_DB + 1.0;
    let n = ks.len();
    let fi = if n >= 2 && ks[0].0 == 0 && silencio(ks[0].1) && !silencio(ks[1].1) { ks[1].0 } else { 0 };
    let fo = if n >= 2 && (ks[n - 1].0 - dur).abs() <= 2 && silencio(ks[n - 1].1) && !silencio(ks[n - 2].1) { dur - ks[n - 2].0 } else { 0 };
    let esperado = if fi > 0 { 2 } else { 0 } + if fo > 0 { 2 } else { 0 };
    let base = if fi > 0 { ks[1].1 } else { ks[n.saturating_sub(2)].1 };
    (esperado == n).then_some((fi, fo, base))
}

/// Fade do áudio na borda do clipe (`entrada` = começo), como rampa no volume do PRÓPRIO clipe:
/// o vizinho encostado não muda. `None` tira. Clipe com outra animação de volume (abaixar na
/// fala) cai na transição de áudio de antes.
pub fn fade_audio(s: &mut Session, clipe: ClipId, entrada: bool, segundos: Option<f64>) -> Resultado {
    let antiga = transicao_do_clipe(s, clipe, entrada).map(|t| t.0);
    let fps = s.active_sequence().map_or(30.0, |q| q.settings.frame_rate.num as f64 / q.settings.frame_rate.den.max(1) as f64);
    let Some((ks, dur, estatico)) = keys_de_volume(s, clipe) else { return Err("clipe não encontrado".into()) };
    let Some((fi, fo, base)) = rampas(&ks, dur) else {
        // volume com outra animação: mantém o jeito antigo (transição de áudio)
        return s
            .edit_group("Fade de áudio", |s| {
                if let Some(id) = antiga {
                    s.execute("sequence.removeTransition", json!({"transitions": [id.0]}))?;
                }
                if let Some(seg) = segundos {
                    let quadros = (seg * fps).round().max(2.0) as i64;
                    s.execute("sequence.applyAudioTransition", json!({"clip": clipe.0, "edge": if entrada { "in" } else { "out" }, "effect": "constant_power", "frames": quadros}))?;
                }
                Ok(())
            })
            .map_err(|e| e.to_string());
    };
    let base = if base.is_nan() { estatico } else { base };
    let novo = segundos.map_or(0, |seg| crate::regua::tick(seg).0.clamp(0, dur / 2));
    let (fi, fo) = if entrada { (novo, fo) } else { (fi, novo) };
    let inicio = s.active_sequence().and_then(|q| q.find_item(clipe)).map_or(0, |(_, it)| it.start.0);
    s.edit_group("Fade de áudio", |s| {
        if let Some(id) = antiga {
            s.execute("sequence.removeTransition", json!({"transitions": [id.0]}))?;
        }
        if !ks.is_empty() {
            s.execute("effects.toggleAnimation", json!({"clip": clipe.0, "effect": "volume", "param": "level", "mask": null}))?;
        }
        s.execute("effects.setParam", json!({"clip": clipe.0, "effect": "volume", "param": "level", "value": base, "mask": null}))?;
        let mut pontos: Vec<(i64, f64)> = Vec::new();
        if fi > 0 {
            pontos.push((0, SILENCIO_DB));
            pontos.push((fi, base));
        }
        if fo > 0 {
            pontos.push((dur - fo, base));
            pontos.push((dur, SILENCIO_DB));
        }
        for (t, v) in pontos {
            s.execute("effects.setParam", json!({"clip": clipe.0, "effect": "volume", "param": "level", "value": v, "time": inicio + t, "keyframe": true, "mask": null}))?;
        }
        Ok(())
    })
    .map_err(|e| e.to_string())
}

/// Duração (s) do fade na borda do clipe, se houver (rampa no volume ou transição antiga).
pub fn fade_do_clipe(s: &Session, clipe: ClipId, entrada: bool) -> Option<f64> {
    if let Some((ks, dur, _)) = keys_de_volume(s, clipe)
        && let Some((fi, fo, _)) = rampas(&ks, dur)
    {
        let t = if entrada { fi } else { fo };
        if t > 0 {
            return Some(crate::regua::seg(Tick(t)));
        }
    }
    let fps = s.active_sequence().map(|q| q.settings.frame_rate.num as f64 / q.settings.frame_rate.den.max(1) as f64)?;
    transicao_do_clipe(s, clipe, entrada).map(|(_, _, q)| q as f64 / fps)
}

/// Marcadores da sequência aberta: (instante, nome).
pub fn marcadores(s: &Session) -> Vec<(Tick, String)> {
    s.active_sequence().map(|q| q.markers.iter().map(|m| (m.start, m.name.clone())).collect()).unwrap_or_default()
}

/// Põe um marcador em `t`; se já houver um ali (até meio quadro de distância), tira.
#[cfg(test)]
pub fn alternar_marcador(s: &mut Session, t: Tick) -> Resultado {
    let meio_quadro = s.active_sequence().map_or(0, |q| q.settings.frame_rate.frame_duration().0 / 2);
    if let Some((m, _)) = marcadores(s).into_iter().find(|(m, _)| (m.0 - t.0).abs() <= meio_quadro) {
        s.set_playhead(m);
        return exec(s, "markers.clearCurrent", json!({}));
    }
    // no quadro certo (o cursor e o "tirar" trabalham em quadros)
    let t = s.active_sequence().map_or(t, |q| q.settings.frame_rate.snap_nearest(t));
    exec(s, "markers.add", json!({"time": t.0}))
}

/// Cores dos marcadores (as 6 que o OZ Vídeo oferece), guardadas como etiqueta do FilmCraft.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CorMarcador {
    Verde,
    Azul,
    Amarelo,
    Laranja,
    Vermelho,
    Roxo,
}

impl CorMarcador {
    pub const TODAS: [CorMarcador; 6] = [CorMarcador::Verde, CorMarcador::Azul, CorMarcador::Amarelo, CorMarcador::Laranja, CorMarcador::Vermelho, CorMarcador::Roxo];
    pub fn nome(self) -> &'static str {
        match self {
            CorMarcador::Verde => "Verde",
            CorMarcador::Azul => "Azul",
            CorMarcador::Amarelo => "Amarelo",
            CorMarcador::Laranja => "Laranja",
            CorMarcador::Vermelho => "Vermelho",
            CorMarcador::Roxo => "Roxo",
        }
    }
    /// Cor de tela (mais viva que a etiqueta do Premiere, para ler sobre o cinza).
    pub fn rgb(self) -> [u8; 3] {
        match self {
            CorMarcador::Verde => [0x4C, 0xC3, 0x6A],
            CorMarcador::Azul => [0x4A, 0x9B, 0xF5],
            CorMarcador::Amarelo => [0xF2, 0xC9, 0x4C],
            CorMarcador::Laranja => [0xF0, 0x8A, 0x3C],
            CorMarcador::Vermelho => [0xE8, 0x55, 0x5A],
            CorMarcador::Roxo => [0xA8, 0x7B, 0xF0],
        }
    }
    fn etiqueta(self) -> filmcraft_project::Label {
        use filmcraft_project::Label;
        match self {
            CorMarcador::Verde => Label::Green,
            CorMarcador::Azul => Label::Blue,
            CorMarcador::Amarelo => Label::Yellow,
            CorMarcador::Laranja => Label::Mango,
            CorMarcador::Vermelho => Label::Rose,
            CorMarcador::Roxo => Label::Purple,
        }
    }
    fn de_etiqueta(l: filmcraft_project::Label) -> Self {
        use filmcraft_project::Label;
        match l {
            Label::Blue | Label::Cerulean | Label::Iris | Label::Caribbean | Label::Teal => CorMarcador::Azul,
            Label::Yellow | Label::Tan => CorMarcador::Amarelo,
            Label::Mango | Label::Brown => CorMarcador::Laranja,
            Label::Rose | Label::Magenta => CorMarcador::Vermelho,
            Label::Violet | Label::Lavender | Label::Purple => CorMarcador::Roxo,
            Label::Green | Label::Forest => CorMarcador::Verde,
        }
    }
}

/// Um marcador com nota (o "pin" da timeline). Fica na sequência do FilmCraft e vai junto no projeto.
#[derive(Clone, Debug, PartialEq)]
pub struct Marcador {
    pub id: u64,
    pub t: Tick,
    pub nota: String,
    pub cor: CorMarcador,
}

/// Marcadores da sequência aberta, com nota e cor, em ordem de tempo.
pub fn marcadores_com_nota(s: &Session) -> Vec<Marcador> {
    s.active_sequence()
        .map(|q| {
            q.markers
                .iter()
                .map(|m| Marcador { id: m.id.0, t: m.start, nota: if m.comment.is_empty() { m.name.clone() } else { m.comment.clone() }, cor: CorMarcador::de_etiqueta(m.color) })
                .collect()
        })
        .unwrap_or_default()
}

/// Põe um marcador novo no quadro de `t` (com cor e nota) e devolve o id dele.
pub fn adicionar_marcador(s: &mut Session, t: Tick, cor: CorMarcador, nota: &str) -> Result<u64, String> {
    let t = s.active_sequence().map_or(t, |q| q.settings.frame_rate.snap_nearest(t));
    let v = s.execute("markers.add", json!({"time": t.0, "comment": nota, "color": cor.etiqueta().name()})).map_err(|e| e.to_string())?;
    v["marker"].as_u64().ok_or_else(|| "o marcador não voltou id".to_string())
}

/// Troca a nota e/ou a cor de um marcador.
pub fn editar_marcador(s: &mut Session, id: u64, nota: Option<&str>, cor: Option<CorMarcador>) -> Resultado {
    let mut p = json!({"marker": id});
    if let Some(n) = nota {
        p["comment"] = json!(n);
        p["name"] = json!("");
    }
    if let Some(c) = cor {
        p["color"] = json!(c.etiqueta().name());
    }
    exec(s, "markers.edit", p)
}

/// Leva um marcador para o quadro de `t` (sem passar do 00:00).
pub fn mover_marcador(s: &mut Session, id: u64, t: Tick) -> Resultado {
    let t = s.active_sequence().map_or(t, |q| q.settings.frame_rate.snap_nearest(Tick(t.0.max(0))));
    s.edit_sequence("Mover marcador", |q, _, _| {
        if let Some(m) = q.markers.iter_mut().find(|m| m.id.0 == id) {
            m.start = t;
        }
        q.markers.sort_by_key(|m| m.start);
        Ok(())
    })
    .map_err(|e| e.to_string())
}

/// Apaga só este marcador (mesmo que haja outro no mesmo quadro).
pub fn apagar_marcador(s: &mut Session, id: u64) -> Resultado {
    s.edit_sequence("Apagar marcador", |q, _, _| {
        q.markers.retain(|m| m.id.0 != id);
        Ok(())
    })
    .map_err(|e| e.to_string())
}

/// Tratamento da voz (Essential Sound "Dialogue"): cada ajuste ligado ou não, com a intensidade
/// de 0 a 10.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Voz {
    /// Ruído de fundo (ventilador, chiado).
    pub ruido: Option<f64>,
    /// Zumbido da rede elétrica (60 Hz no Brasil).
    pub zumbido: Option<f64>,
    /// Ronco grave (vento, mesa batendo).
    pub ronco: Option<f64>,
    /// "Sss" ardido.
    pub chiado: Option<f64>,
    /// Nivelar: fala baixa e alta mais parecidas.
    pub nivelar: Option<f64>,
    /// Realçar a voz (mais presença).
    pub realcar: Option<f64>,
}

impl Voz {
    /// O "Melhorar voz" de um clique.
    pub const MELHORAR: Voz = Voz { ruido: Some(5.0), zumbido: None, ronco: Some(5.0), chiado: Some(4.0), nivelar: Some(5.0), realcar: Some(4.0) };
    pub const NADA: Voz = Voz { ruido: None, zumbido: None, ronco: None, chiado: None, nivelar: None, realcar: None };
}

/// Os ajustes de voz do clipe (`None` se o clipe não está marcado como fala).
pub fn voz_do_clipe(s: &Session, clipe: ClipId) -> Option<Voz> {
    let e = s.active_sequence()?.find_item(clipe)?.1.essential.clone()?;
    if e.kind != filmcraft_project::essential::AudioType::Dialogue {
        return None;
    }
    let slot = |on: bool, amount: f64, ligada: bool| (ligada && on).then_some(amount);
    Some(Voz {
        ruido: slot(e.repair.noise.on, e.repair.noise.amount, e.repair.enabled),
        zumbido: slot(e.repair.dehum.on, e.repair.dehum.amount, e.repair.enabled),
        ronco: slot(e.repair.rumble.on, e.repair.rumble.amount, e.repair.enabled),
        chiado: slot(e.repair.deess.on, e.repair.deess.amount, e.repair.enabled),
        nivelar: slot(e.clarity.dynamics.on, e.clarity.dynamics.amount, e.clarity.enabled),
        realcar: slot(e.clarity.enhance.on, e.clarity.enhance.amount, e.clarity.enabled),
    })
}

/// Grava os ajustes de voz (marca o clipe como fala na primeira vez). `comeco` = primeiro passo de
/// um arraste.
pub fn tratar_voz(s: &mut Session, clipe: ClipId, voz: &Voz, comeco: bool) -> Resultado {
    let fala = voz_do_clipe(s, clipe).is_some();
    let mut valores = serde_json::Map::new();
    valores.insert("repair.enabled".into(), json!(true));
    valores.insert("clarity.enabled".into(), json!(true));
    valores.insert("repair.humHz".into(), json!(60));
    for (chave, v) in [("repair.noise", voz.ruido), ("repair.dehum", voz.zumbido), ("repair.rumble", voz.ronco), ("repair.deess", voz.chiado), ("clarity.dynamics", voz.nivelar), ("clarity.enhance", voz.realcar)] {
        valores.insert(format!("{chave}.on"), json!(v.is_some()));
        if let Some(a) = v {
            valores.insert(format!("{chave}.amount"), json!(a.clamp(0.0, 10.0)));
        }
    }
    // já é fala: um comando só; no meio de um arraste ele se junta ao passo anterior no desfazer
    if fala {
        return exec(s, "essentialSound.set", json!({"clips": [clipe.0], "values": valores, "begin": comeco}));
    }
    s.edit_group("Voz", |s| {
        if !fala {
            s.execute("essentialSound.setType", json!({"clips": [clipe.0], "type": "dialogue"}))?;
        }
        s.execute("essentialSound.set", json!({"clips": [clipe.0], "values": valores, "begin": comeco || !fala}))?;
        Ok(())
    })
    .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests_voz {
    use super::*;

    #[test]
    fn melhorar_voz_poe_os_efeitos_e_desliga_tira() {
        let mut s = oz_motor::nova_sessao();
        s.execute("file.openDemoProject", json!({})).unwrap();
        let a = s.active_sequence().unwrap().audio_tracks[0].items[0].id;
        assert!(voz_do_clipe(&s, a).is_none());
        let n = s.history.undo.len();
        tratar_voz(&mut s, a, &Voz::MELHORAR, true).unwrap();
        assert_eq!(s.history.undo.len(), n + 1, "um passo só");
        assert_eq!(voz_do_clipe(&s, a), Some(Voz::MELHORAR));
        let efeitos: Vec<String> = s.active_sequence().unwrap().find_item(a).unwrap().1.effects.iter().map(|e| e.effect.clone()).collect();
        for e in ["denoise", "highpass", "deesser", "dynamics", "speech_enhance"] {
            assert!(efeitos.iter().any(|x| x == e), "{e} em {efeitos:?}");
        }
        // um arraste (vários passos seguidos) volta inteiro com um desfazer
        let n = s.history.undo.len();
        for k in 0..5 {
            tratar_voz(&mut s, a, &Voz { ruido: Some(6.0 + f64::from(k)), ..Voz::MELHORAR }, k == 0).unwrap();
        }
        assert!(s.history.undo.len() <= n + 1, "{} passos", s.history.undo.len() - n);
        tratar_voz(&mut s, a, &Voz { ruido: Some(9.0), ..Voz::NADA }, true).unwrap();
        let v = voz_do_clipe(&s, a).unwrap();
        assert_eq!((v.ruido, v.realcar), (Some(9.0), None));
        let efeitos: Vec<String> = s.active_sequence().unwrap().find_item(a).unwrap().1.effects.iter().map(|e| e.effect.clone()).collect();
        assert!(!efeitos.iter().any(|x| x == "speech_enhance"), "desligado sai: {efeitos:?}");
    }
}

#[cfg(test)]
mod tests_fade_marcadores {
    use super::*;

    #[test]
    fn marcador_com_nota_cor_move_e_apaga() {
        let mut s = oz_motor::nova_sessao();
        s.execute("file.openDemoProject", json!({})).unwrap();
        let id = adicionar_marcador(&mut s, Tick(1000), CorMarcador::Azul, "entra a música").unwrap();
        let outro = adicionar_marcador(&mut s, Tick(1000), CorMarcador::Verde, "").unwrap();
        let m = marcadores_com_nota(&s).into_iter().find(|m| m.id == id).unwrap();
        assert_eq!((m.nota.as_str(), m.cor), ("entra a música", CorMarcador::Azul));
        editar_marcador(&mut s, id, Some("corte aqui"), Some(CorMarcador::Vermelho)).unwrap();
        let m = marcadores_com_nota(&s).into_iter().find(|m| m.id == id).unwrap();
        assert_eq!((m.nota.as_str(), m.cor), ("corte aqui", CorMarcador::Vermelho));
        let dois_seg = s.active_sequence().unwrap().settings.frame_rate.snap_nearest(Tick(filmcraft_time::TICKS_PER_SECOND * 2));
        mover_marcador(&mut s, id, dois_seg).unwrap();
        assert_eq!(marcadores_com_nota(&s).into_iter().find(|m| m.id == id).unwrap().t, dois_seg);
        mover_marcador(&mut s, id, Tick(-50)).unwrap();
        assert_eq!(marcadores_com_nota(&s).into_iter().find(|m| m.id == id).unwrap().t, Tick::ZERO, "nunca antes do 00:00");
        apagar_marcador(&mut s, id).unwrap();
        let ids: Vec<u64> = marcadores_com_nota(&s).iter().map(|m| m.id).collect();
        assert!(!ids.contains(&id) && ids.contains(&outro), "apaga só o escolhido");
        for c in CorMarcador::TODAS {
            assert_eq!(CorMarcador::de_etiqueta(c.etiqueta()), c, "a cor vai e volta");
        }
    }

    #[test]
    fn fade_mexe_so_no_proprio_clipe_mesmo_com_vizinho_encostado() {
        let mut s = oz_motor::nova_sessao();
        s.execute("file.openDemoProject", json!({})).unwrap();
        let q = s.active_sequence().unwrap();
        let (a, b) = q
            .audio_tracks
            .iter()
            .find_map(|t| t.items.windows(2).find(|w| w[0].end() == w[1].start).map(|w| (w[0].id, w[1].id)))
            .expect("dois áudios encostados no exemplo");
        let transicoes = |s: &Session| s.active_sequence().unwrap().all_tracks().map(|t| t.transitions.len()).sum::<usize>();
        let antes = transicoes(&s);
        let keys_a = keys_de_volume(&s, a).unwrap().0;
        fade_audio(&mut s, b, true, Some(1.0)).unwrap();
        assert!(transicoes(&s) <= antes, "nenhuma transição nova");
        assert!(transicao_do_clipe(&s, b, true).is_none(), "sem transição entre os dois");
        assert_eq!(keys_de_volume(&s, a).unwrap().0, keys_a, "o vizinho não muda");
        assert!((fade_do_clipe(&s, b, true).unwrap() - 1.0).abs() < 0.05);
        fade_audio(&mut s, b, false, Some(0.5)).unwrap();
        assert!((fade_do_clipe(&s, b, true).unwrap() - 1.0).abs() < 0.05, "a entrada fica");
        assert!((fade_do_clipe(&s, b, false).unwrap() - 0.5).abs() < 0.05);
        fade_audio(&mut s, b, true, None).unwrap();
        assert!(fade_do_clipe(&s, b, true).is_none());
        assert!((fade_do_clipe(&s, b, false).unwrap() - 0.5).abs() < 0.05, "a saída fica");
    }

    #[test]
    fn fade_de_audio_entra_troca_e_sai_e_marcador_alterna() {
        let mut s = oz_motor::nova_sessao();
        s.execute("file.openDemoProject", json!({})).unwrap();
        let musica = s.active_sequence().unwrap().audio_tracks.iter().find(|t| t.items.len() == 1).map(|t| t.items[0].id).expect("música sozinha numa trilha");
        fade_audio(&mut s, musica, true, Some(1.0)).unwrap();
        assert!((fade_do_clipe(&s, musica, true).unwrap() - 1.0).abs() < 0.05);
        fade_audio(&mut s, musica, false, Some(0.5)).unwrap();
        assert!((fade_do_clipe(&s, musica, false).unwrap() - 0.5).abs() < 0.05);
        fade_audio(&mut s, musica, true, Some(0.5)).unwrap();
        assert!((fade_do_clipe(&s, musica, true).unwrap() - 0.5).abs() < 0.05, "troca, não soma");
        fade_audio(&mut s, musica, true, None).unwrap();
        assert!(fade_do_clipe(&s, musica, true).is_none());
        let t = Tick(filmcraft_time::TICKS_PER_SECOND * 3 + 7);
        let antes = marcadores(&s).len();
        alternar_marcador(&mut s, t).unwrap();
        assert_eq!(marcadores(&s).len(), antes + 1);
        alternar_marcador(&mut s, t).unwrap();
        assert_eq!(marcadores(&s).len(), antes, "o segundo M no mesmo lugar tira");
    }
}

#[cfg(test)]
mod tests_transicao {
    use super::*;

    #[test]
    fn transicao_entra_troca_e_sai() {
        let mut s = oz_motor::nova_sessao();
        s.execute("file.openDemoProject", json!({})).unwrap();
        let segundo = s.active_sequence().unwrap().video_tracks[0].items[1].id;
        aplicar_transicao(&mut s, segundo, true, "cross_dissolve", 12).unwrap();
        let depois = s.active_sequence().unwrap().video_tracks[0].transitions.len();
        let (_, efeito, q) = transicao_do_clipe(&s, segundo, true).expect("transição na entrada");
        assert_eq!((efeito.as_str(), q), ("cross_dissolve", 12));
        // trocar não acumula
        aplicar_transicao(&mut s, segundo, true, "dip_to_black", 20).unwrap();
        assert_eq!(s.active_sequence().unwrap().video_tracks[0].transitions.len(), depois, "troca, não soma");
        assert_eq!(transicao_do_clipe(&s, segundo, true).unwrap().1, "dip_to_black");
        tirar_transicao(&mut s, segundo, true).unwrap();
        assert!(transicao_do_clipe(&s, segundo, true).is_none());
        assert!(TRANSICOES.iter().all(|(id, _)| filmcraft_project::vtransition::find_transition(id, filmcraft_project::EffectKind::VideoTransition).is_some()), "todas existem no FilmCraft");
    }

    #[test]
    fn transicao_no_corte_fica_centrada_troca_e_sai() {
        let mut s = oz_motor::nova_sessao();
        s.execute("file.openDemoProject", json!({})).unwrap();
        let c = cortes(&s);
        assert!(!c.is_empty(), "a demo tem clipes encostados");
        let corte = c[0];
        assert_eq!(corte_perto(&s, None, Tick(corte.tempo.0 + 1000), Tick(5000)), Some(corte));
        assert_eq!(corte_perto(&s, None, Tick(corte.tempo.0 + crate::regua::tick(50.0).0), Tick(5000)).map(|c| c.tempo), None);
        let n = s.history.undo.len();
        aplicar_no_corte(&mut s, &corte, "cross_zoom", 20).unwrap();
        assert_eq!(s.history.undo.len(), n + 1, "um passo");
        let ja = transicoes_video(&s).len().saturating_sub(1);
        let v = transicoes_video(&s);
        let (id, ini, fim, _) = *v.iter().find(|t| transicao_por_id(&s, t.0).is_some_and(|x| x.5 == Some(corte.depois))).expect("a transição no corte");
        let (efeito, q, _, _, de, para) = transicao_por_id(&s, id).unwrap();
        assert_eq!((efeito.as_str(), q, de, para), ("cross_zoom", 20, Some(corte.antes), Some(corte.depois)));
        // centrada no corte (meio quadro de folga)
        assert!(((ini.0 + fim.0) / 2 - corte.tempo.0).abs() <= crate::regua::tick(1.0 / 48.0).0, "{ini:?}..{fim:?} corte {:?}", corte.tempo);
        // soltar outra no mesmo corte troca, não soma
        aplicar_no_corte(&mut s, &corte, "iris_round", 20).unwrap();
        assert_eq!(transicoes_video(&s).len(), ja + 1);
        let no_corte = |s: &Session| transicao_do_clipe(s, corte.depois, true).map(|t| t.0);
        let id = no_corte(&s).unwrap();
        mudar_transicao(&mut s, id, "iris_round", 30).unwrap();
        assert_eq!(transicao_por_id(&s, no_corte(&s).unwrap()).unwrap().1, 30);
        assert_eq!(nome_transicao("iris_round"), "Íris");
        let id = no_corte(&s).unwrap();
        tirar_transicao_id(&mut s, id).unwrap();
        assert_eq!(transicoes_video(&s).len(), ja);
    }
}

/// Velocidade do clipe em % (100 = normal; 200 = 2×). O clipe muda de duração; o resto da
/// timeline fica onde está.
pub fn velocidade(s: &mut Session, clipe: ClipId, pct: f64) -> Resultado {
    selecionar(s, &[clipe])?;
    exec(s, "clip.speedDuration", json!({"clips": [clipe.0], "speed": pct.clamp(5.0, 2000.0), "reverse": false, "ripple": false}))
}

/// Volume do clipe de áudio (ganho em dB; 0 = original).
pub fn volume(s: &mut Session, clipe: ClipId, db: f64) -> Resultado {
    exec(s, "clip.audioGain", json!({"clips": [clipe.0], "mode": "set", "db": db.clamp(-60.0, 24.0)}))
}

pub fn volume_do_clipe(s: &Session, clipe: ClipId) -> f64 {
    s.active_sequence().and_then(|q| q.find_item(clipe)).map_or(0.0, |(_, i)| i.gain_db)
}

#[cfg(test)]
mod tests_velocidade {
    use super::*;

    #[test]
    fn dobro_da_velocidade_metade_da_duracao_e_volume() {
        let mut s = oz_motor::nova_sessao();
        s.execute("file.openDemoProject", json!({})).unwrap();
        let c = s.active_sequence().unwrap().video_tracks[1].items[0].clone();
        velocidade(&mut s, c.id, 200.0).unwrap();
        let depois = s.active_sequence().unwrap().find_item(c.id).unwrap().1.clone();
        assert!((depois.speed - 2.0).abs() < 1e-9);
        let razao = depois.duration.0 as f64 / c.duration.0 as f64;
        assert!((razao - 0.5).abs() < 0.02, "metade da duração: {razao}");
        let a = s.active_sequence().unwrap().audio_tracks[1].items[0].id;
        volume(&mut s, a, -6.0).unwrap();
        assert_eq!(volume_do_clipe(&s, a), -6.0);
    }
}

#[cfg(test)]
mod tests_grupo {
    use super::*;

    #[test]
    fn grupo_anda_junto_e_desagrupa() {
        let mut s = oz_motor::nova_sessao();
        s.execute("file.openDemoProject", json!({})).unwrap();
        let q = s.active_sequence().unwrap();
        let v1: Vec<(ClipId, Tick)> = q.video_tracks[0].items.iter().map(|i| (i.id, i.start)).collect();
        let (a, b) = (v1[0], v1[3]);
        assert!(agrupar(&mut s, &[a.0]).is_err(), "um clipe só não agrupa");
        agrupar(&mut s, &[a.0, b.0]).unwrap();
        // o grupo leva junto o áudio ligado de cada vídeo
        let membros = membros_do_grupo(&s, a.0);
        assert!(membros.contains(&a.0) && membros.contains(&b.0) && membros.len() == 4, "{membros:?}");
        let audio_de = |s: &Session, c: ClipId| {
            let q = s.active_sequence().unwrap();
            let l = q.find_item(c).unwrap().1.link;
            q.audio_tracks.iter().flat_map(|t| &t.items).find(|i| i.link == l && l.is_some()).map(|i| (i.id, i.start))
        };
        let audio_b = audio_de(&s, b.0).expect("áudio ligado");
        // move o primeiro 1 s para a direita: o outro anda junto
        let um = Tick(filmcraft_time::TICKS_PER_SECOND);
        let pos = |s: &Session, c: ClipId| s.active_sequence().unwrap().find_item(c).unwrap().1.start;
        // abre espaço: some o clipe do lado do primeiro
        let vizinho = v1[1].0;
        apagar(&mut s, &[vizinho], false).unwrap();
        mover(&mut s, a.0, Tick(a.1.0 + um.0), None).unwrap();
        assert_eq!(pos(&s, a.0), Tick(a.1.0 + um.0));
        assert_eq!(pos(&s, b.0), Tick(b.1.0 + um.0), "o grupo anda junto");
        assert_eq!(pos(&s, audio_b.0), Tick(audio_b.1.0 + um.0), "o áudio ligado anda uma vez só");
        desagrupar(&mut s, &[b.0]).unwrap();
        assert_eq!(membros_do_grupo(&s, a.0), vec![a.0], "sem grupo");
    }
}

#[cfg(test)]
mod tests_musica {
    use super::*;

    #[test]
    fn musica_abaixa_na_fala_e_desliga() {
        let mut s = oz_motor::nova_sessao();
        s.execute("file.openDemoProject", json!({})).unwrap();
        let q = s.active_sequence().unwrap();
        // a trilha de música do exemplo (A2, áudio sem imagem)
        let musica = q.audio_tracks.iter().flat_map(|t| &t.items).find(|i| !s.project.source_streams(i.item).0).expect("música no exemplo").id;
        let nivel = |s: &Session| {
            let it = s.active_sequence().unwrap().find_item(musica).unwrap().1.clone();
            let lvl = it.effect("volume").and_then(|e| e.param("level")).cloned().expect("volume");
            let vals: Vec<f64> = if lvl.keyframes.is_empty() { vec![lvl.value.as_f64().unwrap_or(0.0)] } else { lvl.keyframes.iter().filter_map(|k| k.value.as_f64()).collect() };
            (it.essential.as_ref().is_some_and(|e| e.ducking.enabled), vals)
        };
        let base = nivel(&s).1.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
        abaixar_na_fala(&mut s, musica, true, -12.0).unwrap();
        let (ligado, vals) = nivel(&s);
        assert!(ligado);
        // o som do exemplo toca o tempo todo: a música fica 12 dB abaixo do volume dela
        assert!(vals.iter().any(|v| (v - (base - 12.0)).abs() < 1e-6), "{vals:?} (base {base})");
        abaixar_na_fala(&mut s, musica, false, -12.0).unwrap();
        let (ligado, vals) = nivel(&s);
        assert!(!ligado);
        assert!(vals.iter().all(|v| (v - base).abs() < 1e-6), "desligado: volume reto {vals:?}");
    }
}
