//! Configurações do OZ Vídeo escolhidas pela pessoa: onde fica o cache, quanta memória o app
//! pode usar para guardar quadros prontos e se a imagem é montada pela placa de vídeo ou pelo
//! processador. Ficam em `%APPDATA%/oz-video/configuracoes.json`.

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

/// Quem monta a imagem (prévia e exportação).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Render {
    /// Placa de vídeo: play mais fluido e exportação bem mais rápida (volta sozinha para o
    /// processador se a placa der erro).
    Gpu,
    /// Só processador: para placas com problema de driver.
    Cpu,
}

impl Render {
    pub const TODOS: [Render; 2] = [Render::Gpu, Render::Cpu];
    pub fn nome(self) -> &'static str {
        match self {
            Render::Gpu => "Placa de vídeo (GPU)",
            Render::Cpu => "Processador (CPU)",
        }
    }
    fn chave(self) -> &'static str {
        match self {
            Render::Gpu => "gpu",
            Render::Cpu => "cpu",
        }
    }
}

/// Resolução da prévia no visor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Qualidade {
    /// Metade tocando (fluido), cheia parado (nítido para conferir).
    Automatica,
    Cheia,
    Metade,
    /// Um terço (o "Terço" do After).
    Terco,
    Quarto,
}

impl Qualidade {
    pub const TODAS: [Qualidade; 5] = [Qualidade::Automatica, Qualidade::Cheia, Qualidade::Metade, Qualidade::Terco, Qualidade::Quarto];
    pub fn nome(self) -> &'static str {
        match self {
            Qualidade::Automatica => "Automática",
            Qualidade::Cheia => "Cheia",
            Qualidade::Metade => "Metade",
            Qualidade::Terco => "1/3",
            Qualidade::Quarto => "1/4",
        }
    }
    pub fn dica(self) -> &'static str {
        match self {
            Qualidade::Automatica => "Metade da resolução tocando e cheia parado",
            Qualidade::Cheia => "Sempre na resolução do vídeo (pede mais da máquina no play)",
            Qualidade::Metade => "Metade da resolução, tocando e parado",
            Qualidade::Terco => "Um terço da resolução: meio-termo entre Metade e 1/4",
            Qualidade::Quarto => "Um quarto da resolução: para projetos pesados ou máquinas fracas",
        }
    }
    /// Fração da resolução da sequência.
    pub fn escala(self, tocando: bool) -> f32 {
        match self {
            Qualidade::Automatica => {
                if tocando {
                    0.5
                } else {
                    1.0
                }
            }
            Qualidade::Cheia => 1.0,
            Qualidade::Metade => 0.5,
            Qualidade::Terco => 1.0 / 3.0,
            Qualidade::Quarto => 0.25,
        }
    }
    /// Ctrl+J: Cheia → Metade → 1/4 → Cheia (das outras, vai para Cheia).
    pub fn proxima_atalho(self) -> Self {
        match self {
            Qualidade::Cheia => Qualidade::Metade,
            Qualidade::Metade => Qualidade::Quarto,
            _ => Qualidade::Cheia,
        }
    }
    /// Aviso discreto no visor quando a prévia não está na resolução cheia ("Prévia em 1/2").
    pub fn aviso(self, tocando: bool) -> Option<String> {
        let e = self.escala(tocando);
        if e >= 0.999 {
            return None;
        }
        let d = (1.0 / e).round() as u32;
        Some(format!("Prévia em 1/{d}"))
    }
    fn chave(self) -> &'static str {
        match self {
            Qualidade::Automatica => "auto",
            Qualidade::Cheia => "cheia",
            Qualidade::Metade => "metade",
            Qualidade::Terco => "terco",
            Qualidade::Quarto => "quarto",
        }
    }
    fn da_chave(c: &str) -> Self {
        Qualidade::TODAS.into_iter().find(|q| q.chave() == c).unwrap_or(Qualidade::Automatica)
    }
}

/// Memória para quadros prontos: mínimo que mantém o play fluido em 1080p.
pub const RAM_MIN_MB: u32 = 512;
/// Padrão (o mesmo do FilmCraft).
pub const RAM_PADRAO_MB: u32 = 768;

#[derive(Clone, Debug, PartialEq)]
pub struct Configuracoes {
    /// `None` = pasta padrão ([`pasta_cache_padrao`]).
    pub pasta_cache: Option<PathBuf>,
    pub ram_mb: u32,
    pub render: Render,
    pub qualidade: Qualidade,
    /// Rascunho (o "Draft"/"Fast Previews" do After): a prévia sai sem desfoque de movimento
    /// e sem os efeitos pesados. Nunca vale na exportação.
    pub rascunho: bool,
}

impl Default for Configuracoes {
    fn default() -> Self {
        Self { pasta_cache: None, ram_mb: RAM_PADRAO_MB, render: Render::Gpu, qualidade: Qualidade::Automatica, rascunho: false }
    }
}

impl Configuracoes {
    /// Lê do disco; arquivo ausente ou estragado = padrão (nunca impede o app de abrir).
    pub fn carregar() -> Self {
        arquivo().and_then(|a| std::fs::read_to_string(a).ok()).and_then(|t| serde_json::from_str::<Value>(&t).ok()).map(|v| Self::de_json(&v)).unwrap_or_default()
    }

    /// Grava de forma atômica (arquivo temporário + renomear).
    pub fn salvar(&self) -> std::io::Result<()> {
        let Some(a) = arquivo() else { return Ok(()) };
        if let Some(p) = a.parent() {
            std::fs::create_dir_all(p)?;
        }
        let tmp = a.with_extension("json.tmp");
        std::fs::write(&tmp, serde_json::to_string_pretty(&self.para_json()).unwrap_or_default())?;
        std::fs::rename(tmp, a)
    }

    pub fn de_json(v: &Value) -> Self {
        let p = Self::default();
        Self {
            pasta_cache: v.get("pastaCache").and_then(Value::as_str).filter(|s| !s.trim().is_empty()).map(PathBuf::from),
            ram_mb: v.get("ramMb").and_then(Value::as_u64).map(|m| limitar_ram(m as u32)).unwrap_or(p.ram_mb),
            render: match v.get("render").and_then(Value::as_str) {
                Some("cpu") => Render::Cpu,
                _ => Render::Gpu,
            },
            qualidade: Qualidade::da_chave(v.get("qualidadePrevia").and_then(Value::as_str).unwrap_or_default()),
            rascunho: v.get("previaRascunho").and_then(Value::as_bool).unwrap_or(false),
        }
    }

    pub fn para_json(&self) -> Value {
        json!({
            "pastaCache": self.pasta_cache.as_ref().map(|p| p.to_string_lossy().to_string()).unwrap_or_default(),
            "ramMb": self.ram_mb,
            "render": self.render.chave(),
            "qualidadePrevia": self.qualidade.chave(),
            "previaRascunho": self.rascunho,
        })
    }

    /// A pasta de cache em uso (a escolhida ou a padrão).
    pub fn pasta_cache(&self) -> PathBuf {
        self.pasta_cache.clone().unwrap_or_else(pasta_cache_padrao)
    }

    /// Bytes do cache de quadros prontos.
    pub fn bytes_cache_quadros(&self) -> usize {
        self.ram_mb as usize * (1 << 20)
    }

    pub fn usa_gpu(&self) -> bool {
        self.render == Render::Gpu
    }
}

fn arquivo() -> Option<PathBuf> {
    if cfg!(test) {
        return None;
    }
    std::env::var("APPDATA").ok().map(|a| PathBuf::from(a).join("oz-video").join("configuracoes.json"))
}

/// `%LOCALAPPDATA%/oz-video/cache` (o cache não vai junto no perfil itinerante do Windows).
pub fn pasta_cache_padrao() -> PathBuf {
    std::env::var("LOCALAPPDATA").map(|a| PathBuf::from(a).join("oz-video").join("cache")).unwrap_or_else(|_| std::env::temp_dir().join("oz-video"))
}

/// Memória física do computador em MB (`None` se o Windows não responder).
pub fn ram_total_mb() -> Option<u32> {
    #[cfg(windows)]
    {
        use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
        let mut m: MEMORYSTATUSEX = unsafe { std::mem::zeroed() };
        m.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
        // SAFETY: estrutura zerada com o tamanho certo, como a função pede
        if unsafe { GlobalMemoryStatusEx(&mut m) } != 0 {
            return Some((m.ullTotalPhys >> 20) as u32);
        }
        None
    }
    #[cfg(not(windows))]
    None
}

/// Máximo que o app pode reservar: metade da memória do computador (o resto fica para o Windows
/// e para o próprio app abrir os vídeos), nunca menos que o mínimo.
pub fn ram_max_mb() -> u32 {
    ram_total_mb().map(|t| (t / 2).max(RAM_MIN_MB)).unwrap_or(4096)
}

pub fn limitar_ram(mb: u32) -> u32 {
    mb.clamp(RAM_MIN_MB, ram_max_mb())
}

/// Tamanho de tudo que está dentro de `pasta` (bytes).
pub fn tamanho_pasta(pasta: &Path) -> u64 {
    let mut total = 0;
    let mut pilha = vec![pasta.to_path_buf()];
    while let Some(d) = pilha.pop() {
        let Ok(rd) = std::fs::read_dir(&d) else { continue };
        for e in rd.flatten() {
            match e.metadata() {
                Ok(m) if m.is_dir() => pilha.push(e.path()),
                Ok(m) => total += m.len(),
                Err(_) => {}
            }
        }
    }
    total
}

/// Apaga o que está no cache, menos `manter` (motions provisórios do projeto aberto ainda não
/// salvo, por exemplo). Devolve quantos bytes saíram.
pub fn limpar_cache(pasta: &Path, manter: &[PathBuf]) -> u64 {
    let Ok(rd) = std::fs::read_dir(pasta) else { return 0 };
    let mut liberado = 0;
    for e in rd.flatten() {
        let p = e.path();
        if manter.iter().any(|m| m.starts_with(&p)) {
            continue;
        }
        let antes = if p.is_dir() { tamanho_pasta(&p) } else { e.metadata().map(|m| m.len()).unwrap_or(0) };
        let ok = if p.is_dir() { std::fs::remove_dir_all(&p).is_ok() } else { std::fs::remove_file(&p).is_ok() };
        if ok {
            liberado += antes;
        }
    }
    liberado
}

/// "1,2 GB", "340 MB".
pub fn texto_tamanho(bytes: u64) -> String {
    let mb = bytes as f64 / (1u64 << 20) as f64;
    if mb >= 1024.0 { format!("{:.1} GB", mb / 1024.0).replace('.', ",") } else { format!("{mb:.0} MB") }
}

/// A pasta escolhida dá para usar? (cria e grava um arquivo de teste)
pub fn pasta_gravavel(p: &Path) -> Result<(), String> {
    std::fs::create_dir_all(p).map_err(|e| format!("Não deu para criar a pasta: {e}"))?;
    let teste = p.join(".oz-video-teste");
    std::fs::write(&teste, b"ok").map_err(|e| format!("A pasta não aceita gravar arquivos: {e}"))?;
    let _ = std::fs::remove_file(teste);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ida_e_volta_pelo_json() {
        let c = Configuracoes { pasta_cache: Some(PathBuf::from(r"D:\cache oz")), ram_mb: RAM_MIN_MB, render: Render::Cpu, qualidade: Qualidade::Terco, rascunho: true };
        assert_eq!(Configuracoes::de_json(&c.para_json()), c);
        assert_eq!(Configuracoes::de_json(&json!({})), Configuracoes::default(), "arquivo vazio = padrão");
        assert_eq!(Configuracoes::de_json(&json!({"ramMb": 1, "render": "??"})).ram_mb, RAM_MIN_MB, "memória fora do limite volta para o mínimo");
    }

    #[test]
    fn escalas_da_previa_como_no_after() {
        assert_eq!(Qualidade::Cheia.escala(true), 1.0);
        assert_eq!(Qualidade::Metade.escala(false), 0.5);
        assert!((Qualidade::Terco.escala(false) - 1.0 / 3.0).abs() < 1e-6);
        assert_eq!(Qualidade::Quarto.escala(true), 0.25);
        assert_eq!(Qualidade::Automatica.escala(true), 0.5);
        assert_eq!(Qualidade::Automatica.escala(false), 1.0);
        assert_eq!(Qualidade::Terco.aviso(false).as_deref(), Some("Prévia em 1/3"));
        assert_eq!(Qualidade::Metade.aviso(false).as_deref(), Some("Prévia em 1/2"));
        assert_eq!(Qualidade::Cheia.aviso(true), None);
        assert_eq!(Qualidade::Automatica.aviso(false), None, "parado, a automática fica cheia");
        // Ctrl+J
        assert_eq!(Qualidade::Cheia.proxima_atalho(), Qualidade::Metade);
        assert_eq!(Qualidade::Metade.proxima_atalho(), Qualidade::Quarto);
        assert_eq!(Qualidade::Quarto.proxima_atalho(), Qualidade::Cheia);
        for q in Qualidade::TODAS {
            assert_eq!(Qualidade::da_chave(q.chave()), q);
        }
    }

    #[test]
    fn memoria_dentro_do_que_o_computador_tem() {
        let total = ram_total_mb().expect("o Windows informa a memória");
        assert!(total > 1024);
        assert!(ram_max_mb() <= total.max(RAM_MIN_MB * 2));
        assert_eq!(limitar_ram(u32::MAX), ram_max_mb());
    }

    #[test]
    fn limpar_cache_mantem_o_que_esta_em_uso() {
        let pasta = std::env::temp_dir().join(format!("oz-video-cache-teste-{}", std::process::id()));
        let usar = pasta.join("motions-1");
        std::fs::create_dir_all(&usar).unwrap();
        std::fs::write(usar.join("a.ozmotion"), vec![0u8; 1000]).unwrap();
        std::fs::create_dir_all(pasta.join("Previews")).unwrap();
        std::fs::write(pasta.join("Previews").join("p.bin"), vec![0u8; 3000]).unwrap();
        assert_eq!(tamanho_pasta(&pasta), 4000);
        assert_eq!(limpar_cache(&pasta, std::slice::from_ref(&usar)), 3000);
        assert!(usar.join("a.ozmotion").exists());
        assert!(!pasta.join("Previews").exists());
        assert!(pasta_gravavel(&pasta).is_ok());
        let _ = std::fs::remove_dir_all(pasta);
        assert_eq!(texto_tamanho(1536 << 20), "1,5 GB");
        assert_eq!(texto_tamanho(340 << 20), "340 MB");
    }
}
