//! IA: do roteiro ao vídeo montado.
//!
//! O Claude lê o roteiro e devolve um **script OZ** (JSON): as cenas na ordem, com a fala, a
//! mídia de cada uma, o que aparece na tela, tarjas e transições, mais legenda, música, voz e cor
//! do vídeo inteiro. O app executa o script com os mesmos comandos da edição à mão; tudo fica
//! editável e um Ctrl+Z desfaz a montagem inteira.
//!
//! Dois caminhos, o mesmo script:
//! - **Chave da API**: o app pede ao Claude direto (resposta já no formato, por saída estruturada).
//! - **Pelo site** (conta grátis): o app monta o pedido, a pessoa cola no claude.ai e traz de volta
//!   a resposta; o app acha o JSON dentro do texto.

use std::path::Path;

use filmcraft_engine::{EngineError, Session};
use filmcraft_project::{ClipId, ItemId, ItemKind};
use filmcraft_time::{TICKS_PER_SECOND, Tick};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::{edicao, packs, propriedades_clipe};

/// Modelo usado com a chave da API.
pub const MODELO: &str = "claude-opus-5-5";
const URL_API: &str = "https://api.anthropic.com/v1/messages";

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Tarja {
    pub nome: String,
    #[serde(default)]
    pub funcao: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Cena {
    /// O que é falado (ou narrado) na cena; vira a legenda.
    pub texto: String,
    /// Nome de um arquivo da aba Mídia; sem mídia, a cena vira um cartão com o texto.
    pub midia: Option<String>,
    /// Duração; sem ela, a da mídia (ou o tempo de falar o texto).
    pub segundos: Option<f64>,
    /// Texto grande na tela (título da cena).
    pub na_tela: Option<String>,
    pub tarja: Option<Tarja>,
    /// Como a cena entra: "corte", "dissolver" ou "preto".
    pub transicao: Option<String>,
}

/// O script OZ: o vídeo inteiro.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Script {
    pub cenas: Vec<Cena>,
    /// Nome do preset de legenda (ver `oz_ponte::legendas::presets`); sem ele, sem legenda.
    pub legendas: Option<String>,
    /// Nome de um arquivo de música da aba Mídia (abaixa sozinha na fala).
    pub musica: Option<String>,
    pub melhorar_voz: bool,
    /// Visual pronto de cor (ver `propriedades_clipe::VISUAIS`).
    pub visual: Option<String>,
}

/// Uma mídia do projeto que a IA pode usar.
#[derive(Clone, Debug, PartialEq)]
pub struct Midia {
    pub item: ItemId,
    pub nome: String,
    pub segundos: f64,
    pub imagem: bool,
}

pub fn midias(s: &Session) -> Vec<Midia> {
    let mut v: Vec<Midia> = s
        .project
        .items
        .values()
        .filter(|i| matches!(i.kind, ItemKind::Media(_)))
        .map(|i| {
            let (imagem, _) = s.project.source_streams(i.id);
            Midia { item: i.id, nome: i.name.clone(), segundos: seg(i.duration()), imagem }
        })
        .collect();
    v.sort_by(|a, b| a.nome.cmp(&b.nome));
    v
}

fn seg(t: Tick) -> f64 {
    t.0 as f64 / TICKS_PER_SECOND as f64
}

fn tick(s: f64) -> Tick {
    Tick((s * TICKS_PER_SECOND as f64).round() as i64)
}

/// A mídia com esse nome (sem diferença de maiúsculas; a extensão é opcional).
fn achar_midia<'a>(lista: &'a [Midia], nome: &str) -> Option<&'a Midia> {
    let alvo = nome.trim().to_lowercase();
    let sem_ext = |n: &str| n.rsplit_once('.').map_or(n.to_string(), |(a, _)| a.to_string());
    lista.iter().find(|m| m.nome.to_lowercase() == alvo).or_else(|| lista.iter().find(|m| sem_ext(&m.nome.to_lowercase()) == sem_ext(&alvo)))
}

// ---------------------------------------------------------------------------------------------
// O pedido
// ---------------------------------------------------------------------------------------------

/// O esquema JSON do script (para a saída estruturada da API e para o pedido pelo site).
pub fn esquema() -> Value {
    let talvez = |t: Value| json!({"anyOf": [t, {"type": "null"}]});
    json!({
        "type": "object",
        "additionalProperties": false,
        "required": ["cenas", "legendas", "musica", "melhorar_voz", "visual"],
        "properties": {
            "cenas": {
                "type": "array",
                "items": {
                    "type": "object",
                    "additionalProperties": false,
                    "required": ["texto", "midia", "segundos", "na_tela", "tarja", "transicao"],
                    "properties": {
                        "texto": {"type": "string"},
                        "midia": talvez(json!({"type": "string"})),
                        "segundos": talvez(json!({"type": "number"})),
                        "na_tela": talvez(json!({"type": "string"})),
                        "tarja": talvez(json!({
                            "type": "object",
                            "additionalProperties": false,
                            "required": ["nome", "funcao"],
                            "properties": {"nome": {"type": "string"}, "funcao": {"type": "string"}}
                        })),
                        "transicao": talvez(json!({"type": "string", "enum": ["corte", "dissolver", "preto"]}))
                    }
                }
            },
            "legendas": talvez(json!({"type": "string"})),
            "musica": talvez(json!({"type": "string"})),
            "melhorar_voz": {"type": "boolean"},
            "visual": talvez(json!({"type": "string"}))
        }
    })
}

/// As instruções do pedido: o formato do script, as mídias do projeto e o que existe no app.
pub fn instrucoes(lista: &[Midia], formato: (u32, u32)) -> String {
    let midias = if lista.is_empty() {
        "(nenhuma: o projeto ainda não tem vídeos nem músicas; use cartões de texto)".to_string()
    } else {
        lista.iter().map(|m| format!("- {} ({}, {:.1} s)", m.nome, if m.imagem { "vídeo/imagem" } else { "só som" }, m.segundos)).collect::<Vec<_>>().join("\n")
    };
    let presets = oz_ponte::legendas::presets().iter().map(|p| p.nome).collect::<Vec<_>>().join(", ");
    let visuais = propriedades_clipe::VISUAIS[1..].join(", ");
    format!(
        "Você monta vídeos no OZ Vídeo, um editor de vídeo. A partir do roteiro, devolva um script OZ: \
um objeto JSON que segue exatamente o esquema abaixo. O app executa o script e põe tudo na timeline.\n\n\
Formato do vídeo: {w}×{h}.\n\n\
Mídias do projeto (use só estes nomes, exatamente como estão):\n{midias}\n\n\
Regras:\n\
- Cada cena é um trecho do roteiro, na ordem. \"texto\" é o que é falado na cena (vira legenda).\n\
- \"midia\": o vídeo que aparece na cena (um nome da lista) ou null; sem mídia, a cena vira um cartão com o texto.\n\
- \"segundos\": a duração da cena, ou null para usar a da mídia (ou o tempo de falar o texto).\n\
- \"na_tela\": título curto em destaque, ou null. Use pouco: abertura, mudança de assunto, números.\n\
- \"tarja\": nome e função da pessoa que aparece pela primeira vez, ou null.\n\
- \"transicao\": \"corte\" (padrão), \"dissolver\" ou \"preto\" (entre blocos de assunto).\n\
- \"legendas\": um destes presets ou null: {presets}.\n\
- \"musica\": um arquivo de \"só som\" da lista, ou null.\n\
- \"melhorar_voz\": true se há gente falando nos vídeos.\n\
- \"visual\": um destes visuais de cor ou null: {visuais}.\n\n\
Esquema:\n{esquema}",
        w = formato.0,
        h = formato.1,
        esquema = serde_json::to_string_pretty(&esquema()).unwrap_or_default(),
    )
}

/// O pedido completo para colar no claude.ai (conta grátis).
pub fn pedido_para_o_site(roteiro: &str, lista: &[Midia], formato: (u32, u32)) -> String {
    format!(
        "{}\n\nResponda só com o JSON, dentro de um bloco ```json, sem nenhuma explicação.\n\nRoteiro:\n\"\"\"\n{}\n\"\"\"",
        instrucoes(lista, formato),
        roteiro.trim()
    )
}

/// Acha o JSON dentro de uma resposta colada (com ou sem o bloco ```json e texto em volta).
pub fn achar_json(resposta: &str) -> Option<&str> {
    let t = resposta.trim();
    let dentro_do_bloco = t.split("```").skip(1).step_by(2).map(|b| b.trim_start_matches("json").trim()).find(|b| b.starts_with('{'));
    match dentro_do_bloco {
        Some(b) => Some(b),
        None => match (t.find('{'), t.rfind('}')) {
            (Some(a), Some(b)) if b > a => Some(&t[a..=b]),
            _ => None,
        },
    }
}

/// O pedido para colar no claude.ai (conta grátis), para qualquer tarefa: instruções + conteúdo.
pub fn pedido_site(sistema: &str, texto: &str, esquema: &Value) -> String {
    format!(
        "{sistema}\n\nResponda só com o JSON, dentro de um bloco ```json, sem nenhuma explicação, neste formato (JSON Schema):\n{}\n\n{}",
        serde_json::to_string(esquema).unwrap_or_default(),
        texto.trim()
    )
}

/// Acha o script dentro da resposta (com ou sem o bloco ```json e texto em volta).
pub fn ler_script(resposta: &str) -> Result<Script, String> {
    let Some(candidato) = achar_json(resposta) else {
        return Err("Não achei o script na resposta. Cole a resposta inteira do Claude (o bloco que começa com {).".into());
    };
    let script: Script = serde_json::from_str(candidato).map_err(|e| format!("O script veio com um erro: {e}"))?;
    if script.cenas.is_empty() {
        return Err("O script não tem cenas.".into());
    }
    Ok(script)
}

// ---------------------------------------------------------------------------------------------
// A chamada com a chave da API
// ---------------------------------------------------------------------------------------------

/// Onde a chave fica guardada: `%APPDATA%/oz-video/chave-claude.txt` (só neste computador).
fn arquivo_da_chave() -> Option<std::path::PathBuf> {
    std::env::var("APPDATA").ok().map(|a| std::path::PathBuf::from(a).join("oz-video").join("chave-claude.txt"))
}

/// A chave salva (ou a da variável `ANTHROPIC_API_KEY`).
pub fn chave_salva() -> Option<String> {
    arquivo_da_chave()
        .and_then(|a| std::fs::read_to_string(a).ok())
        .map(|c| c.trim().to_string())
        .filter(|c| !c.is_empty())
        .or_else(|| std::env::var("ANTHROPIC_API_KEY").ok().filter(|c| !c.trim().is_empty()))
}

pub fn salvar_chave(chave: &str) -> Result<(), String> {
    let a = arquivo_da_chave().ok_or("não achei a pasta do usuário")?;
    if let Some(p) = a.parent() {
        std::fs::create_dir_all(p).map_err(|e| e.to_string())?;
    }
    std::fs::write(a, chave.trim()).map_err(|e| e.to_string())
}

pub fn apagar_chave() {
    if let Some(a) = arquivo_da_chave() {
        let _ = std::fs::remove_file(a);
    }
}

/// O corpo do pedido à API: saída estruturada no esquema do script, e se o pedido for recusado
/// pelos filtros de segurança, outro modelo tenta de novo no servidor (`fallbacks`).
pub fn corpo_do_pedido(roteiro: &str, lista: &[Midia], formato: (u32, u32)) -> Value {
    corpo_json(&instrucoes(lista, formato), &format!("Roteiro:\n\"\"\"\n{}\n\"\"\"", roteiro.trim()), &esquema())
}

/// O corpo de um pedido qualquer com saída estruturada: instruções + conteúdo + formato da resposta.
pub fn corpo_json(sistema: &str, texto: &str, esquema: &Value) -> Value {
    json!({
        "model": MODELO,
        "max_tokens": 16000,
        "fallbacks": "default",
        "system": sistema,
        "output_config": {"effort": "medium", "format": {"type": "json_schema", "schema": esquema}},
        "messages": [{"role": "user", "content": texto}]
    })
}

/// Lê a resposta da API: o texto (o JSON do script) ou o motivo de não ter vindo.
pub fn texto_da_resposta(r: &Value) -> Result<String, String> {
    if let Some(e) = r.get("error") {
        return Err(format!("O Claude respondeu com erro: {}", e.get("message").and_then(Value::as_str).unwrap_or("desconhecido")));
    }
    match r.get("stop_reason").and_then(Value::as_str) {
        Some("refusal") => return Err("O Claude recusou o pedido. Tente reescrever o roteiro.".into()),
        Some("max_tokens") => return Err("O roteiro ficou grande demais para uma resposta só. Tente dividir em partes.".into()),
        _ => {}
    }
    let texto: String = r.get("content").and_then(Value::as_array).into_iter().flatten().filter(|b| b.get("type").and_then(Value::as_str) == Some("text")).filter_map(|b| b.get("text").and_then(Value::as_str)).collect();
    if texto.trim().is_empty() { Err("A resposta veio vazia.".into()) } else { Ok(texto) }
}

/// Cliente HTTPS (TLS em Rust puro, certificados do Windows), o mesmo do download do modelo de
/// transcrição. Não trata código de erro HTTP como falha: quem chama lê a resposta.
pub(crate) fn agente_https() -> ureq::Agent {
    let provedor = std::sync::Arc::new(rustls_rustcrypto::provider());
    ureq::Agent::config_builder()
        .tls_config(
            ureq::tls::TlsConfig::builder()
                .provider(ureq::tls::TlsProvider::Rustls)
                .root_certs(ureq::tls::RootCerts::PlatformVerifier)
                .unversioned_rustls_crypto_provider(provedor)
                .build(),
        )
        .timeout_global(Some(std::time::Duration::from_secs(600)))
        .http_status_as_error(false)
        .build()
        .into()
}

/// Pede o script ao Claude (bloqueia: chamar numa thread).
pub fn pedir_ao_claude(chave: &str, roteiro: &str, lista: &[Midia], formato: (u32, u32)) -> Result<Script, String> {
    ler_script(&enviar(chave, &corpo_do_pedido(roteiro, lista, formato))?)
}

/// Pede ao Claude uma resposta em JSON no formato dado (bloqueia: chamar numa thread). Serve para
/// qualquer tarefa (roteiro, cortes...). Devolve o texto do JSON.
pub fn pedir_json(chave: &str, sistema: &str, texto: &str, esquema: &Value) -> Result<String, String> {
    enviar(chave, &corpo_json(sistema, texto, esquema))
}

fn enviar(chave: &str, corpo: &Value) -> Result<String, String> {
    let agente = agente_https();
    let corpo = serde_json::to_string(corpo).map_err(|e| e.to_string())?;
    let mut resp = agente
        .post(URL_API)
        .header("x-api-key", chave.trim())
        .header("anthropic-version", "2026-10-21")
        .header("anthropic-beta", "server-side-fallback-2026-07-01")
        .header("content-type", "application/json")
        .send(corpo)
        .map_err(|e| format!("Sem conexão com o Claude: {e}"))?;
    let status = resp.status().as_u16();
    let texto = resp.body_mut().read_to_string().map_err(|e| e.to_string())?;
    let v: Value = serde_json::from_str(&texto).map_err(|_| format!("Resposta estranha do Claude (código {status})."))?;
    if status == 401 {
        return Err("A chave não foi aceita. Confira a chave em console.anthropic.com.".into());
    }
    texto_da_resposta(&v)
}

// ---------------------------------------------------------------------------------------------
// A montagem
// ---------------------------------------------------------------------------------------------

/// O que a montagem fez.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Resumo {
    pub cenas: usize,
    pub textos: usize,
    pub legendas: bool,
    pub musica: bool,
    /// Mídias citadas no script que não estão no projeto (a cena virou cartão).
    pub faltaram: Vec<String>,
    pub duracao: f64,
}

/// Duração de uma cena: a pedida, a da mídia ou o tempo de falar o texto (2,6 palavras por s).
fn duracao_da_cena(c: &Cena, midia: Option<&Midia>) -> f64 {
    let falar = (c.texto.split_whitespace().count() as f64 / 2.6 + 0.6).max(2.0);
    match (c.segundos.filter(|s| *s > 0.2), midia) {
        (Some(s), Some(m)) => s.min(m.segundos),
        (Some(s), None) => s,
        (None, Some(m)) => m.segundos.min(falar.max(4.0)),
        (None, None) => falar,
    }
}

/// Palavras com tempo estimado (o texto do roteiro espalhado pela duração da cena, pelo
/// tamanho de cada palavra): legenda sem precisar transcrever.
fn palavras_estimadas(texto: &str, inicio: f64, duracao: f64) -> Vec<oz_ponte::legendas::Palavra> {
    let palavras: Vec<&str> = texto.split_whitespace().collect();
    let pesos: Vec<f64> = palavras.iter().map(|p| p.chars().count() as f64 + 1.0).collect();
    let total: f64 = pesos.iter().sum();
    let (a, util) = (inicio + 0.1, (duracao - 0.2).max(0.3));
    let mut t = a;
    palavras
        .iter()
        .zip(&pesos)
        .map(|(p, w)| {
            let d = util * w / total.max(1.0);
            let pal = oz_ponte::legendas::Palavra { texto: (*p).to_string(), inicio: tick(t), fim: tick(t + d * 0.92) };
            t += d;
            pal
        })
        .collect()
}

fn erro(e: impl ToString) -> EngineError {
    EngineError::Other(e.to_string())
}

/// Grava um motion Full HD na pasta (adaptado ao formato do projeto) e põe na timeline em `t`.
fn por_motion(s: &mut Session, pasta: &Path, nome: &str, conteudo: &str, t: Tick, formato: (u32, u32)) -> filmcraft_engine::Result<()> {
    std::fs::create_dir_all(pasta).map_err(erro)?;
    let arq = crate::projeto::livre(&pasta.join(format!("{}.ozmotion", packs::nome_limpo(nome))));
    std::fs::write(&arq, conteudo).map_err(erro)?;
    packs::adaptar_ao_projeto(&arq, formato.0, formato.1).map_err(erro)?;
    s.execute("graphics.newFromFile", json!({"path": arq.to_string_lossy(), "time": t.0}))?;
    Ok(())
}

/// Executa o script no fim da timeline aberta, num passo só de desfazer. Os motions novos vão
/// para `pasta`.
pub fn montar(s: &mut Session, script: &Script, pasta: &Path) -> Result<Resumo, String> {
    let q = s.active_sequence().ok_or("sem sequência aberta")?;
    let formato = (q.settings.width, q.settings.height);
    let fps = (q.settings.frame_rate.num, q.settings.frame_rate.den);
    let inicio = q.all_tracks().flat_map(|t| t.items.iter()).map(|i| i.end()).max().unwrap_or(Tick::ZERO);
    let lista = midias(s);
    let visual = script.visual.as_deref().and_then(|v| propriedades_clipe::VISUAIS.iter().position(|n| n.eq_ignore_ascii_case(v.trim()))).filter(|i| *i > 0);
    let mut resumo = Resumo { cenas: script.cenas.len(), ..Default::default() };
    let r = s.edit_group("Montar o roteiro", |s| {
        let mut t = seg(inicio);
        let mut palavras = Vec::new();
        let (mut videos, mut audios): (Vec<ClipId>, Vec<ClipId>) = (Vec::new(), Vec::new());
        for (k, c) in script.cenas.iter().enumerate() {
            let m = c.midia.as_deref().and_then(|n| {
                let achada = achar_midia(&lista, n).filter(|m| m.imagem);
                if achada.is_none() {
                    resumo.faltaram.push(n.to_string());
                }
                achada
            });
            let dur = duracao_da_cena(c, m);
            match m {
                Some(m) => {
                    let r = s.execute("timeline.place", json!({"item": m.item.0, "track": "V1", "audioTrack": "A1", "time": tick(t).0, "sourceIn": 0, "duration": tick(dur).0, "insert": false}))?;
                    let ids: Vec<ClipId> = r["clips"].as_array().into_iter().flatten().filter_map(Value::as_u64).map(ClipId).collect();
                    let q = s.active_sequence().ok_or(EngineError::NoSequence)?;
                    let (v, a): (Vec<ClipId>, Vec<ClipId>) = ids.iter().partition(|id| q.video_tracks.iter().any(|tr| tr.items.iter().any(|i| i.id == **id)));
                    if k > 0
                        && let Some(efeito) = match c.transicao.as_deref() {
                            Some("dissolver") => Some("cross_dissolve"),
                            Some("preto") => Some("dip_to_black"),
                            _ => None,
                        }
                        && let Some(primeiro) = v.first()
                    {
                        let quadros = (0.5 * fps.0 as f64 / fps.1.max(1) as f64).round() as i64;
                        edicao::aplicar_transicao(s, *primeiro, true, efeito, quadros).map_err(erro)?;
                    }
                    videos.extend(v);
                    audios.extend(a);
                }
                None => {
                    let texto = c.na_tela.as_deref().filter(|x| !x.trim().is_empty()).unwrap_or(&c.texto);
                    por_motion(s, pasta, &format!("Cena {}", k + 1), &packs::cartao(texto.trim(), dur), tick(t), formato)?;
                    resumo.textos += 1;
                }
            }
            if m.is_some()
                && let Some(titulo) = c.na_tela.as_deref().filter(|x| !x.trim().is_empty())
            {
                por_motion(s, pasta, titulo, &packs::titulo(titulo.trim(), dur.min(4.0)), tick(t), formato)?;
                resumo.textos += 1;
            }
            if let Some(tj) = c.tarja.as_ref().filter(|tj| !tj.nome.trim().is_empty()) {
                por_motion(s, pasta, &format!("Tarja {}", tj.nome), &packs::tarja(tj.nome.trim(), tj.funcao.trim(), dur.min(5.0)), tick(t + 0.3), formato)?;
                resumo.textos += 1;
            }
            palavras.extend(palavras_estimadas(&c.texto, t, dur));
            t += dur;
        }
        resumo.duracao = t - seg(inicio);
        // legenda do roteiro (tempos estimados; com a transcrição do áudio fica no tempo exato)
        if let Some(preset) = script.legendas.as_deref()
            && !palavras.is_empty()
        {
            let estilo = oz_ponte::legendas::presets().into_iter().find(|p| p.nome.eq_ignore_ascii_case(preset.trim())).map(|p| p.estilo).unwrap_or_default();
            if let Some((proj, comp, comeco)) = oz_ponte::legendas::motion_legendas(formato.0, formato.1, fps, &palavras, &estilo) {
                std::fs::create_dir_all(pasta).map_err(erro)?;
                let arq = crate::projeto::livre(&pasta.join("Legendas do roteiro.ozmotion"));
                let dados = oz_ponte::legendas::DadosLegendas { palavras: palavras.clone(), estilo };
                std::fs::write(&arq, oz_ponte::escrever_arquivo_com(&proj, comp, Some(json!({ oz_ponte::legendas::CHAVE_EXTRA: dados })))).map_err(erro)?;
                s.execute("graphics.newFromFile", json!({"path": arq.to_string_lossy(), "time": comeco.0}))?;
                resumo.legendas = true;
            }
        }
        if let Some(nome) = script.musica.as_deref() {
            match achar_midia(&lista, nome) {
                Some(m) => {
                    let dur = m.segundos.min(resumo.duracao);
                    let r = s.execute("timeline.place", json!({"item": m.item.0, "audioTrack": "new", "video": false, "time": inicio.0, "sourceIn": 0, "duration": tick(dur).0, "insert": false}))?;
                    if let Some(clip) = r["clips"].as_array().and_then(|c| c.first()).and_then(Value::as_u64).map(ClipId) {
                        // abaixa na fala só se houver fala (vídeos com som)
                        if !audios.is_empty() {
                            edicao::abaixar_na_fala(s, clip, true, -12.0).map_err(erro)?;
                        }
                        edicao::fade_audio(s, clip, false, Some(1.0)).map_err(erro)?;
                        resumo.musica = true;
                    }
                }
                None => resumo.faltaram.push(nome.to_string()),
            }
        }
        if script.melhorar_voz {
            for a in &audios {
                edicao::tratar_voz(s, *a, &edicao::Voz::MELHORAR, true).map_err(erro)?;
            }
        }
        if let Some(i) = visual {
            for v in &videos {
                propriedades_clipe::escrever_cor(s, *v, &propriedades_clipe::Cor { visual: i as u32, ..Default::default() }, true).map_err(erro)?;
            }
        }
        Ok(())
    });
    r.map_err(|e| e.to_string())?;
    Ok(resumo)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn demo() -> Session {
        let mut s = oz_motor::nova_sessao();
        s.execute("file.openDemoProject", json!({})).unwrap();
        s
    }

    #[test]
    fn le_o_script_com_ou_sem_bloco_e_texto_em_volta() {
        let puro = r#"{"cenas":[{"texto":"Oi","midia":null,"segundos":null,"na_tela":null,"tarja":null,"transicao":null}],"legendas":null,"musica":null,"melhorar_voz":false,"visual":null}"#;
        assert_eq!(ler_script(puro).unwrap().cenas.len(), 1);
        let com_bloco = format!("Claro! Aqui está:\n\n```json\n{puro}\n```\n\nQualquer coisa me avise.");
        assert_eq!(ler_script(&com_bloco).unwrap().cenas[0].texto, "Oi");
        // campos que faltam ficam no padrão
        assert_eq!(ler_script(r#"{"cenas":[{"texto":"Só isso"}]}"#).unwrap().cenas[0].midia, None);
        assert!(ler_script("não sei").is_err());
        assert!(ler_script(r#"{"cenas":[]}"#).is_err(), "sem cenas");
    }

    #[test]
    fn pedido_lista_as_midias_e_o_corpo_pede_o_esquema() {
        let s = demo();
        let lista = midias(&s);
        assert!(lista.iter().any(|m| m.nome == "Ocean_Sunset.mp4" && m.imagem));
        let pedido = pedido_para_o_site("Fala galera", &lista, (1080, 1920));
        assert!(pedido.contains("Ocean_Sunset.mp4") && pedido.contains("1080×1920") && pedido.contains("Fala galera") && pedido.contains("```json"));
        let corpo = corpo_do_pedido("Fala galera", &lista, (1080, 1920));
        assert_eq!(corpo["model"], MODELO);
        let outro = corpo_json("regras", "conteúdo", &json!({"type": "object"}));
        assert_eq!(outro["system"], "regras");
        assert_eq!(outro["messages"][0]["content"], "conteúdo");
        assert_eq!(outro["output_config"]["format"]["schema"]["type"], "object");
        assert_eq!(achar_json("texto ```json\n{\"a\":1}\n``` fim"), Some("{\"a\":1}"));
        assert_eq!(achar_json("sem nada"), None);
        assert!(pedido_site("regras", "conteúdo", &json!({"type": "object"})).contains("```json"));
        assert_eq!(corpo["output_config"]["format"]["type"], "json_schema");
        assert_eq!(corpo["output_config"]["format"]["schema"]["additionalProperties"], false);
        // a resposta da API: só os blocos de texto; recusa e erro viram mensagem
        let ok = json!({"stop_reason": "end_turn", "content": [{"type": "thinking", "thinking": ""}, {"type": "text", "text": "{\"cenas\":[{\"texto\":\"a\"}]}"}]});
        assert!(ler_script(&texto_da_resposta(&ok).unwrap()).is_ok());
        assert!(texto_da_resposta(&json!({"stop_reason": "refusal", "content": []})).unwrap_err().contains("recusou"));
        assert!(texto_da_resposta(&json!({"type": "error", "error": {"message": "invalid x-api-key"}})).unwrap_err().contains("invalid x-api-key"));
    }

    #[test]
    fn monta_cenas_textos_legenda_e_musica_e_um_ctrl_z_desfaz() {
        let mut s = demo();
        let pasta = std::env::temp_dir().join(format!("oz-video-ia-{}", std::process::id()));
        let antes = s.active_sequence().unwrap().all_tracks().map(|t| t.items.len()).sum::<usize>();
        let fim_antes = s.active_sequence().unwrap().all_tracks().flat_map(|t| t.items.iter()).map(|i| i.end()).max().unwrap();
        let script = ler_script(
            r#"{"cenas":[
                {"texto":"Bem-vindos ao canal","midia":null,"segundos":3,"na_tela":"BEM-VINDOS","tarja":null,"transicao":null},
                {"texto":"Hoje vamos ver o pôr do sol na praia","midia":"Ocean_Sunset","segundos":4,"na_tela":null,"tarja":{"nome":"Valtz","funcao":"criador"},"transicao":"corte"},
                {"texto":"E a aurora boreal","midia":"Aurora_Timelapse.mp4","segundos":3,"na_tela":"AURORA","tarja":null,"transicao":"dissolver"},
                {"texto":"Até a próxima","midia":"Nao_Existe.mp4","segundos":2,"na_tela":null,"tarja":null,"transicao":null}
            ],"legendas":"Pop","musica":"Ambient_Score.wav","melhorar_voz":true,"visual":"Filme quente"}"#,
        )
        .unwrap();
        let n_desfazer = s.history.undo.len();
        let r = montar(&mut s, &script, &pasta).unwrap();
        assert_eq!(r.cenas, 4);
        assert_eq!(r.faltaram, vec!["Nao_Existe.mp4".to_string()], "a mídia que não existe vira cartão");
        assert_eq!(r.textos, 4, "cartões da 1ª e da 4ª cena, tarja da 2ª, título da 3ª: {r:?}");
        assert!(r.legendas && r.musica);
        assert!((r.duracao - 12.0).abs() < 0.1, "{}", r.duracao);
        let q = s.active_sequence().unwrap();
        let depois_fim = q.all_tracks().flat_map(|t| t.items.iter()).map(|i| i.end()).max().unwrap();
        assert!((seg(depois_fim) - seg(fim_antes) - 12.0).abs() < 0.2, "monta depois do que já existia");
        let aurora = q.video_tracks.iter().flat_map(|t| &t.items).find(|i| i.start >= fim_antes && s.project.item(i.item).is_some_and(|x| x.name == "Aurora_Timelapse.mp4")).expect("cena da aurora");
        assert!(aurora.effects.iter().any(|e| e.effect == "lumetri"), "visual de cor aplicado");
        assert!(edicao::transicao_do_clipe(&s, aurora.id, true).is_some(), "dissolver na entrada");
        assert_eq!(s.history.undo.len(), n_desfazer + 1, "um passo só no desfazer");
        s.execute("edit.undo", json!({})).unwrap();
        assert_eq!(s.active_sequence().unwrap().all_tracks().map(|t| t.items.len()).sum::<usize>(), antes, "Ctrl+Z desfaz tudo");
        let _ = std::fs::remove_dir_all(pasta);
    }
}
