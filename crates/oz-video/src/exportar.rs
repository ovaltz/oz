//! Exportação em segundo plano, pelo FilmCraft. A tela acompanha o progresso sem congelar.

use filmcraft_engine::Session;
use serde_json::json;

/// Tipo de arquivo de saída.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum TipoArquivo {
    /// MP4 H.264: abre em qualquer lugar.
    Mp4,
    /// MP4 H.265 (HEVC): arquivo menor, mesma qualidade (precisa da placa de vídeo NVIDIA).
    Mp4Hevc,
    /// MOV ProRes HQ: grande, para editar em outro programa sem perder qualidade.
    Mov,
    /// GIF animado (sem som).
    Gif,
}

impl TipoArquivo {
    pub const TODOS: [TipoArquivo; 4] = [TipoArquivo::Mp4, TipoArquivo::Mp4Hevc, TipoArquivo::Mov, TipoArquivo::Gif];
    pub fn nome(self) -> &'static str {
        match self {
            TipoArquivo::Mp4 => "MP4",
            TipoArquivo::Mp4Hevc => "MP4 · H.265",
            TipoArquivo::Mov => "MOV · ProRes",
            TipoArquivo::Gif => "GIF",
        }
    }
    pub fn dica(self) -> &'static str {
        match self {
            TipoArquivo::Mp4 => "Abre em qualquer lugar (H.264)",
            TipoArquivo::Mp4Hevc => "Arquivo menor, mesma qualidade",
            TipoArquivo::Mov => "Para editar em outro programa sem perder qualidade",
            TipoArquivo::Gif => "Animação sem som",
        }
    }
    pub fn extensao(self) -> &'static str {
        match self {
            TipoArquivo::Mp4 | TipoArquivo::Mp4Hevc => "mp4",
            TipoArquivo::Mov => "mov",
            TipoArquivo::Gif => "gif",
        }
    }
    fn formato(self) -> &'static str {
        match self {
            TipoArquivo::Mp4 => "h264",
            TipoArquivo::Mp4Hevc => "hevc",
            TipoArquivo::Mov => "prores",
            TipoArquivo::Gif => "gif",
        }
    }
}

/// Resolução pelo lado menor (1080p = 1080 no lado menor, em pé ou deitado).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Resolucao {
    P720,
    P1080,
    P1440,
    P2160,
    /// Largura × altura escolhidas pela pessoa.
    Personalizada { largura: u32, altura: u32 },
}

/// Como o vídeo cabe num tamanho de outra proporção.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Ajuste {
    /// Mostra tudo, com barras pretas.
    Encaixar,
    /// Preenche e corta o que sobra.
    Preencher,
    /// Preenche deformando a imagem.
    Esticar,
}

impl Ajuste {
    pub const TODOS: [Ajuste; 3] = [Ajuste::Encaixar, Ajuste::Preencher, Ajuste::Esticar];
    pub fn nome(self) -> &'static str {
        match self {
            Ajuste::Encaixar => "Encaixar (barras)",
            Ajuste::Preencher => "Preencher (corta)",
            Ajuste::Esticar => "Esticar",
        }
    }
    fn filmcraft(self) -> &'static str {
        match self {
            Ajuste::Encaixar => "scaleToFit",
            Ajuste::Preencher => "scaleToFill",
            Ajuste::Esticar => "stretchToFill",
        }
    }
}

impl Resolucao {
    pub const TODAS: [Resolucao; 4] = [Resolucao::P720, Resolucao::P1080, Resolucao::P1440, Resolucao::P2160];
    pub fn nome(self) -> &'static str {
        match self {
            Resolucao::P720 => "720p",
            Resolucao::P1080 => "1080p",
            Resolucao::P1440 => "2K",
            Resolucao::P2160 => "4K",
            Resolucao::Personalizada { .. } => "Personalizada",
        }
    }
    pub fn lado_menor(self) -> u32 {
        match self {
            Resolucao::P720 => 720,
            Resolucao::P1080 => 1080,
            Resolucao::P1440 => 1440,
            Resolucao::P2160 => 2160,
            Resolucao::Personalizada { largura, altura } => largura.min(altura),
        }
    }
    /// Escala sobre o tamanho da sequência e o tamanho final (pares, como os codecs pedem).
    pub fn aplicar(self, largura: u32, altura: u32) -> (f32, (u32, u32)) {
        if let Resolucao::Personalizada { largura: l, altura: a } = self {
            let par = |v: u32| (v.clamp(16, 7680) / 2) * 2;
            return (l as f32 / largura.max(1) as f32, (par(l), par(a)));
        }
        let escala = self.lado_menor() as f32 / largura.min(altura).max(1) as f32;
        let par = |v: u32| ((v as f32 * escala / 2.0).round() as u32) * 2;
        (escala, (par(largura), par(altura)))
    }
    /// O tamanho final tem outra proporção que a sequência (precisa escolher o ajuste).
    pub fn muda_proporcao(self, largura: u32, altura: u32) -> bool {
        let (_, (l, a)) = self.aplicar(largura, altura);
        (l as f64 / a.max(1) as f64 - largura as f64 / altura.max(1) as f64).abs() > 0.01
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Pedido {
    pub caminho: String,
    pub tipo: TipoArquivo,
    /// Sequência a exportar (um formato); `None` = a aberta.
    pub sequencia: Option<u64>,
    /// Usar a placa de vídeo (NVENC / Media Foundation). Bem mais rápido; desligado usa o
    /// encoder próprio, só no processador.
    pub placa_de_video: bool,
    /// Só um trecho, em segundos (testes e prévias). `None` = o vídeo inteiro.
    pub trecho: Option<(f64, f64)>,
    /// Fração do tamanho (1.0 = tamanho da sequência).
    pub escala: f32,
    /// Tamanho exato (resolução personalizada); quando há, vale no lugar da escala.
    pub tamanho: Option<(u32, u32)>,
    pub ajuste: Ajuste,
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
        "format": p.tipo.formato(),
        "hardwareEncoding": if p.placa_de_video { "auto" } else { "off" },
        "gpuRendering": if p.placa_de_video { "auto" } else { "off" },
        "scale": p.escala,
        "wait": false,
    });
    if let Some(seq) = p.sequencia {
        params["sequence"] = json!(seq);
    }
    if let Some((l, a)) = p.tamanho {
        params["width"] = json!(l);
        params["height"] = json!(a);
        params["scale"] = json!(1.0);
        params["settings"] = json!({ "scaling": p.ajuste.filmcraft() });
    }
    if p.tipo == TipoArquivo::Mov {
        params["proresProfile"] = json!("hq");
    }
    if p.tipo == TipoArquivo::Gif {
        params["audio"] = json!(false);
    }
    if let Some((a, b)) = p.trecho {
        params["range"] = json!("custom");
        params["startSeconds"] = json!(a);
        params["endSeconds"] = json!(b);
    }
    let r = s.execute("file.exportMedia", params).map_err(|e| e.to_string())?;
    let job = r["job"].as_u64().ok_or_else(|| format!("a exportação não começou: {r}"))?;
    // exportando, nenhum motion sai em rascunho (a exportação é sempre na qualidade total)
    oz_ponte::rascunho::exportacao_comecou(job);
    Ok(job)
}

pub fn situacao(s: &Session, job: u64) -> Situacao {
    let Some(j) = s.jobs.iter().find(|j| j.id == job) else {
        oz_ponte::rascunho::exportacao_terminou(job);
        return Situacao::Falhou("trabalho de exportação não encontrado".into());
    };
    let resultado = j.result.lock().unwrap_or_else(|e| e.into_inner()).clone();
    if resultado.is_some() {
        oz_ponte::rascunho::exportacao_terminou(job);
    }
    match resultado {
        None => Situacao::Andando(j.progress.fraction()),
        Some(Ok(rel)) => Situacao::Pronto { caminho: rel.path.clone(), segundos: rel.seconds },
        Some(Err(e)) => Situacao::Falhou(e),
    }
}

pub fn cancelar(s: &mut Session, job: u64) {
    let _ = s.execute("jobs.cancel", json!({"job": job}));
    oz_ponte::rascunho::exportacao_terminou(job);
}

/// Pasta Vídeos do usuário.
pub fn pasta_padrao() -> std::path::PathBuf {
    std::env::var("USERPROFILE").map(|u| std::path::PathBuf::from(u).join("Videos")).unwrap_or_else(|_| std::env::temp_dir())
}

/// Pasta Vídeos do usuário: "oz video 1.mp4", "oz video 2.mp4"… o primeiro número livre.
pub fn caminho_padrao() -> String {
    proximo_livre(&pasta_padrao())
}

/// Caracteres que o Windows não aceita em nome de arquivo.
const PROIBIDOS: &str = r#"\/:*?"<>|"#;

/// Caminho final: pasta + nome + extensão do tipo; se já existir, "nome 2", "nome 3"…
pub fn caminho_final(pasta: &std::path::Path, nome: &str, tipo: TipoArquivo) -> std::path::PathBuf {
    let limpo: String = nome.trim().chars().map(|c| if PROIBIDOS.contains(c) { '-' } else { c }).collect();
    let limpo = if limpo.is_empty() { "oz video".to_string() } else { limpo };
    crate::projeto::livre(&pasta.join(format!("{limpo}.{}", tipo.extensao())))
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
        let pedido = Pedido { caminho: saida.to_string_lossy().to_string(), tipo: TipoArquivo::Mp4, sequencia: None, placa_de_video: false, trecho: Some((0.0, 1.0)), escala: 0.25, tamanho: None, ajuste: Ajuste::Encaixar };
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

    fn exportar_e_esperar(s: &mut Session, p: &Pedido) -> String {
        let job = iniciar(s, p).unwrap();
        let inicio = std::time::Instant::now();
        loop {
            match situacao(s, job) {
                Situacao::Andando(_) => {
                    assert!(inicio.elapsed().as_secs() < 120, "travou");
                    std::thread::sleep(std::time::Duration::from_millis(50));
                }
                Situacao::Pronto { caminho, .. } => return caminho,
                Situacao::Falhou(e) => panic!("{e}"),
            }
        }
    }

    #[test]
    fn exportar_ignora_o_rascunho_da_previa() {
        let mut s = oz_motor::nova_sessao();
        s.execute("file.openDemoProject", json!({})).unwrap();
        let caminho = caminho_final(&std::env::temp_dir(), &format!("oz-teste-rascunho-{}", std::process::id()), TipoArquivo::Mp4);
        let job = iniciar(&mut s, &Pedido { caminho: caminho.to_string_lossy().to_string(), tipo: TipoArquivo::Mp4, sequencia: None, placa_de_video: false, trecho: Some((0.0, 0.2)), escala: 0.125, tamanho: None, ajuste: Ajuste::Encaixar }).unwrap();
        assert!(oz_ponte::rascunho::exportando(job), "a exportação fica registrada");
        assert!(!oz_ponte::rascunho::vale(true, oz_ponte::rascunho::exportando(job)), "mesmo com a prévia em rascunho, exportando sai completo");
        let inicio = std::time::Instant::now();
        let fim = loop {
            match situacao(&s, job) {
                Situacao::Andando(_) => {
                    assert!(inicio.elapsed().as_secs() < 120, "travou");
                    std::thread::sleep(std::time::Duration::from_millis(50));
                }
                outra => break outra,
            }
        };
        assert!(!oz_ponte::rascunho::exportando(job), "acabou: sai do registro ({fim:?})");
        if let Situacao::Pronto { caminho, .. } = fim {
            let _ = std::fs::remove_file(caminho);
        }
    }

    #[test]
    fn exporta_mov_prores_e_gif() {
        let mut s = oz_motor::nova_sessao();
        s.execute("file.openDemoProject", json!({})).unwrap();
        for tipo in [TipoArquivo::Mov, TipoArquivo::Gif] {
            let caminho = caminho_final(&std::env::temp_dir(), &format!("oz-teste-{}-{:?}", std::process::id(), tipo), tipo);
            let feito = exportar_e_esperar(&mut s, &Pedido { caminho: caminho.to_string_lossy().to_string(), tipo, sequencia: None, placa_de_video: false, trecho: Some((0.0, 0.3)), escala: 0.125, tamanho: None, ajuste: Ajuste::Encaixar });
            assert!(feito.to_lowercase().ends_with(tipo.extensao()), "{feito}");
            assert!(std::fs::metadata(&feito).unwrap().len() > 100, "{tipo:?}");
            let _ = std::fs::remove_file(feito);
        }
    }

    #[test]
    fn exporta_outro_formato_pela_sequencia() {
        let mut s = oz_motor::nova_sessao();
        s.execute("file.openDemoProject", json!({})).unwrap();
        let principal = s.state.active_sequence.unwrap();
        let v = crate::formatos::criar(&mut s, principal, crate::projeto::Formato::Vertical).unwrap();
        let caminho = caminho_final(&std::env::temp_dir(), &format!("oz-teste-vertical-{}", std::process::id()), TipoArquivo::Mp4);
        let feito = exportar_e_esperar(&mut s, &Pedido { caminho: caminho.to_string_lossy().to_string(), tipo: TipoArquivo::Mp4, sequencia: Some(v.0), placa_de_video: false, trecho: Some((0.0, 0.3)), escala: 0.25, tamanho: None, ajuste: Ajuste::Encaixar });
        assert!(std::fs::metadata(&feito).unwrap().len() > 100);
        assert_eq!(s.state.active_sequence, Some(principal), "não trocou a sequência aberta");
        let _ = std::fs::remove_file(feito);
    }

    #[test]
    fn importar_video_com_som_traz_imagem_e_audio_ligados() {
        // um vídeo de verdade com som: um pedaço do exemplo exportado
        let mut s = oz_motor::nova_sessao();
        s.execute("file.openDemoProject", json!({})).unwrap();
        let caminho = caminho_final(&std::env::temp_dir(), &format!("oz-teste-com-som-{}", std::process::id()), TipoArquivo::Mp4);
        let video = exportar_e_esperar(&mut s, &Pedido { caminho: caminho.to_string_lossy().to_string(), tipo: TipoArquivo::Mp4, sequencia: None, placa_de_video: false, trecho: Some((0.0, 0.3)), escala: 0.125, tamanho: None, ajuste: Ajuste::Encaixar });

        let mut p = crate::projeto::novo("Teste", crate::projeto::Formato::Horizontal, 30.0).unwrap();
        let r = crate::edicao::importar(&mut p, &video, filmcraft_time::Tick::ZERO).unwrap();
        assert_eq!(r["clips"].as_array().map(Vec::len), Some(2), "imagem + som: {r}");
        let q = p.active_sequence().unwrap();
        assert_eq!(q.video_tracks[0].items.len(), 1, "imagem na V1 do projeto vazio");
        assert_eq!(q.audio_tracks[0].items.len(), 1, "som na A1");
        // de novo no mesmo lugar: a imagem vai por cima e o som para a próxima trilha livre
        crate::edicao::importar(&mut p, &video, filmcraft_time::Tick::ZERO).unwrap();
        let q = p.active_sequence().unwrap();
        assert_eq!(q.video_tracks.iter().filter(|t| !t.items.is_empty()).count(), 2);
        assert_eq!(q.video_tracks[1].items.len(), 1);
        assert_eq!(q.audio_tracks.iter().filter(|t| !t.items.is_empty()).count(), 2);
        let _ = std::fs::remove_file(video);
    }

    #[test]
    fn resolucao_personalizada_sai_no_tamanho_pedido() {
        let mut s = oz_motor::nova_sessao();
        s.execute("file.openDemoProject", json!({})).unwrap();
        for ajuste in Ajuste::TODOS {
            let caminho = caminho_final(&std::env::temp_dir(), &format!("oz-teste-640-{}-{ajuste:?}", std::process::id()), TipoArquivo::Mp4);
            let feito = exportar_e_esperar(
                &mut s,
                &Pedido { caminho: caminho.to_string_lossy().to_string(), tipo: TipoArquivo::Mp4, sequencia: None, placa_de_video: false, trecho: Some((0.0, 0.3)), escala: 1.0, tamanho: Some((640, 640)), ajuste },
            );
            let fonte = filmcraft_engine::MediaPool::default().open_file(&feito, &filmcraft_engine::FsServices).unwrap();
            let v = fonte.info().video.clone().unwrap();
            assert_eq!((v.width, v.height), (640, 640), "{ajuste:?}");
            let _ = std::fs::remove_file(feito);
        }
    }

    #[test]
    fn personalizada_calcula_e_avisa_proporcao_diferente() {
        let r = Resolucao::Personalizada { largura: 1081, altura: 1350 };
        assert_eq!(r.aplicar(1920, 1080).1, (1080, 1350), "números pares");
        assert!(r.muda_proporcao(1920, 1080));
        assert!(!Resolucao::P720.muda_proporcao(1920, 1080));
        assert!(!Resolucao::Personalizada { largura: 1280, altura: 720 }.muda_proporcao(1920, 1080));
    }

    #[test]
    fn resolucao_pelo_lado_menor_e_nome_limpo() {
        assert_eq!(Resolucao::P720.aplicar(1920, 1080).1, (1280, 720));
        assert_eq!(Resolucao::P720.aplicar(1080, 1920).1, (720, 1280), "em pé também");
        assert_eq!(Resolucao::P2160.aplicar(1920, 1080).1, (3840, 2160));
        let c = caminho_final(std::path::Path::new("C:/x"), "meu: vídeo?", TipoArquivo::Mov);
        assert!(c.to_string_lossy().ends_with("meu- vídeo-.mov"), "{}", c.display());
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
