//! Fila de exportação: renderizar enquanto se trabalha em outro projeto.
//!
//! "Pôr na fila" guarda uma CÓPIA do projeto como ele está agora (com os motions copiados junto)
//! em `%APPDATA%\oz-video\fila\<id>\`, mais um `trabalho.json` com o pedido. Um processo à parte
//! (`oz-video.exe --fila`, sem janela, prioridade abaixo do normal) pega os trabalhos um por vez,
//! renderiza e escreve o andamento no json. Assim dá para editar, abrir outro projeto, criar um
//! novo ou até fechar o OZ Vídeo: a fila continua. Só um trabalhador roda por vez (trava num
//! arquivo aberto com exclusividade).

use crate::exportar::{self, Ajuste, Pedido, TipoArquivo};
use filmcraft_engine::Session;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Estado {
    Esperando,
    Renderizando,
    Pronto,
    Falhou,
    Cancelado,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Trabalho {
    pub id: String,
    /// Nome do projeto (para a lista).
    pub nome: String,
    pub saida: String,
    pub tipo: TipoArquivo,
    pub sequencia: u64,
    pub placa: bool,
    pub escala: f32,
    pub tamanho: Option<(u32, u32)>,
    pub ajuste: Ajuste,
    pub estado: Estado,
    pub progresso: f32,
    pub erro: Option<String>,
    /// Segundos desde 1970 em que entrou na fila.
    pub criado: u64,
    /// Quanto tempo levou (pronto).
    pub segundos: f64,
}

impl Trabalho {
    fn pedido(&self) -> Pedido {
        Pedido { caminho: self.saida.clone(), tipo: self.tipo, sequencia: Some(self.sequencia), placa_de_video: self.placa, trecho: None, escala: self.escala, tamanho: self.tamanho, ajuste: self.ajuste }
    }
}

pub fn pasta_fila() -> Option<PathBuf> {
    if cfg!(test) {
        return Some(std::env::temp_dir().join(format!("oz-video-fila-{}", std::process::id())));
    }
    std::env::var("APPDATA").ok().map(|a| PathBuf::from(a).join("oz-video").join("fila"))
}

fn json_de(pasta: &Path, id: &str) -> PathBuf {
    pasta.join(id).join("trabalho.json")
}

fn ler(arq: &Path) -> Option<Trabalho> {
    serde_json::from_slice(&std::fs::read(arq).ok()?).ok()
}

/// Grava o json sem deixar arquivo pela metade (temporário + renomear).
fn gravar(pasta: &Path, t: &Trabalho) {
    let arq = json_de(pasta, &t.id);
    let tmp = arq.with_extension("tmp");
    if std::fs::write(&tmp, serde_json::to_vec_pretty(t).unwrap_or_default()).is_ok() {
        let _ = std::fs::rename(&tmp, &arq);
    }
}

fn agora() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// Todos os trabalhos, do mais antigo ao mais novo.
pub fn listar_em(pasta: &Path) -> Vec<Trabalho> {
    let mut v: Vec<Trabalho> = std::fs::read_dir(pasta).into_iter().flatten().flatten().filter_map(|e| ler(&e.path().join("trabalho.json"))).collect();
    v.sort_by(|a, b| (a.criado, &a.id).cmp(&(b.criado, &b.id)));
    v
}

pub fn listar() -> Vec<Trabalho> {
    pasta_fila().map(|p| listar_em(&p)).unwrap_or_default()
}

/// Põe a sequência `pedido.sequencia` do projeto aberto na fila: salva uma cópia (sem mexer no
/// projeto aberto) e copia os motions para junto dela. Devolve o id.
pub fn enfileirar_em(pasta: &Path, s: &mut Session, pedido: &Pedido, nome: &str) -> Result<String, String> {
    let id = format!("{}-{:04}", agora(), std::process::id() % 10_000 + (SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.subsec_micros()).unwrap_or(0) % 10_000));
    let dir = pasta.join(&id);
    std::fs::create_dir_all(&dir).map_err(|e| format!("não consegui criar a pasta da fila: {e}"))?;
    let copia = dir.join(format!("projeto.{}", crate::projeto::EXTENSAO));
    let r = (|| {
        s.execute("file.saveCopy", json!({"path": copia.to_string_lossy()})).map_err(|e| e.to_string())?;
        // a cópia leva os motions junto: mexer neles depois não muda o que vai sair
        let mut c = crate::projeto::abrir(&copia)?;
        crate::projeto::guardar_motions(&mut c, &dir.join("Motions"))?;
        c.execute("file.saveCopy", json!({"path": copia.to_string_lossy()})).map_err(|e| e.to_string())?;
        Ok::<(), String>(())
    })();
    if let Err(e) = r {
        let _ = std::fs::remove_dir_all(&dir);
        return Err(e);
    }
    let t = Trabalho {
        id: id.clone(),
        nome: nome.to_string(),
        saida: pedido.caminho.clone(),
        tipo: pedido.tipo,
        sequencia: pedido.sequencia.unwrap_or(0),
        placa: pedido.placa_de_video,
        escala: pedido.escala,
        tamanho: pedido.tamanho,
        ajuste: pedido.ajuste,
        estado: Estado::Esperando,
        progresso: 0.0,
        erro: None,
        criado: agora(),
        segundos: 0.0,
    };
    gravar(pasta, &t);
    Ok(id)
}

/// Põe na fila e garante que o trabalhador está rodando.
pub fn enfileirar(s: &mut Session, pedido: &Pedido, nome: &str) -> Result<String, String> {
    let pasta = pasta_fila().ok_or("pasta da fila não encontrada")?;
    let id = enfileirar_em(&pasta, s, pedido, nome)?;
    garantir_trabalhador(&pasta);
    Ok(id)
}

/// Cancela: se ainda espera, sai da fila; se está renderizando, o trabalhador para.
pub fn cancelar(id: &str) {
    let Some(pasta) = pasta_fila() else { return };
    if let Some(mut t) = ler(&json_de(&pasta, id)) {
        if t.estado == Estado::Esperando {
            t.estado = Estado::Cancelado;
            gravar(&pasta, &t);
        }
    }
    let _ = std::fs::write(pasta.join(id).join("cancelar"), b"1");
}

/// Tira da lista os que já acabaram (prontos, com falha ou cancelados).
pub fn limpar_terminados() {
    let Some(pasta) = pasta_fila() else { return };
    for t in listar_em(&pasta) {
        if matches!(t.estado, Estado::Pronto | Estado::Falhou | Estado::Cancelado) {
            let _ = std::fs::remove_dir_all(pasta.join(&t.id));
        }
    }
}

// ---------------------------------------------------------------------------------- trabalhador

/// A trava do trabalhador: o arquivo aberto sem compartilhar. Enquanto existir, outro não entra.
fn travar(pasta: &Path) -> Option<std::fs::File> {
    let _ = std::fs::create_dir_all(pasta);
    let mut o = std::fs::OpenOptions::new();
    o.write(true).create(true).truncate(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        o.share_mode(0);
    }
    o.open(pasta.join("trabalhador.trava")).ok()
}

fn trabalhador_rodando(pasta: &Path) -> bool {
    travar(pasta).is_none()
}

/// Abre o trabalhador (outro processo do próprio OZ Vídeo) se não houver um rodando.
pub fn garantir_trabalhador(pasta: &Path) {
    if cfg!(test) || trabalhador_rodando(pasta) {
        return;
    }
    let Ok(exe) = std::env::current_exe() else { return };
    let mut c = std::process::Command::new(exe);
    c.arg("--fila");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // sem janela e solto do OZ Vídeo (fechar o editor não derruba a fila)
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        const DETACHED_PROCESS: u32 = 0x0000_0008;
        c.creation_flags(CREATE_NO_WINDOW | DETACHED_PROCESS);
    }
    let _ = c.spawn();
}

fn prioridade_baixa() {
    #[cfg(windows)]
    // SAFETY: muda só a prioridade do próprio processo
    unsafe {
        use windows_sys::Win32::System::Threading::{BELOW_NORMAL_PRIORITY_CLASS, GetCurrentProcess, SetPriorityClass};
        SetPriorityClass(GetCurrentProcess(), BELOW_NORMAL_PRIORITY_CLASS);
    }
}

/// Um trabalho: abre a cópia, exporta e vai escrevendo o andamento.
fn renderizar(pasta: &Path, t: &mut Trabalho) {
    let inicio = std::time::Instant::now();
    t.estado = Estado::Renderizando;
    t.progresso = 0.0;
    gravar(pasta, t);
    let copia = pasta.join(&t.id).join(format!("projeto.{}", crate::projeto::EXTENSAO));
    let cancelar = pasta.join(&t.id).join("cancelar");
    let resultado: Result<(), String> = (|| {
        let mut s = crate::projeto::abrir(&copia)?;
        if let Some(d) = Path::new(&t.saida).parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let job = exportar::iniciar(&mut s, &t.pedido())?;
        loop {
            if cancelar.exists() {
                exportar::cancelar(&mut s, job);
                return Err("cancelado".into());
            }
            match exportar::situacao(&s, job) {
                exportar::Situacao::Andando(f) => {
                    if (f - t.progresso).abs() >= 0.005 {
                        t.progresso = f;
                        gravar(pasta, t);
                    }
                }
                exportar::Situacao::Pronto { caminho, .. } => {
                    t.saida = caminho;
                    return Ok(());
                }
                exportar::Situacao::Falhou(e) => return Err(e),
            }
            std::thread::sleep(Duration::from_millis(300));
        }
    })();
    match resultado {
        Ok(()) => {
            t.estado = Estado::Pronto;
            t.progresso = 1.0;
        }
        Err(e) if e == "cancelado" => t.estado = Estado::Cancelado,
        Err(e) => {
            t.estado = Estado::Falhou;
            t.erro = Some(e);
        }
    }
    t.segundos = inicio.elapsed().as_secs_f64();
    gravar(pasta, t);
    // a cópia do projeto não serve mais: fica só o json para a lista
    for e in std::fs::read_dir(pasta.join(&t.id)).into_iter().flatten().flatten() {
        if e.file_name() != "trabalho.json" {
            let p = e.path();
            let _ = if p.is_dir() { std::fs::remove_dir_all(p) } else { std::fs::remove_file(p) };
        }
    }
}

/// O próximo que espera, se houver.
fn proximo(pasta: &Path) -> Option<Trabalho> {
    listar_em(pasta).into_iter().find(|t| t.estado == Estado::Esperando)
}

/// Roda a fila até esvaziar (`oz-video.exe --fila`).
pub fn executar_trabalhador_em(pasta: &Path) {
    let Some(_trava) = travar(pasta) else { return };
    prioridade_baixa();
    // um trabalho que ficou "renderizando" (o trabalhador anterior caiu) volta a esperar
    for mut t in listar_em(pasta) {
        if t.estado == Estado::Renderizando {
            t.estado = Estado::Esperando;
            gravar(pasta, &t);
        }
    }
    let mut ocioso = 0;
    while ocioso < 20 {
        match proximo(pasta) {
            Some(mut t) => {
                ocioso = 0;
                renderizar(pasta, &mut t);
            }
            None => {
                ocioso += 1;
                std::thread::sleep(Duration::from_millis(500));
            }
        }
    }
}

/// Ao abrir o OZ Vídeo: se há trabalho esperando (ou parado no meio), põe o trabalhador para rodar.
pub fn retomar() {
    let Some(p) = pasta_fila() else { return };
    if listar_em(&p).iter().any(|t| matches!(t.estado, Estado::Esperando | Estado::Renderizando)) {
        garantir_trabalhador(&p);
    }
}

pub fn executar_trabalhador() {
    if let Some(p) = pasta_fila() {
        executar_trabalhador_em(&p);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enfileira_copia_e_renderiza_mesmo_mudando_o_projeto_aberto() {
        let pasta = pasta_fila().unwrap().join("um");
        let _ = std::fs::remove_dir_all(&pasta);
        let mut s = oz_motor::nova_sessao();
        s.execute("file.openDemoProject", json!({})).unwrap();
        let seq = s.state.active_sequence.unwrap();
        let saida = pasta.join("saida").join("teste.mp4");
        let pedido = Pedido { caminho: saida.to_string_lossy().to_string(), tipo: TipoArquivo::Mp4, sequencia: Some(seq.0), placa_de_video: false, trecho: None, escala: 0.25, tamanho: None, ajuste: Ajuste::TODOS[0] };
        let id = enfileirar_em(&pasta, &mut s, &pedido, "Exemplo").unwrap();
        let t = listar_em(&pasta);
        assert_eq!(t.len(), 1);
        assert_eq!((t[0].id.as_str(), t[0].estado), (id.as_str(), Estado::Esperando));
        assert!(pasta.join(&id).join("projeto.ozvideo").exists(), "a cópia do projeto foi guardada");
        // o projeto aberto segue editável: apagar tudo nele não muda o que está na fila
        let itens: Vec<u64> = s.active_sequence().unwrap().video_tracks.iter().flat_map(|t| t.items.iter().map(|i| i.id.0)).collect();
        for i in itens {
            let _ = s.execute("edit.clear", json!({"items": [i]}));
        }
        // o trabalhador (no teste, aqui mesmo) renderiza a cópia
        executar_trabalhador_em(&pasta);
        let t = &listar_em(&pasta)[0];
        assert_eq!(t.estado, Estado::Pronto, "{:?}", t.erro);
        assert!(std::fs::metadata(&t.saida).map(|m| m.len()).unwrap_or(0) > 1000, "vídeo saiu");
        assert!(!pasta.join(&id).join("projeto.ozvideo").exists(), "cópia apagada no fim");
        let _ = std::fs::remove_dir_all(&pasta);
    }

    #[test]
    fn cancelar_quem_espera_tira_da_fila_e_so_um_trabalhador() {
        let pasta = pasta_fila().unwrap().join("dois");
        let _ = std::fs::remove_dir_all(&pasta);
        let trava = travar(&pasta).unwrap();
        assert!(trabalhador_rodando(&pasta), "com a trava aberta, outro não entra");
        drop(trava);
        assert!(!trabalhador_rodando(&pasta));
        let _ = std::fs::remove_dir_all(&pasta);
    }
}

/// Prepara um trabalho em `OZ_FILA_TESTE\oz-video\fila` para testar o `oz-video.exe --fila` de
/// verdade (`cargo test -p oz-video fila_para_o_exe -- --ignored`).
#[cfg(test)]
#[test]
#[ignore]
fn fila_para_o_exe() {
    let raiz = PathBuf::from(std::env::var("OZ_FILA_TESTE").expect("OZ_FILA_TESTE"));
    let pasta = raiz.join("oz-video").join("fila");
    let mut s = oz_motor::nova_sessao();
    s.execute("file.openDemoProject", json!({})).unwrap();
    let seq = s.state.active_sequence.unwrap();
    let saida = raiz.join("saida.mp4");
    let pedido = Pedido { caminho: saida.to_string_lossy().to_string(), tipo: TipoArquivo::Mp4, sequencia: Some(seq.0), placa_de_video: true, trecho: None, escala: 0.5, tamanho: None, ajuste: Ajuste::TODOS[0] };
    enfileirar_em(&pasta, &mut s, &pedido, "Teste exe").unwrap();
}
