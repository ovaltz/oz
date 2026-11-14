//! "Criar com IA" dentro do motion: a pessoa descreve a animação, o Claude devolve um **roteiro
//! de motion** (JSON) e este módulo transforma o roteiro em elementos de verdade: textos, formas,
//! sólidos, nulos, keyframes, efeitos, modo de mesclagem e parentesco. Tudo continua editável.
//!
//! Aqui não há rede: só o formato do roteiro, as instruções do pedido e a aplicação no projeto.

use effectcraft_keyframe::{Interp, Keyframe, Value, easy_ease};
use effectcraft_project::{ItemId as EcItemId, Layer, Project as EcProject};
use effectcraft_time::{TICKS_PER_SECOND, Tick};
use serde::Deserialize;
use serde_json::json;

use crate::{animador_texto, camadas, criar, efeitos, formas};

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct Roteiro {
    /// Apagar o que já existe no motion antes de criar.
    #[serde(default)]
    pub limpar: bool,
    /// De trás para a frente: o último fica por cima.
    #[serde(default)]
    pub elementos: Vec<Elemento>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct Elemento {
    pub tipo: String,
    #[serde(default)]
    pub nome: Option<String>,
    #[serde(default)]
    pub texto: Option<String>,
    /// Tamanho da letra em fração da altura do vídeo (0,08 = 8%).
    #[serde(default)]
    pub tamanho: Option<f64>,
    #[serde(default)]
    pub cor: Option<String>,
    /// Largura e altura da forma em fração do vídeo.
    #[serde(default)]
    pub largura: Option<f64>,
    #[serde(default)]
    pub altura: Option<f64>,
    #[serde(default)]
    pub cantos: Option<f64>,
    /// Posição do centro em fração do vídeo (0,5 e 0,5 = meio).
    #[serde(default)]
    pub x: Option<f64>,
    #[serde(default)]
    pub y: Option<f64>,
    #[serde(default)]
    pub escala: Option<f64>,
    #[serde(default)]
    pub rotacao: Option<f64>,
    #[serde(default)]
    pub opacidade: Option<f64>,
    #[serde(default)]
    pub modo: Option<String>,
    /// Nome de outro elemento do roteiro (ou do motion) que este segue.
    #[serde(default)]
    pub pai: Option<String>,
    #[serde(default)]
    pub desfoque_movimento: Option<bool>,
    /// Uma entrada pronta do app, em vez de keyframes.
    #[serde(default)]
    pub entrada: Option<String>,
    #[serde(default)]
    pub animacoes: Option<Vec<Animacao>>,
    #[serde(default)]
    pub efeitos: Option<Vec<EfeitoPedido>>,
    /// Texto: animar por letra, palavra ou linha (uma depois da outra).
    #[serde(default)]
    pub por_parte: Option<PorParte>,
    /// Máscara simples (retângulo ou elipse com borda suave) sobre o elemento.
    #[serde(default)]
    pub mascara: Option<MascaraPedida>,
}

/// Máscara pedida pelo roteiro: posição e tamanho em fração do vídeo (como x/y dos elementos).
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct MascaraPedida {
    /// retangulo ou elipse.
    pub forma: String,
    pub x: f64,
    pub y: f64,
    pub largura: f64,
    pub altura: f64,
    /// Borda suave em pixels.
    #[serde(default)]
    pub suavizar: Option<f64>,
    #[serde(default)]
    pub inverter: Option<bool>,
}

/// Animação por parte do texto (o animador de texto do After).
#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct PorParte {
    /// letra, palavra ou linha.
    pub unidade: String,
    /// subir, aparecer, desfocar, escalar ou maquina.
    pub efeito: String,
    /// Segundos entre uma parte e a próxima.
    pub atraso: f64,
    /// Segundos desde o começo do motion em que a primeira parte começa.
    #[serde(default)]
    pub inicio: Option<f64>,
    /// esquerda, direita, centro ou aleatoria.
    #[serde(default)]
    pub ordem: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct Animacao {
    pub propriedade: String,
    pub chaves: Vec<Chave>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct Chave {
    /// Segundos desde o começo do motion.
    pub t: f64,
    pub valor: Vec<f64>,
    #[serde(default)]
    pub curva: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct EfeitoPedido {
    pub nome: String,
    #[serde(default)]
    pub parametros: Option<Vec<ParametroPedido>>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
pub struct ParametroPedido {
    pub nome: String,
    pub valor: Vec<f64>,
}

/// Efeitos citados nas instruções (os mais usados em motion), pelo nome do After.
pub const EFEITOS_SUGERIDOS: [&str; 14] = ["Gaussian Blur", "Glow", "Drop Shadow", "Fill", "Gradient Ramp", "Tint", "Hue/Saturation", "Brightness & Contrast", "Invert", "Transform", "Turbulent Displace", "Wave Warp", "Fractal Noise", "Linear Wipe"];

const TIPOS: [&str; 6] = ["texto", "retangulo", "elipse", "solido", "nulo", "ajuste"];
const PROPRIEDADES: [&str; 4] = ["posicao", "escala", "rotacao", "opacidade"];
const CURVAS: [&str; 8] = ["suave", "entrada", "saida", "linear", "parado", "mola_suave", "mola_elastica", "quique"];
const UNIDADES: [&str; 3] = ["letra", "palavra", "linha"];
const EFEITOS_PARTE: [&str; 5] = ["subir", "aparecer", "desfocar", "escalar", "maquina"];
const ORDENS: [&str; 4] = ["esquerda", "direita", "centro", "aleatoria"];
const ENTRADAS: [&str; 6] = ["subir", "escala", "deslizar", "aparecer", "revelar", "glitch"];

/// O formato do roteiro, para a saída estruturada do Claude.
pub fn esquema() -> serde_json::Value {
    let talvez = |t: serde_json::Value| json!({"anyOf": [t, {"type": "null"}]});
    let numero = || json!({"type": "number"});
    let texto = || json!({"type": "string"});
    json!({
        "type": "object",
        "additionalProperties": false,
        "required": ["limpar", "elementos"],
        "properties": {
            "limpar": {"type": "boolean"},
            "elementos": {
                "type": "array",
                "items": {
                    "type": "object",
                    "additionalProperties": false,
                    "required": ["tipo", "nome", "texto", "tamanho", "cor", "largura", "altura", "cantos", "x", "y", "escala", "rotacao", "opacidade", "modo", "pai", "desfoque_movimento", "entrada", "animacoes", "efeitos", "por_parte", "mascara"],
                    "properties": {
                        "tipo": {"type": "string", "enum": TIPOS},
                        "nome": talvez(texto()),
                        "texto": talvez(texto()),
                        "tamanho": talvez(numero()),
                        "cor": talvez(texto()),
                        "largura": talvez(numero()),
                        "altura": talvez(numero()),
                        "cantos": talvez(numero()),
                        "x": talvez(numero()),
                        "y": talvez(numero()),
                        "escala": talvez(numero()),
                        "rotacao": talvez(numero()),
                        "opacidade": talvez(numero()),
                        "modo": talvez(texto()),
                        "pai": talvez(texto()),
                        "desfoque_movimento": talvez(json!({"type": "boolean"})),
                        "entrada": talvez(json!({"type": "string", "enum": ENTRADAS})),
                        "animacoes": talvez(json!({
                            "type": "array",
                            "items": {
                                "type": "object",
                                "additionalProperties": false,
                                "required": ["propriedade", "chaves"],
                                "properties": {
                                    "propriedade": {"type": "string", "enum": PROPRIEDADES},
                                    "chaves": {
                                        "type": "array",
                                        "items": {
                                            "type": "object",
                                            "additionalProperties": false,
                                            "required": ["t", "valor", "curva"],
                                            "properties": {"t": numero(), "valor": {"type": "array", "items": numero()}, "curva": talvez(json!({"type": "string", "enum": CURVAS}))}
                                        }
                                    }
                                }
                            }
                        })),
                        "mascara": talvez(json!({
                            "type": "object",
                            "additionalProperties": false,
                            "required": ["forma", "x", "y", "largura", "altura", "suavizar", "inverter"],
                            "properties": {
                                "forma": {"type": "string", "enum": ["retangulo", "elipse"]},
                                "x": numero(), "y": numero(), "largura": numero(), "altura": numero(),
                                "suavizar": talvez(numero()),
                                "inverter": talvez(json!({"type": "boolean"}))
                            }
                        })),
                        "por_parte": talvez(json!({
                            "type": "object",
                            "additionalProperties": false,
                            "required": ["unidade", "efeito", "atraso", "inicio", "ordem"],
                            "properties": {
                                "unidade": {"type": "string", "enum": UNIDADES},
                                "efeito": {"type": "string", "enum": EFEITOS_PARTE},
                                "atraso": numero(),
                                "inicio": talvez(numero()),
                                "ordem": talvez(json!({"type": "string", "enum": ORDENS}))
                            }
                        })),
                        "efeitos": talvez(json!({
                            "type": "array",
                            "items": {
                                "type": "object",
                                "additionalProperties": false,
                                "required": ["nome", "parametros"],
                                "properties": {
                                    "nome": texto(),
                                    "parametros": talvez(json!({
                                        "type": "array",
                                        "items": {"type": "object", "additionalProperties": false, "required": ["nome", "valor"], "properties": {"nome": texto(), "valor": {"type": "array", "items": numero()}}}
                                    }))
                                }
                            }
                        }))
                    }
                }
            }
        }
    })
}

fn aplicar_mascara(p: &mut EcProject, comp: EcItemId, i: usize, m: &MascaraPedida, avisos: &mut Vec<String>) {
    use crate::mascaras::{self, FormaMascara, NumeroMascara};
    let forma = match m.forma.as_str() {
        "retangulo" => FormaMascara::Retangulo,
        "elipse" => FormaMascara::Elipse,
        f => {
            avisos.push(format!("Máscara desconhecida: \"{f}\"."));
            return;
        }
    };
    let Some(c) = p.comp(comp) else { return };
    let (w, h) = (c.width as f64, c.height as f64);
    let Some(k) = mascaras::adicionar_na_comp(p, comp, i, forma, [m.x * w, m.y * h], [m.largura.abs() * w, m.altura.abs() * h]) else {
        avisos.push("Não consegui pôr a máscara.".into());
        return;
    };
    let mapa = crate::timeline_motion::MapaTempo { inicio_clipe: filmcraft_time::Tick(0), corte_inicio: filmcraft_time::Tick(0), duracao: filmcraft_time::Tick(i64::MAX / 4) };
    if let Some(s) = m.suavizar.filter(|s| s.is_finite()) {
        mascaras::escrever_numero(p, comp, i, k, NumeroMascara::Suavizar, &mapa, filmcraft_time::Tick(0), s.clamp(0.0, 400.0));
    }
    if m.inverter == Some(true) {
        mascaras::definir_invertida(p, comp, i, k, true);
    }
}

/// As instruções do pedido: como escrever o roteiro para este motion.
pub fn instrucoes(largura: u32, altura: u32, fps: f64, duracao_seg: f64, existentes: &[String]) -> String {
    let modos: Vec<&str> = camadas::MODOS.iter().map(|(_, n)| *n).collect();
    let ja = if existentes.is_empty() { "nenhum".to_string() } else { existentes.join(", ") };
    format!(
        "Você é o motion designer do OZ Vídeo. A pessoa descreve uma animação e você devolve um roteiro de motion em JSON, que o app transforma em camadas editáveis (como no After Effects).\n\n\
O motion tem {largura}×{altura} px, {fps:.0} quadros por segundo e dura {duracao_seg:.1} s. Elementos que já existem nele: {ja}.\n\n\
Regras do roteiro:\n\
- \"elementos\" vai de trás para a frente: o último fica por cima.\n\
- \"tipo\": texto, retangulo, elipse, solido (cor chapada do tamanho do vídeo), nulo (invisível, serve de pai) ou ajuste (os efeitos dele valem para tudo embaixo).\n\
- Medidas em fração do vídeo: \"x\" e \"y\" são o centro do elemento (0,5 e 0,5 = meio; y cresce para baixo); \"largura\" e \"altura\" da forma também (largura 0,5 = metade da largura do vídeo); \"tamanho\" do texto é fração da altura (0,08 = letra com 8% da altura). No texto, \"y\" é a linha de base (onde as letras apoiam): para centralizar um texto numa forma, use o y da forma mais um terço do tamanho da letra. \"cantos\" vai de 0 (reto) a 1 (pílula).\n\
- \"cor\" em hexadecimal (#RRGGBB). \"escala\" e \"opacidade\" em %, \"rotacao\" em graus.\n\
- \"animacoes\": por propriedade (posicao, escala, rotacao, opacidade), uma lista de \"chaves\" com \"t\" em segundos desde o começo do motion, \"valor\" (posicao: [x, y] em fração; as outras: [número]) e \"curva\". A curva vale para o trecho que SAI daquela chave até a próxima: suave, entrada, saida, linear, parado, ou uma mola: mola_suave (passa ~5% do destino e assenta: tarja, botão), mola_elastica (passa ~30% e oscila: ênfase divertida) e quique (bate no destino e quica). Com mola, ponha só as duas chaves (de onde vem e o destino): o app calcula o passe e a volta. Toda animação precisa de pelo menos duas chaves e de tempos entre 0 e {duracao_seg:.1}.\n\
- \"entrada\": uma entrada pronta ({entradas}) no lugar de keyframes de entrada. Não use os dois para a mesma coisa.\n\
- \"por_parte\" (só texto): o texto entra por \"unidade\" (letra, palavra ou linha), uma parte depois da outra, com \"efeito\" (subir, aparecer, desfocar, escalar, maquina = máquina de escrever), \"atraso\" em segundos entre as partes (letra 0,03–0,07; palavra 0,1–0,15; linha 0,17–0,2), \"inicio\" em segundos e \"ordem\" (esquerda, direita, centro, aleatoria). Não junte com \"entrada\" no mesmo texto.\n\
- \"mascara\" (opcional, qualquer elemento): recorta o elemento num \"retangulo\" ou \"elipse\" com centro \"x\",\"y\" e \"largura\",\"altura\" em fração do vídeo, \"suavizar\" = borda suave em pixels (0–80) e \"inverter\" = mostra só o lado de fora. Use para vinhetas, janelas e revelar com borda macia.\n\
- \"efeitos\": pelo nome do After Effects, em inglês. Os mais úteis: {efeitos}. \"parametros\" é opcional: nome do parâmetro em inglês como no After (ex.: Blurriness, Glow Radius, Glow Intensity, Opacity, Distance, Softness) e \"valor\" como lista de números (cor: [r, g, b] de 0 a 1; ligado/desligado: [1] ou [0]).\n\
- \"modo\" de mesclagem: {modos}.\n\
- \"pai\": o nome de outro elemento; o filho segue posição, escala e rotação do pai. Bom para mover um grupo com um nulo.\n\
- \"limpar\": true só se a pessoa pedir para refazer do zero.\n\
- Dê um \"nome\" curto e claro a cada elemento (\"Fundo\", \"Nome\", \"Cargo\"; nunca \"Layer 1\"). Campos que não se aplicam ficam null.\n\n\
Como um motion designer sênior faria:\n\
1. Escolha uma personalidade e mantenha em tudo: Elegante (entradas 0,5–0,7 s, curva suave, sem mola, desfoque e opacidade), Enérgico (0,25–0,4 s, mola_suave ou mola_elastica no pop, escala e rotação pequenas), Corporativo (0,4–0,5 s, curva saida, deslizes curtos, nada de quique), Divertido (mola_elastica e quique, rotações, cores fortes).\n\
2. Tempos (30 q/s): entrada 0,3 a 0,7 s; saída mais curta que a entrada (~70%), com curva entrada (acelera para sair); o miolo fica parado e legível (pelo menos 1,5 s para ler um título). Nunca use \"entrada\" (acelerando) para algo que está chegando: chegada é saida ou suave.\n\
3. Escalone: o segundo elemento começa 0,07 a 0,13 s depois do primeiro; o secundário pode começar antes do herói terminar. Saia na ordem contrária.\n\
4. Movimento com intenção: deslocamentos curtos (2–5% do vídeo), escala de 80–90% para 100% (ou de 0 com mola), rotação de no máximo 6–10°; um só movimento principal por elemento.\n\
5. Hierarquia: um herói (o maior e o primeiro), o resto apoia. Poucas camadas bem animadas valem mais que muitas.\n\
6. Legibilidade: textos dentro da área segura (8% a 92% do vídeo), letra de pelo menos 4% da altura, contraste forte; sobre vídeo, use contorno, sombra (Drop Shadow) ou uma forma atrás.\n\
7. Antes de responder, confira: toda animação tem começo e fim dentro da duração; nada fica fora da tela no miolo; há saída no fim se o motion termina com o elemento visível; nomes claros. Responda só com o JSON do roteiro.",
        entradas = ENTRADAS.join(", "),
        efeitos = EFEITOS_SUGERIDOS.join(", "),
        modos = modos.join(", "),
    )
}

/// O que foi feito, para mostrar à pessoa.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Resumo {
    pub criados: usize,
    /// O que o roteiro pediu e não existe (efeito, parâmetro, pai…): nada disso impede o resto.
    pub avisos: Vec<String>,
}

/// Lê o roteiro do JSON (o texto que o Claude devolveu).
pub fn ler(json_texto: &str) -> Result<Roteiro, String> {
    let r: Roteiro = serde_json::from_str(json_texto).map_err(|e| format!("O roteiro veio num formato que não entendi: {e}"))?;
    if r.elementos.is_empty() {
        return Err("O roteiro veio sem nenhum elemento.".into());
    }
    Ok(r)
}

fn cor_hex(s: &str) -> Option<[f32; 3]> {
    let h = s.trim().trim_start_matches('#');
    if h.len() != 6 {
        return None;
    }
    let n = u32::from_str_radix(h, 16).ok()?;
    Some([((n >> 16) & 255) as f32 / 255.0, ((n >> 8) & 255) as f32 / 255.0, (n & 255) as f32 / 255.0])
}

fn camada_mut(p: &mut EcProject, comp: EcItemId, i: usize) -> Option<&mut Layer> {
    p.comp_mut(comp)?.layers.get_mut(i)
}

fn tick(seg: f64, dur: Tick) -> Tick {
    Tick(((seg.max(0.0) * TICKS_PER_SECOND as f64).round() as i64).min(dur.0))
}

/// Monta o valor de uma propriedade de transformação a partir dos números do roteiro.
fn valor_de(prop: &str, nums: &[f64], atual: &Value, w: f64, h: f64) -> Option<Value> {
    let a = *nums.first()?;
    Some(match prop {
        "posicao" => {
            let b = *nums.get(1)?;
            match atual {
                Value::Vec3([_, _, z]) => Value::Vec3([a * w, b * h, *z]),
                _ => Value::Vec2([a * w, b * h]),
            }
        }
        "escala" => {
            let b = nums.get(1).copied().unwrap_or(a);
            match atual {
                Value::Vec3(_) => Value::Vec3([a, b, 100.0]),
                _ => Value::Vec2([a, b]),
            }
        }
        "rotacao" => Value::Scalar(a),
        "opacidade" => Value::Scalar(a.clamp(0.0, 100.0)),
        _ => return None,
    })
}

fn caminho(prop: &str) -> Option<&'static str> {
    Some(match prop {
        "posicao" => "transform/position",
        "escala" => "transform/scale",
        "rotacao" => "transform/rotation",
        "opacidade" => "transform/opacity",
        _ => return None,
    })
}

fn chave_com_curva(t: Tick, v: Value, curva: Option<&str>) -> Keyframe {
    let mut k = Keyframe::new(t, v);
    match curva.unwrap_or("suave") {
        "linear" => {}
        "entrada" => easy_ease(&mut k, true, false),
        "saida" => easy_ease(&mut k, false, true),
        "parado" => k.out_interp = Interp::Hold,
        // a mola entra depois, com keyframes por quadro até a próxima chave
        "mola_suave" | "mola_elastica" | "quique" => {}
        _ => easy_ease(&mut k, true, true),
    }
    k
}

fn entrada_de(nome: &str) -> Option<criar::Entrada> {
    Some(match nome.to_lowercase().as_str() {
        "subir" => criar::Entrada::Subir,
        "escala" => criar::Entrada::Escala,
        "deslizar" => criar::Entrada::Deslizar,
        "aparecer" => criar::Entrada::Aparecer,
        "revelar" => criar::Entrada::Revelar,
        "glitch" => criar::Entrada::Glitch,
        _ => return None,
    })
}

fn modo_de(nome: &str) -> Option<effectcraft_color::BlendMode> {
    let n = nome.trim().to_lowercase();
    camadas::MODOS.iter().find(|(m, pt)| pt.to_lowercase() == n || m.label().to_lowercase() == n).map(|(m, _)| *m)
}

/// Põe os efeitos pedidos na camada `i`.
fn por_efeitos(p: &mut EcProject, comp: EcItemId, i: usize, pedidos: &[EfeitoPedido], avisos: &mut Vec<String>) {
    for pedido in pedidos {
        let Some(spec) = effectcraft_effects::lookup(&pedido.nome) else {
            avisos.push(format!("Efeito \"{}\" não existe; ficou de fora.", pedido.nome));
            continue;
        };
        let Some(uid) = efeitos::adicionar(p, comp, i, spec.id) else { continue };
        let Some(g) = camada_mut(p, comp, i).and_then(|l| l.props.sub_mut("effects")).and_then(|fx| fx.find_group_mut(uid)) else { continue };
        for par in pedido.parametros.iter().flatten() {
            let alvo = par.nome.trim().to_lowercase();
            let mut achou = false;
            g.walk_mut(&mut |pr| {
                if achou || pr.name.to_lowercase() != alvo {
                    return;
                }
                let n = &par.valor;
                let novo = match (&pr.value, n.as_slice()) {
                    (Value::Scalar(_), [a, ..]) => Some(Value::Scalar(*a)),
                    (Value::Vec2(_), [a, b, ..]) => Some(Value::Vec2([*a, *b])),
                    (Value::Color(c), [r, g, b, ..]) => Some(Value::Color([*r, *g, *b, c[3]])),
                    (Value::Bool(_), [a, ..]) => Some(Value::Bool(*a != 0.0)),
                    (Value::Enum(_), [a, ..]) => Some(Value::Enum(a.max(0.0) as u32)),
                    _ => None,
                };
                if let Some(v) = novo {
                    pr.value = v;
                    pr.keys.clear();
                    achou = true;
                }
            });
            if !achou {
                avisos.push(format!("O efeito {} não tem o parâmetro \"{}\".", spec.name, par.nome));
            }
        }
    }
}

/// Aplica o roteiro no motion. Cada elemento entra por cima dos anteriores.
pub fn aplicar(p: &mut EcProject, comp: EcItemId, r: &Roteiro) -> Result<Resumo, String> {
    let c = p.comp(comp).ok_or("motion não encontrado")?;
    let (w, h, dur) = (c.width as f64, c.height as f64, c.duration);
    let fps = c.frame_rate.num as f64 / c.frame_rate.den.max(1) as f64;
    let quadro = TICKS_PER_SECOND * c.frame_rate.den.max(1) / c.frame_rate.num.max(1);
    let antigas = c.layers.len();
    let mut resumo = Resumo::default();
    // (nome do elemento, pai pedido): resolvidos no fim, quando todos existem
    let mut pais: Vec<(String, String)> = Vec::new();

    for e in &r.elementos {
        let cor = e.cor.as_deref().and_then(cor_hex);
        let criado = match e.tipo.as_str() {
            "texto" => criar::adicionar_texto(p, comp, e.texto.as_deref().unwrap_or("Texto")),
            "retangulo" => formas::adicionar_forma(p, comp, formas::TipoForma::Retangulo),
            "elipse" => formas::adicionar_forma(p, comp, formas::TipoForma::Elipse),
            "solido" => camadas::adicionar_solido(p, comp, e.nome.as_deref().unwrap_or("Sólido"), cor.unwrap_or([0.1, 0.1, 0.1])),
            "nulo" => camadas::adicionar_nulo(p, comp),
            "ajuste" => camadas::adicionar_ajuste(p, comp),
            outro => {
                resumo.avisos.push(format!("Tipo de elemento desconhecido: \"{outro}\"."));
                None
            }
        };
        let Some(i) = criado else { continue };
        resumo.criados += 1;

        // conteúdo
        match e.tipo.as_str() {
            "texto" => {
                if let Some(mut t) = criar::ler_texto(p, comp, i) {
                    if let Some(tam) = e.tamanho {
                        t.tamanho = (tam.clamp(0.01, 1.0) * h).round();
                    }
                    if let Some(c) = cor {
                        t.cor = [c[0], c[1], c[2], 1.0];
                    }
                    criar::escrever_texto(p, comp, i, &t);
                }
            }
            "retangulo" | "elipse" => {
                if let Some(mut f) = formas::ler_forma(p, comp, i) {
                    if let Some(l) = e.largura {
                        f.largura = (l.clamp(0.001, 4.0) * w).round();
                    }
                    if let Some(a) = e.altura {
                        f.altura = (a.clamp(0.001, 4.0) * h).round();
                    }
                    if let Some(k) = e.cantos {
                        f.arredondamento = (k.clamp(0.0, 1.0) * f.largura.min(f.altura) / 2.0).round();
                    }
                    if let Some(c) = cor {
                        f.cor = [c[0], c[1], c[2], 1.0];
                    }
                    formas::escrever_forma(p, comp, i, &f);
                }
            }
            _ => {}
        }
        if let Some(n) = e.nome.as_deref().filter(|n| !n.trim().is_empty()) {
            criar::renomear_camada(p, comp, i, n);
        } else if let Some(t) = e.texto.as_deref().filter(|_| e.tipo == "texto") {
            criar::renomear_camada(p, comp, i, t);
        }

        // transformação: tira a animação padrão do elemento novo e põe a do roteiro
        if let Some(l) = camada_mut(p, comp, i) {
            for prop in PROPRIEDADES {
                let Some(pr) = caminho(prop).and_then(|cam| l.props.prop_mut(cam)) else { continue };
                if !pr.keys.is_empty() {
                    let fim = pr.keys.iter().map(|k| k.time).max().unwrap_or(Tick(0));
                    // o valor "parado" do elemento: o do meio da animação padrão
                    pr.value = pr.value_at(Tick(fim.0 / 2));
                    pr.keys.clear();
                }
                let fixo: Option<Vec<f64>> = match prop {
                    "posicao" => match (e.x, e.y) {
                        (None, None) => None,
                        (x, y) => Some(vec![x.unwrap_or(0.5), y.unwrap_or(0.5)]),
                    },
                    "escala" => e.escala.map(|s| vec![s]),
                    "rotacao" => e.rotacao.map(|s| vec![s]),
                    _ => e.opacidade.map(|s| vec![s]),
                };
                if prop == "opacidade" && fixo.is_none() {
                    pr.value = Value::Scalar(100.0);
                }
                if let Some(v) = fixo.and_then(|n| valor_de(prop, &n, &pr.value, w, h)) {
                    pr.value = v;
                }
            }
            for a in e.animacoes.iter().flatten() {
                let Some(pr) = caminho(&a.propriedade).and_then(|cam| l.props.prop_mut(cam)) else {
                    resumo.avisos.push(format!("Propriedade desconhecida: \"{}\".", a.propriedade));
                    continue;
                };
                let mut chaves: Vec<Keyframe> = a.chaves.iter().filter_map(|k| valor_de(&a.propriedade, &k.valor, &pr.value, w, h).map(|v| chave_com_curva(tick(k.t, dur), v, k.curva.as_deref()))).collect();
                chaves.sort_by_key(|k| k.time);
                chaves.dedup_by_key(|k| k.time);
                if chaves.len() >= 2 {
                    pr.keys = chaves;
                    // molas: do fim para o começo (os keyframes novos ficam depois de cada chave)
                    let mut molas: Vec<(Tick, crate::mola::Mola)> = a.chaves.iter().filter_map(|k| Some((tick(k.t, dur), crate::mola::Mola::pelo_nome(k.curva.as_deref()?)?))).collect();
                    molas.sort_by_key(|(t, _)| std::cmp::Reverse(*t));
                    for (t, m) in molas {
                        crate::mola::no_trecho(pr, t, quadro, m);
                    }
                } else if let Some(k) = chaves.pop() {
                    pr.value = k.value;
                }
            }
        }
        if let Some(ent) = e.entrada.as_deref() {
            match entrada_de(ent) {
                Some(x) => {
                    criar::aplicar_entrada(p, comp, i, x);
                }
                None => resumo.avisos.push(format!("Entrada desconhecida: \"{ent}\".")),
            }
        }
        if let Some(pp) = &e.por_parte {
            match (animador_texto::Unidade::pelo_nome(&pp.unidade), animador_texto::Efeito::pelo_nome(&pp.efeito)) {
                (Some(u), Some(ef)) if e.tipo == "texto" => {
                    let mut cfg = animador_texto::Config::novo(u, ef);
                    if pp.atraso.is_finite() && pp.atraso >= 0.0 {
                        cfg.atraso = (pp.atraso * fps).min(30.0);
                    }
                    if let Some(o) = pp.ordem.as_deref().and_then(animador_texto::Ordem::pelo_nome) {
                        cfg.ordem = o;
                    }
                    if animador_texto::aplicar(p, comp, i, tick(pp.inicio.unwrap_or(0.0), dur), &cfg).is_none() {
                        resumo.avisos.push("Não consegui animar o texto por parte.".into());
                    }
                }
                (Some(_), Some(_)) => resumo.avisos.push(format!("\"por_parte\" só vale para texto (\"{}\").", e.nome.as_deref().unwrap_or(&e.tipo))),
                _ => resumo.avisos.push(format!("Animação por parte desconhecida: {} / {}.", pp.unidade, pp.efeito)),
            }
        }
        if let Some(m) = &e.mascara {
            aplicar_mascara(p, comp, i, m, &mut resumo.avisos);
        }
        if let Some(fx) = &e.efeitos {
            por_efeitos(p, comp, i, fx, &mut resumo.avisos);
        }
        if let Some(mut cfg) = camadas::ler(p, comp, i) {
            if let Some(m) = e.modo.as_deref() {
                match modo_de(m) {
                    Some(x) => cfg.modo = x,
                    None => resumo.avisos.push(format!("Modo de mesclagem desconhecido: \"{m}\".")),
                }
            }
            if let Some(b) = e.desfoque_movimento {
                cfg.desfoque_movimento = b;
            }
            camadas::escrever(p, comp, i, &cfg);
        }
        if let Some(pai) = e.pai.as_deref().filter(|s| !s.trim().is_empty()) {
            let nome = p.comp(comp).and_then(|c| c.layers.get(i)).map(|l| l.name.clone()).unwrap_or_default();
            pais.push((nome, pai.to_string()));
        }
    }
    if resumo.criados == 0 {
        return Err("O roteiro não criou nenhum elemento.".into());
    }
    if r.limpar && antigas > 0 {
        if let Some(c) = p.comp_mut(comp) {
            let novas = c.layers.len() - antigas;
            c.layers.truncate(novas);
        }
        camadas::limpar_referencias(p, comp);
    }
    for (filho, pai) in pais {
        let achar = |p: &EcProject, n: &str| p.comp(comp).and_then(|c| c.layers.iter().position(|l| l.name.eq_ignore_ascii_case(n.trim())));
        match (achar(p, &filho), achar(p, &pai)) {
            (Some(i), Some(k)) if i != k => {
                if let Some(mut cfg) = camadas::ler(p, comp, i) {
                    cfg.pai = Some(k);
                    camadas::escrever(p, comp, i, &cfg);
                }
            }
            _ => resumo.avisos.push(format!("Não achei o pai \"{pai}\" de \"{filho}\".")),
        }
    }
    if p.comp(comp).is_some_and(|c| c.enable_motion_blur) && r.elementos.iter().any(|e| e.desfoque_movimento == Some(true)) {
        // a chave geral já está ligada: nada a fazer
    } else if r.elementos.iter().any(|e| e.desfoque_movimento == Some(true))
        && let Some(c) = p.comp_mut(comp)
    {
        c.enable_motion_blur = true;
    }
    Ok(resumo)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::criar::motion_texto;

    const ROTEIRO: &str = r##"{
      "limpar": true,
      "elementos": [
        {"tipo": "solido", "nome": "Fundo", "cor": "#101020", "opacidade": 80},
        {"tipo": "nulo", "nome": "Grupo", "x": 0.5, "y": 0.5,
         "animacoes": [{"propriedade": "escala", "chaves": [{"t": 0, "valor": [80], "curva": "saida"}, {"t": 0.5, "valor": [100], "curva": "suave"}]}]},
        {"tipo": "retangulo", "nome": "Tarja", "largura": 0.5, "altura": 0.1, "cantos": 1, "cor": "#FF0055", "x": 0.5, "y": 0.8, "pai": "Grupo", "modo": "Tela",
         "efeitos": [{"nome": "Gaussian Blur", "parametros": [{"nome": "Blurriness", "valor": [12]}, {"nome": "Não existe", "valor": [1]}]}, {"nome": "Efeito Inventado", "parametros": null}]},
        {"tipo": "texto", "nome": "Título", "texto": "OZ VÍDEO", "tamanho": 0.1, "cor": "#FFFFFF", "x": 0.5, "y": 0.8, "pai": "Grupo", "desfoque_movimento": true,
         "animacoes": [
           {"propriedade": "posicao", "chaves": [{"t": 0, "valor": [0.5, 1.1], "curva": "saida"}, {"t": 0.4, "valor": [0.5, 0.8], "curva": "suave"}]},
           {"propriedade": "opacidade", "chaves": [{"t": 0, "valor": [0], "curva": null}, {"t": 0.3, "valor": [100], "curva": null}]}
         ]},
        {"tipo": "elipse", "nome": "Ponto", "largura": 0.05, "altura": 0.05, "entrada": "escala"}
      ]
    }"##;

    #[test]
    fn esquema_e_instrucoes_citam_o_que_existe() {
        for nome in EFEITOS_SUGERIDOS {
            assert!(effectcraft_effects::lookup(nome).is_some(), "efeito sugerido não existe: {nome}");
        }
        for e in ENTRADAS {
            assert!(entrada_de(e).is_some(), "{e}");
        }
        let i = instrucoes(1080, 1920, 30.0, 4.0, &["Logo".into()]);
        assert!(i.contains("1080×1920") && i.contains("Logo") && i.contains("Gaussian Blur") && i.contains("Tela"));
        assert_eq!(esquema()["properties"]["elementos"]["type"], "array");
    }

    #[test]
    fn roteiro_vira_camadas_com_keyframes_efeitos_modo_e_pai() {
        let (mut p, comp) = motion_texto(1920, 1080, (30, 1), 4.0, "Velho");
        let r = ler(ROTEIRO).unwrap();
        let resumo = aplicar(&mut p, comp, &r).unwrap();
        assert_eq!(resumo.criados, 5);
        assert_eq!(resumo.avisos.len(), 2, "{:?}", resumo.avisos);
        let c = p.comp(comp).unwrap();
        let nomes: Vec<&str> = c.layers.iter().map(|l| l.name.as_str()).collect();
        assert_eq!(nomes, vec!["Ponto", "Título", "Tarja", "Grupo", "Fundo"], "o último do roteiro fica por cima e o texto velho saiu");
        let titulo = &c.layers[1];
        let pos = titulo.props.prop("transform/position").unwrap();
        assert_eq!(pos.keys.len(), 2);
        let fim = pos.value_at(Tick(TICKS_PER_SECOND));
        let (x, y) = match fim {
            Value::Vec3([x, y, _]) | Value::Vec2([x, y]) => (x, y),
            _ => panic!(),
        };
        // o título segue o nulo "Grupo" (no meio do vídeo, âncora 50,50): a posição fica guardada
        // no espaço do pai, e na tela continua em 960 × 864
        assert!((x - 50.0).abs() < 1.0 && (y - 374.0).abs() < 1.0, "{x} {y}");
        let caixa = crate::timeline_motion::caixas_camadas(&p, comp, Tick(TICKS_PER_SECOND * 2)).into_iter().find(|(i, _)| *i == 1).map(|(_, c)| c).unwrap();
        let cx = (caixa[0][0] + caixa[2][0]) / 2.0;
        assert!((cx - 960.0).abs() < 4.0, "o título continua no meio da tela: {cx}");
        assert!(titulo.switches.motion_blur && c.enable_motion_blur);
        assert_eq!(criar::ler_texto(&p, comp, 1).unwrap().tamanho, 108.0);
        let tarja = camadas::ler(&p, comp, 2).unwrap();
        assert_eq!(tarja.modo, effectcraft_color::BlendMode::Screen);
        assert_eq!(tarja.pai, Some(3));
        assert_eq!(camadas::ler(&p, comp, 1).unwrap().pai, Some(3));
        let f = formas::ler_forma(&p, comp, 2).unwrap();
        assert_eq!((f.largura, f.altura, f.arredondamento), (960.0, 108.0, 54.0));
        let fx = c.layers[2].effects().unwrap();
        assert_eq!(fx.groups().count(), 1);
        assert_eq!(fx.groups().next().unwrap().props().find(|q| q.name == "Blurriness").unwrap().value, Value::Scalar(12.0));
        assert_eq!(c.layers[4].props.prop("transform/opacity").unwrap().value, Value::Scalar(80.0));
        assert!(c.layers[0].props.prop("transform/scale").unwrap().is_animated(), "a entrada pronta animou a escala");
    }

    #[test]
    fn mola_e_animacao_por_parte_pelo_roteiro() {
        let (mut p, comp) = motion_texto(1280, 720, (30, 1), 3.0, "Velho");
        let r = ler(r##"{"limpar": true, "elementos": [
            {"tipo": "retangulo", "nome": "Botão", "largura": 0.3, "altura": 0.1, "x": 0.5, "y": 0.8,
             "animacoes": [{"propriedade": "escala", "chaves": [{"t": 0, "valor": [0], "curva": "mola_elastica"}, {"t": 0.5, "valor": [100], "curva": null}]}]},
            {"tipo": "texto", "nome": "Título", "texto": "OLA MUNDO", "tamanho": 0.1, "x": 0.5, "y": 0.5,
             "por_parte": {"unidade": "letra", "efeito": "subir", "atraso": 0.05, "inicio": 0.2, "ordem": "centro"}},
            {"tipo": "retangulo", "nome": "Errado", "por_parte": {"unidade": "letra", "efeito": "subir", "atraso": 0.05, "inicio": null, "ordem": null}}
        ]}"##).unwrap();
        let resumo = aplicar(&mut p, comp, &r).unwrap();
        assert_eq!(resumo.avisos.len(), 1, "por_parte em forma vira aviso: {:?}", resumo.avisos);
        let c = p.comp(comp).unwrap();
        let botao = c.layers.iter().find(|l| l.name == "Botão").unwrap();
        let esc = botao.props.prop("transform/scale").unwrap();
        assert!(esc.keys.len() > 5, "a mola pôs keyframes por quadro");
        let maior = (0..15).map(|q| esc.value_at(Tick(q * TICKS_PER_SECOND / 30)).components()[0]).fold(0.0, f64::max);
        assert!(maior > 115.0, "passa do destino: {maior}");
        assert!((esc.value_at(Tick(TICKS_PER_SECOND / 2)).components()[0] - 100.0).abs() < 1e-6);
        let titulo = c.layers.iter().position(|l| l.name == "Título").unwrap();
        assert!(animador_texto::tem(&p, comp, titulo));
        // antes do início (0,2 s) as letras estão escondidas (só o título no quadro)
        let (mut p, comp) = motion_texto(1280, 720, (30, 1), 3.0, "Velho");
        let so_titulo = r##"{"limpar": true, "elementos": [{"tipo": "texto", "nome": "Título", "texto": "OLA MUNDO", "tamanho": 0.1, "x": 0.5, "y": 0.5,
             "por_parte": {"unidade": "letra", "efeito": "subir", "atraso": 0.05, "inicio": 0.2, "ordem": "centro"}}]}"##;
        aplicar(&mut p, comp, &ler(so_titulo).unwrap()).unwrap();
        let img = effectcraft_render::render_frame(&p, comp, Tick(TICKS_PER_SECOND / 10), 0.5);
        let alfa_cedo: f32 = img.data.iter().map(|x| x[3]).sum();
        let img = effectcraft_render::render_frame(&p, comp, Tick(2 * TICKS_PER_SECOND), 0.5);
        let alfa_tarde: f32 = img.data.iter().map(|x| x[3]).sum();
        assert!(alfa_tarde > alfa_cedo + 100.0, "{alfa_cedo} {alfa_tarde}");
        let i = instrucoes(1280, 720, 30.0, 3.0, &[]);
        assert!(i.contains("mola_elastica") && i.contains("por_parte") && i.contains("personalidade"));
        assert_eq!(esquema()["properties"]["elementos"]["items"]["properties"]["por_parte"]["anyOf"][0]["properties"]["unidade"]["enum"][0], "letra");
    }

    #[test]
    fn mascara_pelo_roteiro_recorta_o_elemento() {
        let (mut p, comp) = motion_texto(640, 360, (30, 1), 2.0, "Velho");
        let r = ler(r##"{"limpar": true, "elementos": [
            {"tipo": "retangulo", "nome": "Fundo", "largura": 1.0, "altura": 1.0, "x": 0.5, "y": 0.5,
             "mascara": {"forma": "elipse", "x": 0.5, "y": 0.5, "largura": 0.4, "altura": 0.4, "suavizar": 20, "inverter": null}},
            {"tipo": "retangulo", "nome": "Ruim", "mascara": {"forma": "estrela", "x": 0.5, "y": 0.5, "largura": 0.1, "altura": 0.1, "suavizar": null, "inverter": null}}
        ]}"##).unwrap();
        let resumo = aplicar(&mut p, comp, &r).unwrap();
        assert_eq!(resumo.avisos.len(), 1, "{:?}", resumo.avisos);
        let i = p.comp(comp).unwrap().layers.iter().position(|l| l.name == "Fundo").unwrap();
        assert_eq!(crate::mascaras::quantas(&p, comp, i), 1);
        let img = effectcraft_render::render_frame(&p, comp, Tick(TICKS_PER_SECOND), 1.0);
        let w = img.width as usize;
        let a = |x: usize, y: usize| img.data[y * w + x][3];
        assert!(a(320, 180) > 0.9, "meio aparece");
        assert!(a(10, 10) < 0.05, "canto recortado");
        assert!(esquema()["properties"]["elementos"]["items"]["properties"]["mascara"].is_object());
    }

    #[test]
    fn sem_limpar_o_que_existia_fica_embaixo() {
        let (mut p, comp) = motion_texto(1920, 1080, (30, 1), 4.0, "Velho");
        let r = ler(r##"{"limpar": false, "elementos": [{"tipo": "texto", "texto": "Novo"}]}"##).unwrap();
        aplicar(&mut p, comp, &r).unwrap();
        let c = p.comp(comp).unwrap();
        assert_eq!(c.layers.len(), 2);
        assert_eq!(c.layers[0].name, "Novo");
    }

    #[test]
    fn roteiro_ruim_e_recusado_com_mensagem() {
        assert!(ler("isto não é json").is_err());
        assert!(ler(r#"{"limpar": false, "elementos": []}"#).is_err());
        let (mut p, comp) = motion_texto(640, 360, (30, 1), 2.0, "Velho");
        let r = ler(r#"{"elementos": [{"tipo": "holograma"}]}"#).unwrap();
        assert!(aplicar(&mut p, comp, &r).is_err());
        assert_eq!(p.comp(comp).unwrap().layers.len(), 1, "nada mudou");
    }

    /// O roteiro aplicado desenha um quadro sem quebrar.
    #[test]
    fn roteiro_aplicado_renderiza() {
        let (mut p, comp) = motion_texto(480, 270, (30, 1), 4.0, "Velho");
        aplicar(&mut p, comp, &ler(ROTEIRO).unwrap()).unwrap();
        let q = crate::FonteMotion::new("t", std::sync::Arc::new(p), comp).unwrap().quadro(filmcraft_time::Tick(filmcraft_time::TICKS_PER_SECOND), 1.0);
        assert_eq!((q.width, q.height), (480, 270));
    }
}
