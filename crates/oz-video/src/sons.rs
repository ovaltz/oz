//! Efeitos sonoros embutidos (pop, boing, impacto, subida, whoosh…), sintetizados aqui mesmo:
//! nada de arquivo de terceiros, então não há licença para cuidar. Cada som vira um WAV (48 kHz,
//! 16 bits, mono) em `%APPDATA%\oz-video\sons` na primeira vez que é usado.

use std::f64::consts::TAU;
use std::path::PathBuf;

const TAXA: u32 = 48_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Som {
    Pop,
    Boing,
    Impacto,
    Subida,
    Whoosh,
    Clique,
    Plim,
    Moeda,
    TiqueTaque,
    Teclado,
    Obturador,
    Gongo,
}

impl Som {
    pub const TODOS: [Som; 12] = [Som::Pop, Som::Boing, Som::Impacto, Som::Subida, Som::Whoosh, Som::Clique, Som::Plim, Som::Moeda, Som::TiqueTaque, Som::Teclado, Som::Obturador, Som::Gongo];

    pub fn nome(self) -> &'static str {
        match self {
            Som::Pop => "Pop",
            Som::Boing => "Boing",
            Som::Impacto => "Impacto",
            Som::Subida => "Subida",
            Som::Whoosh => "Whoosh",
            Som::Clique => "Clique",
            Som::Plim => "Plim",
            Som::Moeda => "Moeda",
            Som::TiqueTaque => "Tique-taque",
            Som::Teclado => "Teclado",
            Som::Obturador => "Foto",
            Som::Gongo => "Gongo",
        }
    }

    pub fn dica(self) -> &'static str {
        match self {
            Som::Pop => "Estalo curto para texto ou elemento aparecendo",
            Som::Boing => "Mola de desenho animado",
            Som::Impacto => "Pancada grave para corte ou revelação",
            Som::Subida => "Tensão crescendo por 2 segundos até o corte",
            Som::Whoosh => "Passagem de ar para transição",
            Som::Clique => "Clique de mouse",
            Som::Plim => "Sino curto e brilhante",
            Som::Moeda => "Moeda / dinheiro entrando",
            Som::TiqueTaque => "Relógio andando (2 segundos)",
            Som::Teclado => "Digitação rápida (1,5 segundo)",
            Som::Obturador => "Clique de câmera fotográfica",
            Som::Gongo => "Gongo longo",
        }
    }

    /// As amostras, de -1 a 1.
    pub fn amostras(self) -> Vec<f32> {
        let mut r = Ruido(0x1234_5678);
        let s = |seg: f64| (seg * TAXA as f64) as usize;
        let t = |i: usize| i as f64 / TAXA as f64;
        let v: Vec<f64> = match self {
            Som::Pop => (0..s(0.12))
                .map(|i| {
                    let x = t(i);
                    let f = 900.0 * (-x * 40.0).exp() + 300.0;
                    (TAU * f * x).sin() * (-x * 45.0).exp()
                })
                .collect(),
            Som::Boing => (0..s(0.6))
                .map(|i| {
                    let x = t(i);
                    let f = 220.0 + 160.0 * (TAU * 9.0 * x).sin() * (-x * 4.0).exp() + 120.0 * x;
                    (TAU * f * x).sin() * (-x * 5.0).exp()
                })
                .collect(),
            Som::Impacto => (0..s(1.2))
                .map(|i| {
                    let x = t(i);
                    let grave = (TAU * (45.0 + 80.0 * (-x * 18.0).exp()) * x).sin() * (-x * 3.5).exp();
                    let estalo = r.prox() * (-x * 60.0).exp() * 0.6;
                    grave + estalo
                })
                .collect(),
            Som::Subida => {
                let mut fase = 0.0;
                (0..s(2.0))
                    .map(|i| {
                        let x = t(i);
                        let f = 120.0 * 2f64.powf(x * 2.2);
                        fase += TAU * f / TAXA as f64;
                        let env = (x / 2.0).powi(2);
                        (fase.sin() * 0.5 + (fase * 1.5).sin() * 0.25 + r.prox() * 0.35 * x / 2.0) * env
                    })
                    .collect()
            }
            Som::Whoosh => {
                let (mut a, mut b) = (0.0, 0.0);
                (0..s(0.7))
                    .map(|i| {
                        let x = t(i) / 0.7;
                        // ruído filtrado com o filtro abrindo e fechando
                        let k = 0.02 + 0.25 * (std::f64::consts::PI * x).sin();
                        a += k * (r.prox() - a);
                        b += k * (a - b);
                        b * (std::f64::consts::PI * x).sin().powi(2) * 3.0
                    })
                    .collect()
            }
            Som::Clique => (0..s(0.04)).map(|i| r.prox() * (-t(i) * 300.0).exp() + (TAU * 2500.0 * t(i)).sin() * (-t(i) * 200.0).exp() * 0.5).collect(),
            Som::Plim => (0..s(1.0))
                .map(|i| {
                    let x = t(i);
                    [(1568.0, 1.0), (3136.0, 0.4), (4704.0, 0.2)].iter().map(|(f, a)| (TAU * f * x).sin() * a).sum::<f64>() * (-x * 5.0).exp() * 0.6
                })
                .collect(),
            Som::Moeda => (0..s(0.45))
                .map(|i| {
                    let x = t(i);
                    let f = if x < 0.08 { 988.0 } else { 1319.0 };
                    let sq = if (TAU * f * x).sin() >= 0.0 { 1.0 } else { -1.0 };
                    sq * 0.35 * if x < 0.08 { 1.0 } else { (-(x - 0.08) * 7.0).exp() }
                })
                .collect(),
            Som::TiqueTaque => (0..s(2.0))
                .map(|i| {
                    let x = t(i);
                    let fase = (x * 2.0).fract() / 2.0;
                    let f = if (x * 2.0) as usize % 2 == 0 { 3200.0 } else { 2600.0 };
                    (TAU * f * fase).sin() * (-fase * 250.0).exp() * 0.8
                })
                .collect(),
            Som::Teclado => {
                let mut v = vec![0.0; s(1.5)];
                let mut pos = 0usize;
                while pos < v.len() {
                    let tom = 1800.0 + r.prox().abs() * 1200.0;
                    for k in 0..s(0.03).min(v.len() - pos) {
                        let x = t(k);
                        v[pos + k] += (r.prox() * 0.7 + (TAU * tom * x).sin() * 0.4) * (-x * 180.0).exp();
                    }
                    pos += s(0.07 + r.prox().abs() * 0.08);
                }
                v
            }
            Som::Obturador => (0..s(0.18))
                .map(|i| {
                    let x = t(i);
                    let a = (-x * 120.0).exp();
                    let b = if x > 0.09 { (-(x - 0.09) * 120.0).exp() } else { 0.0 };
                    r.prox() * (a + b * 0.8)
                })
                .collect(),
            Som::Gongo => (0..s(3.0))
                .map(|i| {
                    let x = t(i);
                    [(110.0, 1.0), (163.0, 0.6), (237.0, 0.45), (311.0, 0.3), (447.0, 0.2)].iter().map(|(f, a)| (TAU * f * x * (1.0 + 0.002 * (TAU * 3.0 * x).sin())).sin() * a).sum::<f64>() * (-x * 1.2).exp() * 0.4 * (x * 200.0).min(1.0)
                })
                .collect(),
        };
        // normaliza com folga (-1 dBFS)
        let pico = v.iter().fold(0.0f64, |m, x| m.max(x.abs())).max(1e-9);
        v.iter().map(|x| (x / pico * 0.89) as f32).collect()
    }

    /// O arquivo WAV do som na biblioteca (cria se faltar).
    pub fn arquivo(self) -> Result<PathBuf, String> {
        let pasta = pasta().ok_or("pasta da biblioteca não encontrada")?;
        std::fs::create_dir_all(&pasta).map_err(|e| e.to_string())?;
        let arq = pasta.join(format!("{}.wav", self.nome()));
        if !arq.exists() {
            let tmp = arq.with_extension("tmp");
            std::fs::write(&tmp, wav(&self.amostras())).map_err(|e| e.to_string())?;
            std::fs::rename(&tmp, &arq).map_err(|e| e.to_string())?;
        }
        Ok(arq)
    }
}

/// A biblioteca de efeitos sonoros: `Documentos\OZ Vídeo\Efeitos sonoros`. Vem com os sons
/// embutidos e a pessoa vai colocando os dela (subpastas viram grupos).
pub fn pasta() -> Option<PathBuf> {
    if cfg!(test) {
        return Some(std::env::temp_dir().join(format!("oz-video-sons-{}", std::process::id())));
    }
    crate::app::pasta_projetos_padrao().map(|p| p.join("Efeitos sonoros"))
}

const EXTENSOES: [&str; 8] = ["wav", "mp3", "aac", "m4a", "ogg", "flac", "opus", "aif"];

pub fn eh_audio(p: &std::path::Path) -> bool {
    p.extension().and_then(|e| e.to_str()).is_some_and(|e| EXTENSOES.contains(&e.to_ascii_lowercase().as_str()))
}

/// Cria a pasta e põe os sons embutidos na primeira vez (marca num arquivo oculto: se a pessoa
/// apagar um som nosso, ele não volta sozinho).
pub fn preparar_biblioteca() -> Option<PathBuf> {
    let pasta = pasta()?;
    std::fs::create_dir_all(&pasta).ok()?;
    let marca = pasta.join(".oz-sons-1");
    if !marca.exists() {
        for s in Som::TODOS {
            let _ = s.arquivo();
        }
        let _ = std::fs::write(&marca, b"sons embutidos do OZ Video ja gravados");
    }
    Some(pasta)
}

/// Um som da biblioteca: grupo (subpasta; vazio na raiz), nome e arquivo.
#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub grupo: String,
    pub nome: String,
    pub arquivo: PathBuf,
}

/// Os sons da pasta (raiz e subpastas de um nível), em ordem de grupo e nome.
pub fn listar(pasta: &std::path::Path) -> Vec<Item> {
    let mut v = Vec::new();
    let mut ler = |dir: &std::path::Path, grupo: &str, v: &mut Vec<Item>| {
        let Ok(rd) = std::fs::read_dir(dir) else { return Vec::new() };
        let mut subs = Vec::new();
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                subs.push(p);
            } else if eh_audio(&p) {
                let nome = p.file_stem().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                v.push(Item { grupo: grupo.to_string(), nome, arquivo: p });
            }
        }
        subs
    };
    for sub in ler(pasta, "", &mut v) {
        let g = sub.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        ler(&sub, &g, &mut v);
    }
    v.sort_by(|a, b| (a.grupo.to_lowercase(), a.nome.to_lowercase()).cmp(&(b.grupo.to_lowercase(), b.nome.to_lowercase())));
    v
}

/// Copia arquivos de áudio para a biblioteca (nome livre se já existir). Devolve quantos entraram.
pub fn adicionar(pasta: &std::path::Path, arquivos: &[PathBuf]) -> usize {
    let _ = std::fs::create_dir_all(pasta);
    arquivos
        .iter()
        .filter(|a| eh_audio(a))
        .filter(|a| {
            let Some(nome) = a.file_name() else { return false };
            let alvo = crate::projeto::livre(&pasta.join(nome));
            std::fs::copy(a, alvo).is_ok()
        })
        .count()
}

/// Ruído branco repetível.
struct Ruido(u32);

impl Ruido {
    fn prox(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as f64 / u32::MAX as f64 * 2.0 - 1.0
    }
}

fn wav(a: &[f32]) -> Vec<u8> {
    let dados = (a.len() * 2) as u32;
    let mut o = Vec::with_capacity(44 + dados as usize);
    o.extend(b"RIFF");
    o.extend((36 + dados).to_le_bytes());
    o.extend(b"WAVEfmt ");
    o.extend(16u32.to_le_bytes());
    o.extend(1u16.to_le_bytes());
    o.extend(1u16.to_le_bytes());
    o.extend(TAXA.to_le_bytes());
    o.extend((TAXA * 2).to_le_bytes());
    o.extend(2u16.to_le_bytes());
    o.extend(16u16.to_le_bytes());
    o.extend(b"data");
    o.extend(dados.to_le_bytes());
    for x in a {
        o.extend(((x.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes());
    }
    o
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn todos_tem_som_sem_estourar_e_viram_wav() {
        for s in Som::TODOS {
            let a = s.amostras();
            assert!(a.len() > 1000, "{}", s.nome());
            assert!(a.iter().all(|x| x.is_finite() && x.abs() <= 0.9), "{}", s.nome());
            let rms = (a.iter().map(|x| x * x).sum::<f32>() / a.len() as f32).sqrt();
            assert!(rms > 0.01, "{}: {rms}", s.nome());
            let b = wav(&a);
            assert_eq!(&b[..4], b"RIFF");
            assert_eq!(b.len(), 44 + a.len() * 2);
        }
    }

    #[test]
    fn biblioteca_vem_com_os_nossos_e_aceita_os_da_pessoa() {
        let pasta = preparar_biblioteca().unwrap();
        let lista = listar(&pasta);
        assert!(Som::TODOS.iter().all(|s| lista.iter().any(|i| i.nome == s.nome() && i.grupo.is_empty())));
        // a pessoa põe um som dela numa subpasta e outro pelo "Adicionar"
        let sub = pasta.join("Memes");
        std::fs::create_dir_all(&sub).unwrap();
        std::fs::write(sub.join("risada.mp3"), b"x").unwrap();
        std::fs::write(sub.join("leia-me.txt"), b"x").unwrap();
        let fora = std::env::temp_dir().join(format!("oz-som-fora-{}.wav", std::process::id()));
        std::fs::write(&fora, b"x").unwrap();
        assert_eq!(adicionar(&pasta, &[fora.clone(), sub.join("leia-me.txt")]), 1);
        let lista = listar(&pasta);
        assert!(lista.iter().any(|i| i.grupo == "Memes" && i.nome == "risada"));
        assert!(!lista.iter().any(|i| i.nome == "leia-me"));
        assert!(lista.iter().any(|i| i.grupo.is_empty() && i.arquivo.file_name() == fora.file_name()));
        // apagou um nosso: não volta sozinho
        std::fs::remove_file(pasta.join("Pop.wav")).unwrap();
        preparar_biblioteca();
        assert!(!pasta.join("Pop.wav").exists());
        let _ = std::fs::remove_file(fora);
    }

    #[test]
    fn som_entra_na_timeline_no_cursor() {
        let mut s = oz_motor::nova_sessao();
        s.execute("file.openDemoProject", serde_json::json!({})).unwrap();
        let arq = Som::Clique.arquivo().unwrap();
        crate::edicao::importar(&mut s, &arq.to_string_lossy(), filmcraft_time::Tick(0)).unwrap();
    }
}
