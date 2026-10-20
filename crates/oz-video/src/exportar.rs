//! Exportação em segundo plano, pelo FilmCraft. A tela acompanha o progresso sem congelar.

use filmcraft_engine::Session;
use serde_json::json;

#[derive(Clone, Debug, PartialEq)]
pub struct Pedido {
    pub caminho: String,
    /// Usar a placa de vídeo (NVENC / Media Foundation). Bem mais rápido; desligado usa o
    /// encoder próprio, só no processador.
    pub placa_de_video: bool,
    /// Só um trecho, em segundos (testes e prévias). `None` = o vídeo inteiro.
    pub trecho: Option<(f64, f64)>,
    /// Fração do tamanho (1.0 = tamanho da sequência).
    pub escala: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Situacao {
    Andando(f32),
    Pronto { caminho: String, segundos: f64 },
    Falhou(String),
}

/// Começa a exportar e devolve o número do trabalho.
pub fn iniciar(s: &mut Session, p: &Pedido) -> Result<u64, String> {
    let mut params = json!({
        "path": p.caminho,
        "format": "h264",
        "hardwareEncoding": if p.placa_de_video { "auto" } else { "off" },
        "gpuRendering": if p.placa_de_video { "auto" } else { "off" },
        "scale": p.escala,
        "wait": false,
    });
    if let Some((a, b)) = p.trecho {
        params["range"] = json!("custom");
        params["startSeconds"] = json!(a);
        params["endSeconds"] = json!(b);
    }
    let r = s.execute("file.exportMedia", params).map_err(|e| e.to_string())?;
    r["job"].as_u64().ok_or_else(|| format!("a exportação não começou: {r}"))
}

pub fn situacao(s: &Session, job: u64) -> Situacao {
    let Some(j) = s.jobs.iter().find(|j| j.id == job) else { return Situacao::Falhou("trabalho de exportação não encontrado".into()) };
    let resultado = j.result.lock().unwrap_or_else(|e| e.into_inner()).clone();
    match resultado {
        None => Situacao::Andando(j.progress.fraction()),
        Some(Ok(rel)) => Situacao::Pronto { caminho: rel.path.clone(), segundos: rel.seconds },
        Some(Err(e)) => Situacao::Falhou(e),
    }
}

pub fn cancelar(s: &mut Session, job: u64) {
    let _ = s.execute("jobs.cancel", json!({"job": job}));
}

/// Pasta Vídeos do usuário: "oz video 1.mp4", "oz video 2.mp4"… o primeiro número livre.
pub fn caminho_padrao() -> String {
    let base = std::env::var("USERPROFILE").map(|u| std::path::PathBuf::from(u).join("Videos")).unwrap_or_else(|_| std::env::temp_dir());
    proximo_livre(&base)
}

fn proximo_livre(pasta: &std::path::Path) -> String {
    (1..).map(|n| pasta.join(format!("oz video {n}.mp4"))).find(|c| !c.exists()).map(|c| c.to_string_lossy().to_string()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exporta_um_trecho_em_segundo_plano() {
        let mut s = oz_motor::nova_sessao();
        s.execute("file.openDemoProject", json!({})).unwrap();
        let saida = std::env::temp_dir().join(format!("oz-video-export-{}.mp4", std::process::id()));
        let pedido = Pedido { caminho: saida.to_string_lossy().to_string(), placa_de_video: false, trecho: Some((0.0, 1.0)), escala: 0.25 };
        let job = iniciar(&mut s, &pedido).unwrap();
        let inicio = std::time::Instant::now();
        let fim = loop {
            match situacao(&s, job) {
                Situacao::Andando(f) => {
                    assert!((0.0..=1.0).contains(&f));
                    assert!(inicio.elapsed().as_secs() < 120, "exportação travou");
                    std::thread::sleep(std::time::Duration::from_millis(50));
                }
                outra => break outra,
            }
        };
        let Situacao::Pronto { caminho, .. } = fim else { panic!("{fim:?}") };
        let tamanho = std::fs::metadata(&caminho).unwrap().len();
        assert!(tamanho > 1000, "arquivo de vídeo de verdade ({tamanho} bytes)");
        let _ = std::fs::remove_file(caminho);
    }

    #[test]
    fn nome_padrao_pula_os_que_ja_existem() {
        let pasta = std::env::temp_dir().join(format!("oz-video-nomes-{}", std::process::id()));
        std::fs::create_dir_all(&pasta).unwrap();
        assert!(proximo_livre(&pasta).ends_with("oz video 1.mp4"));
        std::fs::write(pasta.join("oz video 1.mp4"), b"x").unwrap();
        assert!(proximo_livre(&pasta).ends_with("oz video 2.mp4"));
        let _ = std::fs::remove_dir_all(pasta);
    }
}
