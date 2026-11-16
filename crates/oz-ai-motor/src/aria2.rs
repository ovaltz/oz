//! Acha o aria2c no computador e, se não houver, instala uma cópia só do app.
//!
//! Ordem de busca: o escolhido pela pessoa → o que vem junto do app → o do OZ Downloader →
//! o do sistema (PATH) → a cópia que o app instalou antes.
//! Instalação: baixa a versão oficial fixa do aria2, confere a impressão digital (SHA-256) e
//! extrai só o `aria2c.exe` e os arquivos de licença para a pasta de dados do app.

use sha2::{Digest, Sha256};
use std::io::Read;
use std::path::{Path, PathBuf};

/// Versão oficial fixa do aria2 para Windows (licença GPL-2.0; programa separado, só chamado).
pub const VERSAO: &str = "1.37.0";
pub const URL: &str = "https://github.com/aria2/aria2/releases/download/release-1.37.0/aria2-1.37.0-win-64bit-build1.zip";
/// SHA-256 do zip acima, conferido em 2026-11-16.
pub const SHA256: &str = "67d015301eef0b612191212d564c5bb0a14b5b9c4796b76454276a4d28d9b288";

const PROGRAMA: &str = if cfg!(windows) {
    "aria2c.exe"
} else {
    "aria2c"
};

/// Onde procurar. Cada campo é opcional para dar para testar sem depender da máquina.
#[derive(Debug, Default, Clone)]
pub struct Lugares {
    /// O escolhido pela pessoa no painel Motor.
    pub escolhido: Option<PathBuf>,
    /// Pasta do programa do OZ AI Studio.
    pub pasta_do_app: Option<PathBuf>,
    /// `%LOCALAPPDATA%` (o OZ Downloader fica em `OZ Downloader\bin`).
    pub local_app_data: Option<PathBuf>,
    /// Pastas do PATH do sistema.
    pub path: Vec<PathBuf>,
    /// Pasta de dados do OZ AI Studio (onde fica a cópia instalada pelo app).
    pub dados_do_app: Option<PathBuf>,
}

impl Lugares {
    /// Os lugares reais desta máquina.
    pub fn desta_maquina(escolhido: Option<PathBuf>, dados_do_app: Option<PathBuf>) -> Lugares {
        Lugares {
            escolhido,
            pasta_do_app: std::env::current_exe()
                .ok()
                .and_then(|e| e.parent().map(Path::to_path_buf)),
            local_app_data: std::env::var_os("LOCALAPPDATA").map(PathBuf::from),
            path: std::env::var_os("PATH")
                .map(|p| std::env::split_paths(&p).collect())
                .unwrap_or_default(),
            dados_do_app,
        }
    }
}

/// De onde veio o aria2c encontrado (para mostrar na tela).
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Origem {
    Escolhido,
    JuntoDoApp,
    OzDownloader,
    Sistema,
    InstaladoPeloApp,
}

/// Pasta onde o app guarda a cópia dele.
pub fn pasta_instalacao(dados_do_app: &Path) -> PathBuf {
    dados_do_app.join("aria2")
}

/// Procura o aria2c, na ordem de preferência.
pub fn localizar(l: &Lugares) -> Option<(PathBuf, Origem)> {
    let mut candidatos: Vec<(PathBuf, Origem)> = Vec::new();
    if let Some(p) = &l.escolhido {
        candidatos.push((p.clone(), Origem::Escolhido));
    }
    if let Some(p) = &l.pasta_do_app {
        candidatos.push((p.join(PROGRAMA), Origem::JuntoDoApp));
    }
    if let Some(p) = &l.local_app_data {
        candidatos.push((
            p.join("OZ Downloader").join("bin").join(PROGRAMA),
            Origem::OzDownloader,
        ));
    }
    for p in &l.path {
        candidatos.push((p.join(PROGRAMA), Origem::Sistema));
    }
    if let Some(p) = &l.dados_do_app {
        candidatos.push((pasta_instalacao(p).join(PROGRAMA), Origem::InstaladoPeloApp));
    }
    candidatos.into_iter().find(|(p, _)| p.is_file())
}

/// Confere a impressão digital SHA-256 de um conteúdo.
pub fn confere_sha256(conteudo: &[u8], esperado: &str) -> bool {
    let calculado: String = Sha256::digest(conteudo)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    calculado.eq_ignore_ascii_case(esperado)
}

/// Tira do zip o `aria2c.exe` e os arquivos de licença (os do topo de cada pasta), para `destino`.
/// Devolve o caminho do programa extraído.
pub fn extrair(zip_bytes: &[u8], destino: &Path) -> Result<PathBuf, String> {
    let mut zip =
        zip::ZipArchive::new(std::io::Cursor::new(zip_bytes)).map_err(|e| e.to_string())?;
    std::fs::create_dir_all(destino).map_err(|e| e.to_string())?;
    let mut programa = None;
    for i in 0..zip.len() {
        let mut item = zip.by_index(i).map_err(|e| e.to_string())?;
        if item.is_dir() {
            continue;
        }
        // Só o nome do arquivo: nunca usa as pastas de dentro do zip (evita escrever fora do destino).
        let Some(nome) = item
            .enclosed_name()
            .and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
        else {
            continue;
        };
        let maiusculo = nome.to_ascii_uppercase();
        let eh_programa = nome.eq_ignore_ascii_case("aria2c.exe");
        let eh_licenca = maiusculo.starts_with("COPYING") || maiusculo.starts_with("LICENSE");
        if !(eh_programa || eh_licenca) {
            continue;
        }
        let mut conteudo = Vec::new();
        item.read_to_end(&mut conteudo).map_err(|e| e.to_string())?;
        let alvo = destino.join(&nome);
        std::fs::write(&alvo, conteudo).map_err(|e| e.to_string())?;
        if eh_programa {
            programa = Some(alvo);
        }
    }
    programa.ok_or_else(|| "o pacote do aria2 não tem o aria2c.exe".to_string())
}

/// Baixa a versão oficial fixa do aria2, confere e instala na pasta de dados do app.
/// Bloqueia (uns segundos): chamar fora da thread da tela.
pub fn instalar(dados_do_app: &Path) -> Result<PathBuf, String> {
    // Certificados do próprio sistema (funciona também atrás de proxy de empresa).
    let tls = ureq::tls::TlsConfig::builder().root_certs(ureq::tls::RootCerts::PlatformVerifier);
    #[cfg(windows)]
    let tls = tls.provider(ureq::tls::TlsProvider::NativeTls);
    let tls = tls.build();
    let agente: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(std::time::Duration::from_secs(120)))
        .tls_config(tls)
        .build()
        .into();
    let mut resposta = agente
        .get(URL)
        .call()
        .map_err(|e| format!("não consegui baixar o aria2: {e}"))?;
    let bytes = resposta
        .body_mut()
        .with_config()
        .limit(50 * 1024 * 1024)
        .read_to_vec()
        .map_err(|e| format!("download do aria2 interrompido: {e}"))?;
    if !confere_sha256(&bytes, SHA256) {
        return Err("o arquivo do aria2 baixado não confere com o oficial; não instalei".into());
    }
    extrair(&bytes, &pasta_instalacao(dados_do_app))
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::io::Write;

    fn criar(p: &Path) {
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, "x").unwrap();
    }

    #[test]
    fn segue_a_ordem_de_preferencia() {
        let dir = tempfile::tempdir().unwrap();
        let r = dir.path();
        let l = Lugares {
            escolhido: None,
            pasta_do_app: Some(r.join("app")),
            local_app_data: Some(r.join("local")),
            path: vec![r.join("sistema")],
            dados_do_app: Some(r.join("dados")),
        };
        assert_eq!(localizar(&l), None);

        criar(&pasta_instalacao(&r.join("dados")).join(PROGRAMA));
        assert_eq!(localizar(&l).unwrap().1, Origem::InstaladoPeloApp);
        criar(&r.join("sistema").join(PROGRAMA));
        assert_eq!(localizar(&l).unwrap().1, Origem::Sistema);
        criar(&r.join("local/OZ Downloader/bin").join(PROGRAMA));
        assert_eq!(localizar(&l).unwrap().1, Origem::OzDownloader);
        criar(&r.join("app").join(PROGRAMA));
        assert_eq!(localizar(&l).unwrap().1, Origem::JuntoDoApp);

        let escolhido = r.join("meu/aria2c.exe");
        criar(&escolhido);
        let l = Lugares {
            escolhido: Some(escolhido.clone()),
            ..l
        };
        assert_eq!(localizar(&l), Some((escolhido, Origem::Escolhido)));
    }

    #[test]
    fn escolhido_que_nao_existe_e_ignorado() {
        let dir = tempfile::tempdir().unwrap();
        let sistema = dir.path().join("sis");
        criar(&sistema.join(PROGRAMA));
        let l = Lugares {
            escolhido: Some(dir.path().join("sumiu.exe")),
            path: vec![sistema],
            ..Default::default()
        };
        assert_eq!(localizar(&l).unwrap().1, Origem::Sistema);
    }

    #[test]
    fn confere_a_impressao_digital() {
        // SHA-256 de "abc".
        assert!(confere_sha256(
            b"abc",
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        ));
        assert!(!confere_sha256(
            b"abd",
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        ));
    }

    fn zip_de_teste(arquivos: &[(&str, &str)]) -> Vec<u8> {
        let mut buf = std::io::Cursor::new(Vec::new());
        {
            let mut z = zip::ZipWriter::new(&mut buf);
            let op = zip::write::SimpleFileOptions::default();
            for (nome, conteudo) in arquivos {
                z.start_file(*nome, op).unwrap();
                z.write_all(conteudo.as_bytes()).unwrap();
            }
            z.finish().unwrap();
        }
        buf.into_inner()
    }

    #[test]
    fn extrai_so_o_programa_e_as_licencas() {
        let dir = tempfile::tempdir().unwrap();
        let zip = zip_de_teste(&[
            ("aria2-1.37.0/aria2c.exe", "programa"),
            ("aria2-1.37.0/COPYING", "gpl"),
            ("aria2-1.37.0/LICENSE.OpenSSL", "openssl"),
            ("aria2-1.37.0/README.html", "leia"),
            ("../../fora.exe", "malicioso"),
        ]);
        let destino = dir.path().join("aria2");
        let p = extrair(&zip, &destino).unwrap();
        assert_eq!(p, destino.join("aria2c.exe"));
        assert_eq!(std::fs::read_to_string(&p).unwrap(), "programa");
        assert!(destino.join("COPYING").is_file());
        assert!(destino.join("LICENSE.OpenSSL").is_file());
        assert!(!destino.join("README.html").exists());
        assert!(!dir.path().join("fora.exe").exists());
    }

    #[test]
    fn zip_sem_programa_da_erro() {
        let dir = tempfile::tempdir().unwrap();
        assert!(extrair(&zip_de_teste(&[("x/COPYING", "gpl")]), dir.path()).is_err());
        assert!(extrair(b"isso nao e zip", dir.path()).is_err());
    }
}
