//! O cérebro do chat: conversa com o Claude pela API da Anthropic (HTTP direto; não há SDK
//! oficial para Rust). A resposta chega aos poucos (streaming), para a tela mostrar enquanto o
//! Claude escreve.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::io::{BufRead, BufReader};

pub const URL: &str = "https://api.anthropic.com/v1/messages";
pub const VERSAO_API: &str = "2026-10-21";
/// Se o Claude recusar por política, a própria API tenta de novo num modelo adequado.
pub const BETA_FALLBACK: &str = "server-side-fallback-2026-07-01";

/// Modelos que a pessoa escolhe no seletor do chat.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Modelo {
    Opus,
    Sonnet,
    Haiku,
    /// DeepSeek V4 Pro, pelo endereço da DeepSeek no formato da API do Claude.
    DeepseekPro,
    DeepseekFlash,
}

/// De quem é a conta (e a chave) que o modelo usa.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Provedor {
    Anthropic,
    Deepseek,
}

/// Endereço oficial da DeepSeek no formato da API do Claude.
pub const URL_DEEPSEEK: &str = "https://api.deepseek.com/anthropic/v1/messages";

impl Provedor {
    pub fn url(self) -> &'static str {
        match self {
            Provedor::Anthropic => URL,
            Provedor::Deepseek => URL_DEEPSEEK,
        }
    }
}

impl Modelo {
    pub const TODOS: [Modelo; 5] = [
        Modelo::Opus,
        Modelo::Sonnet,
        Modelo::Haiku,
        Modelo::DeepseekPro,
        Modelo::DeepseekFlash,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Modelo::Opus => "claude-opus-5-5",
            Modelo::Sonnet => "claude-sonnet-5-5",
            Modelo::Haiku => "claude-haiku-5-5",
            Modelo::DeepseekPro => "deepseek-v4-pro",
            Modelo::DeepseekFlash => "deepseek-v4-flash",
        }
    }

    pub fn nome(self) -> &'static str {
        match self {
            Modelo::Opus => "Claude Opus 5.5",
            Modelo::Sonnet => "Claude Sonnet 5.5",
            Modelo::Haiku => "Claude Haiku 5.5",
            Modelo::DeepseekPro => "DeepSeek V4 Pro",
            Modelo::DeepseekFlash => "DeepSeek V4 Flash",
        }
    }

    /// Frase curta para o seletor.
    pub fn descricao(self) -> &'static str {
        match self {
            Modelo::Opus => "O mais capaz. Melhor para criar e planejar.",
            Modelo::Sonnet => "Rápido e esperto. Bom para o dia a dia.",
            Modelo::Haiku => "O mais rápido e barato. Bom para pedidos simples.",
            Modelo::DeepseekPro => "Bom e barato. Servidores na China: evite material de cliente.",
            Modelo::DeepseekFlash => {
                "O mais barato. Servidores na China: evite material de cliente."
            }
        }
    }

    pub fn provedor(self) -> Provedor {
        match self {
            Modelo::DeepseekPro | Modelo::DeepseekFlash => Provedor::Deepseek,
            _ => Provedor::Anthropic,
        }
    }

    /// Esforço de raciocínio para conversa: o padrão do Opus (médio); baixo nos outros.
    /// A DeepSeek não recebe esse campo (decisão de 16/11).
    fn esforco(self) -> Option<&'static str> {
        match self {
            Modelo::Opus => Some("medium"),
            Modelo::Sonnet | Modelo::Haiku => Some("low"),
            Modelo::DeepseekPro | Modelo::DeepseekFlash => None,
        }
    }

    /// Troca automática em caso de recusa: só Opus e Sonnet (é da Anthropic).
    fn tem_fallback(self) -> bool {
        matches!(self, Modelo::Opus | Modelo::Sonnet)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Papel {
    Pessoa,
    Ia,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mensagem {
    pub papel: Papel,
    pub texto: String,
}

/// Monta o corpo do pedido à API.
pub fn montar_pedido(modelo: Modelo, sistema: &str, mensagens: &[Mensagem], stream: bool) -> Value {
    let msgs: Vec<Value> = mensagens
        .iter()
        .filter(|m| !m.texto.trim().is_empty())
        .map(|m| {
            json!({
                "role": match m.papel { Papel::Pessoa => "user", Papel::Ia => "assistant" },
                "content": m.texto,
            })
        })
        .collect();
    let mut pedido = json!({
        "model": modelo.id(),
        "max_tokens": if stream { 32000 } else { 8000 },
        "system": sistema,
        "messages": msgs,
    });
    if let Some(e) = modelo.esforco() {
        pedido["output_config"] = json!({ "effort": e });
    }
    if stream {
        pedido["stream"] = json!(true);
    }
    if modelo.tem_fallback() {
        pedido["fallbacks"] = json!("default");
    }
    pedido
}

/// Ajusta um pedido montado para o Claude (ex.: o de atualizar a memória, que usa o Haiku) para a
/// conta da pessoa: na DeepSeek vira o V4 Flash, sem `fallbacks` nem `output_config`.
pub fn para_provedor(p: Provedor, mut pedido: Value) -> Value {
    if p == Provedor::Deepseek {
        pedido["model"] = json!(Modelo::DeepseekFlash.id());
        if let Some(o) = pedido.as_object_mut() {
            o.remove("fallbacks");
            o.remove("output_config");
        }
    }
    pedido
}

/// O que vem de cada evento do streaming que interessa à tela.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Evento {
    /// Modelo que de fato respondeu (pode ser outro, se houve troca por recusa).
    Inicio {
        modelo: String,
    },
    Texto(String),
    /// Começo de um pedido de ferramenta (ex.: gerar_imagem).
    FerramentaInicio {
        indice: u64,
        nome: String,
    },
    /// Pedaço do JSON da entrada da ferramenta.
    FerramentaTrecho {
        indice: u64,
        json: String,
    },
    Fim {
        motivo: String,
    },
    Erro(String),
}

/// Lê o streaming (SSE) linha a linha. Só as linhas `data:` importam.
pub fn ler_linha_sse(linha: &str) -> Option<Evento> {
    let dados = linha.strip_prefix("data:")?.trim();
    let v: Value = serde_json::from_str(dados).ok()?;
    match v["type"].as_str()? {
        "message_start" => Some(Evento::Inicio {
            modelo: v["message"]["model"].as_str().unwrap_or("").to_string(),
        }),
        "content_block_delta" if v["delta"]["type"] == "text_delta" => Some(Evento::Texto(
            v["delta"]["text"].as_str().unwrap_or("").to_string(),
        )),
        "content_block_start" if v["content_block"]["type"] == "tool_use" => {
            Some(Evento::FerramentaInicio {
                indice: v["index"].as_u64().unwrap_or(0),
                nome: v["content_block"]["name"]
                    .as_str()
                    .unwrap_or("")
                    .to_string(),
            })
        }
        "content_block_delta" if v["delta"]["type"] == "input_json_delta" => {
            Some(Evento::FerramentaTrecho {
                indice: v["index"].as_u64().unwrap_or(0),
                json: v["delta"]["partial_json"]
                    .as_str()
                    .unwrap_or("")
                    .to_string(),
            })
        }
        "message_delta" => v["delta"]["stop_reason"].as_str().map(|m| Evento::Fim {
            motivo: m.to_string(),
        }),
        "error" => Some(Evento::Erro(texto_erro(&v))),
        _ => None,
    }
}

fn texto_erro(v: &Value) -> String {
    let tipo = v["error"]["type"].as_str().unwrap_or("");
    let msg = v["error"]["message"]
        .as_str()
        .unwrap_or("erro desconhecido");
    match tipo {
        "overloaded_error" => {
            "O Claude está sobrecarregado agora. Tente de novo em instantes ou troque de modelo."
                .into()
        }
        _ => format!("Erro do Claude: {msg}"),
    }
}

/// Explica em português um erro HTTP da API.
pub fn explicar_status(status: u16, corpo: &str) -> String {
    let msg = serde_json::from_str::<Value>(corpo)
        .ok()
        .and_then(|v| v["error"]["message"].as_str().map(str::to_string))
        .unwrap_or_default();
    match status {
        401 => "A chave de API não foi aceita. Confira se copiou inteira ou gere outra no console da Anthropic.".into(),
        403 => "Esta chave não tem permissão para esse modelo.".into(),
        429 => "Limite de uso atingido nessa conta. Espere um pouco ou troque de modelo.".into(),
        529 => "O Claude está sobrecarregado agora. Tente de novo em instantes.".into(),
        400 if msg.contains("credit") => "Sem créditos na conta da API. Adicione créditos no console da Anthropic.".into(),
        _ => format!("Erro {status} da API{}", if msg.is_empty() { String::new() } else { format!(": {msg}") }),
    }
}

/// Resultado de uma resposta completa.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Resposta {
    pub texto: String,
    pub modelo: String,
    pub motivo: String,
    /// Ferramentas que o Claude pediu para usar, com a entrada já lida.
    pub ferramentas: Vec<Chamada>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Chamada {
    pub nome: String,
    /// Entrada da ferramenta; `None` se o JSON veio quebrado (não executar).
    pub entrada: Option<Value>,
}

/// Ferramentas que o assistente pode usar. A entrada é conferida no app antes de executar.
pub fn ferramentas() -> Value {
    let tipos: Vec<&str> = crate::textos::TIPOS.iter().map(|t| t.0).collect();
    let mut lista = ferramentas_de_midia();
    lista.as_array_mut().unwrap().push(json!({
        "name": "escrever_textos",
        "description": format!(
            "Escreve TEXTOS PRONTOS para publicar (descrição do YouTube, post, títulos, anúncio, legenda, e-mail) e coloca numa nota na tela. Use quando a pessoa pedir qualquer um desses textos, ou depois de um roteiro aprovado ('agora a descrição e o post'). Escreva no idioma da pessoa, com o tom e o público da memória do projeto; aproveite o roteiro e as notas da tela. Faça 3 variações quando fizer sentido escolher (títulos: 5 a 10). Regras de cada tipo:\n{}",
            crate::textos::regras()
        ),
        "input_schema": {
            "type": "object",
            "properties": {
                "tipo": { "type": "string", "enum": tipos },
                "titulo": { "type": "string", "description": "Assunto curto, em português, para o nome do bloco." },
                "variacoes": {
                    "type": "array",
                    "description": "As versões do texto, prontas para copiar (1 a 10).",
                    "items": { "type": "string" }
                }
            },
            "required": ["tipo", "titulo", "variacoes"],
            "additionalProperties": false
        },
        "strict": true,
        "eager_input_streaming": true
    }));
    lista
}

fn ferramentas_de_midia() -> Value {
    json!([{
        "name": "gerar_imagem",
        "description": "Gera UMA imagem na tela infinita do projeto. Use quando a pessoa pedir uma imagem ou aprovar uma ideia visual. Escreva a descrição em inglês, detalhada (assunto, ambiente, luz, estilo, enquadramento), respeitando a memória e o guia de estilo do projeto. PERSONAGEM FIXO / REFERÊNCIA: quando a cena tiver um personagem, produto ou estilo que já está numa imagem da tela (os ELEMENTOS LIGADOS a uma cena no resumo da tela, ou os que a pessoa apontar), passe os números desses blocos em `referencias` e, na descrição, chame-os de 'image 1', 'image 2'… na mesma ordem (ex.: 'the bear from image 1 walking on a beach at sunset, same face, fur and clothes'). Sem referência a imagem sai pelo Z-Image Turbo; com referência, pelo FLUX.2 Klein, que mantém o personagem.",
        "input_schema": {
            "type": "object",
            "properties": {
                "descricao": { "type": "string", "description": "Prompt em inglês para o gerador de imagem." },
                "proporcao": { "type": "string", "enum": ["quadrado", "paisagem", "retrato"] },
                "titulo": { "type": "string", "description": "Nome curto em português para o bloco na tela." },
                "referencias": {
                    "type": "array",
                    "description": "Números dos blocos de imagem da tela usados como referência (até 4), na ordem image 1, image 2…",
                    "items": { "type": "integer" }
                },
                "quantidade": { "type": "integer", "description": "Quantas versões (1 a 4). Só use se a pessoa pedir um número; senão vale o que ela escolheu na tela." },
                "esforco": { "type": "string", "enum": ["rapido", "normal", "caprichado"], "description": "Rápido (menor, mais veloz), normal ou caprichado (maior, mais lento). Só use se a pessoa pedir; senão vale o da tela." }
            },
            "required": ["descricao", "proporcao", "titulo"],
            "additionalProperties": false
        },
        "strict": true,
        "eager_input_streaming": true
    }, {
        "name": "gerar_video",
        "description": "Gera UM vídeo curto (1 a 5 s) na tela, com o modelo de vídeo instalado (Wan 2.2 5B). Pode partir de uma imagem que já está na tela (use bloco_inicial com o número do bloco, como aparece em o_que_esta_na_tela) — é o jeito de 'animar' uma imagem aprovada. Escreva a descrição em inglês: o que acontece, movimento de câmera, luz e estilo. Demora alguns minutos.",
        "input_schema": {
            "type": "object",
            "properties": {
                "descricao": { "type": "string", "description": "Prompt em inglês: ação, movimento, câmera, luz, estilo." },
                "proporcao": { "type": "string", "enum": ["quadrado", "paisagem", "retrato"] },
                "segundos": { "type": "integer", "description": "Duração, de 1 a 5." },
                "titulo": { "type": "string", "description": "Nome curto em português para o bloco." },
                "bloco_inicial": { "type": "integer", "description": "Número do bloco de imagem da tela que abre o vídeo (opcional)." },
                "quantidade": { "type": "integer", "description": "Quantas versões (1 a 4). Só use se a pessoa pedir um número; senão vale o que ela escolheu na tela." },
                "esforco": { "type": "string", "enum": ["rapido", "normal", "caprichado"], "description": "Rápido (menor, mais veloz), normal ou caprichado (maior, mais lento). Só use se a pessoa pedir; senão vale o da tela." }
            },
            "required": ["descricao", "proporcao", "segundos", "titulo"],
            "additionalProperties": false
        },
        "strict": true,
        "eager_input_streaming": true
    }, {
        "name": "gerar_musica",
        "description": "Gera UMA música (com voz cantada ou instrumental) na tela, com o modelo de música instalado (ACE-Step 1.5). O estilo vai em inglês, como tags (gênero, instrumentos, clima, voz). A letra usa marcações como [Verse], [Chorus], [Bridge]; deixe vazia para instrumental. Demora um pouco.",
        "input_schema": {
            "type": "object",
            "properties": {
                "estilo": { "type": "string", "description": "Tags em inglês: gênero, instrumentos, clima, tipo de voz." },
                "letra": { "type": "string", "description": "Letra com [Verse]/[Chorus]… ou vazio para instrumental." },
                "segundos": { "type": "integer", "description": "Duração, de 10 a 240." },
                "bpm": { "type": "integer", "description": "Andamento, de 40 a 220." },
                "idioma": { "type": "string", "enum": ["pt", "en", "es", "fr", "it", "ja"] },
                "titulo": { "type": "string", "description": "Nome curto em português para o bloco." }
            },
            "required": ["estilo", "letra", "segundos", "bpm", "idioma", "titulo"],
            "additionalProperties": false
        },
        "strict": true,
        "eager_input_streaming": true
    }, {
        "name": "escrever_roteiro",
        "description": "Escreve um ROTEIRO dividido em cenas e coloca na tela: um bloco com o roteiro inteiro e um bloco por cena, ligados a ele. Use quando a pessoa pedir roteiro, história, episódio, vídeo com começo, meio e fim, ou quando um projeto precisar ser planejado em cenas antes de gerar imagens e vídeos. Escreva em português (ou no idioma pedido), respeitando a memória do projeto. Depois a pessoa aprova e você gera a mídia de cada cena.",
        "input_schema": {
            "type": "object",
            "properties": {
                "titulo": { "type": "string", "description": "Título do roteiro." },
                "ideia": { "type": "string", "description": "A ideia em uma ou duas frases." },
                "cenas": {
                    "type": "array",
                    "description": "As cenas, em ordem (até 30).",
                    "items": {
                        "type": "object",
                        "properties": {
                            "titulo": { "type": "string", "description": "Nome curto da cena." },
                            "texto": { "type": "string", "description": "Narração, falas e ação da cena." },
                            "visual": { "type": "string", "description": "Como a cena deve parecer: lugar, personagens, luz, câmera." }
                        },
                        "required": ["titulo", "texto", "visual"],
                        "additionalProperties": false
                    }
                }
            },
            "required": ["titulo", "ideia", "cenas"],
            "additionalProperties": false
        },
        "strict": true,
        "eager_input_streaming": true
    }, {
        "name": "gerar_voz",
        "description": "Gera uma NARRAÇÃO (voz falada) na tela com o Chatterbox, perto do nível do ElevenLabs. Escreva o texto exatamente como deve ser falado, no idioma pedido (português por padrão), com pontuação natural. Pode imitar a voz de um bloco de áudio da tela (bloco_voz, número do resumo da tela; uma amostra de 10 s basta).",
        "input_schema": {
            "type": "object",
            "properties": {
                "texto": { "type": "string", "description": "O que deve ser falado, já no idioma certo." },
                "idioma": { "type": "string", "enum": ["pt", "en", "es", "fr", "it", "de", "ja", "ko", "zh", "ru", "ar", "hi", "nl", "pl", "tr", "sv", "da", "fi", "no", "el", "he", "ms", "sw"] },
                "titulo": { "type": "string", "description": "Nome curto em português para o bloco." },
                "emocao": { "type": "number", "description": "0 = neutra, 0.5 = natural, 1 = bem expressiva." },
                "bloco_voz": { "type": "integer", "description": "Número do bloco de áudio da tela cuja voz deve ser imitada (opcional)." }
            },
            "required": ["texto", "idioma", "titulo"],
            "additionalProperties": false
        },
        "strict": true,
        "eager_input_streaming": true
    }])
}

/// Conserta a entrada de uma ferramenta: modelos locais pequenos às vezes mandam uma lista ou um
/// objeto como texto (`"variacoes": "[\"a\", \"b\"]"`). Campos assim são lidos de volta como JSON.
pub fn desembrulhar(entrada: Option<&Value>) -> Option<Value> {
    let mut v = entrada?.clone();
    if let Some(obj) = v.as_object_mut() {
        for campo in obj.values_mut() {
            if let Some(s) = campo.as_str() {
                let t = s.trim();
                if (t.starts_with('[') && t.ends_with(']'))
                    || (t.starts_with('{') && t.ends_with('}'))
                {
                    if let Ok(lido) = serde_json::from_str::<Value>(t) {
                        *campo = lido;
                    }
                }
            }
        }
    }
    Some(v)
}

/// Acrescenta as ferramentas ao pedido.
pub fn com_ferramentas(mut pedido: Value) -> Value {
    pedido["tools"] = ferramentas();
    pedido
}

fn agente() -> ureq::Agent {
    let tls = ureq::tls::TlsConfig::builder().root_certs(ureq::tls::RootCerts::PlatformVerifier);
    #[cfg(windows)]
    let tls = tls.provider(ureq::tls::TlsProvider::NativeTls);
    ureq::Agent::config_builder()
        .tls_config(tls.build())
        .http_status_as_error(false)
        .timeout_global(Some(std::time::Duration::from_secs(600)))
        .build()
        .into()
}

/// Envia o pedido e lê a resposta aos poucos, chamando `ao_texto` a cada pedaço de texto.
/// Bloqueia até terminar: chamar fora da thread da tela.
pub fn conversar(
    url: &str,
    chave: &str,
    pedido: &Value,
    mut ao_texto: impl FnMut(&str),
) -> Result<Resposta, String> {
    let mut req = agente()
        .post(url)
        .header("x-api-key", chave)
        .header("anthropic-version", VERSAO_API)
        .header("content-type", "application/json");
    if pedido.get("fallbacks").is_some() {
        req = req.header("anthropic-beta", BETA_FALLBACK);
    }
    let resposta = req
        .send(pedido.to_string())
        .map_err(|e| format!("Sem conexão com a Anthropic: {e}"))?;
    let status = resposta.status().as_u16();
    let mut corpo = resposta.into_body();
    if status != 200 {
        let texto = corpo.read_to_string().unwrap_or_default();
        return Err(explicar_status(status, &texto));
    }
    let mut final_ = Resposta {
        texto: String::new(),
        modelo: String::new(),
        motivo: String::new(),
        ferramentas: vec![],
    };
    let mut em_andamento: Vec<(u64, String, String)> = Vec::new();
    for linha in BufReader::new(corpo.as_reader()).lines() {
        let linha = linha.map_err(|e| format!("A conexão caiu no meio da resposta: {e}"))?;
        match ler_linha_sse(&linha) {
            Some(Evento::Inicio { modelo }) => final_.modelo = modelo,
            Some(Evento::Texto(t)) => {
                ao_texto(&t);
                final_.texto.push_str(&t);
            }
            Some(Evento::FerramentaInicio { indice, nome }) => {
                em_andamento.push((indice, nome, String::new()))
            }
            Some(Evento::FerramentaTrecho { indice, json }) => {
                if let Some(f) = em_andamento.iter_mut().find(|f| f.0 == indice) {
                    f.2.push_str(&json);
                }
            }
            Some(Evento::Fim { motivo }) => final_.motivo = motivo,
            Some(Evento::Erro(e)) => return Err(e),
            None => {}
        }
    }
    final_.ferramentas = em_andamento
        .into_iter()
        .map(|(_, nome, json)| Chamada {
            nome,
            entrada: serde_json::from_str(if json.is_empty() { "{}" } else { &json }).ok(),
        })
        .collect();
    if final_.motivo == "refusal" && final_.texto.trim().is_empty() {
        final_.texto = "Não posso ajudar com esse pedido.".into();
    }
    Ok(final_)
}

/// Pedido simples, sem streaming, devolvendo o texto (usado para atualizar a memória).
pub fn perguntar(url: &str, chave: &str, pedido: &Value) -> Result<String, String> {
    let mut req = agente()
        .post(url)
        .header("x-api-key", chave)
        .header("anthropic-version", VERSAO_API)
        .header("content-type", "application/json");
    if pedido.get("fallbacks").is_some() {
        req = req.header("anthropic-beta", BETA_FALLBACK);
    }
    let resposta = req.send(pedido.to_string()).map_err(|e| e.to_string())?;
    let status = resposta.status().as_u16();
    let texto = resposta
        .into_body()
        .read_to_string()
        .map_err(|e| e.to_string())?;
    if status != 200 {
        return Err(explicar_status(status, &texto));
    }
    let v: Value = serde_json::from_str(&texto).map_err(|e| e.to_string())?;
    if v["stop_reason"] == "refusal" {
        return Err("recusado".into());
    }
    Ok(v["content"]
        .as_array()
        .map(|blocos| {
            blocos
                .iter()
                .filter(|b| b["type"] == "text")
                .filter_map(|b| b["text"].as_str())
                .collect::<Vec<_>>()
                .join("")
        })
        .unwrap_or_default())
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;

    fn msgs() -> Vec<Mensagem> {
        vec![
            Mensagem {
                papel: Papel::Pessoa,
                texto: "oi".into(),
            },
            Mensagem {
                papel: Papel::Ia,
                texto: "  ".into(),
            },
            Mensagem {
                papel: Papel::Ia,
                texto: "olá!".into(),
            },
            Mensagem {
                papel: Papel::Pessoa,
                texto: "faz uma vinheta".into(),
            },
        ]
    }

    #[test]
    fn pedido_do_opus() {
        let p = montar_pedido(Modelo::Opus, "sistema", &msgs(), true);
        assert_eq!(p["model"], "claude-opus-5-5");
        assert_eq!(p["stream"], true);
        assert_eq!(p["fallbacks"], "default");
        assert_eq!(p["output_config"]["effort"], "medium");
        assert_eq!(p["system"], "sistema");
        assert!(
            p.get("thinking").is_none(),
            "Opus 5.5 recusa thinking desligado; omitir"
        );
        assert!(
            p.get("temperature").is_none(),
            "removido na versão 2026-10-21"
        );
        let m = p["messages"].as_array().unwrap();
        assert_eq!(m.len(), 3, "mensagem vazia sai");
        assert_eq!(m[0]["role"], "user");
        assert_eq!(m[1]["role"], "assistant");
    }

    #[test]
    fn haiku_sem_fallback_e_sem_stream() {
        let p = montar_pedido(Modelo::Haiku, "s", &msgs(), false);
        assert_eq!(p["model"], "claude-haiku-5-5");
        assert!(p.get("fallbacks").is_none());
        assert!(p.get("stream").is_none());
        assert_eq!(p["output_config"]["effort"], "low");
    }

    /// DeepSeek: mesmo formato do Claude, sem fallbacks, sem anthropic-beta e sem effort.
    #[test]
    fn pedido_da_deepseek() {
        let p = com_ferramentas(montar_pedido(Modelo::DeepseekPro, "s", &msgs(), true));
        assert_eq!(p["model"], "deepseek-v4-pro");
        assert!(p.get("fallbacks").is_none());
        assert!(p.get("output_config").is_none());
        assert!(p["tools"].is_array());
        assert_eq!(Modelo::DeepseekFlash.provedor(), Provedor::Deepseek);
        assert_eq!(Modelo::Opus.provedor(), Provedor::Anthropic);
        assert!(
            Provedor::Deepseek
                .url()
                .starts_with("https://api.deepseek.com/anthropic")
        );
        assert!(Modelo::DeepseekPro.descricao().contains("China"));
        let mem = para_provedor(
            Provedor::Deepseek,
            montar_pedido(Modelo::Haiku, "s", &msgs(), false),
        );
        assert_eq!(mem["model"], "deepseek-v4-flash");
        assert!(mem.get("output_config").is_none());
        let igual = montar_pedido(Modelo::Haiku, "s", &msgs(), false);
        assert_eq!(para_provedor(Provedor::Anthropic, igual.clone()), igual);
    }

    #[test]
    fn le_o_streaming() {
        assert_eq!(
            ler_linha_sse(
                r#"data: {"type":"message_start","message":{"model":"claude-opus-5-5"}}"#
            ),
            Some(Evento::Inicio {
                modelo: "claude-opus-5-5".into()
            })
        );
        assert_eq!(
            ler_linha_sse(
                r#"data: {"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":"Olá"}}"#
            ),
            Some(Evento::Texto("Olá".into()))
        );
        assert_eq!(
            ler_linha_sse(
                r#"data: {"type":"content_block_delta","index":0,"delta":{"type":"thinking_delta","thinking":""}}"#
            ),
            None,
            "o raciocínio não aparece no chat"
        );
        assert_eq!(
            ler_linha_sse(r#"data: {"type":"message_delta","delta":{"stop_reason":"end_turn"}}"#),
            Some(Evento::Fim {
                motivo: "end_turn".into()
            })
        );
        assert!(matches!(
            ler_linha_sse(r#"data: {"type":"error","error":{"type":"overloaded_error","message":"x"}}"#),
            Some(Evento::Erro(e)) if e.contains("sobrecarregado")
        ));
        assert_eq!(ler_linha_sse("event: ping"), None);
        assert_eq!(ler_linha_sse("data: lixo"), None);
    }

    #[test]
    fn le_pedido_de_ferramenta() {
        assert_eq!(
            ler_linha_sse(
                r#"data: {"type":"content_block_start","index":1,"content_block":{"type":"tool_use","id":"t1","name":"gerar_imagem","input":{}}}"#
            ),
            Some(Evento::FerramentaInicio {
                indice: 1,
                nome: "gerar_imagem".into()
            })
        );
        assert_eq!(
            ler_linha_sse(
                r#"data: {"type":"content_block_delta","index":1,"delta":{"type":"input_json_delta","partial_json":"{\"descricao\":"}}"#
            ),
            Some(Evento::FerramentaTrecho {
                indice: 1,
                json: "{\"descricao\":".into()
            })
        );
    }

    #[test]
    fn ferramentas_bem_definidas() {
        let f = ferramentas();
        let g = &f[0];
        assert_eq!(g["name"], "gerar_imagem");
        assert_eq!(f[1]["name"], "gerar_video");
        assert_eq!(f[2]["name"], "gerar_musica");
        assert_eq!(f[3]["name"], "escrever_roteiro");
        assert_eq!(f[4]["name"], "gerar_voz");
        assert_eq!(f[5]["name"], "escrever_textos");
        assert!(
            f[5]["description"]
                .as_str()
                .unwrap()
                .contains("descricao_youtube")
        );
        assert_eq!(
            f[5]["input_schema"]["properties"]["tipo"]["enum"]
                .as_array()
                .unwrap()
                .len(),
            8
        );
        let idiomas = f[4]["input_schema"]["properties"]["idioma"]["enum"]
            .as_array()
            .unwrap();
        assert!(
            idiomas
                .iter()
                .all(|i| crate::voz::IDIOMAS.contains(&i.as_str().unwrap()))
        );
        assert_eq!(f[1]["input_schema"]["additionalProperties"], false);
        for i in [0, 1] {
            let props = &f[i]["input_schema"]["properties"];
            assert_eq!(props["esforco"]["enum"][2], "caprichado");
            assert!(props["quantidade"].is_object());
            let req = f[i]["input_schema"]["required"].as_array().unwrap();
            assert!(!req.iter().any(|r| r == "quantidade" || r == "esforco"));
        }
        assert_eq!(g["input_schema"]["additionalProperties"], false);
        assert_eq!(g["strict"], true);
        let p = com_ferramentas(montar_pedido(Modelo::Opus, "s", &msgs(), true));
        assert!(p["tools"].is_array());
        assert!(
            p.get("tool_choice").is_none(),
            "Opus 5.5 recusa uso forçado"
        );
    }

    #[test]
    fn explica_erros_em_portugues() {
        assert!(explicar_status(401, "").contains("chave"));
        assert!(explicar_status(429, "").contains("Limite"));
        assert!(
            explicar_status(
                400,
                r#"{"error":{"message":"Your credit balance is too low"}}"#
            )
            .contains("créditos")
        );
        assert_eq!(
            explicar_status(500, r#"{"error":{"message":"falhou"}}"#),
            "Erro 500 da API: falhou"
        );
    }

    /// Servidor de mentira que responde uma vez com `status` e `corpo`, e devolve o pedido recebido.
    fn servidor(status: u16, corpo: &'static str) -> (String, std::thread::JoinHandle<String>) {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/v1/messages", l.local_addr().unwrap());
        let h = std::thread::spawn(move || {
            let (mut s, _) = l.accept().unwrap();
            let mut recebido = Vec::new();
            let mut buf = [0u8; 65536];
            loop {
                let n = s.read(&mut buf).unwrap();
                recebido.extend_from_slice(&buf[..n]);
                let t = String::from_utf8_lossy(&recebido);
                if let Some(fim) = t.find("\r\n\r\n") {
                    let tam: usize = t
                        .lines()
                        .find_map(|l| {
                            l.to_ascii_lowercase()
                                .strip_prefix("content-length:")
                                .map(|v| v.trim().parse().unwrap())
                        })
                        .unwrap_or(0);
                    if recebido.len() >= fim + 4 + tam {
                        break;
                    }
                }
            }
            let r = format!(
                "HTTP/1.1 {status} X\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
                corpo.len()
            );
            s.write_all(r.as_bytes()).unwrap();
            String::from_utf8_lossy(&recebido).into_owned()
        });
        (url, h)
    }

    #[test]
    fn conversa_completa_com_streaming() {
        let sse = "event: message_start\ndata: {\"type\":\"message_start\",\"message\":{\"model\":\"claude-opus-5-5\"}}\n\n\
                   event: content_block_delta\ndata: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"text_delta\",\"text\":\"Oi, \"}}\n\n\
                   event: content_block_delta\ndata: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"text_delta\",\"text\":\"Valter!\"}}\n\n\
                   event: message_delta\ndata: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"end_turn\"}}\n\n";
        let (url, h) = servidor(200, sse);
        let mut pedacos = Vec::new();
        let r = conversar(
            &url,
            "sk-ant-teste",
            &montar_pedido(Modelo::Opus, "s", &msgs(), true),
            |t| pedacos.push(t.to_string()),
        )
        .unwrap();
        assert_eq!(pedacos, vec!["Oi, ", "Valter!"]);
        assert_eq!(
            r,
            Resposta {
                texto: "Oi, Valter!".into(),
                modelo: "claude-opus-5-5".into(),
                motivo: "end_turn".into(),
                ferramentas: vec![]
            }
        );
        let pedido = h.join().unwrap().to_ascii_lowercase();
        assert!(pedido.contains("x-api-key: sk-ant-teste"));
        assert!(pedido.contains("anthropic-version: 2026-10-21"));
        assert!(pedido.contains("anthropic-beta: server-side-fallback-2026-07-01"));
    }

    #[test]
    fn junta_a_entrada_da_ferramenta() {
        let sse = "data: {\"type\":\"message_start\",\"message\":{\"model\":\"claude-opus-5-5\"}}\n\
                   data: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"text_delta\",\"text\":\"Gerando!\"}}\n\
                   data: {\"type\":\"content_block_start\",\"index\":1,\"content_block\":{\"type\":\"tool_use\",\"id\":\"t\",\"name\":\"gerar_imagem\",\"input\":{}}}\n\
                   data: {\"type\":\"content_block_delta\",\"index\":1,\"delta\":{\"type\":\"input_json_delta\",\"partial_json\":\"{\\\"descricao\\\": \\\"a fox\\\", \"}}\n\
                   data: {\"type\":\"content_block_delta\",\"index\":1,\"delta\":{\"type\":\"input_json_delta\",\"partial_json\":\"\\\"proporcao\\\": \\\"quadrado\\\", \\\"titulo\\\": \\\"Raposa\\\"}\"}}\n\
                   data: {\"type\":\"content_block_start\",\"index\":2,\"content_block\":{\"type\":\"tool_use\",\"id\":\"u\",\"name\":\"gerar_imagem\",\"input\":{}}}\n\
                   data: {\"type\":\"content_block_delta\",\"index\":2,\"delta\":{\"type\":\"input_json_delta\",\"partial_json\":\"{quebrado\"}}\n\
                   data: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"tool_use\"}}\n";
        let (url, _h) = servidor(200, sse);
        let r = conversar(&url, "k", &json!({}), |_| {}).unwrap();
        assert_eq!(r.texto, "Gerando!");
        assert_eq!(r.motivo, "tool_use");
        assert_eq!(r.ferramentas.len(), 2);
        assert_eq!(
            r.ferramentas[0].entrada,
            Some(json!({"descricao": "a fox", "proporcao": "quadrado", "titulo": "Raposa"}))
        );
        assert_eq!(r.ferramentas[1].entrada, None, "JSON quebrado não executa");
    }

    #[test]
    fn chave_recusada_vira_mensagem_clara() {
        let (url, _h) = servidor(
            401,
            r#"{"type":"error","error":{"type":"authentication_error","message":"invalid x-api-key"}}"#,
        );
        let e = conversar(
            &url,
            "sk-ant-ruim",
            &montar_pedido(Modelo::Haiku, "s", &msgs(), true),
            |_| {},
        )
        .unwrap_err();
        assert!(e.contains("chave"), "{e}");
    }

    #[test]
    fn perguntar_junta_os_textos() {
        let (url, _h) = servidor(
            200,
            r##"{"content":[{"type":"thinking","thinking":""},{"type":"text","text":"# Memória"}],"stop_reason":"end_turn"}"##,
        );
        assert_eq!(
            perguntar(
                &url,
                "k",
                &montar_pedido(Modelo::Haiku, "s", &msgs(), false)
            )
            .unwrap(),
            "# Memória"
        );
    }
}
