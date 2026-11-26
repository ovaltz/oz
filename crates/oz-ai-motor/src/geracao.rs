//! Geração de mídia pelo ComfyUI ligado.
//!
//! Cada função `fluxo_*` monta um fluxo pronto (o "Motor OZ"): a pessoa nunca vê nós. Os nós e
//! valores vêm dos fluxos oficiais do ComfyUI (ex.: blueprint "Text to Image (Z-Image-Turbo)").
//! Depois: [`enfileirar`] manda para a fila, [`ler_historico`] diz se terminou e [`baixar_saida`]
//! traz o arquivo gerado.

use serde::Serialize;
use serde_json::{Value, json};
use std::time::Duration;

/// Formatos de imagem (múltiplos de 16, ~1 megapixel).
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Proporcao {
    Quadrado,
    Paisagem,
    Retrato,
}

impl Proporcao {
    pub fn tamanho(self) -> (u32, u32) {
        self.tamanho_com(Esforco::Normal)
    }

    /// Tamanho da imagem conforme o esforço (múltiplos de 16): rápido ~0,6 MP, normal ~1 MP,
    /// caprichado ~2 MP (o Z-Image e o Klein vão bem até 2 MP).
    pub fn tamanho_com(self, e: Esforco) -> (u32, u32) {
        match (self, e) {
            (Proporcao::Quadrado, Esforco::Rapido) => (768, 768),
            (Proporcao::Paisagem, Esforco::Rapido) => (1024, 576),
            (Proporcao::Retrato, Esforco::Rapido) => (576, 1024),
            (Proporcao::Quadrado, Esforco::Normal) => (1024, 1024),
            (Proporcao::Paisagem, Esforco::Normal) => (1344, 768),
            (Proporcao::Retrato, Esforco::Normal) => (768, 1344),
            (Proporcao::Quadrado, Esforco::Caprichado) => (1440, 1440),
            (Proporcao::Paisagem, Esforco::Caprichado) => (1920, 1088),
            (Proporcao::Retrato, Esforco::Caprichado) => (1088, 1920),
        }
    }
}

/// Esforço da geração (pedido do dono): qualidade × rapidez.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Esforco {
    Rapido,
    #[default]
    Normal,
    Caprichado,
}

/// Máximo de versões por pedido (cada uma é uma geração com semente própria).
pub const MAX_QUANTIDADE: u32 = 4;

/// Opções de geração escolhidas na tela (valem quando o pedido não diz outra coisa).
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize, Serialize)]
pub struct Opcoes {
    pub quantidade: u32,
    pub esforco: Esforco,
}

impl Default for Opcoes {
    fn default() -> Self {
        Opcoes {
            quantidade: 1,
            esforco: Esforco::Normal,
        }
    }
}

/// Arquivos do Z-Image Turbo (os mesmos do pacote da Loja).
pub const Z_IMAGE_ARQUIVOS: [(&str, &str); 3] = [
    ("diffusion_models", "z_image_turbo_int8_convrot.safetensors"),
    ("text_encoders", "qwen_3_4b_fp8_mixed.safetensors"),
    ("vae", "ae.safetensors"),
];

/// Texto → imagem com o Z-Image Turbo (8 passos, cfg 1, res_multistep, shift 3).
pub fn fluxo_z_image(texto: &str, proporcao: Proporcao, semente: u64, prefixo: &str) -> Value {
    fluxo_z_image_com(texto, proporcao, Esforco::Normal, semente, prefixo)
}

/// O mesmo, escolhendo o esforço (tamanho da imagem).
pub fn fluxo_z_image_com(
    texto: &str,
    proporcao: Proporcao,
    esforco: Esforco,
    semente: u64,
    prefixo: &str,
) -> Value {
    let (w, h) = proporcao.tamanho_com(esforco);
    json!({
        "1": { "class_type": "UNETLoader", "inputs": { "unet_name": Z_IMAGE_ARQUIVOS[0].1, "weight_dtype": "default" } },
        "2": { "class_type": "CLIPLoader", "inputs": { "clip_name": Z_IMAGE_ARQUIVOS[1].1, "type": "lumina2", "device": "default" } },
        "3": { "class_type": "VAELoader", "inputs": { "vae_name": Z_IMAGE_ARQUIVOS[2].1 } },
        "4": { "class_type": "ModelSamplingAuraFlow", "inputs": { "model": ["1", 0], "shift": 3 } },
        "5": { "class_type": "CLIPTextEncode", "inputs": { "text": texto, "clip": ["2", 0] } },
        "6": { "class_type": "ConditioningZeroOut", "inputs": { "conditioning": ["5", 0] } },
        "7": { "class_type": "EmptySD3LatentImage", "inputs": { "width": w, "height": h, "batch_size": 1 } },
        "8": { "class_type": "KSampler", "inputs": {
            "model": ["4", 0], "seed": semente, "steps": 8, "cfg": 1, "sampler_name": "res_multistep",
            "scheduler": "simple", "positive": ["5", 0], "negative": ["6", 0], "latent_image": ["7", 0], "denoise": 1
        } },
        "9": { "class_type": "VAEDecode", "inputs": { "samples": ["8", 0], "vae": ["3", 0] } },
        "10": { "class_type": "SaveImage", "inputs": { "images": ["9", 0], "filename_prefix": prefixo } }
    })
}

/// Arquivos do FLUX.2 Klein 4B (os mesmos do pacote da Loja).
pub const FLUX2_KLEIN_ARQUIVOS: [(&str, &str); 3] = [
    ("diffusion_models", "flux-2-klein-4b.safetensors"),
    ("text_encoders", "qwen_3_4b.safetensors"),
    ("vae", "flux2-vae.safetensors"),
];

/// Máximo de imagens de referência por pedido.
pub const MAX_REFERENCIAS: usize = 4;

/// Imagem com o FLUX.2 Klein 4B, com ou sem imagens de referência (personagem, produto, estilo).
/// Segue o fluxo oficial "Image Edit (FLUX.2 Klein 4B Distilled)": cada referência é reduzida a
/// ~1 megapixel, vira latente (VAEEncode) e entra no positivo e no negativo por ReferenceLatent;
/// Flux2Scheduler com 4 passos, CFGGuider cfg 1, euler. `referencias` são nomes na pasta `input`
/// do ComfyUI (ex.: `oz/urso.png`); na descrição, chame-as de "image 1", "image 2"…
pub fn fluxo_flux2_klein(
    texto: &str,
    proporcao: Proporcao,
    semente: u64,
    referencias: &[&str],
    prefixo: &str,
) -> Value {
    fluxo_flux2_klein_com(
        texto,
        proporcao,
        Esforco::Normal,
        semente,
        referencias,
        prefixo,
    )
}

/// O mesmo, escolhendo o esforço (tamanho da imagem).
pub fn fluxo_flux2_klein_com(
    texto: &str,
    proporcao: Proporcao,
    esforco: Esforco,
    semente: u64,
    referencias: &[&str],
    prefixo: &str,
) -> Value {
    let (w, h) = proporcao.tamanho_com(esforco);
    let mut f = json!({
        "1": { "class_type": "UNETLoader", "inputs": { "unet_name": FLUX2_KLEIN_ARQUIVOS[0].1, "weight_dtype": "default" } },
        "2": { "class_type": "CLIPLoader", "inputs": { "clip_name": FLUX2_KLEIN_ARQUIVOS[1].1, "type": "flux2", "device": "default" } },
        "3": { "class_type": "VAELoader", "inputs": { "vae_name": FLUX2_KLEIN_ARQUIVOS[2].1 } },
        "4": { "class_type": "CLIPTextEncode", "inputs": { "text": texto, "clip": ["2", 0] } },
        "5": { "class_type": "ConditioningZeroOut", "inputs": { "conditioning": ["4", 0] } },
        "6": { "class_type": "EmptyFlux2LatentImage", "inputs": { "width": w, "height": h, "batch_size": 1 } },
        "7": { "class_type": "Flux2Scheduler", "inputs": { "steps": 4, "width": w, "height": h } },
        "8": { "class_type": "KSamplerSelect", "inputs": { "sampler_name": "euler" } },
        "9": { "class_type": "RandomNoise", "inputs": { "noise_seed": semente } },
        "12": { "class_type": "VAEDecode", "inputs": { "samples": ["11", 0], "vae": ["3", 0] } },
        "13": { "class_type": "SaveImage", "inputs": { "images": ["12", 0], "filename_prefix": prefixo } }
    });
    // Corrente de referências: cada uma soma no positivo e no negativo anteriores.
    let (mut pos, mut neg) = (json!(["4", 0]), json!(["5", 0]));
    for (i, img) in referencias.iter().take(MAX_REFERENCIAS).enumerate() {
        let b = 20 + i * 10;
        let id = |k: usize| (b + k).to_string();
        f[id(0)] = json!({ "class_type": "LoadImage", "inputs": { "image": img } });
        f[id(1)] = json!({ "class_type": "ImageScaleToTotalPixels", "inputs": {
            "image": [id(0), 0], "upscale_method": "nearest-exact", "megapixels": 1, "resolution_steps": 1
        } });
        f[id(2)] = json!({ "class_type": "VAEEncode", "inputs": { "pixels": [id(1), 0], "vae": ["3", 0] } });
        f[id(3)] = json!({ "class_type": "ReferenceLatent", "inputs": { "conditioning": pos, "latent": [id(2), 0] } });
        f[id(4)] = json!({ "class_type": "ReferenceLatent", "inputs": { "conditioning": neg, "latent": [id(2), 0] } });
        pos = json!([id(3), 0]);
        neg = json!([id(4), 0]);
    }
    f["10"] = json!({ "class_type": "CFGGuider", "inputs": {
        "model": ["1", 0], "positive": pos, "negative": neg, "cfg": 1
    } });
    f["11"] = json!({ "class_type": "SamplerCustomAdvanced", "inputs": {
        "noise": ["9", 0], "guider": ["10", 0], "sampler": ["8", 0], "sigmas": ["7", 0], "latent_image": ["6", 0]
    } });
    f
}

/// Arquivos do Wan 2.2 5B (os mesmos do pacote da Loja).
pub const WAN_5B_ARQUIVOS: [(&str, &str); 3] = [
    ("diffusion_models", "wan2.2_ti2v_5B_fp16.safetensors"),
    ("text_encoders", "umt5_xxl_fp8_e4m3fn_scaled.safetensors"),
    ("vae", "wan2.2_vae.safetensors"),
];

/// O que não queremos no vídeo (o texto negativo do fluxo oficial do Wan).
const NEGATIVO_WAN: &str = "色调艳丽，过曝，静态，细节模糊不清，字幕，风格，作品，画作，画面，静止，整体发灰，最差质量，低质量，JPEG压缩残留，丑陋的，残缺的，多余的手指，画得不好的手部，画得不好的脸部，畸形的，毁容的，形态畸形的肢体，手指融合，静止不动的画面，杂乱的背景，三条腿，背景人很多，倒着走";

/// Tamanho do vídeo do Wan 5B (múltiplos de 32). Menor que o 720p do fluxo oficial, para caber
/// e não demorar demais numa placa de 12 GB.
pub fn tamanho_video(p: Proporcao) -> (u32, u32) {
    tamanho_video_com(p, Esforco::Normal)
}

/// Tamanho e passos do vídeo conforme o esforço: rápido = menor e 12 passos; normal = o de
/// sempre (20 passos); caprichado = o 720p do fluxo oficial (1280×704) com 30 passos, bem mais
/// lento na 3060.
pub fn tamanho_video_com(p: Proporcao, e: Esforco) -> (u32, u32) {
    match (p, e) {
        (Proporcao::Quadrado, Esforco::Rapido) => (512, 512),
        (Proporcao::Paisagem, Esforco::Rapido) => (704, 384),
        (Proporcao::Retrato, Esforco::Rapido) => (384, 704),
        (Proporcao::Quadrado, Esforco::Normal) => (736, 736),
        (Proporcao::Paisagem, Esforco::Normal) => (960, 544),
        (Proporcao::Retrato, Esforco::Normal) => (544, 960),
        (Proporcao::Quadrado, Esforco::Caprichado) => (960, 960),
        (Proporcao::Paisagem, Esforco::Caprichado) => (1280, 704),
        (Proporcao::Retrato, Esforco::Caprichado) => (704, 1280),
    }
}

pub fn passos_video(e: Esforco) -> u32 {
    match e {
        Esforco::Rapido => 12,
        Esforco::Normal => 20,
        Esforco::Caprichado => 30,
    }
}

/// Quadros para `segundos` a 24 por segundo (o Wan pede 4n+1).
pub fn quadros(segundos: u32) -> u32 {
    segundos.clamp(1, 5) * 24 + 1
}

/// Texto (e, se houver, uma imagem inicial) → vídeo com o Wan 2.2 5B. Segue o fluxo oficial
/// (shift 8, 20 passos, cfg 5, uni_pc, 24 fps). `imagem_inicial` é o nome do arquivo na pasta
/// `input` do ComfyUI (ex.: `oz/cena1.png`).
pub fn fluxo_wan_5b(
    texto: &str,
    proporcao: Proporcao,
    segundos: u32,
    semente: u64,
    imagem_inicial: Option<&str>,
    prefixo: &str,
) -> Value {
    fluxo_wan_5b_com(
        texto,
        proporcao,
        Esforco::Normal,
        segundos,
        semente,
        imagem_inicial,
        prefixo,
    )
}

/// O mesmo, escolhendo o esforço (tamanho e passos).
pub fn fluxo_wan_5b_com(
    texto: &str,
    proporcao: Proporcao,
    esforco: Esforco,
    segundos: u32,
    semente: u64,
    imagem_inicial: Option<&str>,
    prefixo: &str,
) -> Value {
    let (w, h) = tamanho_video_com(proporcao, esforco);
    let passos = passos_video(esforco);
    let mut f = json!({
        "1": { "class_type": "UNETLoader", "inputs": { "unet_name": WAN_5B_ARQUIVOS[0].1, "weight_dtype": "default" } },
        "2": { "class_type": "CLIPLoader", "inputs": { "clip_name": WAN_5B_ARQUIVOS[1].1, "type": "wan", "device": "default" } },
        "3": { "class_type": "VAELoader", "inputs": { "vae_name": WAN_5B_ARQUIVOS[2].1 } },
        "4": { "class_type": "ModelSamplingSD3", "inputs": { "model": ["1", 0], "shift": 8 } },
        "5": { "class_type": "CLIPTextEncode", "inputs": { "text": texto, "clip": ["2", 0] } },
        "6": { "class_type": "CLIPTextEncode", "inputs": { "text": NEGATIVO_WAN, "clip": ["2", 0] } },
        "7": { "class_type": "Wan22ImageToVideoLatent", "inputs": {
            "vae": ["3", 0], "width": w, "height": h, "length": quadros(segundos), "batch_size": 1
        } },
        "8": { "class_type": "KSampler", "inputs": {
            "model": ["4", 0], "seed": semente, "steps": passos, "cfg": 5, "sampler_name": "uni_pc",
            "scheduler": "simple", "positive": ["5", 0], "negative": ["6", 0], "latent_image": ["7", 0], "denoise": 1
        } },
        "9": { "class_type": "VAEDecode", "inputs": { "samples": ["8", 0], "vae": ["3", 0] } },
        "10": { "class_type": "CreateVideo", "inputs": { "images": ["9", 0], "fps": 24 } },
        "11": { "class_type": "SaveVideo", "inputs": {
            "video": ["10", 0], "filename_prefix": prefixo, "format": "mp4", "format.codec": "auto"
        } }
    });
    if let Some(img) = imagem_inicial {
        f["12"] = json!({ "class_type": "LoadImage", "inputs": { "image": img } });
        f["7"]["inputs"]["start_image"] = json!(["12", 0]);
    }
    f
}

/// Pedido de vídeo feito pelo chat (ferramenta `gerar_video`).
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PedidoVideo {
    pub descricao: String,
    pub proporcao: Proporcao,
    pub segundos: u32,
    pub titulo: String,
    /// Número do bloco da tela (como no resumo da tela, [1], [2]…) cuja imagem abre o vídeo.
    #[serde(default)]
    pub bloco_inicial: Option<u32>,
    /// Quantas versões (1 a 4). Sem valor = o escolhido na tela.
    #[serde(default)]
    pub quantidade: Option<u32>,
    /// Sem valor = o escolhido na tela.
    #[serde(default)]
    pub esforco: Option<Esforco>,
}

pub fn validar_pedido_video(entrada: Option<&Value>) -> Result<PedidoVideo, String> {
    let entrada = entrada.ok_or("o pedido veio quebrado")?;
    let p: PedidoVideo =
        serde_json::from_value(entrada.clone()).map_err(|e| format!("pedido inválido: {e}"))?;
    if p.descricao.trim().is_empty() || p.descricao.len() > 4000 {
        return Err("descrição vazia ou longa demais".into());
    }
    let titulo: String = p.titulo.trim().chars().take(80).collect();
    Ok(PedidoVideo {
        titulo: if titulo.is_empty() {
            "Vídeo".into()
        } else {
            titulo
        },
        segundos: p.segundos.clamp(1, 5),
        ..p
    })
}

/// Arquivo do ACE-Step 1.5 Turbo (tudo num só, como no pacote da Loja).
pub const ACE_STEP_ARQUIVOS: [(&str, &str); 1] =
    [("checkpoints", "ace_step_1.5_turbo_aio.safetensors")];

/// Idiomas que o ACE-Step aceita e que oferecemos.
pub const IDIOMAS_MUSICA: [&str; 6] = ["pt", "en", "es", "fr", "it", "ja"];

/// Estilo + letra → música com o ACE-Step 1.5 Turbo. Segue o fluxo oficial do ComfyUI
/// (shift 3, 8 passos, cfg 1, euler; o codificador gera os códigos de áudio).
pub fn fluxo_ace_step(
    estilo: &str,
    letra: &str,
    segundos: u32,
    bpm: u32,
    idioma: &str,
    semente: u64,
    prefixo: &str,
) -> Value {
    let segundos = segundos.clamp(10, 240) as f64;
    let letra = if letra.trim().is_empty() {
        "[Instrumental]"
    } else {
        letra
    };
    json!({
        "1": { "class_type": "CheckpointLoaderSimple", "inputs": { "ckpt_name": ACE_STEP_ARQUIVOS[0].1 } },
        "2": { "class_type": "TextEncodeAceStepAudio1.5", "inputs": {
            "clip": ["1", 1], "tags": estilo, "lyrics": letra, "seed": semente, "bpm": bpm.clamp(40, 220),
            "duration": segundos, "timesignature": "4", "language": idioma, "keyscale": "C major",
            "generate_audio_codes": true, "cfg_scale": 2.0, "temperature": 0.85, "top_p": 0.9, "top_k": 0, "min_p": 0.0
        } },
        "3": { "class_type": "ModelSamplingAuraFlow", "inputs": { "model": ["1", 0], "shift": 3 } },
        "4": { "class_type": "ConditioningZeroOut", "inputs": { "conditioning": ["2", 0] } },
        "5": { "class_type": "EmptyAceStep1.5LatentAudio", "inputs": { "seconds": segundos, "batch_size": 1 } },
        "6": { "class_type": "KSampler", "inputs": {
            "model": ["3", 0], "seed": semente, "steps": 8, "cfg": 1, "sampler_name": "euler", "scheduler": "simple",
            "positive": ["2", 0], "negative": ["4", 0], "latent_image": ["5", 0], "denoise": 1
        } },
        "7": { "class_type": "VAEDecodeAudio", "inputs": { "samples": ["6", 0], "vae": ["1", 2] } },
        "8": { "class_type": "SaveAudioAdvanced", "inputs": {
            "audio": ["7", 0], "filename_prefix": prefixo, "format": "mp3", "format.quality": "320k"
        } }
    })
}

/// Pedido de música feito pelo chat (ferramenta `gerar_musica`).
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PedidoMusica {
    pub estilo: String,
    pub letra: String,
    pub segundos: u32,
    pub bpm: u32,
    pub idioma: String,
    pub titulo: String,
}

pub fn validar_pedido_musica(entrada: Option<&Value>) -> Result<PedidoMusica, String> {
    let entrada = entrada.ok_or("o pedido veio quebrado")?;
    let p: PedidoMusica =
        serde_json::from_value(entrada.clone()).map_err(|e| format!("pedido inválido: {e}"))?;
    if p.estilo.trim().is_empty() || p.estilo.len() > 2000 || p.letra.len() > 8000 {
        return Err("estilo vazio ou texto longo demais".into());
    }
    let titulo: String = p.titulo.trim().chars().take(80).collect();
    Ok(PedidoMusica {
        titulo: if titulo.is_empty() {
            "Música".into()
        } else {
            titulo
        },
        segundos: p.segundos.clamp(10, 240),
        bpm: p.bpm.clamp(40, 220),
        idioma: if IDIOMAS_MUSICA.contains(&p.idioma.as_str()) {
            p.idioma
        } else {
            "en".into()
        },
        ..p
    })
}

/// Pedido de imagem feito pelo chat (ferramenta `gerar_imagem`).
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PedidoImagem {
    pub descricao: String,
    pub proporcao: Proporcao,
    pub titulo: String,
    /// Números dos blocos de imagem da tela usados como referência (personagem, produto, estilo).
    /// Com referência, a imagem sai pelo FLUX.2 Klein.
    #[serde(default)]
    pub referencias: Vec<u32>,
    /// Quantas versões (1 a 4). Sem valor = o escolhido na tela.
    #[serde(default)]
    pub quantidade: Option<u32>,
    /// Sem valor = o escolhido na tela.
    #[serde(default)]
    pub esforco: Option<Esforco>,
}

/// Junta o que veio no pedido com as opções da tela: o pedido manda; a tela completa.
pub fn resolver_opcoes(quantidade: Option<u32>, esforco: Option<Esforco>, tela: Opcoes) -> Opcoes {
    Opcoes {
        quantidade: quantidade
            .unwrap_or(tela.quantidade)
            .clamp(1, MAX_QUANTIDADE),
        esforco: esforco.unwrap_or(tela.esforco),
    }
}

/// Títulos de uma série de versões: "Gato" sozinho, ou "Gato (1/3)", "Gato (2/3)"…
pub fn titulos_da_serie(titulo: &str, quantidade: u32) -> Vec<String> {
    let n = quantidade.clamp(1, MAX_QUANTIDADE);
    if n == 1 {
        return vec![titulo.to_string()];
    }
    (1..=n).map(|i| format!("{titulo} ({i}/{n})")).collect()
}

#[cfg(test)]
mod testes_serie {
    use super::*;

    #[test]
    fn titulos_numerados_e_limitados() {
        assert_eq!(titulos_da_serie("Gato", 1), vec!["Gato"]);
        assert_eq!(titulos_da_serie("Gato", 3)[2], "Gato (3/3)");
        assert_eq!(titulos_da_serie("Gato", 9).len(), MAX_QUANTIDADE as usize);
        assert_eq!(titulos_da_serie("Gato", 0), vec!["Gato"]);
    }
}

/// Confere a entrada que o Claude mandou antes de executar (com o JSON chegando aos pedaços, a
/// API não garante o formato).
pub fn validar_pedido_imagem(entrada: Option<&Value>) -> Result<PedidoImagem, String> {
    let entrada = crate::cerebro::desembrulhar(entrada).ok_or("o pedido veio quebrado")?;
    let p: PedidoImagem =
        serde_json::from_value(entrada).map_err(|e| format!("pedido inválido: {e}"))?;
    if p.descricao.trim().is_empty() || p.descricao.len() > 4000 {
        return Err("descrição vazia ou longa demais".into());
    }
    let titulo: String = p.titulo.trim().chars().take(80).collect();
    let mut referencias = Vec::new();
    for r in p.referencias.iter().copied().filter(|&r| r > 0) {
        if !referencias.contains(&r) && referencias.len() < MAX_REFERENCIAS {
            referencias.push(r);
        }
    }
    Ok(PedidoImagem {
        titulo: if titulo.is_empty() {
            "Imagem".into()
        } else {
            titulo
        },
        referencias,
        ..p
    })
}

fn agente(segundos: u64) -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(segundos)))
        .http_status_as_error(false)
        .build()
        .into()
}

/// Explica o erro que o ComfyUI devolve ao recusar um fluxo.
pub fn explicar_recusa(corpo: &str) -> String {
    let v: Value = serde_json::from_str(corpo).unwrap_or(Value::Null);
    let falta_modelo = v["node_errors"].as_object().is_some_and(|nos| {
        nos.values().any(|n| {
            n["errors"]
                .as_array()
                .is_some_and(|es| es.iter().any(|e| e["type"] == "value_not_in_list"))
        })
    });
    if falta_modelo {
        return "O ComfyUI não achou um dos arquivos do modelo. Instale o pacote pela Loja de modelos.".into();
    }
    let msg = v["error"]["message"].as_str().unwrap_or("fluxo recusado");
    format!("O ComfyUI recusou o pedido: {msg}")
}

/// Manda o fluxo para a fila do ComfyUI. Devolve o identificador do pedido.
pub fn enfileirar(endereco: &str, fluxo: &Value, cliente: &str) -> Result<String, String> {
    let corpo = json!({ "prompt": fluxo, "client_id": cliente }).to_string();
    let resp = agente(30)
        .post(format!("{endereco}/prompt"))
        .header("content-type", "application/json")
        .send(corpo)
        .map_err(|e| format!("O ComfyUI não respondeu (está ligado?): {e}"))?;
    let status = resp.status().as_u16();
    let texto = resp
        .into_body()
        .read_to_string()
        .map_err(|e| e.to_string())?;
    if status != 200 {
        return Err(explicar_recusa(&texto));
    }
    let v: Value = serde_json::from_str(&texto).map_err(|e| e.to_string())?;
    v["prompt_id"]
        .as_str()
        .map(str::to_string)
        .ok_or_else(|| "o ComfyUI não devolveu o pedido".into())
}

/// Um arquivo gerado, como o ComfyUI descreve.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Saida {
    pub nome: String,
    pub subpasta: String,
    pub tipo: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Andamento {
    /// Ainda na fila ou gerando.
    Esperando,
    Pronto(Vec<Saida>),
    Erro(String),
}

/// Lê a resposta de `/history/<pedido>`.
pub fn ler_historico(json: &str, pedido: &str) -> Andamento {
    let v: Value = match serde_json::from_str(json) {
        Ok(v) => v,
        Err(_) => return Andamento::Esperando,
    };
    let item = &v[pedido];
    if item.is_null() {
        return Andamento::Esperando;
    }
    if item["status"]["status_str"] == "error" {
        let msg = item["status"]["messages"]
            .as_array()
            .and_then(|ms| {
                ms.iter().find_map(|m| {
                    (m[0] == "execution_error").then(|| {
                        m[1]["exception_message"]
                            .as_str()
                            .unwrap_or("erro")
                            .trim()
                            .to_string()
                    })
                })
            })
            .unwrap_or_else(|| "erro na geração".into());
        return Andamento::Erro(traduzir_erro_execucao(&msg));
    }
    if item["status"]["completed"] != true {
        return Andamento::Esperando;
    }
    let mut saidas = Vec::new();
    if let Some(nos) = item["outputs"].as_object() {
        for no in nos.values() {
            for chave in ["images", "videos", "audio", "gifs"] {
                for a in no[chave].as_array().into_iter().flatten() {
                    if a["type"] == "output" {
                        saidas.push(Saida {
                            nome: a["filename"].as_str().unwrap_or("").to_string(),
                            subpasta: a["subfolder"].as_str().unwrap_or("").to_string(),
                            tipo: "output".into(),
                        });
                    }
                }
            }
        }
    }
    Andamento::Pronto(saidas)
}

/// Erros comuns da geração em português.
pub fn traduzir_erro_execucao(msg: &str) -> String {
    let m = msg.to_ascii_lowercase();
    if m.contains("out of memory") || m.contains("allocation on device") {
        "A placa de vídeo ficou sem memória. Feche outros programas pesados ou use um modelo mais leve.".into()
    } else {
        format!("Erro na geração: {msg}")
    }
}

fn codificar(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (b as char).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}

/// Traz o conteúdo de um arquivo gerado.
pub fn baixar_saida(endereco: &str, s: &Saida) -> Result<Vec<u8>, String> {
    let url = format!(
        "{endereco}/view?filename={}&subfolder={}&type={}",
        codificar(&s.nome),
        codificar(&s.subpasta),
        codificar(&s.tipo)
    );
    let resp = agente(120).get(&url).call().map_err(|e| e.to_string())?;
    if resp.status() != 200 {
        return Err(format!(
            "não consegui pegar o arquivo gerado ({})",
            resp.status()
        ));
    }
    resp.into_body()
        .with_config()
        .limit(2 * 1024 * 1024 * 1024)
        .read_to_vec()
        .map_err(|e| e.to_string())
}

/// Gera do começo ao fim: enfileira, espera (até `limite`) e devolve os arquivos (nome, conteúdo).
/// Bloqueia: chamar fora da thread da tela.
pub fn gerar(
    endereco: &str,
    fluxo: &Value,
    cliente: &str,
    limite: Duration,
) -> Result<Vec<(String, Vec<u8>)>, String> {
    let pedido = enfileirar(endereco, fluxo, cliente)?;
    let inicio = std::time::Instant::now();
    loop {
        if inicio.elapsed() > limite {
            return Err("A geração passou do tempo limite.".into());
        }
        std::thread::sleep(Duration::from_millis(800));
        let Ok(resp) = agente(15)
            .get(format!("{endereco}/history/{pedido}"))
            .call()
        else {
            continue;
        };
        let texto = resp.into_body().read_to_string().unwrap_or_default();
        match ler_historico(&texto, &pedido) {
            Andamento::Esperando => {}
            Andamento::Erro(e) => return Err(e),
            Andamento::Pronto(saidas) if saidas.is_empty() => {
                return Err("A geração terminou sem arquivo.".into());
            }
            Andamento::Pronto(saidas) => {
                return saidas
                    .iter()
                    .map(|s| baixar_saida(endereco, s).map(|b| (s.nome.clone(), b)))
                    .collect();
            }
        }
    }
}

#[cfg(test)]
pub(crate) mod testes {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;

    fn ligacoes_validas(f: &Value) {
        let nos = f.as_object().unwrap();
        for (id, no) in nos {
            for v in no["inputs"].as_object().unwrap().values() {
                if let Some(l) = v.as_array() {
                    assert!(
                        nos.contains_key(l[0].as_str().unwrap()),
                        "nó {id} aponta para {}",
                        l[0]
                    );
                }
            }
        }
    }

    #[test]
    fn fluxo_do_klein_com_referencias() {
        let f = fluxo_flux2_klein(
            "the bear from image 1 at the beach",
            Proporcao::Retrato,
            7,
            &["oz/urso.png", "oz/praia.png"],
            "OZ",
        );
        ligacoes_validas(&f);
        assert_eq!(f["2"]["inputs"]["type"], "flux2");
        assert_eq!(f["7"]["inputs"]["steps"], 4);
        assert_eq!(
            (
                f["6"]["inputs"]["width"].as_u64(),
                f["6"]["inputs"]["height"].as_u64()
            ),
            (Some(768), Some(1344))
        );
        assert_eq!(f["20"]["inputs"]["image"], "oz/urso.png");
        assert_eq!(f["30"]["inputs"]["image"], "oz/praia.png");
        // A 2ª referência soma na corrente da 1ª, e o guia usa o fim da corrente.
        assert_eq!(f["33"]["inputs"]["conditioning"], json!(["23", 0]));
        assert_eq!(f["10"]["inputs"]["positive"], json!(["33", 0]));
        assert_eq!(f["10"]["inputs"]["negative"], json!(["34", 0]));
        assert_eq!(f["10"]["inputs"]["cfg"], 1);
    }

    #[test]
    fn fluxo_do_klein_sem_referencia_e_texto_para_imagem() {
        let f = fluxo_flux2_klein("a fox", Proporcao::Quadrado, 1, &[], "OZ");
        ligacoes_validas(&f);
        assert_eq!(f["10"]["inputs"]["positive"], json!(["4", 0]));
        assert!(f.get("20").is_none());
        let muitas = ["a", "b", "c", "d", "e"];
        let g = fluxo_flux2_klein("x", Proporcao::Quadrado, 1, &muitas, "OZ");
        assert!(
            g.get("50").is_some() && g.get("60").is_none(),
            "no máximo 4 referências"
        );
    }

    #[test]
    fn esforco_muda_tamanho_e_passos() {
        let rapido = fluxo_z_image_com("x", Proporcao::Paisagem, Esforco::Rapido, 1, "OZ");
        let capricho = fluxo_z_image_com("x", Proporcao::Paisagem, Esforco::Caprichado, 1, "OZ");
        assert_eq!(rapido["7"]["inputs"]["width"], 1024);
        assert_eq!(capricho["7"]["inputs"]["width"], 1920);
        let k = fluxo_flux2_klein_com("x", Proporcao::Retrato, Esforco::Caprichado, 1, &[], "OZ");
        assert_eq!(
            (
                k["6"]["inputs"]["height"].as_u64(),
                k["7"]["inputs"]["height"].as_u64()
            ),
            (Some(1920), Some(1920))
        );
        let v = fluxo_wan_5b_com(
            "x",
            Proporcao::Paisagem,
            Esforco::Caprichado,
            3,
            1,
            None,
            "OZ",
        );
        assert_eq!(
            (
                v["7"]["inputs"]["width"].as_u64(),
                v["8"]["inputs"]["steps"].as_u64()
            ),
            (Some(1280), Some(30))
        );
        let r = fluxo_wan_5b_com("x", Proporcao::Paisagem, Esforco::Rapido, 3, 1, None, "OZ");
        assert_eq!(r["8"]["inputs"]["steps"], 12);
        // Todos os tamanhos em múltiplos de 16 (imagem) e de 32 (vídeo).
        for p in [Proporcao::Quadrado, Proporcao::Paisagem, Proporcao::Retrato] {
            for e in [Esforco::Rapido, Esforco::Normal, Esforco::Caprichado] {
                let (w, h) = p.tamanho_com(e);
                assert!(w % 16 == 0 && h % 16 == 0, "{w}x{h}");
                let (w, h) = tamanho_video_com(p, e);
                assert!(w % 32 == 0 && h % 32 == 0, "{w}x{h}");
            }
        }
    }

    #[test]
    fn pedido_manda_e_tela_completa() {
        let tela = Opcoes {
            quantidade: 3,
            esforco: Esforco::Caprichado,
        };
        assert_eq!(resolver_opcoes(None, None, tela), tela);
        assert_eq!(
            resolver_opcoes(Some(9), Some(Esforco::Rapido), tela),
            Opcoes {
                quantidade: MAX_QUANTIDADE,
                esforco: Esforco::Rapido
            }
        );
        assert_eq!(resolver_opcoes(Some(0), None, tela).quantidade, 1);
        let p = validar_pedido_imagem(Some(&json!({
            "descricao": "x", "proporcao": "quadrado", "titulo": "t", "quantidade": 2, "esforco": "rapido"
        })))
        .unwrap();
        assert_eq!((p.quantidade, p.esforco), (Some(2), Some(Esforco::Rapido)));
    }

    #[test]
    fn pedido_de_imagem_com_referencias() {
        let p = validar_pedido_imagem(Some(&json!({
            "descricao": "x", "proporcao": "quadrado", "titulo": "t", "referencias": [2, 2, 0, 5, 6, 7, 8]
        })))
        .unwrap();
        assert_eq!(p.referencias, vec![2, 5, 6, 7]);
        let sem = validar_pedido_imagem(Some(
            &json!({"descricao": "x", "proporcao": "quadrado", "titulo": "t"}),
        ))
        .unwrap();
        assert!(sem.referencias.is_empty());
    }

    #[test]
    fn fluxo_do_z_image_segue_o_oficial() {
        let f = fluxo_z_image("a red fox", Proporcao::Paisagem, 42, "OZ");
        assert_eq!(f["2"]["inputs"]["type"], "lumina2");
        assert_eq!(f["4"]["inputs"]["shift"], 3);
        let k = &f["8"]["inputs"];
        assert_eq!(
            (
                k["steps"].as_u64(),
                k["cfg"].as_u64(),
                k["sampler_name"].as_str()
            ),
            (Some(8), Some(1), Some("res_multistep"))
        );
        assert_eq!(k["seed"], 42);
        assert_eq!(
            (
                f["7"]["inputs"]["width"].as_u64(),
                f["7"]["inputs"]["height"].as_u64()
            ),
            (Some(1344), Some(768))
        );
        assert_eq!(f["5"]["inputs"]["text"], "a red fox");
        // Toda ligação aponta para um nó que existe.
        let nos = f.as_object().unwrap();
        for no in nos.values() {
            for v in no["inputs"].as_object().unwrap().values() {
                if let Some(l) = v.as_array() {
                    assert!(nos.contains_key(l[0].as_str().unwrap()));
                }
            }
        }
    }

    #[test]
    fn valida_o_pedido_do_chat() {
        let ok = json!({"descricao": "a fox", "proporcao": "retrato", "titulo": "  Raposa  "});
        let p = validar_pedido_imagem(Some(&ok)).unwrap();
        assert_eq!(
            (p.proporcao, p.titulo.as_str()),
            (Proporcao::Retrato, "Raposa")
        );
        assert!(validar_pedido_imagem(None).is_err());
        assert!(
            validar_pedido_imagem(Some(
                &json!({"descricao": "x", "proporcao": "panorama", "titulo": "t"})
            ))
            .is_err()
        );
        assert!(
            validar_pedido_imagem(Some(
                &json!({"descricao": " ", "proporcao": "quadrado", "titulo": "t"})
            ))
            .is_err()
        );
        assert!(
            validar_pedido_imagem(Some(
                &json!({"descricao": "x", "proporcao": "quadrado", "titulo": "t", "extra": 1})
            ))
            .is_err()
        );
        let sem_titulo = validar_pedido_imagem(Some(
            &json!({"descricao": "x", "proporcao": "quadrado", "titulo": ""}),
        ))
        .unwrap();
        assert_eq!(sem_titulo.titulo, "Imagem");
    }

    #[test]
    fn fluxo_do_wan_segue_o_oficial() {
        let f = fluxo_wan_5b("a knight walks", Proporcao::Paisagem, 5, 7, None, "OZ");
        assert_eq!(f["2"]["inputs"]["type"], "wan");
        assert_eq!(f["4"]["inputs"]["shift"], 8);
        let k = &f["8"]["inputs"];
        assert_eq!(
            (
                k["steps"].as_u64(),
                k["cfg"].as_u64(),
                k["sampler_name"].as_str()
            ),
            (Some(20), Some(5), Some("uni_pc"))
        );
        assert_eq!(f["7"]["inputs"]["length"], 121);
        assert!(f["7"]["inputs"].get("start_image").is_none());
        assert_eq!(f["11"]["inputs"]["format"], "mp4");
        let com_imagem = fluxo_wan_5b("x", Proporcao::Retrato, 3, 1, Some("oz/cena.png"), "OZ");
        assert_eq!(com_imagem["12"]["inputs"]["image"], "oz/cena.png");
        assert_eq!(com_imagem["7"]["inputs"]["start_image"], json!(["12", 0]));
        assert_eq!(com_imagem["7"]["inputs"]["length"], 73);
        for p in [Proporcao::Quadrado, Proporcao::Paisagem, Proporcao::Retrato] {
            let (w, h) = tamanho_video(p);
            assert_eq!((w % 32, h % 32), (0, 0));
        }
        for s in 0..8 {
            assert_eq!((quadros(s) - 1) % 4, 0);
        }
    }

    #[test]
    fn valida_o_pedido_de_video() {
        let p = validar_pedido_video(Some(&json!({"descricao": "x", "proporcao": "paisagem", "segundos": 9, "titulo": "Cena 1", "bloco_inicial": 2}))).unwrap();
        assert_eq!((p.segundos, p.bloco_inicial), (5, Some(2)));
        let sem_bloco = validar_pedido_video(Some(
            &json!({"descricao": "x", "proporcao": "paisagem", "segundos": 3, "titulo": "t"}),
        ))
        .unwrap();
        assert_eq!(sem_bloco.bloco_inicial, None);
        assert!(
            validar_pedido_video(Some(
                &json!({"descricao": "", "proporcao": "paisagem", "segundos": 3, "titulo": "t"})
            ))
            .is_err()
        );
    }

    #[test]
    fn le_o_historico_de_video() {
        let pronto = r#"{"p1":{"status":{"status_str":"success","completed":true},"outputs":{"11":{"images":[{"filename":"OZ_00001_.mp4","subfolder":"","type":"output"}],"animated":[true]}}}}"#;
        assert!(
            matches!(ler_historico(pronto, "p1"), Andamento::Pronto(s) if s[0].nome.ends_with(".mp4"))
        );
    }

    #[test]
    fn fluxo_do_ace_step_segue_o_oficial() {
        let f = fluxo_ace_step("lofi, mellow piano", "", 60, 90, "pt", 5, "OZ");
        assert_eq!(f["2"]["inputs"]["lyrics"], "[Instrumental]");
        assert_eq!(f["2"]["inputs"]["language"], "pt");
        assert_eq!(f["2"]["inputs"]["clip"], json!(["1", 1]));
        assert_eq!(f["7"]["inputs"]["vae"], json!(["1", 2]));
        assert_eq!(f["3"]["inputs"]["shift"], 3);
        let k = &f["6"]["inputs"];
        assert_eq!(
            (k["steps"].as_u64(), k["sampler_name"].as_str()),
            (Some(8), Some("euler"))
        );
        assert_eq!(f["5"]["inputs"]["seconds"], 60.0);
        assert_eq!(f["8"]["inputs"]["format"], "mp3");
        assert_eq!(
            fluxo_ace_step("x", "y", 999, 1, "en", 1, "OZ")["5"]["inputs"]["seconds"],
            240.0
        );
    }

    #[test]
    fn valida_o_pedido_de_musica() {
        let p = validar_pedido_musica(Some(&json!({"estilo": "epic orchestral", "letra": "", "segundos": 5, "bpm": 500, "idioma": "xx", "titulo": "Tema"}))).unwrap();
        assert_eq!((p.segundos, p.bpm, p.idioma.as_str()), (10, 220, "en"));
        assert!(validar_pedido_musica(Some(&json!({"estilo": " ", "letra": "", "segundos": 30, "bpm": 90, "idioma": "pt", "titulo": "t"}))).is_err());
    }

    #[test]
    fn tamanhos_multiplos_de_16() {
        for p in [Proporcao::Quadrado, Proporcao::Paisagem, Proporcao::Retrato] {
            let (w, h) = p.tamanho();
            assert_eq!((w % 16, h % 16), (0, 0));
        }
    }

    #[test]
    fn le_o_historico() {
        assert_eq!(ler_historico("{}", "p1"), Andamento::Esperando);
        let pronto = r#"{"p1":{"status":{"status_str":"success","completed":true},"outputs":{"10":{"images":[{"filename":"OZ_00001_.png","subfolder":"","type":"output"},{"filename":"tmp.png","subfolder":"","type":"temp"}]}}}}"#;
        assert_eq!(
            ler_historico(pronto, "p1"),
            Andamento::Pronto(vec![Saida {
                nome: "OZ_00001_.png".into(),
                subpasta: "".into(),
                tipo: "output".into()
            }])
        );
        let erro = r#"{"p1":{"status":{"status_str":"error","completed":false,"messages":[["execution_error",{"exception_message":"CUDA out of memory. Tried to allocate"}]]},"outputs":{}}}"#;
        assert!(
            matches!(ler_historico(erro, "p1"), Andamento::Erro(e) if e.contains("sem memória"))
        );
    }

    #[test]
    fn explica_modelo_faltando() {
        let corpo = r#"{"error":{"type":"prompt_outputs_failed_validation","message":"Prompt outputs failed validation"},"node_errors":{"1":{"errors":[{"type":"value_not_in_list","message":"Value not in list"}]}}}"#;
        assert!(explicar_recusa(corpo).contains("Loja"));
        assert!(explicar_recusa(r#"{"error":{"message":"x"}}"#).contains("recusou"));
    }

    /// ComfyUI de mentira: responde a cada pedido na ordem de `respostas` e guarda o que recebeu.
    /// Lê o pedido HTTP inteiro (cabeçalho + corpo pelo Content-Length). Responder e fechar sem
    /// ler o corpo todo faz o Windows derrubar a conexão ("Peer disconnected"; BUG-0025).
    pub(crate) fn ler_pedido_inteiro(s: &mut std::net::TcpStream) -> Vec<u8> {
        let mut recebido = Vec::new();
        let mut buf = [0u8; 65536];
        loop {
            let n = s.read(&mut buf).unwrap_or(0);
            if n == 0 {
                break;
            }
            recebido.extend_from_slice(&buf[..n]);
            let t = String::from_utf8_lossy(&recebido);
            if let Some(fim) = t.find("\r\n\r\n") {
                let tam: usize = t[..fim]
                    .lines()
                    .find_map(|l| {
                        l.to_ascii_lowercase()
                            .strip_prefix("content-length:")
                            .and_then(|v| v.trim().parse().ok())
                    })
                    .unwrap_or(0);
                if recebido.len() >= fim + 4 + tam {
                    break;
                }
            }
        }
        recebido
    }

    fn servidor(respostas: Vec<(u16, Vec<u8>)>) -> (String, std::thread::JoinHandle<Vec<String>>) {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let end = format!("http://{}", l.local_addr().unwrap());
        let h = std::thread::spawn(move || {
            let mut pedidos = Vec::new();
            for (status, corpo) in respostas {
                let (mut s, _) = l.accept().unwrap();
                let recebido = ler_pedido_inteiro(&mut s);
                pedidos.push(
                    String::from_utf8_lossy(&recebido)
                        .lines()
                        .next()
                        .unwrap_or("")
                        .to_string(),
                );
                let cab = format!(
                    "HTTP/1.1 {status} X\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    corpo.len()
                );
                s.write_all(cab.as_bytes()).unwrap();
                s.write_all(&corpo).unwrap();
            }
            pedidos
        });
        (end, h)
    }

    #[test]
    fn gera_do_comeco_ao_fim() {
        let historico = br#"{"p9":{"status":{"status_str":"success","completed":true},"outputs":{"10":{"images":[{"filename":"OZ 1.png","subfolder":"","type":"output"}]}}}}"#.to_vec();
        let (end, h) = servidor(vec![
            (
                200,
                br#"{"prompt_id":"p9","number":1,"node_errors":{}}"#.to_vec(),
            ),
            (200, b"{}".to_vec()),
            (200, historico),
            (200, b"PNG!".to_vec()),
        ]);
        let r = gerar(
            &end,
            &fluxo_z_image("x", Proporcao::Quadrado, 1, "OZ"),
            "c",
            Duration::from_secs(20),
        )
        .unwrap();
        assert_eq!(r, vec![("OZ 1.png".to_string(), b"PNG!".to_vec())]);
        let pedidos = h.join().unwrap();
        assert!(pedidos[0].starts_with("POST /prompt"));
        assert!(pedidos[1].starts_with("GET /history/p9"));
        assert!(pedidos[3].starts_with("GET /view?filename=OZ%201.png&subfolder=&type=output"));
    }

    #[test]
    fn recusa_vira_mensagem_clara() {
        let (end, _h) = servidor(vec![(
            400,
            br#"{"error":{"message":"x"},"node_errors":{"1":{"errors":[{"type":"value_not_in_list"}]}}}"#.to_vec(),
        )]);
        let e = gerar(&end, &json!({}), "c", Duration::from_secs(5)).unwrap_err();
        assert!(e.contains("Loja"), "{e}");
    }
}
