//! Conversa com o ComfyUI ligado, pela API HTTP local dele.
//!
//! - `GET /system_stats`: responde quando o ComfyUI está pronto; traz a versão e a placa vista;
//! - `GET /models/<tipo>`: lista os modelos que ele enxerga de cada tipo.

use serde::{Deserialize, Serialize};
use std::time::Duration;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Estado {
    pub versao: String,
    /// Nome da placa que o ComfyUI está usando, se informou.
    pub placa: Option<String>,
}

#[derive(Deserialize)]
struct Stats {
    #[serde(default)]
    system: Sistema,
    #[serde(default)]
    devices: Vec<Dispositivo>,
}

#[derive(Deserialize, Default)]
struct Sistema {
    #[serde(default)]
    comfyui_version: String,
}

#[derive(Deserialize)]
struct Dispositivo {
    #[serde(default)]
    name: String,
}

fn agente(segundos: u64) -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(segundos)))
        .build()
        .into()
}

fn get_texto(url: &str) -> Result<String, String> {
    agente(5)
        .get(url)
        .call()
        .map_err(|e| e.to_string())?
        .body_mut()
        .read_to_string()
        .map_err(|e| e.to_string())
}

/// Lê a resposta do `/system_stats`.
pub fn ler_estado(json: &str) -> Option<Estado> {
    let s: Stats = serde_json::from_str(json).ok()?;
    let placa = s
        .devices
        .into_iter()
        .map(|d| d.name)
        .find(|n| !n.is_empty());
    let versao = if s.system.comfyui_version.is_empty() {
        "desconhecida".to_string()
    } else {
        s.system.comfyui_version
    };
    Some(Estado { versao, placa })
}

/// Pergunta se o ComfyUI em `endereco` está pronto. `None` = ainda não respondeu.
pub fn estado(endereco: &str) -> Option<Estado> {
    ler_estado(&get_texto(&format!("{endereco}/system_stats")).ok()?)
}

/// Modelos que o ComfyUI enxerga de um tipo (ex.: `checkpoints`, `vae`).
pub fn modelos(endereco: &str, tipo: &str) -> Result<Vec<String>, String> {
    let texto = get_texto(&format!("{endereco}/models/{tipo}"))?;
    serde_json::from_str(&texto).map_err(|e| e.to_string())
}

/// Espera o ComfyUI ficar pronto, perguntando a cada meio segundo, até `limite`.
pub fn esperar_pronto(endereco: &str, limite: Duration) -> Option<Estado> {
    let inicio = std::time::Instant::now();
    while inicio.elapsed() < limite {
        if let Some(e) = estado(endereco) {
            return Some(e);
        }
        std::thread::sleep(Duration::from_millis(500));
    }
    None
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;

    /// Servidor de mentira que responde `corpo` a cada pedido e devolve o endereço.
    fn servidor(respostas: Vec<&'static str>) -> String {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let end = format!("http://{}", l.local_addr().unwrap());
        std::thread::spawn(move || {
            for corpo in respostas {
                let (mut s, _) = l.accept().unwrap();
                let mut buf = [0u8; 2048];
                let _ = s.read(&mut buf);
                let r = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
                    corpo.len()
                );
                s.write_all(r.as_bytes()).unwrap();
            }
        });
        end
    }

    const STATS: &str = r#"{"system":{"os":"nt","comfyui_version":"0.3.70"},"devices":[{"name":"cuda:0 NVIDIA GeForce RTX 3060 : cudaMallocAsync","vram_total":12884377600}]}"#;

    #[test]
    fn le_o_system_stats() {
        let e = ler_estado(STATS).unwrap();
        assert_eq!(e.versao, "0.3.70");
        assert!(e.placa.unwrap().contains("RTX 3060"));
        assert_eq!(ler_estado("{}").unwrap().versao, "desconhecida");
        assert_eq!(ler_estado("lixo"), None);
    }

    #[test]
    fn conversa_com_um_comfy_ligado() {
        let end = servidor(vec![STATS, r#"["wan2.2_ti2v_5B_fp16.safetensors"]"#]);
        assert_eq!(estado(&end).unwrap().versao, "0.3.70");
        assert_eq!(
            modelos(&end, "diffusion_models").unwrap(),
            vec!["wan2.2_ti2v_5B_fp16.safetensors"]
        );
    }

    #[test]
    fn comfy_desligado_nao_responde() {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let end = format!("http://{}", l.local_addr().unwrap());
        drop(l);
        assert_eq!(estado(&end), None);
        assert_eq!(esperar_pronto(&end, Duration::from_millis(600)), None);
    }
}
