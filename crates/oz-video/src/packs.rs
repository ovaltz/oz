//! Packs de presets: uma pasta por pack em `%APPDATA%/oz-video/packs`, com um `pack.json`
//! (nome, autor, versão) e um `.ozmotion` por preset. Um preset é um motion pronto (texto,
//! título, tarja...) que entra na timeline com um clique. O pack "OZ Básico" vem com o app e é
//! recriado se faltar; os packs da pessoa são criados aqui dentro (salvar um motion como preset).

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

/// Pack que vem com o app (não aceita presets novos).
pub const PACK_EMBUTIDO: &str = "OZ Básico";
/// Os packs que vêm com o app, na ordem da lista (nenhum aceita presets novos).
pub const PACKS_EMBUTIDOS: [&str; 4] = [PACK_EMBUTIDO, crate::presets_motion::NOME_PACK, crate::presets_motion::NOME_PACK_LOOKS, crate::presets_texto::NOME_PACK];

fn e_embutido(nome: &str) -> bool {
    PACKS_EMBUTIDOS.contains(&nome)
}
const ARQUIVO_PACK: &str = "pack.json";

#[derive(Clone, Debug, PartialEq)]
pub struct Pack {
    pub pasta: PathBuf,
    pub nome: String,
    pub autor: String,
    pub versao: String,
    pub presets: Vec<Preset>,
}

impl Pack {
    pub fn embutido(&self) -> bool {
        e_embutido(&self.nome)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Preset {
    pub nome: String,
    pub arquivo: PathBuf,
}

/// `%APPDATA%/oz-video/packs`.
pub fn pasta_packs() -> PathBuf {
    std::env::var("APPDATA").map(|a| PathBuf::from(a).join("oz-video").join("packs")).unwrap_or_else(|_| std::env::temp_dir().join("oz-video-packs"))
}

/// Os packs da pasta, o embutido primeiro e os outros por nome; presets por nome.
pub fn listar(raiz: &Path) -> Vec<Pack> {
    let Ok(rd) = std::fs::read_dir(raiz) else { return Vec::new() };
    let mut packs: Vec<Pack> = rd.flatten().filter(|e| e.path().is_dir()).filter_map(|e| ler_pack(&e.path())).collect();
    packs.sort_by_key(|p| (PACKS_EMBUTIDOS.iter().position(|n| *n == p.nome).unwrap_or(PACKS_EMBUTIDOS.len()), p.nome.to_lowercase()));
    packs
}

fn ler_pack(pasta: &Path) -> Option<Pack> {
    let info: Value = std::fs::read_to_string(pasta.join(ARQUIVO_PACK)).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or(Value::Null);
    let nome = info["nome"].as_str().map(str::to_string).or_else(|| pasta.file_name().map(|n| n.to_string_lossy().to_string()))?;
    let mut presets: Vec<Preset> = std::fs::read_dir(pasta)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("ozmotion")))
        .map(|p| Preset { nome: p.file_stem().map(|n| n.to_string_lossy().to_string()).unwrap_or_default(), arquivo: p })
        .collect();
    presets.sort_by_key(|p| p.nome.to_lowercase());
    Some(Pack {
        pasta: pasta.to_path_buf(),
        nome,
        autor: info["autor"].as_str().unwrap_or_default().to_string(),
        versao: info["versao"].as_str().unwrap_or("1.0").to_string(),
        presets,
    })
}

/// Nome que serve de nome de arquivo/pasta no Windows.
pub fn nome_limpo(nome: &str) -> String {
    let n: String = nome.chars().map(|c| if r#"<>:"/\|?*"#.contains(c) || c.is_control() { ' ' } else { c }).collect();
    let n = n.trim().trim_end_matches('.').trim().to_string();
    if n.is_empty() { "Sem nome".into() } else { n }
}

/// Cria um pack novo (ou devolve o que já tem esse nome).
pub fn criar_pack(raiz: &Path, nome: &str, autor: &str) -> Result<PathBuf, String> {
    let nome = nome_limpo(nome);
    if e_embutido(&nome) {
        return Err(format!("\"{nome}\" é um pack que vem com o app: escolha outro nome."));
    }
    let pasta = raiz.join(&nome);
    std::fs::create_dir_all(&pasta).map_err(|e| format!("Não consegui criar o pack: {e}"))?;
    if !pasta.join(ARQUIVO_PACK).exists() {
        let info = json!({ "nome": nome, "autor": autor, "versao": "1.0", "app": "oz video" });
        std::fs::write(pasta.join(ARQUIVO_PACK), serde_json::to_string_pretty(&info).unwrap_or_default()).map_err(|e| e.to_string())?;
    }
    Ok(pasta)
}

/// Guarda o motion `origem` como preset `nome` no pack. Nome repetido ganha um número.
pub fn salvar_preset(pack: &Path, nome: &str, origem: &Path) -> Result<PathBuf, String> {
    if pack.file_name().is_some_and(|n| e_embutido(&n.to_string_lossy())) {
        return Err("O pack que vem com o app não recebe presets novos.".into());
    }
    let bytes = std::fs::read(origem).map_err(|e| format!("Não consegui ler o motion: {e}"))?;
    oz_ponte::ler_arquivo(&bytes).map_err(|e| format!("O arquivo não é um motion válido: {e}"))?;
    let destino = crate::projeto::livre(&pack.join(format!("{}.ozmotion", nome_limpo(nome))));
    std::fs::write(&destino, bytes).map_err(|e| format!("Não consegui gravar o preset: {e}"))?;
    Ok(destino)
}

/// Copia o preset para `pasta` (a do projeto) para entrar na timeline: o projeto nunca aponta
/// para dentro do pack (apagar ou mudar o pack não estraga projetos).
pub fn copia_para_projeto(preset: &Preset, pasta: &Path) -> Result<PathBuf, String> {
    std::fs::create_dir_all(pasta).map_err(|e| e.to_string())?;
    let destino = crate::projeto::livre(&pasta.join(format!("{}.ozmotion", nome_limpo(&preset.nome))));
    std::fs::copy(&preset.arquivo, &destino).map_err(|e| format!("Não consegui copiar o preset: {e}"))?;
    Ok(destino)
}

/// Muda o motion do arquivo para o tamanho do projeto (um preset 16:9 num projeto 9:16), se for
/// diferente. Os dados extras do arquivo (legendas) ficam.
pub fn adaptar_ao_projeto(arquivo: &Path, largura: u32, altura: u32) -> Result<(), String> {
    let bytes = std::fs::read(arquivo).map_err(|e| e.to_string())?;
    let (mut p, comp) = oz_ponte::ler_arquivo(&bytes).map_err(|e| e.to_string())?;
    if p.comp(comp).is_some_and(|c| (c.width, c.height) == (largura, altura)) {
        return Ok(());
    }
    if !oz_ponte::adaptar::adaptar(&mut p, comp, largura, altura) {
        return Err("não consegui adaptar o preset ao tamanho do projeto".into());
    }
    let extras = oz_ponte::ler_extras(&bytes);
    std::fs::write(arquivo, oz_ponte::escrever_arquivo_com(&p, comp, extras)).map_err(|e| e.to_string())
}

/// Extensão do pack em arquivo único (para distribuir).
pub const EXTENSAO_PACK: &str = "ozpack";
/// Versão do formato `.ozpack`.
const FORMATO_PACK: u64 = 1;

/// Junta o pack num arquivo `.ozpack` (JSON com o `pack.json` e cada `.ozmotion` dentro).
pub fn exportar(pack: &Pack, destino: &Path) -> Result<(), String> {
    let mut presets = serde_json::Map::new();
    for pr in &pack.presets {
        let texto = std::fs::read_to_string(&pr.arquivo).map_err(|e| format!("Não consegui ler {}: {e}", pr.nome))?;
        presets.insert(pr.nome.clone(), Value::String(texto));
    }
    let v = json!({
        "ozpack": FORMATO_PACK,
        "nome": pack.nome,
        "autor": pack.autor,
        "versao": pack.versao,
        "presets": presets,
    });
    let tmp = destino.with_extension("ozpack.tmp");
    std::fs::write(&tmp, serde_json::to_string(&v).unwrap_or_default()).map_err(|e| format!("Não consegui gravar o pack: {e}"))?;
    std::fs::rename(&tmp, destino).map_err(|e| format!("Não consegui gravar o pack: {e}"))
}

/// Instala um `.ozpack` na pasta dos packs. Um pack com o mesmo nome é atualizado (presets com o
/// mesmo nome são trocados, os outros ficam). Presets que não são motion válido são recusados.
pub fn importar(raiz: &Path, arquivo: &Path) -> Result<Pack, String> {
    let texto = std::fs::read_to_string(arquivo).map_err(|e| format!("Não consegui ler o pack: {e}"))?;
    let v: Value = serde_json::from_str(&texto).map_err(|_| "Este arquivo não é um pack do OZ Vídeo.".to_string())?;
    let formato = v["ozpack"].as_u64().ok_or("Este arquivo não é um pack do OZ Vídeo.")?;
    if formato > FORMATO_PACK {
        return Err("Este pack foi feito numa versão mais nova do OZ Vídeo: atualize o app.".into());
    }
    let nome = v["nome"].as_str().filter(|n| !n.trim().is_empty()).ok_or("Pack sem nome.")?;
    let presets = v["presets"].as_object().ok_or("Pack sem presets.")?;
    // confere tudo antes de gravar qualquer coisa
    for (n, m) in presets {
        let ok = m.as_str().is_some_and(|t| oz_ponte::ler_arquivo(t.as_bytes()).is_ok());
        if !ok {
            return Err(format!("O preset \"{n}\" está estragado; nada foi instalado."));
        }
    }
    let pasta = criar_pack(raiz, nome, v["autor"].as_str().unwrap_or_default())?;
    let info = json!({ "nome": nome_limpo(nome), "autor": v["autor"], "versao": v["versao"].as_str().unwrap_or("1.0"), "app": "oz video" });
    std::fs::write(pasta.join(ARQUIVO_PACK), serde_json::to_string_pretty(&info).unwrap_or_default()).map_err(|e| e.to_string())?;
    for (n, m) in presets {
        let destino = pasta.join(format!("{}.ozmotion", nome_limpo(n)));
        std::fs::write(&destino, m.as_str().unwrap_or_default()).map_err(|e| format!("Não consegui gravar {n}: {e}"))?;
    }
    ler_pack(&pasta).ok_or_else(|| "Pack instalado mas não consegui ler de volta.".into())
}

/// Garante os packs embutidos na pasta (OZ Básico e OZ Motion; recria os arquivos que faltarem).
pub fn garantir_embutido(raiz: &Path) {
    garantir_pack(raiz, PACK_EMBUTIDO, presets_embutidos);
    garantir_pack(raiz, crate::presets_motion::NOME_PACK, crate::presets_motion::presets);
    garantir_pack(raiz, crate::presets_motion::NOME_PACK_LOOKS, crate::presets_motion::looks);
    garantir_pack(raiz, crate::presets_texto::NOME_PACK, crate::presets_texto::presets);
}

fn garantir_pack(raiz: &Path, nome_pack: &str, presets: fn() -> Vec<(&'static str, String)>) {
    let pasta = raiz.join(nome_pack);
    if std::fs::create_dir_all(&pasta).is_err() {
        return;
    }
    let info = json!({ "nome": nome_pack, "autor": "OZ", "versao": "1.0", "app": "oz video" });
    let _ = std::fs::write(pasta.join(ARQUIVO_PACK), serde_json::to_string_pretty(&info).unwrap_or_default());
    for (nome, bytes) in presets() {
        let arq = pasta.join(format!("{}.ozmotion", nome_limpo(nome)));
        if !arq.exists() {
            let _ = std::fs::write(arq, bytes);
        }
    }
}

/// Os presets do OZ Básico, feitos com as mesmas peças do painel (Full HD, 3 s).
pub(crate) fn presets_embutidos() -> Vec<(&'static str, String)> {
    use oz_ponte::criar::{self, Alinhamento, Entrada, Sombra};
    let fazer = |texto: &str, mudar: &dyn Fn(&mut criar::Texto), entrada: Entrada, sombra: Option<Sombra>| {
        let (mut p, comp) = criar::motion_texto(1920, 1080, (30, 1), 3.0, texto);
        if let Some(mut t) = criar::ler_texto(&p, comp, 0) {
            mudar(&mut t);
            criar::escrever_texto(&mut p, comp, 0, &t);
        }
        criar::aplicar_entrada(&mut p, comp, 0, entrada);
        criar::escrever_sombra(&mut p, comp, 0, sombra);
        oz_ponte::escrever_arquivo(&p, comp)
    };
    vec![
        ("Título com contorno", fazer("SEU TÍTULO", &|t| {
            t.contorno = 8.0;
        }, Entrada::Escala, None)),
        ("Título com sombra", fazer("Seu título", &|_| {}, Entrada::Subir, Some(Sombra::default()))),
        ("Destaque amarelo", fazer("DESTAQUE", &|t| {
            t.cor = [1.0, 0.82, 0.1, 1.0];
            t.contorno = 6.0;
        }, Entrada::Escala, Some(Sombra { distancia: 4.0, suavidade: 6.0, ..Default::default() }))),
        ("Texto à esquerda", fazer("Seu texto", &|t| {
            t.alinhamento = Alinhamento::Esquerda;
            t.tamanho *= 0.7;
            t.estilo = "SemiBold".into();
        }, Entrada::Deslizar, Some(Sombra { opacidade: 40.0, ..Default::default() }))),
        ("Aparecer suave", fazer("Seu texto", &|t| {
            t.estilo = "Medium".into();
        }, Entrada::Aparecer, None)),
    ]
    .into_iter()
    .chain(presets_com_formas())
    .collect()
}

/// Uma camada de forma ou de texto de um preset: o que é, onde fica o centro e como entra.
enum Peca<'a> {
    Forma { tipo: oz_ponte::formas::TipoForma, tamanho: [f64; 2], raio: f64, cor: [f32; 4] },
    Texto { texto: &'a str, tamanho: f64, cor: [f32; 4], estilo: &'a str },
}

/// Monta um motion Full HD com as peças (a primeira fica embaixo), cada uma centrada em `centro`
/// e com a sua entrada.
fn montar(duracao: f64, pecas: &[(Peca<'_>, [f64; 2], oz_ponte::criar::Entrada)]) -> String {
    use oz_ponte::{criar, formas};
    let (w, h) = (1920.0, 1080.0);
    let (mut p, comp) = formas::motion_forma(1920, 1080, (30, 1), duracao, formas::TipoForma::Retangulo);
    for (peca, centro, entrada) in pecas {
        let ok = match peca {
            Peca::Forma { tipo, tamanho, raio, cor } => formas::adicionar_forma(&mut p, comp, *tipo).is_some_and(|i| {
                let Some(mut f) = formas::ler_forma(&p, comp, i) else { return false };
                (f.largura, f.altura, f.arredondamento, f.cor) = (tamanho[0], tamanho[1], *raio, *cor);
                formas::escrever_forma(&mut p, comp, i, &f)
            }),
            Peca::Texto { texto, tamanho, cor, estilo } => criar::adicionar_texto(&mut p, comp, texto).is_some_and(|i| {
                let mut t = criar::Texto::simples(texto, *tamanho, *cor);
                t.estilo = (*estilo).into();
                criar::escrever_texto(&mut p, comp, i, &t)
            }),
        };
        if ok {
            criar::aplicar_entrada(&mut p, comp, 0, *entrada);
            oz_ponte::propriedades::deslocar(&mut p, comp, 0, centro[0] - w / 2.0, centro[1] - h / 2.0);
        }
    }
    // a forma que o motion já trazia ficou por baixo de todas: sai no fim
    let n = p.comp(comp).map_or(0, |c| c.layers.len());
    criar::apagar_camada(&mut p, comp, n.saturating_sub(1));
    oz_ponte::escrever_arquivo(&p, comp)
}

/// Tarja de nome e função (a do OZ Básico) com os textos dados. Motion Full HD.
pub(crate) fn tarja(nome: &str, funcao: &str, duracao: f64) -> String {
    use oz_ponte::criar::Entrada;
    montar(duracao, &[
        (Peca::Forma { tipo: oz_ponte::formas::TipoForma::Retangulo, tamanho: [700.0, 150.0], raio: 10.0, cor: [0.07, 0.07, 0.07, 0.92] }, [470.0, 890.0], Entrada::Deslizar),
        (Peca::Forma { tipo: oz_ponte::formas::TipoForma::Retangulo, tamanho: [10.0, 150.0], raio: 0.0, cor: [0.96, 0.85, 0.04, 1.0] }, [125.0, 890.0], Entrada::Deslizar),
        (Peca::Texto { texto: nome, tamanho: 54.0, cor: [0.97, 0.97, 0.97, 1.0], estilo: "Bold" }, [480.0, 852.0], Entrada::Deslizar),
        (Peca::Texto { texto: funcao, tamanho: 34.0, cor: [0.7, 0.7, 0.7, 1.0], estilo: "Medium" }, [480.0, 908.0], Entrada::Aparecer),
    ])
}

/// Cartão de texto em tela cheia (fundo escuro, texto no meio): cena sem vídeo.
pub(crate) fn cartao(texto: &str, duracao: f64) -> String {
    use oz_ponte::criar::Entrada;
    let tamanho = if texto.chars().count() > 40 { 64.0 } else { 104.0 };
    montar(duracao, &[
        (Peca::Forma { tipo: oz_ponte::formas::TipoForma::Retangulo, tamanho: [1920.0, 1080.0], raio: 0.0, cor: [0.05, 0.05, 0.05, 1.0] }, [960.0, 540.0], Entrada::Aparecer),
        (Peca::Texto { texto, tamanho, cor: [0.97, 0.97, 0.97, 1.0], estilo: "Bold" }, [960.0, 540.0], Entrada::Subir),
    ])
}

/// Título por cima do vídeo (no alto, com sombra de fundo para ler em qualquer imagem).
pub(crate) fn titulo(texto: &str, duracao: f64) -> String {
    use oz_ponte::criar::Entrada;
    let largura = (texto.chars().count() as f64 * 46.0 + 120.0).min(1800.0);
    montar(duracao, &[
        (Peca::Forma { tipo: oz_ponte::formas::TipoForma::Retangulo, tamanho: [largura, 130.0], raio: 16.0, cor: [0.0, 0.0, 0.0, 0.55] }, [960.0, 170.0], Entrada::Aparecer),
        (Peca::Texto { texto, tamanho: 76.0, cor: [0.97, 0.97, 0.97, 1.0], estilo: "Bold" }, [960.0, 170.0], Entrada::Escala),
    ])
}

/// Tarjas, chamada e vinhetas: formas e textos juntos no mesmo motion.
fn presets_com_formas() -> Vec<(&'static str, String)> {
    use oz_ponte::criar::Entrada;
    use oz_ponte::formas::TipoForma;
    const AMARELO: [f32; 4] = [0.96, 0.85, 0.04, 1.0];
    const ESCURO: [f32; 4] = [0.05, 0.05, 0.05, 1.0];
    const BRANCO: [f32; 4] = [0.97, 0.97, 0.97, 1.0];
    let retangulo = |tamanho: [f64; 2], raio: f64, cor: [f32; 4]| Peca::Forma { tipo: TipoForma::Retangulo, tamanho, raio, cor };
    let texto = |texto: &'static str, tamanho: f64, cor: [f32; 4], estilo: &'static str| Peca::Texto { texto, tamanho, cor, estilo };
    vec![
        ("Tarja nome", montar(4.0, &[
            (retangulo([640.0, 104.0], 12.0, AMARELO), [440.0, 900.0], Entrada::Deslizar),
            (texto("SEU NOME", 60.0, ESCURO, "Bold"), [440.0, 900.0], Entrada::Deslizar),
        ])),
        ("Tarja nome e função", montar(4.0, &[
            (retangulo([700.0, 150.0], 10.0, [0.07, 0.07, 0.07, 0.92]), [470.0, 890.0], Entrada::Deslizar),
            (retangulo([10.0, 150.0], 0.0, AMARELO), [125.0, 890.0], Entrada::Deslizar),
            (texto("Seu Nome", 54.0, BRANCO, "Bold"), [480.0, 852.0], Entrada::Deslizar),
            (texto("sua função ou canal", 34.0, [0.7, 0.7, 0.7, 1.0], "Medium"), [480.0, 908.0], Entrada::Aparecer),
        ])),
        ("Inscreva-se", montar(3.0, &[
            (retangulo([500.0, 116.0], 58.0, [0.9, 0.13, 0.09, 1.0]), [960.0, 900.0], Entrada::Escala),
            (texto("INSCREVA-SE", 58.0, BRANCO, "Bold"), [960.0, 900.0], Entrada::Escala),
        ])),
        ("Abertura", montar(3.0, &[
            (retangulo([1920.0, 1080.0], 0.0, ESCURO), [960.0, 540.0], Entrada::Aparecer),
            (texto("SEU TÍTULO", 140.0, BRANCO, "Bold"), [960.0, 520.0], Entrada::Revelar),
            (retangulo([180.0, 10.0], 5.0, AMARELO), [960.0, 640.0], Entrada::Deslizar),
        ])),
        ("Encerramento", montar(5.0, &[
            (retangulo([1920.0, 1080.0], 0.0, ESCURO), [960.0, 540.0], Entrada::Aparecer),
            (texto("OBRIGADO POR ASSISTIR", 96.0, BRANCO, "Bold"), [960.0, 470.0], Entrada::Subir),
            (texto("até o próximo vídeo", 44.0, [0.7, 0.7, 0.7, 1.0], "Medium"), [960.0, 580.0], Entrada::Aparecer),
        ])),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn raiz(nome: &str) -> PathBuf {
        let r = std::env::temp_dir().join(format!("oz-video-packs-{nome}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&r);
        r
    }

    #[test]
    fn embutido_vem_primeiro_e_tem_presets_validos() {
        let r = raiz("embutido");
        garantir_embutido(&r);
        criar_pack(&r, "Aaa meu pack", "Valter").unwrap();
        let packs = listar(&r);
        assert_eq!(packs[0].nome, PACK_EMBUTIDO, "o embutido fica no topo mesmo com nome que vem antes");
        assert_eq!(packs[0].presets.len(), 10);
        for p in &packs[0].presets {
            let bytes = std::fs::read(&p.arquivo).unwrap();
            assert!(oz_ponte::ler_arquivo(&bytes).is_ok(), "{}", p.nome);
        }
        // apagar um preset do embutido: volta na próxima vez
        std::fs::remove_file(&packs[0].presets[0].arquivo).unwrap();
        garantir_embutido(&r);
        assert_eq!(listar(&r)[0].presets.len(), 10);
        let _ = std::fs::remove_dir_all(r);
    }

    #[test]
    fn tarja_nome_tem_a_faixa_amarela_e_nada_no_meio() {
        let (_, arq) = presets_embutidos().into_iter().find(|(n, _)| *n == "Tarja nome").unwrap();
        let fonte = oz_ponte::FonteMotion::from_bytes("t", arq.as_bytes()).unwrap();
        let q = fonte.quadro(filmcraft_time::Tick(filmcraft_time::TICKS_PER_SECOND * 2), 0.5);
        let filmcraft_frame::PixelData::RgbaF32(px) = &q.data else { panic!() };
        let em = |x: usize, y: usize| {
            let i = (y * q.width as usize + x) * 4;
            [px[i], px[i + 1], px[i + 2], px[i + 3]]
        };
        // ponta esquerda da faixa (fora do texto), em meia resolução
        let a = em(150, 450);
        assert!(a[3] > 0.9 && a[0] > 0.8 && a[2] < 0.2, "amarelo: {a:?}");
        assert!(em(480, 270)[3] < 0.01, "o meio da tela fica vazio (a forma inicial saiu)");
    }

    #[test]
    fn preset_16_9_se_adapta_ao_projeto_9_16() {
        let r = raiz("adaptar");
        std::fs::create_dir_all(&r).unwrap();
        let arq = r.join("tarja.ozmotion");
        let (_, bytes) = presets_embutidos().into_iter().find(|(n, _)| *n == "Tarja nome").unwrap();
        std::fs::write(&arq, &bytes).unwrap();
        adaptar_ao_projeto(&arq, 1080, 1920).unwrap();
        let (p, comp) = oz_ponte::ler_arquivo(&std::fs::read(&arq).unwrap()).unwrap();
        let c = p.comp(comp).unwrap();
        assert_eq!((c.width, c.height), (1080, 1920));
        // tudo dentro do quadro novo
        let t = effectcraft_time::Tick((c.duration.0 as f64 * 0.6) as i64);
        for (_, cantos) in oz_ponte::timeline_motion::caixas_camadas(&p, comp, t) {
            for k in cantos {
                assert!(k[0] >= -1.0 && k[0] <= 1081.0 && k[1] >= -1.0 && k[1] <= 1921.0, "{k:?}");
            }
        }
        // mesmo tamanho: não mexe no arquivo
        let antes = std::fs::read(&arq).unwrap();
        adaptar_ao_projeto(&arq, 1080, 1920).unwrap();
        assert_eq!(std::fs::read(&arq).unwrap(), antes);
        let _ = std::fs::remove_dir_all(r);
    }

    #[test]
    fn exportar_e_importar_ozpack() {
        let r = raiz("ozpack");
        garantir_embutido(&r);
        let embutido = listar(&r)[0].clone();
        let pasta = criar_pack(&r, "Títulos", "Valter").unwrap();
        for pr in embutido.presets.iter().take(3) {
            salvar_preset(&pasta, &pr.nome, &pr.arquivo).unwrap();
        }
        let pack = listar(&r).into_iter().find(|p| p.nome == "Títulos").unwrap();
        let arq = r.join("Títulos.ozpack");
        exportar(&pack, &arq).unwrap();

        // em outro computador (outra pasta de packs)
        let outro = raiz("ozpack-outro");
        let instalado = importar(&outro, &arq).unwrap();
        assert_eq!((instalado.nome.as_str(), instalado.autor.as_str()), ("Títulos", "Valter"));
        assert_eq!(instalado.presets.iter().map(|p| &p.nome).collect::<Vec<_>>(), pack.presets.iter().map(|p| &p.nome).collect::<Vec<_>>());
        for (a, b) in instalado.presets.iter().zip(&pack.presets) {
            assert_eq!(std::fs::read(&a.arquivo).unwrap(), std::fs::read(&b.arquivo).unwrap(), "{}", a.nome);
        }
        // importar de novo atualiza, não duplica
        importar(&outro, &arq).unwrap();
        assert_eq!(listar(&outro).len(), 1);
        assert_eq!(listar(&outro)[0].presets.len(), 3);

        // arquivos que não são pack, ou com preset estragado, não instalam nada
        let ruim = r.join("ruim.ozpack");
        std::fs::write(&ruim, "{}").unwrap();
        assert!(importar(&outro, &ruim).is_err());
        std::fs::write(&ruim, r#"{"ozpack":1,"nome":"Quebrado","presets":{"x":"não"}}"#).unwrap();
        assert!(importar(&outro, &ruim).is_err());
        assert!(!outro.join("Quebrado").exists(), "nada gravado");
        std::fs::write(&ruim, r#"{"ozpack":99,"nome":"Futuro","presets":{}}"#).unwrap();
        assert!(importar(&outro, &ruim).unwrap_err().contains("mais nova"));
        let _ = std::fs::remove_dir_all(r);
        let _ = std::fs::remove_dir_all(outro);
    }

    #[test]
    fn salvar_preset_no_pack_e_trazer_para_o_projeto() {
        let r = raiz("salvar");
        garantir_embutido(&r);
        let embutido = listar(&r)[0].clone();
        let pack = criar_pack(&r, "Meu: pack?", "Valter").unwrap();
        assert_eq!(pack.file_name().unwrap().to_string_lossy(), "Meu  pack", "sem caracteres proibidos no Windows");
        assert!(criar_pack(&r, PACK_EMBUTIDO, "").is_err());
        let origem = &embutido.presets[0].arquivo;
        assert!(salvar_preset(&embutido.pasta, "x", origem).is_err(), "o embutido não recebe presets");
        let a = salvar_preset(&pack, "Título", origem).unwrap();
        let b = salvar_preset(&pack, "Título", origem).unwrap();
        assert_ne!(a, b, "nome repetido não sobrescreve");
        let lixo = r.join("lixo.ozmotion");
        std::fs::write(&lixo, "não é motion").unwrap();
        assert!(salvar_preset(&pack, "Lixo", &lixo).is_err());

        let meu = listar(&r).into_iter().find(|p| p.pasta == pack).unwrap();
        assert_eq!((meu.nome.as_str(), meu.autor.as_str(), meu.presets.len()), ("Meu  pack", "Valter", 2));
        let projeto = r.join("projeto motions");
        let c = copia_para_projeto(&meu.presets[0], &projeto).unwrap();
        assert!(c.starts_with(&projeto) && c.exists());
        let _ = std::fs::remove_dir_all(r);
    }
}
