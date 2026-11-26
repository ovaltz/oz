//! Cérebro local: o chat conversando com uma IA que roda no próprio PC, pelo Ollama
//! (programa gratuito, `http://127.0.0.1:11434`). Serve para continuar quando o limite do Claude
//! acabar (decisão do dono): lê a mesma memória do projeto e usa as mesmas ferramentas.

use crate::cerebro::{Chamada, Mensagem, Papel, Resposta};
use serde_json::{Value, json};
use std::io::{BufRead, BufReader};
use std::time::Duration;

pub const ENDERECO_PADRAO: &str = "http://127.0.0.1:11434";

fn agente(segundos: u64) -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(segundos)))
        .http_status_as_error(false)
        .build()
        .into()
}

/// Lê a resposta de `/api/tags` (modelos instalados no Ollama).
pub fn ler_modelos(json: &str) -> Vec<String> {
    serde_json::from_str::<Value>(json)
        .ok()
        .and_then(|v| v["models"].as_array().cloned())
        .unwrap_or_default()
        .iter()
        .filter_map(|m| m["name"].as_str().map(str::to_string))
        .collect()
}

/// Modelos instalados no Ollama. Vazio = Ollama desligado ou sem modelos.
pub fn modelos(endereco: &str) -> Vec<String> {
    agente(3)
        .get(format!("{endereco}/api/tags"))
        .call()
        .ok()
        .and_then(|r| r.into_body().read_to_string().ok())
        .map(|t| ler_modelos(&t))
        .unwrap_or_default()
}

/// O modelo já está no Ollama? Aceita o nome com ou sem a etiqueta `:latest`.
pub fn tem_modelo(instalados: &[String], modelo: &str) -> bool {
    let normal = |m: &str| {
        if m.contains(':') {
            m.to_string()
        } else {
            format!("{m}:latest")
        }
    };
    let alvo = normal(modelo);
    instalados.iter().any(|m| normal(m) == alvo)
}

/// Andamento de um download do Ollama, a partir de uma linha de `/api/pull`.
/// Devolve (porcento, etapa) ou o erro que o Ollama mandou.
pub fn ler_linha_pull(linha: &str) -> Option<Result<(u8, String), String>> {
    let v: Value = serde_json::from_str(linha.trim()).ok()?;
    if let Some(e) = v["error"].as_str() {
        if e.contains("requires ollama version") {
            return Some(Err(format!(
                "Este modelo precisa de um Ollama mais novo. Atualize o Ollama (ícone na bandeja → Restart to update, ou ollama.com) e tente de novo. ({e})"
            )));
        }
        return Some(Err(format!("O Ollama recusou: {e}")));
    }
    let status = v["status"].as_str().unwrap_or("").to_string();
    let porcento = match (v["completed"].as_f64(), v["total"].as_f64()) {
        (Some(c), Some(t)) if t > 0.0 => ((c / t) * 100.0).clamp(0.0, 100.0) as u8,
        _ if status == "success" => 100,
        _ => 0,
    };
    let etapa = match status.as_str() {
        "success" => "Pronto".to_string(),
        s if s.starts_with("pulling") => format!("Baixando… {porcento}%"),
        s if s.starts_with("verifying") => "Conferindo o arquivo…".into(),
        s if s.starts_with("writing") => "Guardando…".into(),
        s => s.to_string(),
    };
    Some(Ok((porcento, etapa)))
}

/// Baixa um modelo pelo Ollama (`/api/pull`), avisando o andamento. Liga o Ollama se precisar.
/// Bloqueia até terminar: chamar fora da thread da tela.
pub fn baixar(
    endereco: &str,
    modelo: &str,
    mut ao_andar: impl FnMut(u8, &str),
) -> Result<(), String> {
    if !garantir_ligado(endereco) {
        return Err("Instale o Ollama (ollama.com) para usar a IA local.".into());
    }
    let resp = agente(6 * 3600)
        .post(format!("{endereco}/api/pull"))
        .header("content-type", "application/json")
        .send(json!({ "model": modelo, "stream": true }).to_string())
        .map_err(|e| format!("Sem conexão com o Ollama: {e}"))?;
    let status = resp.status().as_u16();
    let mut corpo = resp.into_body();
    if status != 200 {
        return Err(format!(
            "O Ollama recusou ({status}): {}",
            corpo.read_to_string().unwrap_or_default()
        ));
    }
    let mut ok = false;
    for linha in BufReader::new(corpo.as_reader()).lines() {
        let linha = linha.map_err(|e| format!("O download caiu: {e}"))?;
        match ler_linha_pull(&linha) {
            Some(Ok((p, etapa))) => {
                ok = etapa == "Pronto";
                ao_andar(p, &etapa);
            }
            Some(Err(e)) => return Err(e),
            None => {}
        }
    }
    if ok {
        Ok(())
    } else {
        Err("O download terminou sem confirmação do Ollama.".into())
    }
}

/// O Ollama está respondendo (mesmo sem modelos)?
pub fn ligado(endereco: &str) -> bool {
    agente(2)
        .get(format!("{endereco}/api/tags"))
        .call()
        .is_ok_and(|r| r.status() == 200)
}

/// Onde procurar o programa do Ollama: o PATH e a pasta padrão de instalação no Windows.
pub fn localizar_programa(
    path: &[std::path::PathBuf],
    local_app_data: Option<&std::path::Path>,
) -> Option<std::path::PathBuf> {
    let nome = if cfg!(windows) {
        "ollama.exe"
    } else {
        "ollama"
    };
    path.iter()
        .map(|p| p.join(nome))
        .chain(local_app_data.map(|l| l.join("Programs").join("Ollama").join(nome)))
        .find(|p| p.is_file())
}

/// Se o Ollama não responde, tenta ligar o servidor (`ollama serve`, escondido) e espera até 20 s.
/// No PC do dono o ícone da bandeja não subia o servidor sozinho (relatório 2026-11-16).
pub fn garantir_ligado(endereco: &str) -> bool {
    if ligado(endereco) {
        return true;
    }
    let path: Vec<std::path::PathBuf> = std::env::var_os("PATH")
        .map(|p| std::env::split_paths(&p).collect())
        .unwrap_or_default();
    let local = std::env::var_os("LOCALAPPDATA").map(std::path::PathBuf::from);
    let Some(programa) = localizar_programa(&path, local.as_deref()) else {
        return false;
    };
    let mut cmd = std::process::Command::new(programa);
    cmd.arg("serve")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    crate::comfy::esconder_janela(&mut cmd);
    nao_herdar_terminal();
    if cmd.spawn().is_err() {
        return false;
    }
    let inicio = std::time::Instant::now();
    while inicio.elapsed() < Duration::from_secs(20) {
        if ligado(endereco) {
            return true;
        }
        std::thread::sleep(Duration::from_millis(500));
    }
    false
}

/// O `ollama serve` fica rodando depois que o `oz-ai` termina. No Windows, um processo novo herda
/// as saídas "herdáveis" do terminal; se a saída do `oz-ai` for um cano (`| Out-String`), o cano
/// nunca fecha e o comando parece travar (relatório do PC, 2026-11-16). Marca as saídas padrão
/// deste processo como não herdáveis antes de ligar o servidor.
fn nao_herdar_terminal() {
    #[cfg(windows)]
    unsafe {
        use windows_sys::Win32::Foundation::{HANDLE_FLAG_INHERIT, SetHandleInformation};
        use windows_sys::Win32::System::Console::{
            GetStdHandle, STD_ERROR_HANDLE, STD_INPUT_HANDLE, STD_OUTPUT_HANDLE,
        };
        for qual in [STD_INPUT_HANDLE, STD_OUTPUT_HANDLE, STD_ERROR_HANDLE] {
            let h = GetStdHandle(qual);
            if !h.is_null() {
                SetHandleInformation(h, HANDLE_FLAG_INHERIT, 0);
            }
        }
    }
}

/// Converte as ferramentas do formato da Anthropic para o do Ollama (função com `parameters`).
pub fn converter_ferramentas(anthropic: &Value) -> Value {
    Value::Array(
        anthropic
            .as_array()
            .into_iter()
            .flatten()
            .map(|f| {
                json!({ "type": "function", "function": {
                    "name": f["name"], "description": f["description"], "parameters": f["input_schema"]
                }})
            })
            .collect(),
    )
}

/// Monta o pedido ao Ollama.
pub fn montar_pedido(
    modelo: &str,
    sistema: &str,
    mensagens: &[Mensagem],
    ferramentas: Option<&Value>,
    stream: bool,
) -> Value {
    let mut msgs = vec![json!({ "role": "system", "content": sistema })];
    msgs.extend(mensagens.iter().filter(|m| !m.texto.trim().is_empty()).map(|m| {
        json!({ "role": match m.papel { Papel::Pessoa => "user", Papel::Ia => "assistant" }, "content": m.texto })
    }));
    let mut p = json!({ "model": modelo, "messages": msgs, "stream": stream, "options": { "num_ctx": 16384 } });
    if let Some(f) = ferramentas {
        p["tools"] = converter_ferramentas(f);
    }
    p
}

/// O que vem numa linha do streaming do Ollama (uma linha JSON por pedaço).
#[derive(Debug, Clone, PartialEq)]
pub enum Pedaco {
    Texto(String),
    Ferramentas(Vec<Chamada>),
    Fim,
    Erro(String),
}

pub fn ler_linha(linha: &str) -> Vec<Pedaco> {
    let Ok(v) = serde_json::from_str::<Value>(linha) else {
        return vec![];
    };
    if let Some(e) = v["error"].as_str() {
        return vec![Pedaco::Erro(format!("Erro da IA local: {e}"))];
    }
    let mut saida = Vec::new();
    if let Some(t) = v["message"]["content"].as_str()
        && !t.is_empty()
    {
        saida.push(Pedaco::Texto(t.to_string()));
    }
    if let Some(chamadas) = v["message"]["tool_calls"].as_array()
        && !chamadas.is_empty()
    {
        saida.push(Pedaco::Ferramentas(
            chamadas
                .iter()
                .map(|c| {
                    let args = &c["function"]["arguments"];
                    // Alguns modelos mandam os argumentos como texto JSON em vez de objeto.
                    let entrada = match args {
                        Value::String(s) => serde_json::from_str(s).ok(),
                        Value::Object(_) => Some(args.clone()),
                        _ => None,
                    };
                    Chamada {
                        nome: c["function"]["name"].as_str().unwrap_or("").to_string(),
                        entrada,
                    }
                })
                .collect(),
        ));
    }
    if v["done"] == true {
        saida.push(Pedaco::Fim);
    }
    saida
}

/// Conversa com o Ollama, chamando `ao_texto` a cada pedaço. Bloqueia: fora da thread da tela.
pub fn conversar(
    endereco: &str,
    pedido: &Value,
    mut ao_texto: impl FnMut(&str),
) -> Result<Resposta, String> {
    let resp = agente(900)
        .post(format!("{endereco}/api/chat"))
        .header("content-type", "application/json")
        .send(pedido.to_string())
        .map_err(|_| "A IA local não respondeu. O Ollama está aberto?".to_string())?;
    let status = resp.status().as_u16();
    let mut corpo = resp.into_body();
    if status != 200 {
        let t = corpo.read_to_string().unwrap_or_default();
        let msg = serde_json::from_str::<Value>(&t)
            .ok()
            .and_then(|v| v["error"].as_str().map(str::to_string))
            .unwrap_or(t);
        return Err(format!("Erro da IA local: {msg}"));
    }
    let mut r = Resposta {
        texto: String::new(),
        modelo: pedido["model"].as_str().unwrap_or("").to_string(),
        motivo: String::new(),
        ferramentas: vec![],
    };
    for linha in BufReader::new(corpo.as_reader()).lines() {
        let linha = linha.map_err(|e| format!("A conexão com a IA local caiu: {e}"))?;
        for p in ler_linha(&linha) {
            match p {
                Pedaco::Texto(t) => {
                    ao_texto(&t);
                    r.texto.push_str(&t);
                }
                Pedaco::Ferramentas(mut c) => r.ferramentas.append(&mut c),
                Pedaco::Fim => r.motivo = "end_turn".into(),
                Pedaco::Erro(e) => return Err(e),
            }
        }
    }
    Ok(r)
}

/// Pedido simples, sem streaming (usado para atualizar a memória sem o Claude).
pub fn perguntar(endereco: &str, pedido: &Value) -> Result<String, String> {
    let mut p = pedido.clone();
    p["stream"] = json!(false);
    conversar(endereco, &p, |_| {}).map(|r| r.texto)
}

/// Converte o pedido de memória (formato Anthropic, ver [`crate::memoria::pedido_atualizar`])
/// para o Ollama.
pub fn de_pedido_anthropic(modelo: &str, pedido: &Value) -> Value {
    let sistema = pedido["system"].as_str().unwrap_or("");
    let mensagens: Vec<Mensagem> = pedido["messages"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|m| Mensagem {
            papel: if m["role"] == "assistant" {
                Papel::Ia
            } else {
                Papel::Pessoa
            },
            texto: m["content"].as_str().unwrap_or("").to_string(),
        })
        .collect();
    montar_pedido(modelo, sistema, &mensagens, None, false)
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::io::Write;
    use std::net::TcpListener;

    #[test]
    fn sabe_se_o_modelo_esta_instalado() {
        let tem = vec!["qwen3.5:9b".to_string(), "llama3:latest".to_string()];
        assert!(tem_modelo(&tem, "qwen3.5:9b"));
        assert!(tem_modelo(&tem, "llama3"));
        assert!(!tem_modelo(&tem, "inkling-2-mini:26b-a5b"));
    }

    #[test]
    fn le_o_andamento_do_pull() {
        assert_eq!(
            ler_linha_pull(r#"{"status":"pulling abc","total":200,"completed":50}"#),
            Some(Ok((25, "Baixando… 25%".into())))
        );
        assert_eq!(
            ler_linha_pull(r#"{"status":"success"}"#),
            Some(Ok((100, "Pronto".into())))
        );
        assert!(matches!(
            ler_linha_pull(r#"{"error":"pull model manifest: file does not exist"}"#),
            Some(Err(e)) if e.contains("recusou")
        ));
        assert!(matches!(
            ler_linha_pull(r#"{"error":"model requires ollama version v0.40.18 or newer (current version is v0.40.16)"}"#),
            Some(Err(e)) if e.contains("Atualize o Ollama")
        ));
        assert_eq!(ler_linha_pull("lixo"), None);
    }

    #[test]
    fn le_os_modelos_instalados() {
        let t = r#"{"models":[{"name":"qwen3.5:9b","size":1},{"name":"gemma4:12b"}]}"#;
        assert_eq!(ler_modelos(t), vec!["qwen3.5:9b", "gemma4:12b"]);
        assert!(ler_modelos("lixo").is_empty());
    }

    #[test]
    fn acha_o_programa_do_ollama() {
        let dir = tempfile::tempdir().unwrap();
        let nome = if cfg!(windows) {
            "ollama.exe"
        } else {
            "ollama"
        };
        let local = dir.path().join("local");
        assert_eq!(localizar_programa(&[], Some(&local)), None);
        let padrao = local.join("Programs").join("Ollama").join(nome);
        std::fs::create_dir_all(padrao.parent().unwrap()).unwrap();
        std::fs::write(&padrao, "").unwrap();
        assert_eq!(
            localizar_programa(&[dir.path().join("vazio")], Some(&local)),
            Some(padrao)
        );
        let no_path = dir.path().join("bin");
        std::fs::create_dir_all(&no_path).unwrap();
        std::fs::write(no_path.join(nome), "").unwrap();
        assert_eq!(
            localizar_programa(std::slice::from_ref(&no_path), Some(&local)),
            Some(no_path.join(nome)),
            "PATH primeiro"
        );
    }

    #[test]
    fn converte_as_ferramentas() {
        let f = converter_ferramentas(&crate::cerebro::ferramentas());
        assert_eq!(f[0]["type"], "function");
        assert_eq!(f[0]["function"]["name"], "gerar_imagem");
        assert!(f[0]["function"]["parameters"]["properties"]["descricao"].is_object());
        assert!(f[0]["function"].get("strict").is_none());
    }

    #[test]
    fn pedido_leva_sistema_e_historico() {
        let msgs = [
            Mensagem {
                papel: Papel::Pessoa,
                texto: "oi".into(),
            },
            Mensagem {
                papel: Papel::Ia,
                texto: " ".into(),
            },
        ];
        let p = montar_pedido(
            "qwen3.5:9b",
            "sistema",
            &msgs,
            Some(&crate::cerebro::ferramentas()),
            true,
        );
        assert_eq!(
            p["messages"][0],
            json!({"role": "system", "content": "sistema"})
        );
        assert_eq!(p["messages"].as_array().unwrap().len(), 2);
        assert!(p["tools"].is_array());
    }

    #[test]
    fn le_linhas_do_streaming() {
        assert_eq!(
            ler_linha(r#"{"message":{"role":"assistant","content":"Oi"},"done":false}"#),
            vec![Pedaco::Texto("Oi".into())]
        );
        let com_ferramenta = ler_linha(
            r#"{"message":{"role":"assistant","content":"","tool_calls":[{"function":{"name":"gerar_imagem","arguments":{"descricao":"a fox","proporcao":"quadrado","titulo":"Raposa"}}},{"function":{"name":"gerar_video","arguments":"{\"descricao\":\"x\"}"}}]},"done":false}"#,
        );
        let Pedaco::Ferramentas(c) = &com_ferramenta[0] else {
            panic!()
        };
        assert_eq!(c[0].entrada.as_ref().unwrap()["titulo"], "Raposa");
        assert_eq!(
            c[1].entrada.as_ref().unwrap()["descricao"],
            "x",
            "argumentos em texto também valem"
        );
        assert_eq!(
            ler_linha(r#"{"done":true,"message":{"content":""}}"#),
            vec![Pedaco::Fim]
        );
        assert!(
            matches!(&ler_linha(r#"{"error":"model not found"}"#)[0], Pedaco::Erro(e) if e.contains("model not found"))
        );
    }

    fn servidor(status: u16, corpo: &'static str) -> String {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let end = format!("http://{}", l.local_addr().unwrap());
        std::thread::spawn(move || {
            let (mut s, _) = l.accept().unwrap();
            let _ = crate::geracao::testes::ler_pedido_inteiro(&mut s);
            let r = format!(
                "HTTP/1.1 {status} X\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
                corpo.len()
            );
            s.write_all(r.as_bytes()).unwrap();
        });
        end
    }

    #[test]
    fn conversa_com_o_ollama() {
        let end = servidor(
            200,
            "{\"message\":{\"content\":\"Olá, \"},\"done\":false}\n{\"message\":{\"content\":\"Valter\"},\"done\":false}\n{\"message\":{\"content\":\"\"},\"done\":true}\n",
        );
        let mut pedacos = vec![];
        let r = conversar(&end, &json!({"model": "qwen3.5:9b"}), |t| {
            pedacos.push(t.to_string())
        })
        .unwrap();
        assert_eq!(
            (r.texto.as_str(), r.modelo.as_str(), r.motivo.as_str()),
            ("Olá, Valter", "qwen3.5:9b", "end_turn")
        );
        assert_eq!(pedacos.len(), 2);
    }

    #[test]
    fn ollama_desligado_explica() {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let end = format!("http://{}", l.local_addr().unwrap());
        drop(l);
        assert!(
            conversar(&end, &json!({}), |_| {})
                .unwrap_err()
                .contains("Ollama")
        );
        assert!(modelos(&end).is_empty());
    }

    #[test]
    fn converte_o_pedido_de_memoria() {
        let anth = crate::memoria::pedido_atualizar("# M", "oi", "olá");
        let p = de_pedido_anthropic("qwen3.5:9b", &anth);
        assert_eq!(p["messages"][0]["role"], "system");
        assert!(
            p["messages"][1]["content"]
                .as_str()
                .unwrap()
                .contains("Pessoa: oi")
        );
        assert_eq!(p["stream"], false);
    }
}
