//! Arquivo `.ozdesign`: um zip com o manifesto (`ozdesign.json`) e o conteúdo de cada aba no
//! formato do seu motor. Hoje só a aba Vetor (`vetor.vectorcraft`, o formato nativo do
//! VectorCraft); Páginas e Telas entram como novos arquivos dentro do mesmo zip.

use std::io::{Read, Write};
use std::path::Path;

use base64::Engine as _;
use serde_json::{Value, json};

use crate::documento::{Documento, Resultado};

pub const EXTENSAO: &str = "ozdesign";
const MANIFESTO: &str = "ozdesign.json";
const VETOR: &str = "vetor.vectorcraft";
/// Versão do formato; arquivos de versão maior não abrem (são de um OZ Design mais novo).
const VERSAO: u64 = 1;

fn b64(s: &str) -> Resultado<Vec<u8>> {
    base64::engine::general_purpose::STANDARD.decode(s.trim()).map_err(|e| e.to_string())
}

/// Os bytes do `.ozdesign` do documento.
pub fn bytes(doc: &mut Documento) -> Resultado<Vec<u8>> {
    let r = doc.executar("file.saveCopy", json!({"format": "vectorcraft"}))?;
    let vetor = b64(r["dataBase64"].as_str().ok_or("o motor não devolveu o documento")?)?;
    let manifesto = json!({"ozDesign": VERSAO, "abas": {"vetor": VETOR}});
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let opcoes = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    zip.start_file(MANIFESTO, opcoes).map_err(|e| e.to_string())?;
    zip.write_all(serde_json::to_string_pretty(&manifesto).unwrap().as_bytes()).map_err(|e| e.to_string())?;
    zip.start_file(VETOR, opcoes).map_err(|e| e.to_string())?;
    zip.write_all(&vetor).map_err(|e| e.to_string())?;
    Ok(zip.finish().map_err(|e| e.to_string())?.into_inner())
}

/// Salva em `caminho`. Grava num arquivo ao lado e troca no fim: se faltar luz no meio, o
/// arquivo antigo continua inteiro.
pub fn salvar(doc: &mut Documento, caminho: &Path) -> Resultado<()> {
    let dados = bytes(doc)?;
    let temporario = caminho.with_extension("ozdesign.salvando");
    std::fs::write(&temporario, &dados).map_err(|e| format!("{}: {e}", temporario.display()))?;
    std::fs::rename(&temporario, caminho).map_err(|e| format!("{}: {e}", caminho.display()))?;
    doc.caminho = Some(caminho.to_path_buf());
    doc.marcar_salvo();
    Ok(())
}

/// Abre um `.ozdesign` a partir dos bytes.
pub fn de_bytes(dados: &[u8], caminho: Option<&Path>) -> Resultado<Documento> {
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(dados)).map_err(|_| "não é um arquivo do OZ Design".to_string())?;
    let mut ler = |nome: &str| -> Resultado<Vec<u8>> {
        let mut f = zip.by_name(nome).map_err(|_| format!("arquivo incompleto: falta {nome}"))?;
        let mut v = Vec::new();
        f.read_to_end(&mut v).map_err(|e| e.to_string())?;
        Ok(v)
    };
    let manifesto: Value = serde_json::from_slice(&ler(MANIFESTO)?).map_err(|_| "manifesto estragado".to_string())?;
    let versao = manifesto["ozDesign"].as_u64().ok_or("manifesto sem versão")?;
    if versao > VERSAO {
        return Err(format!("este arquivo é de um OZ Design mais novo (formato {versao}); atualize o app"));
    }
    let nome_vetor = manifesto["abas"]["vetor"].as_str().unwrap_or(VETOR).to_string();
    let vetor = ler(&nome_vetor)?;
    let mut sessao = vectorcraft_engine::Session::new();
    let dados64 = base64::engine::general_purpose::STANDARD.encode(&vetor);
    sessao.execute("document.open", &json!({"name": nome_vetor, "dataBase64": dados64})).map_err(|e| format!("aba Vetor: {e}"))?;
    let mut doc = Documento::de_sessao(sessao, caminho.map(Path::to_path_buf));
    doc.marcar_salvo();
    Ok(doc)
}

/// Formatos de outros programas que abrem como documento editável na aba Vetor (camadas, vetores
/// e textos separados), pelo leitor do VectorCraft.
pub const DE_FORA: [&str; 6] = ["ai", "svg", "svgz", "pdf", "eps", "ait"];

/// Abre um `.ozdesign`, ou um arquivo de outro programa (`.ai`, SVG, PDF, EPS) como documento
/// novo: as camadas e os vetores ficam editáveis; salvar pergunta onde guardar o `.ozdesign`.
pub fn abrir(caminho: &Path) -> Resultado<Documento> {
    let extensao = caminho.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    if DE_FORA.contains(&extensao.as_str()) {
        let mut sessao = vectorcraft_engine::Session::new();
        let r = sessao.execute("document.open", &json!({"path": caminho.to_string_lossy()})).map_err(|e| format!("{}: {e}", caminho.display()))?;
        let mut doc = Documento::de_sessao(sessao, None);
        doc.marcar_salvo();
        doc.avisos = r["warnings"].as_array().map(|a| a.iter().filter_map(|w| w.as_str().map(str::to_string)).collect()).unwrap_or_default();
        return Ok(doc);
    }
    let dados = std::fs::read(caminho).map_err(|e| format!("{}: {e}", caminho.display()))?;
    de_bytes(&dados, Some(caminho))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn com_formas() -> Documento {
        let mut d = Documento::novo("Teste", 400.0, 300.0).unwrap();
        d.executar("shape.rectangle", json!({"x": 10, "y": 20, "width": 100, "height": 50})).unwrap();
        let e = d.executar("shape.ellipse", json!({"x": 150, "y": 100, "width": 80, "height": 80})).unwrap()["id"].clone();
        d.executar("paint.setFill", json!({"color": "#ff3b30", "ids": [e]})).unwrap();
        d
    }

    #[test]
    fn salvar_e_abrir_mantem_as_formas_e_as_cores() {
        let mut d = com_formas();
        let pasta = std::env::temp_dir().join("oz-design-arquivo");
        std::fs::create_dir_all(&pasta).unwrap();
        let caminho = pasta.join("teste.ozdesign");
        salvar(&mut d, &caminho).unwrap();
        assert!(!d.sujo(), "depois de salvar não há mudança pendente");
        let mut aberto = abrir(&caminho).unwrap();
        assert!(!aberto.sujo());
        assert_eq!(aberto.nome(), "teste");
        assert_eq!(aberto.prancheta(), [0.0, 0.0, 400.0, 300.0]);
        let camada = &aberto.camadas()[0];
        assert_eq!(camada.nome, "Camada 1");
        let tipos: Vec<_> = camada.filhos.iter().map(|n| n.tipo.as_str()).collect();
        assert_eq!(tipos, ["Ellipse", "Rectangle"]);
        let elipse = camada.filhos[0].id;
        aberto.executar("select.set", json!({"ids": [elipse]})).unwrap();
        assert_eq!(aberto.selecao().preenchimento.as_deref(), Some("#ff3b30"));
    }

    /// O mesmo desenho salvo como .ai, SVG, PDF e EPS volta com as formas separadas e editáveis.
    #[test]
    fn abre_ai_svg_pdf_e_eps_como_documento_editavel() {
        let mut d = com_formas();
        let pasta = std::env::temp_dir().join("oz-design-de-fora");
        std::fs::create_dir_all(&pasta).unwrap();
        for formato in ["ai", "svg", "pdf", "eps"] {
            let caminho = pasta.join(format!("cartaz.{formato}"));
            d.executar("document.export", json!({"format": formato, "path": caminho.to_string_lossy()})).unwrap();
            let mut aberto = abrir(&caminho).unwrap_or_else(|e| panic!("{formato}: {e}"));
            let mut formas = 0;
            fn contar(n: &crate::documento::No, total: &mut usize) {
                if matches!(n.tipo.as_str(), "Path" | "Rectangle" | "Ellipse" | "Compound Path") {
                    *total += 1;
                }
                for f in &n.filhos {
                    contar(f, total);
                }
            }
            for c in aberto.camadas() {
                contar(c, &mut formas);
            }
            assert!(formas >= 2, "{formato}: as duas formas voltam separadas (achou {formas})");
            assert!(aberto.caminho.is_none(), "{formato}: salvar pergunta onde guardar o .ozdesign");
            // a cor da elipse volta
            let tem_vermelho = aberto.executar("select.all", json!({})).is_ok() && {
                let mut achou = false;
                let ids = aberto.selecao().ids.clone();
                for id in ids {
                    aberto.executar("select.set", json!({"ids": [id]})).unwrap();
                    achou |= aberto.selecao().preenchimento.as_deref() == Some("#ff3b30");
                }
                achou
            };
            assert!(tem_vermelho, "{formato}: a cor vermelha volta");
        }
    }

    #[test]
    fn arquivo_estragado_ou_de_versao_nova_nao_abre() {
        assert!(de_bytes(b"nada a ver", None).err().unwrap().contains("não é um arquivo"));
        let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        zip.start_file(MANIFESTO, zip::write::SimpleFileOptions::default()).unwrap();
        zip.write_all(br#"{"ozDesign": 99}"#).unwrap();
        let dados = zip.finish().unwrap().into_inner();
        assert!(de_bytes(&dados, None).err().unwrap().contains("mais novo"));
    }

    #[test]
    fn documento_novo_tem_camada_em_portugues_e_nada_para_desfazer() {
        let mut d = Documento::novo("Post", 1080.0, 1080.0).unwrap();
        assert_eq!(d.camadas()[0].nome, "Camada 1");
        assert!(!d.sujo());
        assert!(d.executar("edit.undo", json!({})).is_err() || d.camadas()[0].nome == "Camada 1");
    }
}
