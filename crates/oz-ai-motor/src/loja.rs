//! A Loja de modelos: um catálogo curado (só modelos bons, decisão do dono), com estrelas de
//! qualidade, selo de compatibilidade, licença e os arquivos de cada pacote, prontos para baixar
//! direto na subpasta certa. O catálogo vem embutido no app (`dados/loja.json`).

use crate::maquina::Maquina;
use crate::pasta_modelos::{self, Arquivo, Situacao};
use crate::selo::{self, Requisitos, Selo};
use serde::{Deserialize, Serialize};
use std::path::Path;

const CATALOGO: &str = include_str!("../dados/loja.json");

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArquivoLoja {
    pub url: String,
    /// Subpasta da pasta de modelos (padrão do ComfyUI).
    pub pasta: String,
    pub nome: String,
    pub tamanho_mb: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pacote {
    pub id: String,
    pub nome: String,
    /// imagem, video, musica, voz, vetor…
    pub tipo: String,
    pub descricao: String,
    /// Qualidade de 0 a 5, comparando com as referências pagas.
    pub estrelas: u8,
    /// false = estimada pelos rankings; true = medida na bancada de testes e aprovada pelo dono.
    pub estrelas_medidas: bool,
    pub licenca: String,
    /// None = ler a licença antes de usar comercialmente.
    pub uso_comercial: Option<bool>,
    /// Modelo mais leve do mesmo tipo, sugerido quando este é pesado demais.
    #[serde(default)]
    pub alternativa: Option<String>,
    pub requisitos: Requisitos,
    #[serde(default)]
    pub arquivos: Vec<ArquivoLoja>,
    /// Pacote que não é só arquivos e tem instalação própria (ex.: "chatterbox", a voz).
    #[serde(default)]
    pub instalador: Option<String>,
    /// Tamanho aproximado, para pacotes com instalador (Python, PyTorch e modelo).
    #[serde(default)]
    pub tamanho_estimado_mb: u64,
}

impl Pacote {
    /// Modelo do Ollama, para os pacotes de IA local (instalador `ollama:<modelo>`).
    pub fn modelo_ollama(&self) -> Option<&str> {
        self.instalador.as_deref()?.strip_prefix("ollama:")
    }

    pub fn tamanho_mb(&self) -> u64 {
        self.arquivos
            .iter()
            .map(|a| a.tamanho_mb)
            .sum::<u64>()
            .max(self.tamanho_estimado_mb)
    }
}

#[derive(Deserialize)]
struct Catalogo {
    pacotes: Vec<Pacote>,
}

pub fn catalogo() -> Vec<Pacote> {
    serde_json::from_str::<Catalogo>(CATALOGO)
        .expect("dados/loja.json válido (conferido nos testes)")
        .pacotes
}

/// Situação de um pacote na pasta de modelos desta pessoa.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct NaMaquina {
    pub selo: Selo,
    /// Arquivos do pacote que ainda não estão prontos na pasta.
    pub faltam: Vec<ArquivoLoja>,
    pub faltam_mb: u64,
    pub instalado: bool,
}

/// Compara o pacote com os arquivos já presentes (prontos, no tipo certo).
pub fn na_maquina(p: &Pacote, maquina: &Maquina, presentes: &[Arquivo]) -> NaMaquina {
    let faltam: Vec<ArquivoLoja> = p
        .arquivos
        .iter()
        .filter(|a| {
            let caminho = format!("{}/{}", a.pasta, a.nome);
            !presentes
                .iter()
                .any(|x| x.caminho == caminho && x.situacao == Situacao::Ok)
        })
        .cloned()
        .collect();
    NaMaquina {
        selo: selo::avaliar(maquina, &p.requisitos),
        faltam_mb: faltam.iter().map(|a| a.tamanho_mb).sum(),
        instalado: faltam.is_empty(),
        faltam,
    }
}

/// Lê a pasta de modelos e diz a situação de cada pacote do catálogo.
pub fn situacao(pasta_modelos: &Path, maquina: &Maquina) -> Vec<(Pacote, NaMaquina)> {
    let presentes = pasta_modelos::ler(pasta_modelos).unwrap_or_default();
    catalogo()
        .into_iter()
        .map(|p| {
            let n = na_maquina(&p, maquina, &presentes);
            (p, n)
        })
        .collect()
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::maquina::Placa;

    fn pc_do_dono() -> Maquina {
        Maquina {
            placas: vec![Placa {
                nome: "RTX 3060".into(),
                vram_mb: 12 * 1024,
            }],
            ram_mb: 16 * 1024,
        }
    }

    #[test]
    fn catalogo_e_coerente() {
        let c = catalogo();
        assert!(c.len() >= 5);
        let ids: Vec<&str> = c.iter().map(|p| p.id.as_str()).collect();
        for p in &c {
            assert!(p.estrelas <= 5, "{}", p.id);
            assert!(!p.arquivos.is_empty() || p.instalador.is_some(), "{}", p.id);
            for a in &p.arquivos {
                assert!(a.url.starts_with("https://huggingface.co/"), "{}", a.url);
                assert!(a.url.ends_with(&a.nome), "nome bate com o link: {}", a.url);
                assert!(
                    pasta_modelos::SUBPASTAS.contains(&a.pasta.as_str()),
                    "{}",
                    a.pasta
                );
                assert!(!a.nome.contains(['/', '\\']));
            }
            if let Some(alt) = &p.alternativa {
                let alt = c.iter().find(|x| &x.id == alt).expect("alternativa existe");
                assert_eq!(alt.tipo, p.tipo, "alternativa do mesmo tipo");
                assert_ne!(
                    selo::avaliar(&pc_do_dono(), &alt.requisitos),
                    Selo::Vermelho,
                    "alternativa roda numa 12 GB"
                );
            }
        }
        let mut unicos = ids.clone();
        unicos.sort();
        unicos.dedup();
        assert_eq!(unicos.len(), ids.len(), "ids únicos");
    }

    #[test]
    fn selos_na_maquina_do_dono() {
        let m = pc_do_dono();
        let c = catalogo();
        let selo_de =
            |id: &str| selo::avaliar(&m, &c.iter().find(|p| p.id == id).unwrap().requisitos);
        assert_eq!(selo_de("z-image-turbo"), Selo::Verde);
        assert_eq!(selo_de("wan22-5b"), Selo::Verde);
        assert_eq!(selo_de("minimax-h3"), Selo::Vermelho);
        assert_eq!(selo_de("ia-qwen35-9b"), Selo::Verde);
        assert_eq!(
            selo_de("ia-inkling-2-mini"),
            Selo::Amarelo,
            "roda, mas devagar"
        );
        let ink = c.iter().find(|p| p.id == "ia-inkling-2-mini").unwrap();
        assert_eq!(ink.modelo_ollama(), Some("inkling-2-mini:26b-a5b"));
        assert_eq!(
            c.iter()
                .find(|p| p.id == "chatterbox")
                .unwrap()
                .modelo_ollama(),
            None
        );
    }

    #[test]
    fn sabe_o_que_falta_baixar() {
        let dir = tempfile::tempdir().unwrap();
        let r = dir.path();
        std::fs::create_dir_all(r.join("vae")).unwrap();
        std::fs::write(r.join("vae/ae.safetensors"), "x").unwrap();
        std::fs::create_dir_all(r.join("text_encoders")).unwrap();
        std::fs::write(r.join("text_encoders/qwen_3_4b_fp8_mixed.safetensors"), "x").unwrap();
        std::fs::write(
            r.join("text_encoders/qwen_3_4b_fp8_mixed.safetensors.aria2"),
            "x",
        )
        .unwrap();
        let s = situacao(r, &pc_do_dono());
        let (p, n) = s.iter().find(|(p, _)| p.id == "z-image-turbo").unwrap();
        assert!(!n.instalado);
        let faltam: Vec<&str> = n.faltam.iter().map(|a| a.nome.as_str()).collect();
        assert_eq!(
            faltam,
            vec![
                "z_image_turbo_int8_convrot.safetensors",
                "qwen_3_4b_fp8_mixed.safetensors"
            ],
            "o pela metade conta como faltando"
        );
        assert_eq!(n.faltam_mb, 5914 + 5371);
        assert_eq!(p.tamanho_mb(), 5914 + 5371 + 320);
    }
}
