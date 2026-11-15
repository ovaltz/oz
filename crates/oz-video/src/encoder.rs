//! OZ Encoder: converter mídia em segundo plano (fila, um arquivo de cada vez) pelo ffmpeg, que
//! roda como programa à parte. Vídeo → MP4/MOV/WEBM/GIF, áudio (de vídeo ou de áudio) → MP3/WAV/
//! M4A, imagem → JPG/PNG/WEBP (inclusive HEIC do iPhone).

use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tipo {
    Video,
    Audio,
    Imagem,
}

impl Tipo {
    pub fn nome(self) -> &'static str {
        match self {
            Tipo::Video => "Vídeo",
            Tipo::Audio => "Áudio",
            Tipo::Imagem => "Imagem",
        }
    }
}

/// O tipo pelo nome do arquivo.
pub fn tipo_de(p: &Path) -> Option<Tipo> {
    let e = p.extension()?.to_string_lossy().to_lowercase();
    Some(match e.as_str() {
        "mp4" | "mov" | "mkv" | "webm" | "avi" | "m4v" | "flv" | "ts" | "mts" | "m2ts" | "wmv" | "3gp" | "mpg" | "mpeg" => Tipo::Video,
        "mp3" | "wav" | "m4a" | "aac" | "flac" | "ogg" | "opus" | "wma" | "aiff" | "aif" => Tipo::Audio,
        "jpg" | "jpeg" | "png" | "webp" | "heic" | "heif" | "bmp" | "tif" | "tiff" | "avif" | "gif" => Tipo::Imagem,
        _ => return None,
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Qualidade {
    Alta,
    Media,
    Leve,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tamanho {
    Original,
    P1080,
    P720,
}

impl Tamanho {
    fn lado(self) -> Option<u32> {
        match self {
            Tamanho::Original => None,
            Tamanho::P1080 => Some(1080),
            Tamanho::P720 => Some(720),
        }
    }
}

/// Um formato de saída.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Destino {
    pub id: &'static str,
    pub nome: &'static str,
    pub dica: &'static str,
    pub ext: &'static str,
    /// O que vira este formato.
    pub aceita: &'static [Tipo],
    /// Sai só o som.
    pub so_audio: bool,
}

pub const DESTINOS: [Destino; 10] = [
    Destino { id: "mp4", nome: "MP4", dica: "Vídeo que abre em qualquer lugar (H.264)", ext: "mp4", aceita: &[Tipo::Video], so_audio: false },
    Destino { id: "mov", nome: "MOV", dica: "Vídeo H.264 em MOV (bom para o iPhone e o Mac)", ext: "mov", aceita: &[Tipo::Video], so_audio: false },
    Destino { id: "webm", nome: "WEBM", dica: "Vídeo para a web (VP9)", ext: "webm", aceita: &[Tipo::Video], so_audio: false },
    Destino { id: "gif", nome: "GIF", dica: "Animação sem som", ext: "gif", aceita: &[Tipo::Video], so_audio: false },
    Destino { id: "mp3", nome: "MP3", dica: "Só o som, arquivo leve", ext: "mp3", aceita: &[Tipo::Video, Tipo::Audio], so_audio: true },
    Destino { id: "wav", nome: "WAV", dica: "Só o som, sem perda (para editar)", ext: "wav", aceita: &[Tipo::Video, Tipo::Audio], so_audio: true },
    Destino { id: "m4a", nome: "M4A", dica: "Só o som (AAC), leve e com boa qualidade", ext: "m4a", aceita: &[Tipo::Video, Tipo::Audio], so_audio: true },
    Destino { id: "jpg", nome: "JPG", dica: "Imagem leve (fotos)", ext: "jpg", aceita: &[Tipo::Imagem], so_audio: false },
    Destino { id: "png", nome: "PNG", dica: "Imagem sem perda, com transparência", ext: "png", aceita: &[Tipo::Imagem], so_audio: false },
    Destino { id: "webp", nome: "WEBP", dica: "Imagem para a web, bem leve", ext: "webp", aceita: &[Tipo::Imagem], so_audio: false },
];

pub fn destino(id: &str) -> Option<Destino> {
    DESTINOS.iter().copied().find(|d| d.id == id)
}

/// Os argumentos do ffmpeg para converter `entrada` em `saida`.
pub fn argumentos(entrada: &Path, saida: &Path, d: Destino, q: Qualidade, t: Tamanho) -> Vec<String> {
    let mut a: Vec<String> = vec!["-hide_banner".into(), "-y".into(), "-i".into(), entrada.to_string_lossy().into()];
    let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
    // reduz pelo lado menor, sem aumentar (vale para vídeo em pé e deitado)
    let escala = t.lado().map(|l| format!("scale='if(gt(iw,ih),-2,min({l},iw))':'if(gt(iw,ih),min({l},ih),-2)'"));
    match d.id {
        "mp4" | "mov" => {
            let crf = match q {
                Qualidade::Alta => "18",
                Qualidade::Media => "23",
                Qualidade::Leve => "28",
            };
            if let Some(e) = &escala {
                a.extend(s(&["-vf", e]));
            }
            a.extend(s(&["-c:v", "libx264", "-preset", "medium", "-crf", crf, "-pix_fmt", "yuv420p", "-c:a", "aac", "-b:a", if q == Qualidade::Leve { "128k" } else { "192k" }]));
            if d.id == "mp4" {
                a.extend(s(&["-movflags", "+faststart"]));
            }
        }
        "webm" => {
            let crf = match q {
                Qualidade::Alta => "24",
                Qualidade::Media => "32",
                Qualidade::Leve => "40",
            };
            if let Some(e) = &escala {
                a.extend(s(&["-vf", e]));
            }
            a.extend(s(&["-c:v", "libvpx-vp9", "-crf", crf, "-b:v", "0", "-row-mt", "1", "-c:a", "libopus", "-b:a", "128k"]));
        }
        "gif" => {
            let (fps, larg) = match q {
                Qualidade::Alta => (20, 720),
                Qualidade::Media => (15, 480),
                Qualidade::Leve => (12, 360),
            };
            let larg = t.lado().map_or(larg, |l| l.min(larg));
            a.extend(s(&["-vf", &format!("fps={fps},scale={larg}:-2:flags=lanczos,split[a][b];[a]palettegen[p];[b][p]paletteuse"), "-an"]));
        }
        "mp3" => {
            let qa = match q {
                Qualidade::Alta => "0",
                Qualidade::Media => "2",
                Qualidade::Leve => "5",
            };
            a.extend(s(&["-vn", "-c:a", "libmp3lame", "-q:a", qa]));
        }
        "wav" => a.extend(s(&["-vn", "-c:a", "pcm_s16le"])),
        "m4a" => {
            let br = match q {
                Qualidade::Alta => "256k",
                Qualidade::Media => "192k",
                Qualidade::Leve => "128k",
            };
            a.extend(s(&["-vn", "-c:a", "aac", "-b:a", br]));
        }
        "jpg" | "png" | "webp" => {
            if let Some(e) = &escala {
                a.extend(s(&["-vf", e]));
            }
            a.extend(s(&["-frames:v", "1", "-update", "1"]));
            match d.id {
                "jpg" => a.extend(s(&["-q:v", match q {
                    Qualidade::Alta => "2",
                    Qualidade::Media => "4",
                    Qualidade::Leve => "8",
                }])),
                "webp" => a.extend(s(&["-c:v", "libwebp", "-quality", match q {
                    Qualidade::Alta => "92",
                    Qualidade::Media => "80",
                    Qualidade::Leve => "60",
                }])),
                _ => {}
            }
        }
        _ => {}
    }
    a.extend(s(&["-progress", "pipe:1", "-nostats"]));
    a.push(saida.to_string_lossy().into());
    a
}

/// Nome de saída que não sobrescreve nada: `foto.png`, `foto (2).png`…; mesmo formato na mesma
/// pasta vira `foto (convertido).ext`.
pub fn saida_livre(entrada: &Path, pasta: Option<&Path>, ext: &str) -> PathBuf {
    let dir = pasta.map(Path::to_path_buf).or_else(|| entrada.parent().map(Path::to_path_buf)).unwrap_or_default();
    let base = entrada.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "arquivo".into());
    let mesmo = entrada.extension().is_some_and(|e| e.to_string_lossy().eq_ignore_ascii_case(ext)) && pasta.is_none_or(|p| Some(p) == entrada.parent());
    let primeiro = if mesmo { format!("{base} (convertido)") } else { base.clone() };
    let mut p = dir.join(format!("{primeiro}.{ext}"));
    let mut n = 2;
    while p.exists() {
        p = dir.join(format!("{primeiro} ({n}).{ext}"));
        n += 1;
    }
    p
}

/// Onde está o ffmpeg: ao lado do app, na pasta do OZ Vídeo em %APPDATA% ou no PATH.
pub fn achar_ffmpeg() -> Option<PathBuf> {
    let mut lugares: Vec<PathBuf> = Vec::new();
    if let Ok(exe) = std::env::current_exe()
        && let Some(d) = exe.parent()
    {
        lugares.push(d.join("ffmpeg.exe"));
    }
    if let Some(d) = pasta_ffmpeg() {
        lugares.push(d.join("ffmpeg.exe"));
    }
    if let Some(p) = lugares.into_iter().find(|p| p.is_file()) {
        return Some(p);
    }
    std::env::var_os("PATH").and_then(|path| std::env::split_paths(&path).map(|d| d.join("ffmpeg.exe")).find(|p| p.is_file()))
}

/// Pasta onde o app guarda o ffmpeg baixado.
pub fn pasta_ffmpeg() -> Option<PathBuf> {
    std::env::var("APPDATA").ok().map(|a| PathBuf::from(a).join("oz-video").join("ffmpeg"))
}

/// Endereço do ffmpeg para baixar (build "essentials" do Windows).
pub const URL_FFMPEG: &str = "https://www.gyan.dev/ffmpeg/builds/ffmpeg-release-essentials.zip";

/// Baixa o ffmpeg (zip) e deixa o ffmpeg.exe em [`pasta_ffmpeg`]. Demorado: rodar em thread.
pub fn baixar_ffmpeg() -> Result<PathBuf, String> {
    let pasta = pasta_ffmpeg().ok_or("Sem pasta do usuário")?;
    std::fs::create_dir_all(&pasta).map_err(|e| e.to_string())?;
    let zip = pasta.join("ffmpeg.zip");
    let resp = ureq::get(URL_FFMPEG).call().map_err(|e| format!("Não consegui baixar: {e}"))?;
    let mut leitor = resp.into_body().into_reader();
    let mut f = std::fs::File::create(&zip).map_err(|e| e.to_string())?;
    std::io::copy(&mut leitor, &mut f).map_err(|e| e.to_string())?;
    drop(f);
    // descompacta pelo PowerShell (já vem no Windows) e acha o ffmpeg.exe lá dentro
    let destino = pasta.join("zip");
    let ok = esconder(Command::new("powershell"))
        .args(["-NoProfile", "-Command", &format!("Expand-Archive -LiteralPath '{}' -DestinationPath '{}' -Force", aspas(&zip), aspas(&destino))])
        .status()
        .map_err(|e| e.to_string())?
        .success();
    if !ok {
        return Err("Não consegui abrir o arquivo baixado".into());
    }
    let exe = achar_em(&destino, "ffmpeg.exe").ok_or("O pacote baixado não tem o ffmpeg.exe")?;
    let final_ = pasta.join("ffmpeg.exe");
    std::fs::copy(&exe, &final_).map_err(|e| e.to_string())?;
    let _ = std::fs::remove_file(&zip);
    let _ = std::fs::remove_dir_all(&destino);
    Ok(final_)
}

/// Caminho dentro de aspas simples do PowerShell (apóstrofo vira dois).
fn aspas(p: &Path) -> String {
    p.display().to_string().replace('\'', "''")
}

fn achar_em(dir: &Path, nome: &str) -> Option<PathBuf> {
    for e in std::fs::read_dir(dir).ok()?.flatten() {
        let p = e.path();
        if p.is_dir() {
            if let Some(x) = achar_em(&p, nome) {
                return Some(x);
            }
        } else if p.file_name().is_some_and(|n| n.eq_ignore_ascii_case(nome)) {
            return Some(p);
        }
    }
    None
}

/// Sem janela preta de console no Windows.
fn esconder(mut c: Command) -> Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000);
    }
    c
}

#[derive(Clone, Debug, PartialEq)]
pub enum Estado {
    Esperando,
    Convertendo(f32),
    Pronto(PathBuf),
    Erro(String),
    Cancelado,
}

#[derive(Clone, Debug)]
pub struct Trabalho {
    pub id: u64,
    pub entrada: PathBuf,
    pub tipo: Tipo,
    pub destino: Destino,
    pub qualidade: Qualidade,
    pub tamanho: Tamanho,
    pub pasta: Option<PathBuf>,
    pub estado: Estado,
}

/// A fila: trabalhos e o que está rodando agora (para cancelar).
#[derive(Default)]
pub struct Fila {
    pub trabalhos: Arc<Mutex<Vec<Trabalho>>>,
    rodando: Arc<Mutex<Option<(u64, Child)>>>,
    ativo: Arc<Mutex<bool>>,
    proximo_id: u64,
}

impl Fila {
    pub fn adicionar(&mut self, entrada: PathBuf, destino: Destino, qualidade: Qualidade, tamanho: Tamanho, pasta: Option<PathBuf>) -> bool {
        let Some(tipo) = tipo_de(&entrada) else { return false };
        if !destino.aceita.contains(&tipo) {
            return false;
        }
        self.proximo_id += 1;
        let t = Trabalho { id: self.proximo_id, entrada, tipo, destino, qualidade, tamanho, pasta, estado: Estado::Esperando };
        if let Ok(mut v) = self.trabalhos.lock() {
            v.push(t);
        }
        true
    }

    pub fn copia(&self) -> Vec<Trabalho> {
        self.trabalhos.lock().map(|v| v.clone()).unwrap_or_default()
    }

    pub fn ocupada(&self) -> bool {
        self.ativo.lock().is_ok_and(|a| *a)
    }

    /// Cancela um trabalho (o que está rodando é interrompido).
    pub fn cancelar(&self, id: u64) {
        if let Ok(mut r) = self.rodando.lock()
            && let Some((rid, filho)) = r.as_mut()
            && *rid == id
        {
            let _ = filho.kill();
        }
        if let Ok(mut v) = self.trabalhos.lock()
            && let Some(t) = v.iter_mut().find(|t| t.id == id)
            && matches!(t.estado, Estado::Esperando | Estado::Convertendo(_))
        {
            t.estado = Estado::Cancelado;
        }
    }

    pub fn tirar_terminados(&self) {
        if let Ok(mut v) = self.trabalhos.lock() {
            v.retain(|t| matches!(t.estado, Estado::Esperando | Estado::Convertendo(_)));
        }
    }

    pub fn tirar(&self, id: u64) {
        self.cancelar(id);
        if let Ok(mut v) = self.trabalhos.lock() {
            v.retain(|t| t.id != id);
        }
    }

    /// Começa a andar a fila numa thread (se já não estiver andando). `avisar` pede um redesenho.
    pub fn comecar(&self, ffmpeg: PathBuf, avisar: impl Fn() + Send + 'static) {
        {
            let Ok(mut a) = self.ativo.lock() else { return };
            if *a {
                return;
            }
            *a = true;
        }
        let (trabalhos, rodando, ativo) = (self.trabalhos.clone(), self.rodando.clone(), self.ativo.clone());
        std::thread::spawn(move || {
            loop {
                let proximo = trabalhos.lock().ok().and_then(|v| v.iter().find(|t| t.estado == Estado::Esperando).cloned());
                let Some(t) = proximo else { break };
                let saida = saida_livre(&t.entrada, t.pasta.as_deref(), t.destino.ext);
                let marcar = |e: Estado| {
                    if let Ok(mut v) = trabalhos.lock()
                        && let Some(x) = v.iter_mut().find(|x| x.id == t.id)
                        && x.estado != Estado::Cancelado
                    {
                        x.estado = e;
                    }
                };
                marcar(Estado::Convertendo(0.0));
                avisar();
                let foi_cancelado = || trabalhos.lock().ok().and_then(|v| v.iter().find(|x| x.id == t.id).map(|x| x.estado == Estado::Cancelado)).unwrap_or(false);
                let r = rodar(&ffmpeg, &t, &saida, &rodando, &foi_cancelado, &|p| {
                    marcar(Estado::Convertendo(p));
                    avisar();
                });
                let cancelado = trabalhos.lock().ok().and_then(|v| v.iter().find(|x| x.id == t.id).map(|x| x.estado == Estado::Cancelado)).unwrap_or(false);
                if cancelado {
                    let _ = std::fs::remove_file(&saida);
                } else {
                    match r {
                        Ok(()) => marcar(Estado::Pronto(saida)),
                        Err(e) => {
                            let _ = std::fs::remove_file(&saida);
                            marcar(Estado::Erro(e));
                        }
                    }
                }
                avisar();
            }
            if let Ok(mut a) = ativo.lock() {
                *a = false;
            }
            avisar();
        });
    }
}

/// Converte um arquivo, avisando o progresso (0 a 1).
fn rodar(ffmpeg: &Path, t: &Trabalho, saida: &Path, rodando: &Arc<Mutex<Option<(u64, Child)>>>, cancelado: &dyn Fn() -> bool, progresso: &dyn Fn(f32)) -> Result<(), String> {
    let args = argumentos(&t.entrada, saida, t.destino, t.qualidade, t.tamanho);
    let mut filho = esconder(Command::new(ffmpeg)).args(&args).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|e| format!("Não consegui abrir o ffmpeg: {e}"))?;
    let out = filho.stdout.take();
    let err = filho.stderr.take();
    if let Ok(mut r) = rodando.lock() {
        *r = Some((t.id, filho));
        // cancelado no instante entre marcar e abrir o ffmpeg: para já
        if cancelado()
            && let Some((_, c)) = r.as_mut()
        {
            let _ = c.kill();
        }
    }
    // a duração vem no começo do stderr; o resto do stderr guarda a última linha (o erro)
    let duracao = Arc::new(Mutex::new(0.0f64));
    let ultima = Arc::new(Mutex::new(String::new()));
    let leitor_err = err.map(|e| {
        let (d, u) = (duracao.clone(), ultima.clone());
        std::thread::spawn(move || {
            for l in BufReader::new(e).lines().map_while(Result::ok) {
                if let Some(i) = l.find("Duration: ")
                    && let Some(seg) = segundos(&l[i + 10..])
                    && let Ok(mut x) = d.lock()
                    && *x == 0.0
                {
                    *x = seg;
                }
                if !l.trim().is_empty()
                    && let Ok(mut x) = u.lock()
                {
                    *x = l.trim().to_string();
                }
            }
        })
    });
    if let Some(o) = out {
        for l in BufReader::new(o).lines().map_while(Result::ok) {
            if let Some(v) = l.strip_prefix("out_time_us=").or_else(|| l.strip_prefix("out_time_ms="))
                && let Ok(us) = v.trim().parse::<f64>()
            {
                let total = duracao.lock().map(|d| *d).unwrap_or(0.0);
                if total > 0.0 {
                    progresso(((us / 1e6) / total).clamp(0.0, 1.0) as f32);
                }
            }
        }
    }
    if let Some(h) = leitor_err {
        let _ = h.join();
    }
    let status = rodando.lock().ok().and_then(|mut r| r.take()).map(|(_, mut c)| c.wait());
    match status {
        Some(Ok(s)) if s.success() => Ok(()),
        _ => Err(ultima.lock().map(|u| traduzir_erro(&u)).unwrap_or_else(|_| "Falhou".into())),
    }
}

/// "00:01:02.50, start…" → 62,5 s.
fn segundos(s: &str) -> Option<f64> {
    let t = s.split(',').next()?.trim();
    let mut p = t.split(':');
    let h: f64 = p.next()?.parse().ok()?;
    let m: f64 = p.next()?.parse().ok()?;
    let sec: f64 = p.next()?.parse().ok()?;
    Some(h * 3600.0 + m * 60.0 + sec)
}

/// O erro do ffmpeg em português simples.
fn traduzir_erro(e: &str) -> String {
    let l = e.to_lowercase();
    if l.contains("does not contain any stream") || l.contains("output file does not contain") {
        "O arquivo não tem o que converter (sem som ou sem imagem)".into()
    } else if l.contains("invalid data") || l.contains("could not find codec") {
        "Formato que o conversor não reconhece".into()
    } else if l.contains("permission denied") {
        "Sem permissão para gravar na pasta".into()
    } else if l.is_empty() {
        "A conversão falhou".into()
    } else {
        format!("A conversão falhou: {}", e.chars().take(160).collect::<String>())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tipos_destinos_e_nomes() {
        assert_eq!(tipo_de(Path::new("a.MP4")), Some(Tipo::Video));
        assert_eq!(tipo_de(Path::new("foto.HEIC")), Some(Tipo::Imagem));
        assert_eq!(tipo_de(Path::new("x.txt")), None);
        assert!(destino("mp3").unwrap().aceita.contains(&Tipo::Video), "vídeo vira MP3");
        assert!(!destino("jpg").unwrap().aceita.contains(&Tipo::Video));
        let args = argumentos(Path::new("v.mov"), Path::new("v.mp4"), destino("mp4").unwrap(), Qualidade::Media, Tamanho::P720);
        assert!(args.iter().any(|a| a == "libx264") && args.iter().any(|a| a.contains("720")));
        assert_eq!(segundos("00:01:02.50, start: 0"), Some(62.5));
        let dir = std::env::temp_dir().join(format!("oz-enc-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let ent = dir.join("foto.png");
        std::fs::write(&ent, b"x").unwrap();
        assert_eq!(saida_livre(&ent, None, "jpg"), dir.join("foto.jpg"));
        assert_eq!(saida_livre(&ent, None, "png"), dir.join("foto (convertido).png"), "não sobrescreve o original");
    }

    /// Converte de verdade quando há ffmpeg no PC (pula se não houver).
    #[test]
    fn converte_imagem_e_audio_com_ffmpeg() {
        let Some(ff) = achar_ffmpeg() else { return };
        let dir = std::env::temp_dir().join(format!("oz-enc-real-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let png = dir.join("cor.png");
        let ok = Command::new(&ff).args(["-hide_banner", "-y", "-f", "lavfi", "-i", "color=c=red:s=64x48:d=1", "-frames:v", "1"]).arg(&png).status().unwrap().success();
        assert!(ok);
        let wav = dir.join("tom.wav");
        assert!(Command::new(&ff).args(["-hide_banner", "-y", "-f", "lavfi", "-i", "sine=f=440:d=1"]).arg(&wav).status().unwrap().success());
        let mut f = Fila::default();
        assert!(f.adicionar(png.clone(), destino("jpg").unwrap(), Qualidade::Media, Tamanho::Original, None));
        assert!(f.adicionar(wav.clone(), destino("mp3").unwrap(), Qualidade::Leve, Tamanho::Original, None));
        assert!(!f.adicionar(wav, destino("png").unwrap(), Qualidade::Leve, Tamanho::Original, None), "áudio não vira imagem");
        f.comecar(ff, || {});
        for _ in 0..200 {
            if !f.ocupada() && f.copia().iter().all(|t| !matches!(t.estado, Estado::Esperando | Estado::Convertendo(_))) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        for t in f.copia() {
            match &t.estado {
                Estado::Pronto(p) => assert!(p.is_file() && std::fs::metadata(p).unwrap().len() > 0, "{p:?}"),
                e => panic!("{e:?}"),
            }
        }
    }
}
