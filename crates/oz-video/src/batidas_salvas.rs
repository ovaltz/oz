//! Batidas encontradas guardadas junto do projeto: o `.ozvideo` é do FilmCraft e não leva dados
//! extras, então elas vão num arquivo ao lado, `<nome>.ozbatidas.json`, com o clipe, a mídia,
//! o BPM e as batidas. Ao abrir o projeto, voltam para o clipe (pelo id; se o id não bater,
//! pelo primeiro clipe da mesma mídia).

use std::path::{Path, PathBuf};

use filmcraft_project::{ClipId, ItemKind, MediaRef};
use filmcraft_engine::Session;
use serde::{Deserialize, Serialize};

use crate::batidas::Resultado;

#[derive(Serialize, Deserialize, Debug, PartialEq)]
struct Arquivo {
    #[serde(rename = "ozBatidas")]
    versao: u32,
    clipe: u64,
    midia: Option<String>,
    bpm: f64,
    batidas: Vec<f64>,
    #[serde(default)]
    ataques: Vec<f64>,
}

/// `<pasta>/<nome>.ozbatidas.json` ao lado do projeto.
pub fn caminho_ao_lado(projeto: &Path) -> PathBuf {
    let nome = projeto.file_stem().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| "projeto".into());
    projeto.with_file_name(format!("{nome}.ozbatidas.json"))
}

fn midia_do_clipe(s: &Session, clipe: ClipId) -> Option<String> {
    let (_, it) = s.active_sequence()?.find_item(clipe)?;
    match &s.project.items.values().find(|i| i.id == it.item)?.kind {
        ItemKind::Media(m) => match &m.media {
            MediaRef::File { path } => Some(path.clone()),
            _ => None,
        },
        _ => None,
    }
}

/// Grava (ou apaga, se não houver batidas) o arquivo ao lado do projeto.
pub fn salvar(s: &Session, projeto: &Path, ritmo: Option<&(ClipId, Resultado)>) -> Result<(), String> {
    let arq = caminho_ao_lado(projeto);
    let Some((clipe, r)) = ritmo.filter(|(_, r)| !r.batidas.is_empty()) else {
        if arq.exists() {
            std::fs::remove_file(&arq).map_err(|e| e.to_string())?;
        }
        return Ok(());
    };
    let dados = Arquivo { versao: 1, clipe: clipe.0, midia: midia_do_clipe(s, *clipe), bpm: r.bpm, batidas: r.batidas.clone(), ataques: r.ataques.clone() };
    let texto = serde_json::to_string_pretty(&dados).map_err(|e| e.to_string())?;
    std::fs::write(&arq, texto).map_err(|e| format!("não consegui salvar as batidas: {e}"))
}

/// Lê as batidas salvas do projeto, se houver e o clipe (ou a mesma mídia) ainda existir.
pub fn abrir(s: &Session, projeto: &Path) -> Option<(ClipId, Resultado)> {
    let texto = std::fs::read_to_string(caminho_ao_lado(projeto)).ok()?;
    let a: Arquivo = serde_json::from_str(&texto).ok()?;
    let r = Resultado { bpm: a.bpm, batidas: a.batidas, ataques: a.ataques };
    let id = ClipId(a.clipe);
    let seq = s.active_sequence()?;
    if seq.find_item(id).is_some() && (a.midia.is_none() || midia_do_clipe(s, id) == a.midia) {
        return Some((id, r));
    }
    let midia = a.midia?;
    let outro = seq.all_tracks().flat_map(|t| t.items.iter()).map(|it| it.id).find(|c| midia_do_clipe(s, *c).as_deref() == Some(midia.as_str()))?;
    Some((outro, r))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn batidas_voltam_ao_reabrir_o_projeto() {
        let pasta = std::env::temp_dir().join(format!("oz-batidas-{}", std::process::id()));
        std::fs::create_dir_all(&pasta).unwrap();
        let mut s = oz_motor::nova_sessao();
        crate::app::abrir_exemplo(&mut s, &pasta).unwrap();
        let clipe = s.active_sequence().unwrap().all_tracks().flat_map(|t| t.items.iter()).find(|it| midia_do_clipe(&s, it.id).is_some()).expect("um clipe com mídia").id;
        let r = Resultado { bpm: 120.0, batidas: vec![0.5, 1.0, 1.5, 2.0], ataques: vec![0.5] };
        let caminho = crate::projeto::salvar(&mut s, &pasta.join("Teste")).unwrap();
        salvar(&s, &caminho, Some(&(clipe, r.clone()))).unwrap();
        assert!(caminho_ao_lado(&caminho).exists());

        let s2 = crate::projeto::abrir(&caminho).unwrap();
        let (c2, r2) = abrir(&s2, &caminho).expect("as batidas voltaram");
        assert_eq!(r2, r);
        assert_eq!(midia_do_clipe(&s2, c2), midia_do_clipe(&s, clipe));

        // sem batidas, o arquivo ao lado some
        salvar(&s2, &caminho, None).unwrap();
        assert!(!caminho_ao_lado(&caminho).exists());
        assert!(abrir(&s2, &caminho).is_none());
        let _ = std::fs::remove_dir_all(&pasta);
    }
}
