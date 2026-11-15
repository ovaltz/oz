//! Achar o ComfyUI já instalado e ligá-lo escondido.
//!
//! O ComfyUI roda como programa separado (licença GPL-3.0: só chamamos, não misturamos código),
//! ouvindo só no próprio computador. Se a pessoa escolher uma pasta de modelos diferente da do
//! ComfyUI, ele passa a ler também essa pasta pelo `extra_model_paths.oz.yaml` que geramos aqui.

use crate::pasta_modelos::SUBPASTAS;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

pub const PORTA_PADRAO: u16 = 8188;

#[derive(Debug, Clone)]
pub struct Config {
    /// Python que roda o ComfyUI (o do pacote embutido).
    pub python: PathBuf,
    /// Pasta do ComfyUI (onde está o `main.py`).
    pub pasta_comfy: PathBuf,
    /// Pasta de modelos extra (fora da `models` do ComfyUI), se a pessoa escolheu uma.
    pub pasta_modelos: Option<PathBuf>,
    pub porta: u16,
}

/// Acha o Python e o `main.py` de um ComfyUI já instalado. Aceita:
/// - a versão portátil (`python_embeded/python.exe` + `ComfyUI/main.py`), apontando para a pasta de
///   fora ou para a `ComfyUI` de dentro;
/// - uma instalação comum com ambiente virtual (`venv` ou `.venv`);
/// - uma instalação comum sem ambiente virtual (usa o `python` do sistema).
pub fn localizar(pasta: &Path, porta: u16) -> Option<Config> {
    let candidatos_comfy = [pasta.join("ComfyUI"), pasta.to_path_buf()];
    let pasta_comfy = candidatos_comfy
        .into_iter()
        .find(|p| p.join("main.py").is_file())?;
    let raiz_portatil = pasta_comfy.parent().map(Path::to_path_buf);
    let mut pythons: Vec<PathBuf> = Vec::new();
    for base in raiz_portatil.iter().chain(std::iter::once(&pasta_comfy)) {
        pythons.push(base.join("python_embeded").join("python.exe"));
    }
    for venv in ["venv", ".venv"] {
        pythons.push(pasta_comfy.join(venv).join("Scripts").join("python.exe"));
        pythons.push(pasta_comfy.join(venv).join("bin").join("python"));
    }
    let python = pythons
        .into_iter()
        .find(|p| p.is_file())
        .unwrap_or_else(|| PathBuf::from("python"));
    Some(Config {
        python,
        pasta_comfy,
        pasta_modelos: None,
        porta,
    })
}

impl Config {
    /// Pasta `models` do próprio ComfyUI.
    pub fn pasta_models_comfy(&self) -> PathBuf {
        self.pasta_comfy.join("models")
    }

    /// Pasta de modelos que o app mostra e onde os downloads caem.
    pub fn pasta_modelos_efetiva(&self) -> PathBuf {
        self.pasta_modelos
            .clone()
            .unwrap_or_else(|| self.pasta_models_comfy())
    }

    /// Caminho do `extra_model_paths.yaml` que o ComfyUI vai ler.
    pub fn arquivo_caminhos(&self) -> PathBuf {
        self.pasta_comfy.join("extra_model_paths.oz.yaml")
    }

    /// Programa e argumentos para ligar o ComfyUI.
    pub fn comando(&self) -> (PathBuf, Vec<String>) {
        let mut args = vec![
            self.pasta_comfy.join("main.py").display().to_string(),
            "--listen".into(),
            "127.0.0.1".into(),
            "--port".into(),
            self.porta.to_string(),
            "--disable-auto-launch".into(),
        ];
        if self.pasta_modelos.is_some() {
            args.push("--extra-model-paths-config".into());
            args.push(self.arquivo_caminhos().display().to_string());
        }
        (self.python.clone(), args)
    }

    /// Liga o ComfyUI escondido (sem janela de terminal), com a saída indo para `log`.
    /// Grava antes o `extra_model_paths.oz.yaml`, se houver pasta de modelos extra.
    pub fn ligar(&self, log: &Path) -> std::io::Result<Child> {
        if let Some(pasta) = &self.pasta_modelos {
            std::fs::write(self.arquivo_caminhos(), yaml_caminhos(pasta))?;
        }
        let saida = std::fs::File::create(log)?;
        let (programa, args) = self.comando();
        let mut cmd = Command::new(programa);
        cmd.args(args)
            .current_dir(&self.pasta_comfy)
            .stdin(Stdio::null())
            .stdout(saida.try_clone()?)
            .stderr(saida);
        esconder_janela(&mut cmd);
        cmd.spawn()
    }

    /// Endereço do ComfyUI ligado.
    pub fn endereco(&self) -> String {
        format!("http://127.0.0.1:{}", self.porta)
    }
}

/// No Windows, não abre a janela preta do terminal.
pub fn esconder_janela(cmd: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    #[cfg(not(windows))]
    let _ = cmd;
}

/// Conteúdo do `extra_model_paths.yaml` apontando para a nossa pasta de modelos.
pub fn yaml_caminhos(pasta_modelos: &Path) -> String {
    let base = pasta_modelos.display().to_string().replace('\\', "/");
    let mut s = format!("oz_ai_studio:\n    base_path: \"{base}\"\n");
    for sub in SUBPASTAS {
        s.push_str(&format!("    {sub}: {sub}/\n"));
    }
    s
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn yaml_aponta_para_a_pasta_de_modelos() {
        let y = yaml_caminhos(Path::new(r"C:\Users\Dono\OZ AI Studio\Modelos"));
        assert!(
            y.starts_with("oz_ai_studio:\n    base_path: \"C:/Users/Dono/OZ AI Studio/Modelos\"\n")
        );
        assert!(y.contains("    vae: vae/\n"));
        assert!(y.contains("    diffusion_models: diffusion_models/\n"));
    }

    fn cfg(pasta_modelos: Option<&str>) -> Config {
        Config {
            python: "py/python.exe".into(),
            pasta_comfy: "comfy".into(),
            pasta_modelos: pasta_modelos.map(PathBuf::from),
            porta: PORTA_PADRAO,
        }
    }

    #[test]
    fn comando_ouve_so_no_proprio_computador() {
        let c = cfg(None);
        let (prog, args) = c.comando();
        assert_eq!(prog, PathBuf::from("py/python.exe"));
        assert_eq!(args[1..5], ["--listen", "127.0.0.1", "--port", "8188"]);
        assert!(!args.iter().any(|a| a == "--extra-model-paths-config"));
        assert_eq!(c.endereco(), "http://127.0.0.1:8188");
        assert_eq!(c.pasta_modelos_efetiva(), PathBuf::from("comfy/models"));
    }

    #[test]
    fn pasta_de_modelos_extra_entra_no_comando() {
        let c = cfg(Some("modelos"));
        let (_, args) = c.comando();
        assert!(
            args.iter()
                .any(|a| a.ends_with("extra_model_paths.oz.yaml"))
        );
        assert_eq!(c.pasta_modelos_efetiva(), PathBuf::from("modelos"));
    }

    fn arquivo(p: &Path) {
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, "").unwrap();
    }

    #[test]
    fn acha_o_comfy_portatil_pela_pasta_de_fora_ou_de_dentro() {
        let dir = tempfile::tempdir().unwrap();
        let r = dir.path();
        arquivo(&r.join("ComfyUI/main.py"));
        arquivo(&r.join("python_embeded/python.exe"));
        for pasta in [r.to_path_buf(), r.join("ComfyUI")] {
            let c = localizar(&pasta, 8188).unwrap();
            assert_eq!(c.pasta_comfy, r.join("ComfyUI"));
            assert_eq!(c.python, r.join("python_embeded/python.exe"));
        }
    }

    #[test]
    fn acha_o_comfy_com_venv_ou_usa_o_python_do_sistema() {
        let dir = tempfile::tempdir().unwrap();
        let r = dir.path();
        arquivo(&r.join("main.py"));
        assert_eq!(localizar(r, 8188).unwrap().python, PathBuf::from("python"));
        arquivo(&r.join("venv/Scripts/python.exe"));
        assert_eq!(
            localizar(r, 8188).unwrap().python,
            r.join("venv/Scripts/python.exe")
        );
    }

    #[test]
    fn pasta_sem_comfy_nao_e_aceita() {
        let dir = tempfile::tempdir().unwrap();
        assert!(localizar(dir.path(), 8188).is_none());
    }
}
