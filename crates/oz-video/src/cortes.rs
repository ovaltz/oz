//! Cortes (13/11): achar os melhores momentos de um vídeo longo, como o OpusClip, dentro do OZ Vídeo.
//!
//! Dois caminhos que terminam na mesma lista de cortes:
//! - **Fala** (podcast, entrevista, vídeo falado): a transcrição vai para o Claude em blocos de
//!   12 minutos que se sobrepõem 2 minutos; ele devolve trechos com título, descrição e nota.
//!   Repetidos (mais da metade do tempo em comum) ficam só com o de nota maior.
//! - **Live** (jogo): o relatório do OZ Live diz onde o chat reagiu (clipa, marcação, doação,
//!   chat agitado). Cada sinal vira uma janela em volta do momento; sinais próximos se juntam e
//!   pesam mais. A fala da janela, quando existe, acerta as bordas e o Claude dá título e nota.
//!
//! As bordas sempre caem em começo e fim de frase, sem começar com "né", "tipo", "aí"...
//! Ideias do estudo do SupoClip (`docs/estudos/supoclip.md`); nenhum código de lá.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

// ---------------------------------------------------------------------------------------------
// O corte
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Origem {
    Fala,
    Live,
}

/// Nota de 0 a 100 em quatro partes de 0 a 25 (gancho, prende, valor, final).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Nota {
    pub gancho: u8,
    pub prende: u8,
    pub valor: u8,
    pub final_: u8,
}

impl Nota {
    pub fn total(&self) -> u8 {
        [self.gancho, self.prende, self.valor, self.final_].iter().map(|n| (*n).min(25)).sum()
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Corte {
    /// Segundos no vídeo.
    pub inicio: f64,
    pub fim: f64,
    pub titulo: String,
    pub descricao: String,
    pub nota: Option<Nota>,
    /// Por que entrou (ex.: "3 pedidos de clipe", "Live Pix de R$ 20,00").
    pub motivos: Vec<String>,
    pub origem: Origem,
    /// Força dos sinais da live (quantas reações); 0 nos cortes pela fala.
    pub forca: f64,
}

impl Corte {
    pub fn duracao(&self) -> f64 {
        (self.fim - self.inicio).max(0.0)
    }
    /// Para ordenar: a nota da IA quando existe, senão a força dos sinais.
    pub fn peso(&self) -> f64 {
        self.nota.map(|n| n.total() as f64).unwrap_or(0.0) * 10.0 + self.forca
    }
}

/// Duração aceita para um corte (curto para redes).
pub const DURACAO_MIN: f64 = 15.0;
pub const DURACAO_MAX: f64 = 90.0;

// ---------------------------------------------------------------------------------------------
// Palavras (segundos)
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub struct Palavra {
    pub texto: String,
    pub inicio: f64,
    pub fim: f64,
}

pub fn de_ticks(p: &[oz_ponte::legendas::Palavra]) -> Vec<Palavra> {
    let s = |t: filmcraft_time::Tick| t.0 as f64 / filmcraft_time::TICKS_PER_SECOND as f64;
    p.iter().map(|w| Palavra { texto: w.texto.clone(), inicio: s(w.inicio), fim: s(w.fim) }).collect()
}

fn limpa(t: &str) -> String {
    t.trim().trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase()
}

/// Palavras que não devem abrir um corte.
const ABERTURA_RUIM: &[&str] = &["né", "tipo", "aí", "então", "e", "é", "éé", "ééé", "hum", "hã", "ahn", "ah", "assim", "mas", "tá", "daí", "bom", "enfim", "uh", "hmm"];

fn fecha_frase(t: &str) -> bool {
    let t = t.trim_end();
    t.ends_with('.') || t.ends_with('!') || t.ends_with('?') || t.ends_with('…')
}

/// Começo de frase: a palavra anterior fecha frase ou há uma pausa antes.
fn comeca_frase(p: &[Palavra], i: usize) -> bool {
    i == 0 || fecha_frase(&p[i - 1].texto) || p[i].inicio - p[i - 1].fim >= 0.6
}

/// Fim de frase: a palavra fecha frase ou há uma pausa depois.
fn termina_frase(p: &[Palavra], i: usize) -> bool {
    i + 1 == p.len() || fecha_frase(&p[i].texto) || p[i + 1].inicio - p[i].fim >= 0.6
}

/// Acerta as bordas para começo e fim de frase (até `folga` segundos para cada lado) e tira
/// vícios da abertura. Sem palavras no trecho, devolve as bordas como vieram.
pub fn ajustar_bordas(p: &[Palavra], inicio: f64, fim: f64, folga: f64) -> (f64, f64) {
    if p.is_empty() || fim <= inicio {
        return (inicio, fim);
    }
    // começo: a frase mais perto do início pedido, dentro da folga
    let candidatos: Vec<usize> = (0..p.len()).filter(|&i| p[i].inicio >= inicio - folga && p[i].inicio <= inicio + folga && comeca_frase(p, i)).collect();
    let mut i0 = match candidatos.iter().min_by(|a, b| (p[**a].inicio - inicio).abs().total_cmp(&(p[**b].inicio - inicio).abs())) {
        Some(&i) => i,
        None => match p.iter().position(|w| w.inicio >= inicio) {
            Some(i) => i,
            None => return (inicio, fim),
        },
    };
    while i0 + 1 < p.len() && ABERTURA_RUIM.contains(&limpa(&p[i0].texto).as_str()) && p[i0 + 1].inicio < fim {
        i0 += 1;
    }
    // fim: a frase que termina mais perto do fim pedido
    let fins: Vec<usize> = (i0..p.len()).filter(|&i| p[i].fim >= fim - folga && p[i].fim <= fim + folga && termina_frase(p, i)).collect();
    let i1 = match fins.iter().min_by(|a, b| (p[**a].fim - fim).abs().total_cmp(&(p[**b].fim - fim).abs())) {
        Some(&i) => i,
        None => match (i0..p.len()).rev().find(|&i| p[i].fim <= fim) {
            Some(i) => i,
            None => return (p[i0].inicio, fim),
        },
    };
    let ini = (p[i0].inicio - 0.15).max(0.0);
    let fi = p[i1].fim + 0.3;
    if fi - ini < 1.0 { (inicio, fim) } else { (ini, fi) }
}

// ---------------------------------------------------------------------------------------------
// Pela fala
// ---------------------------------------------------------------------------------------------

pub const JANELA: f64 = 720.0;
pub const SOBREPOE: f64 = 120.0;

/// Blocos de 12 min que se sobrepõem 2 min (um vídeo curto é um bloco só).
pub fn janelas(duracao: f64) -> Vec<(f64, f64)> {
    let mut v = Vec::new();
    let mut a = 0.0;
    loop {
        let b = (a + JANELA).min(duracao);
        v.push((a, b));
        if b >= duracao {
            break;
        }
        a += JANELA - SOBREPOE;
    }
    v
}

/// Quantos cortes no total: cerca de 1 a cada 5 minutos, entre 3 e 20.
pub fn quantos(duracao: f64) -> usize {
    ((duracao / 300.0).round() as usize).clamp(3, 20)
}

/// A transcrição do bloco em linhas com o segundo em que cada frase começa.
pub fn texto_com_tempo(p: &[Palavra], de: f64, ate: f64) -> String {
    let mut out = String::new();
    let mut linha = String::new();
    let mut inicio_linha = None;
    let palavras: Vec<&Palavra> = p.iter().filter(|w| w.inicio >= de && w.fim <= ate + 0.5).collect();
    for (k, w) in palavras.iter().enumerate() {
        if inicio_linha.is_none() {
            inicio_linha = Some(w.inicio);
        }
        if !linha.is_empty() {
            linha.push(' ');
        }
        linha.push_str(w.texto.trim());
        let pausa = palavras.get(k + 1).map(|n| n.inicio - w.fim >= 0.6).unwrap_or(true);
        if fecha_frase(&w.texto) || pausa || linha.len() > 160 {
            out.push_str(&format!("[{:.1}] {}\n", inicio_linha.unwrap_or(w.inicio), linha));
            linha.clear();
            inicio_linha = None;
        }
    }
    out
}

/// O formato da resposta do Claude (saída estruturada).
pub fn esquema() -> Value {
    json!({
        "type": "object",
        "additionalProperties": false,
        "required": ["cortes"],
        "properties": {
            "cortes": {
                "type": "array",
                "items": {
                    "type": "object",
                    "additionalProperties": false,
                    "required": ["inicio", "fim", "titulo", "descricao", "gancho", "prende", "valor", "final", "motivo"],
                    "properties": {
                        "inicio": {"type": "number"},
                        "fim": {"type": "number"},
                        "titulo": {"type": "string"},
                        "descricao": {"type": "string"},
                        "gancho": {"type": "integer"},
                        "prende": {"type": "integer"},
                        "valor": {"type": "integer"},
                        "final": {"type": "integer"},
                        "motivo": {"type": "string"}
                    }
                }
            }
        }
    })
}

/// Tipos de vídeo: cada um muda o que o Claude procura como "bom momento".
/// (id, nome, dica, orientação).
pub const MODELOS: [(&str, &str, &str, &str); 6] = [
    ("podcast", "Podcast", "Conversa, entrevista, vídeo falado", ""),
    (
        "games",
        "Games",
        "Gameplay com narração: jogadas, viradas, reações",
        "TIPO DE VÍDEO: gameplay com narração (stream de jogo). Procure lances: jogada difícil, virada, clutch, vitória ou derrota no último segundo, bug engraçado, susto, reação exagerada (grito, risada, 'NÃO ACREDITO'), recorde. A fala muitas vezes é curta e emocional: a reação vale mais que a explicação. Prefira trechos de 15 a 40 segundos que comecem um pouco ANTES do lance (para dar contexto) e terminem logo depois da reação. Título no estilo de games, curto e em tom de hype (ex.: 'Virada no último segundo').",
    ),
    (
        "live",
        "Live / bate-papo",
        "Live conversando com o chat",
        "TIPO DE VÍDEO: live de bate-papo com o chat. Procure: resposta engraçada ou polêmica a uma pergunta do chat, história contada do começo ao fim, opinião forte, momento de emoção, desafio. Evite trechos que dependem de ler o chat na tela para fazer sentido.",
    ),
    (
        "aula",
        "Aula / tutorial",
        "Ensina algo: dicas, passo a passo",
        "TIPO DE VÍDEO: aula ou tutorial. Procure dicas completas que se entendem sozinhas, 'erros que todo mundo comete', antes e depois, explicações curtas de um conceito. O trecho precisa ter começo (o problema) e fim (a solução). Título como promessa de aprendizado (ex.: 'O erro que deixa seu áudio ruim').",
    ),
    (
        "humor",
        "Humor",
        "Comédia, esquetes, zoeira",
        "TIPO DE VÍDEO: humor. Procure piadas completas (preparação + punchline), situações absurdas, improvisos e reações. Termine logo depois da risada, sem deixar a piada esfriar. Pode ser curto (10 a 30 s).",
    ),
    (
        "motivacional",
        "Motivacional",
        "Histórias, superação, frases fortes",
        "TIPO DE VÍDEO: motivacional/inspiração. Procure histórias de superação com virada, frases de impacto com contexto, conselhos diretos. Comece pela frase mais forte ou pelo problema; termine na lição.",
    ),
];

/// As regras para o Claude escolher os trechos.
pub fn instrucoes(quantos: usize) -> String {
    instrucoes_modelo(quantos, "podcast")
}

/// As regras com o tipo de vídeo (ver [`MODELOS`]).
pub fn instrucoes_modelo(quantos: usize, modelo: &str) -> String {
    let guia = MODELOS.iter().find(|m| m.0 == modelo).map_or("", |m| m.3);
    let base = instrucoes_base(quantos);
    if guia.is_empty() { base } else { format!("{base}\n\n{guia}") }
}

fn instrucoes_base(quantos: usize) -> String {
    format!(
        "Você escolhe os melhores trechos de um vídeo longo para virar cortes curtos (Reels, Shorts, TikTok).\n\
         Recebe a transcrição com o segundo em que cada frase começa, no formato [segundo] frase.\n\
         Regras:\n\
         - Escolha até {quantos} trechos, só os que funcionam sozinhos, sem precisar do resto do vídeo.\n\
         - Cada trecho dura de {min} a {max} segundos. Use os segundos da transcrição; não invente falas.\n\
         - Comece numa frase que prende logo (pergunta, frase forte, conflito, história) e termine numa conclusão, não no meio de uma ideia.\n\
         - Nunca comece com 'né', 'tipo', 'aí', 'então' ou vícios de fala.\n\
         - titulo: gancho de 3 a 9 palavras, no idioma do vídeo, sem emoji, sem hashtag e sem aspas.\n\
         - descricao: uma ou duas frases para a legenda do post, no idioma do vídeo.\n\
         - Notas de 0 a 25: gancho (prende nos primeiros 3 segundos), prende (segura até o fim), valor (ensina, emociona ou diverte), final (fecha bem). Seja exigente; nota alta é rara.\n\
         - motivo: uma frase curta dizendo por que esse trecho é bom.\n\
         - Se não houver nada bom, devolva a lista vazia.",
        min = DURACAO_MIN as u32,
        max = DURACAO_MAX as u32
    )
}

#[derive(Deserialize)]
struct Resposta {
    cortes: Vec<Bruto>,
}

#[derive(Deserialize)]
struct Bruto {
    inicio: f64,
    fim: f64,
    titulo: String,
    descricao: String,
    gancho: i64,
    prende: i64,
    valor: i64,
    #[serde(rename = "final")]
    final_: i64,
    motivo: String,
}

fn nota_de(b: &Bruto) -> Nota {
    let n = |x: i64| x.clamp(0, 25) as u8;
    Nota { gancho: n(b.gancho), prende: n(b.prende), valor: n(b.valor), final_: n(b.final_) }
}

/// Lê a resposta do Claude: só trechos com começo antes do fim e dentro do bloco.
pub fn ler_resposta(texto: &str, de: f64, ate: f64, origem: Origem) -> Result<Vec<Corte>, String> {
    let r: Resposta = serde_json::from_str(texto.trim()).map_err(|e| format!("Resposta da IA fora do formato: {e}"))?;
    Ok(r.cortes
        .iter()
        .filter(|b| b.fim > b.inicio && b.inicio >= de - 1.0 && b.fim <= ate + 1.0)
        .map(|b| Corte {
            inicio: b.inicio.max(de),
            fim: b.fim.min(ate),
            titulo: b.titulo.trim().to_string(),
            descricao: b.descricao.trim().to_string(),
            nota: Some(nota_de(b)),
            motivos: if b.motivo.trim().is_empty() { vec![] } else { vec![b.motivo.trim().to_string()] },
            origem,
            forca: 0.0,
        })
        .collect())
}

/// Quanto dois cortes têm em comum, em relação ao menor.
pub fn sobreposicao(a: &Corte, b: &Corte) -> f64 {
    let comum = (a.fim.min(b.fim) - a.inicio.max(b.inicio)).max(0.0);
    let menor = a.duracao().min(b.duracao()).max(0.001);
    comum / menor
}

/// Tira repetidos (mais da metade em comum fica só o de peso maior) e ordena do melhor ao pior.
pub fn juntar_repetidos(mut cortes: Vec<Corte>) -> Vec<Corte> {
    cortes.sort_by(|a, b| b.peso().total_cmp(&a.peso()));
    let mut fica: Vec<Corte> = Vec::new();
    for c in cortes {
        if fica.iter().all(|f| sobreposicao(f, &c) <= 0.5) {
            fica.push(c);
        }
    }
    fica
}

/// Ajusta bordas e duração de cada corte pela fala.
pub fn finalizar(cortes: Vec<Corte>, palavras: &[Palavra], duracao_video: f64) -> Vec<Corte> {
    cortes
        .into_iter()
        .map(|mut c| {
            let (a, b) = ajustar_bordas(palavras, c.inicio, c.fim, 2.0);
            c.inicio = a.max(0.0);
            c.fim = b.min(duracao_video.max(b));
            if c.duracao() > DURACAO_MAX {
                let (a, b) = ajustar_bordas(palavras, c.inicio, c.inicio + DURACAO_MAX, 2.0);
                c.inicio = a;
                c.fim = b.min(c.inicio + DURACAO_MAX + 2.0);
            }
            c
        })
        .filter(|c| c.duracao() >= 5.0)
        .collect()
}

// ---------------------------------------------------------------------------------------------
// Pela live (relatório do OZ Live)
// ---------------------------------------------------------------------------------------------

/// Um sinal da live, em segundos do vídeo.
#[derive(Clone, Debug, PartialEq)]
pub struct Sinal {
    pub t: f64,
    pub tipo: TipoSinal,
    pub peso: f64,
    pub texto: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TipoSinal {
    /// Alguém pediu clipe ("clipa", !clipe) ou o streamer marcou.
    Pedido,
    /// Chat agitado (pico dos melhores momentos).
    Chat,
    /// Presente, Live Pix, Super Chat, bits.
    Doacao,
}

impl TipoSinal {
    /// A janela em volta do sinal: o momento bom vem antes de um pedido ou do chat agitado, e a
    /// reação do streamer vem depois de uma doação.
    pub fn janela(self) -> (f64, f64) {
        match self {
            TipoSinal::Pedido => (45.0, 10.0),
            TipoSinal::Chat => (30.0, 15.0),
            TipoSinal::Doacao => (5.0, 35.0),
        }
    }
}

/// O que o OZ Vídeo precisa do relatório.
#[derive(Clone, Debug, Default)]
pub struct Relatorio {
    pub titulo: String,
    pub duracao: f64,
    pub sinais: Vec<Sinal>,
    /// Diferença, por origem do vídeo ("obs", "twitch", "kick"...), entre o começo do relatório e
    /// o começo do vídeo, em segundos.
    pub deslocamentos: Vec<(String, f64)>,
}

fn reais(v: f64) -> String {
    format!("R$ {:.2}", v).replace('.', ",")
}

/// Lê o JSON do relatório do OZ Live (campos velhos e novos são opcionais).
pub fn ler_relatorio(texto: &str) -> Result<Relatorio, String> {
    let v: Value = serde_json::from_str(texto).map_err(|_| "Esse arquivo não é um relatório do OZ Live.".to_string())?;
    if v.get("inicio").is_none() {
        return Err("Esse arquivo não é um relatório do OZ Live.".into());
    }
    let seg = |x: &Value| x.as_f64().map(|ms| ms / 1000.0);
    let mut sinais = Vec::new();
    for m in v["listaMarcadores"].as_array().into_iter().flatten() {
        if let Some(t) = seg(&m["t"]) {
            let r = m["rotulo"].as_str().unwrap_or("").trim();
            sinais.push(Sinal { t, tipo: TipoSinal::Pedido, peso: 3.0, texto: if r.is_empty() { "você marcou".into() } else { format!("você marcou: {r}") } });
        }
    }
    for c in v["listaClipes"].as_array().into_iter().flatten() {
        if let Some(t) = seg(&c["t"]) {
            sinais.push(Sinal { t, tipo: TipoSinal::Pedido, peso: 2.0, texto: "clipe criado".into() });
        }
    }
    for e in v["eventos"].as_array().into_iter().flatten() {
        let Some(t) = seg(&e["t"]) else { continue };
        let s = match e["tipo"].as_str().unwrap_or("") {
            "clipa" => Sinal { t, tipo: TipoSinal::Pedido, peso: 1.0, texto: "pedido de clipe no chat".into() },
            "livepix" => {
                let val = e["valor"].as_f64().unwrap_or(0.0);
                Sinal { t, tipo: TipoSinal::Doacao, peso: 1.0 + (val / 10.0).min(4.0), texto: format!("Live Pix de {}", reais(val)) }
            }
            "superchat" => Sinal { t, tipo: TipoSinal::Doacao, peso: 1.5, texto: format!("Super Chat de {}", e["valor"].as_str().unwrap_or("")) },
            "bits" => {
                let b = e["bits"].as_f64().unwrap_or(0.0);
                Sinal { t, tipo: TipoSinal::Doacao, peso: 1.0 + (b / 500.0).min(3.0), texto: format!("{} bits", b as i64) }
            }
            "presente" => {
                let d = e["diamantes"].as_f64().unwrap_or(1.0);
                Sinal { t, tipo: TipoSinal::Doacao, peso: 0.3 + (d / 100.0).min(3.0), texto: format!("presente {}", e["presente"].as_str().unwrap_or("")).trim().to_string() }
            }
            _ => continue,
        };
        sinais.push(s);
    }
    for m in v["melhoresMomentos"].as_array().into_iter().flatten() {
        if m["tipo"].as_str() == Some("manual") {
            continue; // já veio pela lista de marcações
        }
        let (Some(a), Some(b)) = (seg(&m["inicioMs"]), seg(&m["fimMs"])) else { continue };
        let razao = m["razao"].as_f64().unwrap_or(3.0).min(10.0);
        sinais.push(Sinal { t: (a + b) / 2.0, tipo: TipoSinal::Chat, peso: 1.0 + razao / 3.0, texto: "chat agitado".into() });
    }
    sinais.sort_by(|a, b| a.t.total_cmp(&b.t));
    let deslocamentos = v["deslocamentoVodMs"]
        .as_object()
        .into_iter()
        .flatten()
        .filter_map(|(k, x)| Some((k.clone(), x.as_f64()? / 1000.0)))
        .collect();
    Ok(Relatorio {
        titulo: v["tituloPrincipal"].as_str().unwrap_or("").to_string(),
        duracao: v["duracaoMs"].as_f64().unwrap_or(0.0) / 1000.0,
        sinais,
        deslocamentos,
    })
}

/// Momentos da live: cada sinal vira uma janela (deslocada para o tempo do vídeo); janelas que se
/// tocam viram um momento só, com a força somada. Do mais forte ao mais fraco.
pub fn momentos_da_live(r: &Relatorio, deslocamento: f64, duracao_video: f64) -> Vec<Corte> {
    let mut janelas: Vec<(f64, f64, f64, Vec<String>)> = r
        .sinais
        .iter()
        .map(|s| {
            let (antes, depois) = s.tipo.janela();
            let t = s.t + deslocamento;
            ((t - antes).max(0.0), (t + depois).min(if duracao_video > 0.0 { duracao_video } else { f64::MAX }), s.peso, vec![s.texto.clone()])
        })
        .filter(|(a, b, _, _)| b > a)
        .collect();
    janelas.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut juntas: Vec<(f64, f64, f64, Vec<String>)> = Vec::new();
    for j in janelas {
        match juntas.last_mut() {
            Some(u) if j.0 <= u.1 && j.1 - u.0 <= DURACAO_MAX => {
                u.1 = u.1.max(j.1);
                u.2 += j.2;
                u.3.extend(j.3);
            }
            _ => juntas.push(j),
        }
    }
    let mut cortes: Vec<Corte> = juntas
        .into_iter()
        .map(|(a, b, forca, textos)| {
            let (mut a, mut b) = (a, b);
            if b - a < DURACAO_MIN {
                let falta = (DURACAO_MIN - (b - a)) / 2.0;
                a = (a - falta).max(0.0);
                b += falta;
            }
            Corte { inicio: a, fim: b, titulo: String::new(), descricao: String::new(), nota: None, motivos: resumir(&textos), origem: Origem::Live, forca }
        })
        .collect();
    cortes.sort_by(|a, b| b.forca.total_cmp(&a.forca));
    cortes
}

/// "pedido de clipe no chat" ×3 vira "3 pedidos de clipe no chat".
fn resumir(textos: &[String]) -> Vec<String> {
    let mut contagem: Vec<(String, usize)> = Vec::new();
    for t in textos {
        match contagem.iter_mut().find(|(x, _)| x == t) {
            Some((_, n)) => *n += 1,
            None => contagem.push((t.clone(), 1)),
        }
    }
    contagem
        .into_iter()
        .map(|(t, n)| if n == 1 { t } else if t == "pedido de clipe no chat" { format!("{n} pedidos de clipe no chat") } else { format!("{t} (×{n})") })
        .collect()
}

/// Pedido para o Claude dar título, descrição e nota a um momento já escolhido pela live.
pub fn instrucoes_titulo() -> String {
    "Você recebe a transcrição de um trecho de live de jogo, com o segundo de cada frase, e o que o chat fez nesse trecho.\n\
     Devolva um único item na lista 'cortes' para esse trecho: inicio e fim ajustados para começar no começo da ação ou da fala e terminar quando a reação acaba (entre 15 e 90 segundos, dentro do trecho), \
     titulo (gancho de 3 a 9 palavras, sem emoji, sem hashtag e sem aspas), descricao (uma ou duas frases para o post), notas de 0 a 25 (gancho, prende, valor, final; seja exigente) e motivo curto.\n\
     Use só o que está na transcrição e nos sinais; não invente o que aconteceu no jogo."
        .to_string()
}

pub fn texto_do_momento(c: &Corte, p: &[Palavra]) -> String {
    let fala = texto_com_tempo(p, c.inicio, c.fim);
    format!(
        "Trecho: de {:.1} a {:.1} segundos.\nO que o chat fez: {}.\nTranscrição:\n{}",
        c.inicio,
        c.fim,
        c.motivos.join("; "),
        if fala.trim().is_empty() { "(sem fala no trecho)".to_string() } else { fala }
    )
}

// ---------------------------------------------------------------------------------------------
// Testes
// ---------------------------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    fn frase(texto: &str, de: f64, passo: f64) -> Vec<Palavra> {
        texto.split_whitespace().enumerate().map(|(i, w)| Palavra { texto: w.into(), inicio: de + i as f64 * passo, fim: de + i as f64 * passo + passo * 0.8 }).collect()
    }

    #[test]
    fn janelas_de_doze_minutos_com_sobreposicao() {
        assert_eq!(janelas(300.0), vec![(0.0, 300.0)]);
        let j = janelas(3600.0);
        assert_eq!(j[0], (0.0, 720.0));
        assert_eq!(j[1], (600.0, 1320.0));
        assert_eq!(j.last().unwrap().1, 3600.0);
        assert!(j.windows(2).all(|w| w[1].0 < w[0].1));
    }

    #[test]
    fn quantos_cortes_por_duracao() {
        assert_eq!(quantos(120.0), 3);
        assert_eq!(quantos(3600.0), 12);
        assert_eq!(quantos(5.0 * 3600.0), 20);
    }

    #[test]
    fn bordas_caem_em_frase_e_pulam_vicios() {
        let mut p = frase("isso foi ontem.", 0.0, 0.5);
        p.extend(frase("né então a gente chegou lá e foi incrível.", 3.0, 0.5));
        p.extend(frase("depois disso nada.", 9.0, 0.5));
        // pedido começa no meio do "né" e termina no meio da segunda frase
        let (a, b) = ajustar_bordas(&p, 3.2, 7.0, 2.0);
        assert!((a - (4.0 - 0.15)).abs() < 1e-6, "começa em 'a' depois de 'né então': {a}");
        let fim_frase = p.iter().find(|w| w.texto == "incrível.").unwrap().fim;
        assert!((b - (fim_frase + 0.3)).abs() < 1e-6, "termina no fim da frase: {b}");
    }

    #[test]
    fn sem_palavras_mantem_bordas() {
        assert_eq!(ajustar_bordas(&[], 10.0, 40.0, 2.0), (10.0, 40.0));
    }

    #[test]
    fn texto_com_tempo_por_frase() {
        let mut p = frase("olá pessoal.", 1.0, 0.5);
        p.extend(frase("hoje tem novidade", 5.0, 0.5));
        let t = texto_com_tempo(&p, 0.0, 100.0);
        assert_eq!(t, "[1.0] olá pessoal.\n[5.0] hoje tem novidade\n");
    }

    #[test]
    fn le_resposta_e_descarta_fora_do_bloco() {
        let r = json!({"cortes": [
            {"inicio": 610.0, "fim": 650.0, "titulo": "Ele não esperava", "descricao": "d", "gancho": 20, "prende": 18, "valor": 30, "final": 10, "motivo": "virada"},
            {"inicio": 50.0, "fim": 80.0, "titulo": "fora", "descricao": "", "gancho": 1, "prende": 1, "valor": 1, "final": 1, "motivo": ""},
            {"inicio": 700.0, "fim": 690.0, "titulo": "invertido", "descricao": "", "gancho": 1, "prende": 1, "valor": 1, "final": 1, "motivo": ""}
        ]});
        let c = ler_resposta(&r.to_string(), 600.0, 1320.0, Origem::Fala).unwrap();
        assert_eq!(c.len(), 1);
        assert_eq!(c[0].nota.unwrap().total(), 20 + 18 + 25 + 10, "nota limitada a 25 por parte");
        assert_eq!(c[0].motivos, vec!["virada".to_string()]);
        assert!(ler_resposta("não é json", 0.0, 1.0, Origem::Fala).is_err());
    }

    fn corte(a: f64, b: f64, nota: u8) -> Corte {
        Corte { inicio: a, fim: b, titulo: String::new(), descricao: String::new(), nota: Some(Nota { gancho: nota, ..Default::default() }), motivos: vec![], origem: Origem::Fala, forca: 0.0 }
    }

    #[test]
    fn repetidos_ficam_com_o_melhor() {
        let v = juntar_repetidos(vec![corte(0.0, 40.0, 10), corte(10.0, 45.0, 20), corte(100.0, 130.0, 5)]);
        assert_eq!(v.len(), 2);
        assert_eq!(v[0].nota.unwrap().gancho, 20);
        assert_eq!(v[1].inicio, 100.0);
    }

    #[test]
    fn finalizar_corta_o_que_passa_de_noventa_segundos() {
        let p = frase("uma frase longa que segue sem parar por bastante tempo até acabar.", 0.0, 10.0);
        let v = finalizar(vec![corte(0.0, 140.0, 10)], &p, 200.0);
        assert!(v[0].duracao() <= DURACAO_MAX + 2.5, "duração {}", v[0].duracao());
    }

    const RELATORIO: &str = r#"{
        "inicio": "2026-10-31T12:00:37.000Z", "duracaoMs": 4072367, "tituloPrincipal": "Live de sábado",
        "listaMarcadores": [{"t": 1209229, "rotulo": "", "em": "x"}],
        "listaClipes": [],
        "eventos": [
            {"t": 1200000, "tipo": "clipa", "plataforma": "twitch", "usuario": "a"},
            {"t": 1203000, "tipo": "clipa", "plataforma": "twitch", "usuario": "b"},
            {"t": 1205000, "tipo": "clipa", "plataforma": "twitch", "usuario": "c"},
            {"t": 2500000, "tipo": "livepix", "valor": 20},
            {"t": 3000000, "tipo": "mensagem"}
        ],
        "melhoresMomentos": [
            {"inicioMs": 1209229, "fimMs": 1209229, "tipo": "manual", "motivos": ["você marcou"]},
            {"inicioMs": 600000, "fimMs": 620000, "tipo": "automatico", "razao": 4.0, "motivos": ["chat"]}
        ],
        "deslocamentoVodMs": {"twitch": 12000}
    }"#;

    #[test]
    fn le_relatorio_do_oz_live() {
        let r = ler_relatorio(RELATORIO).unwrap();
        assert_eq!(r.titulo, "Live de sábado");
        assert!((r.duracao - 4072.367).abs() < 1e-6);
        // 1 marcação + 3 clipa + 1 livepix + 1 chat (a marcação "manual" não se repete)
        assert_eq!(r.sinais.len(), 6);
        assert_eq!(r.deslocamentos, vec![("twitch".to_string(), 12.0)]);
        assert!(r.sinais.iter().any(|s| s.texto == "Live Pix de R$ 20,00"));
        assert!(ler_relatorio("{}").is_err());
    }

    #[test]
    fn momentos_juntam_sinais_e_ordenam_pela_forca() {
        let r = ler_relatorio(RELATORIO).unwrap();
        let m = momentos_da_live(&r, 12.0, 5000.0);
        assert_eq!(m.len(), 3, "{m:?}");
        // o mais forte: 3 clipa + marcação, deslocado 12 s
        assert!(m[0].motivos.contains(&"3 pedidos de clipe no chat".to_string()));
        assert!(m[0].motivos.contains(&"você marcou".to_string()));
        assert!(m[0].inicio < 1200.0 + 12.0 && m[0].fim > 1209.229 + 12.0);
        assert!(m[0].duracao() <= DURACAO_MAX);
        // doação: janela olha mais para depois
        let pix = m.iter().find(|c| c.motivos.iter().any(|x| x.starts_with("Live Pix"))).unwrap();
        assert!(pix.inicio >= 2500.0 + 12.0 - 5.0 - 1e-6 && pix.fim >= 2500.0 + 12.0 + 30.0);
    }

    #[test]
    fn momento_curto_ganha_duracao_minima() {
        let r = Relatorio { sinais: vec![Sinal { t: 100.0, tipo: TipoSinal::Pedido, peso: 1.0, texto: "x".into() }], ..Default::default() };
        let m = momentos_da_live(&r, 0.0, 0.0);
        assert!(m[0].duracao() >= DURACAO_MIN);
    }
}
