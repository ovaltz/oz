//! Script universal: uma lista de comandos do motor (os mesmos que os menus usam) em JSON. A
//! pessoa pede ao Claude o que quer, cola o script e o OZ Vídeo faz tudo num passo só do Ctrl+Z
//! (se um passo falhar, nada fica pela metade).

use filmcraft_engine::Session;
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Clone, Debug, Deserialize)]
pub struct Passo {
    pub cmd: String,
    #[serde(default)]
    pub params: Value,
    /// O que o passo faz, em português (só para mostrar).
    #[serde(default)]
    pub nota: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Script {
    #[serde(default)]
    pub resumo: Option<String>,
    pub passos: Vec<Passo>,
}

/// Só edição do projeto: grupos de comandos que mexem na timeline, nos clipes e nos efeitos.
/// Nada que grave arquivos (exportar, proxies, salvar), mude preferências ou janelas.
const PERMITIDOS: [&str; 10] = ["timeline.", "clip.", "markers.", "effects.", "sequence.", "edit.", "track.", "transitions.", "keyframes.", "lumetri."];
/// Exceções liberadas fora dos grupos: importar mídia.
const LIBERADOS: [&str; 2] = ["file.import", "file.importAaf"];
/// Mesmo dentro dos grupos: nada que grave arquivo ou exporte.
const BLOQUEADOS: [&str; 4] = ["export", "render", "proxy", "Proxies"];

pub fn permitido(id: &str) -> bool {
    LIBERADOS.contains(&id) || (PERMITIDOS.iter().any(|p| id.starts_with(p)) && !BLOQUEADOS.iter().any(|b| id.contains(b)))
}

/// Acha o script dentro de um texto colado (com ou sem ```json e texto em volta). Aceita também
/// só a lista de passos.
pub fn ler(texto: &str) -> Result<Script, String> {
    let t = texto.trim();
    let bloco = t.split("```").skip(1).step_by(2).map(|b| b.trim_start_matches("json").trim()).find(|b| b.starts_with('{') || b.starts_with('['));
    let candidato = match bloco {
        Some(b) => b.to_string(),
        None => {
            let a = t.find(['{', '[']).ok_or("Não achei o script no texto colado.")?;
            let b = t.rfind(['}', ']']).ok_or("Não achei o script no texto colado.")?;
            t[a..=b].to_string()
        }
    };
    if candidato.starts_with('[') {
        let passos: Vec<Passo> = serde_json::from_str(&candidato).map_err(|e| format!("O script veio com um erro: {e}"))?;
        if passos.is_empty() {
            return Err("O script não tem passos.".into());
        }
        return Ok(Script { resumo: None, passos });
    }
    let s: Script = serde_json::from_str(&candidato).map_err(|e| format!("O script veio com um erro: {e}"))?;
    if s.passos.is_empty() {
        return Err("O script não tem passos.".into());
    }
    Ok(s)
}

/// Problemas de cada passo antes de rodar (comando que não existe ou não é permitido).
pub fn conferir(s: &Script) -> Vec<(usize, String)> {
    s.passos
        .iter()
        .enumerate()
        .filter_map(|(i, p)| {
            if filmcraft_engine::find_command(&p.cmd).is_none() {
                Some((i, format!("o comando \"{}\" não existe", p.cmd)))
            } else if !permitido(&p.cmd) {
                Some((i, format!("o comando \"{}\" não é permitido em script", p.cmd)))
            } else {
                None
            }
        })
        .collect()
}

/// Roda todos os passos como um passo só do Ctrl+Z. Erro: (número do passo, mensagem), e o
/// projeto volta como estava.
pub fn executar(sessao: &mut Session, s: &Script) -> Result<usize, (usize, String)> {
    if let Some((i, e)) = conferir(s).into_iter().next() {
        return Err((i, e));
    }
    let mut falhou: Option<usize> = None;
    let r = sessao.edit_group(s.resumo.as_deref().unwrap_or("Script"), |q| {
        for (i, p) in s.passos.iter().enumerate() {
            let params = if p.params.is_null() { json!({}) } else { p.params.clone() };
            if let Err(e) = q.execute(&p.cmd, params) {
                falhou = Some(i);
                return Err(e);
            }
        }
        Ok(())
    });
    match r {
        Ok(()) => Ok(s.passos.len()),
        Err(e) => Err((falhou.unwrap_or(0), e.to_string())),
    }
}

/// O retrato do projeto aberto, para o Claude saber o que existe (ids, tempos, trilhas).
pub fn retrato(sessao: &Session) -> String {
    use filmcraft_project::{ItemKind, MediaRef};
    let tps = filmcraft_time::TICKS_PER_SECOND;
    let mut t = String::new();
    if let Some(q) = sessao.active_sequence() {
        let fr = q.settings.frame_rate;
        t += &format!("Sequência aberta: {}×{}, {:.3} fps. Tempo em ticks: {tps} ticks = 1 segundo.\n", q.settings.width, q.settings.height, fr.num as f64 / fr.den.max(1) as f64);
        for (sigla, trilhas) in [("V", &q.video_tracks), ("A", &q.audio_tracks)] {
            for (k, tr) in trilhas.iter().enumerate() {
                t += &format!("Trilha {sigla}{} (id {}):\n", k + 1, tr.id.0);
                for it in &tr.items {
                    t += &format!(
                        "  clipe id {} \"{}\": início {} ({:.2}s), duração {} ({:.2}s), mídia id {}\n",
                        it.id.0,
                        it.name,
                        it.start.0,
                        it.start.0 as f64 / tps as f64,
                        it.duration.0,
                        it.duration.0 as f64 / tps as f64,
                        it.item.0
                    );
                }
            }
        }
        if !q.markers.is_empty() {
            t += "Marcadores:\n";
            for m in &q.markers {
                t += &format!("  {} ({:.2}s) \"{}\"\n", m.start.0, m.start.0 as f64 / tps as f64, m.name);
            }
        }
    } else {
        t += "Nenhuma sequência aberta.\n";
    }
    t += "Mídia do projeto:\n";
    for i in sessao.project.items.values() {
        if let ItemKind::Media(m) = &i.kind
            && let MediaRef::File { path } = &m.media
        {
            t += &format!("  mídia id {} \"{}\" ({path})\n", i.id.0, i.name);
        }
    }
    t
}

/// A lista dos comandos que um script pode usar, com os parâmetros de cada um.
pub fn lista_de_comandos() -> String {
    let mut t = String::new();
    for c in filmcraft_engine::command_specs().iter().filter(|c| permitido(c.id)) {
        t += &format!("- {} ({}): {}\n", c.id, c.label, c.params);
    }
    t
}

/// O pedido completo para colar no Claude.
pub fn pedido(sessao: &Session, o_que_quer: &str) -> String {
    format!(
        "Você vai escrever um script para o editor de vídeo OZ Vídeo.\n\
         O script é um JSON com uma lista de passos; cada passo chama um comando do editor com os parâmetros dele.\n\n\
         Formato (responda SÓ com o JSON, num bloco ```json, sem explicação fora dele):\n\
         {{\n  \"resumo\": \"o que o script faz, curto\",\n  \"passos\": [\n    {{ \"cmd\": \"id.do.comando\", \"params\": {{ ... }}, \"nota\": \"o que este passo faz, em português\" }}\n  ]\n}}\n\n\
         Regras:\n\
         - Use só os comandos da lista abaixo, com os parâmetros como estão descritos (\"?\" = opcional).\n\
         - Tempos são em ticks (veja a conversão no retrato do projeto). Ids de clipes, trilhas e mídias estão no retrato.\n\
         - Os passos rodam em ordem; se um falhar, nada é feito.\n\n\
         O QUE A PESSOA QUER:\n{}\n\n\
         RETRATO DO PROJETO AGORA:\n{}\n\
         COMANDOS DISPONÍVEIS:\n{}",
        o_que_quer.trim(),
        retrato(sessao),
        lista_de_comandos()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_confere_roda_e_desfaz_num_passo() {
        let mut s = oz_motor::nova_sessao();
        s.execute("file.openDemoProject", json!({})).unwrap();
        let antes = s.active_sequence().unwrap().markers.len();
        let texto = "Aqui está:\n```json\n{\"resumo\":\"Dois marcadores\",\"passos\":[{\"cmd\":\"markers.add\",\"params\":{\"target\":\"program\",\"time\":0},\"nota\":\"no começo\"},{\"cmd\":\"markers.add\",\"params\":{\"target\":\"program\",\"time\":2540160000}}]}\n```";
        let sc = ler(texto).unwrap();
        assert_eq!(sc.passos.len(), 2);
        assert!(conferir(&sc).is_empty(), "{:?}", conferir(&sc));
        {
            assert_eq!(executar(&mut s, &sc), Ok(2));
            assert_eq!(s.active_sequence().unwrap().markers.len(), antes + 2);
            s.undo();
            assert_eq!(s.active_sequence().unwrap().markers.len(), antes, "um Ctrl+Z desfaz o script todo");
        }
        // comando bloqueado e inexistente
        let ruim = ler("{\"passos\":[{\"cmd\":\"file.save\"},{\"cmd\":\"nao.existe\"}]}").unwrap();
        let erros = conferir(&ruim);
        assert_eq!(erros.len(), 2, "{erros:?}");
        // passo que falha: nada fica pela metade
        let meio = ler("[{\"cmd\":\"markers.add\",\"params\":{\"target\":\"program\",\"time\":0}},{\"cmd\":\"clip.rename\",\"params\":{\"clip\":999999,\"name\":\"x\"}}]").unwrap();
        let n = s.active_sequence().unwrap().markers.len();
        assert!(executar(&mut s, &meio).is_err());
        assert_eq!(s.active_sequence().unwrap().markers.len(), n, "falhou: volta como estava");
        let p = pedido(&s, "marcar o começo");
        assert!(p.contains("clipe id"));
    }
}
