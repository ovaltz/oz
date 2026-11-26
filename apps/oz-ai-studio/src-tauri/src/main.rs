// Casca do OZ AI Studio: abre a janela com a tela infinita e expõe o motor (oz-ai-motor) para ela.
// Todo trabalho demorado (nvidia-smi, ligar o ComfyUI, downloads) roda fora da thread da tela.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use oz_ai_motor::{
    aria2, cerebro, cerebro_local, cofre, comfy, escuta, comfy_api, config::Config, download, geracao,
    loja, maquina, memoria, pasta_modelos, projetos, roteiro, tela, textos, voz,
};
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::process::Child;
use std::sync::Mutex;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, State};

#[derive(Default)]
struct Estado {
    /// O ComfyUI que o app ligou (para desligar ao fechar).
    comfy: Mutex<Option<Child>>,
    /// O motor de voz que o app ligou (para desligar ao fechar).
    voz: Mutex<Option<Child>>,
}

fn arquivo_config(app: &AppHandle) -> PathBuf {
    app.path()
        .app_config_dir()
        .unwrap_or_else(|_| PathBuf::from("."))
        .join("config.json")
}

fn ler_config(app: &AppHandle) -> Config {
    Config::ler(&arquivo_config(app))
}

fn comfy_da_config(c: &Config) -> Option<comfy::Config> {
    let mut cfg = comfy::localizar(c.pasta_comfy.as_deref()?, comfy::PORTA_PADRAO)?;
    cfg.pasta_modelos = c.pasta_modelos.clone();
    Some(cfg)
}

#[derive(Serialize)]
struct MaquinaParaTela {
    resumo: String,
    vram_mb: u64,
    ram_mb: u64,
}

#[tauri::command]
async fn maquina() -> MaquinaParaTela {
    let m = tauri::async_runtime::spawn_blocking(maquina::detectar)
        .await
        .unwrap_or(maquina::Maquina {
            placas: vec![],
            ram_mb: 0,
        });
    MaquinaParaTela {
        resumo: m.resumo(),
        vram_mb: m.vram_mb(),
        ram_mb: m.ram_mb,
    }
}

#[derive(Serialize)]
struct ConfigParaTela {
    pasta_comfy: Option<String>,
    pasta_modelos: Option<String>,
    aria2c: Option<String>,
    /// Pasta de modelos em uso (a escolhida ou a do ComfyUI).
    pasta_modelos_efetiva: Option<String>,
    comfy_achado: bool,
}

fn config_para_tela(c: &Config) -> ConfigParaTela {
    let cfg = comfy_da_config(c);
    let texto = |p: &Option<PathBuf>| p.as_ref().map(|p| p.display().to_string());
    ConfigParaTela {
        pasta_comfy: texto(&c.pasta_comfy),
        pasta_modelos: texto(&c.pasta_modelos),
        aria2c: texto(&c.aria2c),
        pasta_modelos_efetiva: cfg
            .as_ref()
            .map(|k| k.pasta_modelos_efetiva().display().to_string()),
        comfy_achado: cfg.is_some(),
    }
}

#[tauri::command]
fn config_ler(app: AppHandle) -> ConfigParaTela {
    config_para_tela(&ler_config(&app))
}

#[tauri::command]
fn config_salvar(
    app: AppHandle,
    pasta_comfy: Option<String>,
    pasta_modelos: Option<String>,
    aria2c: Option<String>,
) -> Result<ConfigParaTela, String> {
    let vazio_vira_nada = |s: Option<String>| {
        s.map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .map(PathBuf::from)
    };
    let c = Config {
        pasta_comfy: vazio_vira_nada(pasta_comfy),
        pasta_modelos: vazio_vira_nada(pasta_modelos),
        aria2c: vazio_vira_nada(aria2c),
        // Salvar a configuração do motor não muda o projeto aberto.
        projeto_atual: ler_config(&app).projeto_atual,
    };
    if let Some(p) = &c.pasta_comfy
        && comfy::localizar(p, comfy::PORTA_PADRAO).is_none()
    {
        return Err(format!(
            "Não achei o ComfyUI em {} (procurei o main.py).",
            p.display()
        ));
    }
    c.salvar(&arquivo_config(&app)).map_err(|e| e.to_string())?;
    Ok(config_para_tela(&c))
}

#[derive(Clone, Serialize)]
struct EventoComfy {
    fase: &'static str,
    detalhe: String,
}

fn avisar_comfy(app: &AppHandle, fase: &'static str, detalhe: impl Into<String>) {
    let _ = app.emit(
        "comfy",
        EventoComfy {
            fase,
            detalhe: detalhe.into(),
        },
    );
}

/// Liga o ComfyUI escondido e avisa a tela quando ficar pronto (evento "comfy").
#[tauri::command]
async fn comfy_ligar(app: AppHandle, estado: State<'_, Estado>) -> Result<(), String> {
    let Some(cfg) = comfy_da_config(&ler_config(&app)) else {
        avisar_comfy(&app, "erro", "Escolha a pasta do ComfyUI.");
        return Ok(());
    };
    let endereco = cfg.endereco();
    if let Some(e) = tauri::async_runtime::spawn_blocking({
        let end = endereco.clone();
        move || comfy_api::estado(&end)
    })
    .await
    .ok()
    .flatten()
    {
        avisar_comfy(&app, "pronto", format!("ComfyUI {}", e.versao));
        return Ok(());
    }
    {
        let mut guarda = estado.comfy.lock().map_err(|e| e.to_string())?;
        if guarda.is_none() {
            let log = app
                .path()
                .app_log_dir()
                .unwrap_or_else(|_| std::env::temp_dir())
                .join("comfyui.log");
            let _ = std::fs::create_dir_all(log.parent().unwrap_or(Path::new(".")));
            match cfg.ligar(&log) {
                Ok(filho) => *guarda = Some(filho),
                Err(e) => {
                    avisar_comfy(&app, "erro", format!("Não consegui ligar o ComfyUI: {e}"));
                    return Ok(());
                }
            }
        }
    }
    avisar_comfy(&app, "ligando", "Ligando o ComfyUI…");
    let pronto = tauri::async_runtime::spawn_blocking(move || {
        comfy_api::esperar_pronto(&endereco, Duration::from_secs(240))
    })
    .await
    .ok()
    .flatten();
    match pronto {
        Some(e) => avisar_comfy(&app, "pronto", format!("ComfyUI {}", e.versao)),
        None => avisar_comfy(
            &app,
            "erro",
            "O ComfyUI não respondeu em 4 minutos. Veja o comfyui.log.",
        ),
    }
    Ok(())
}

#[tauri::command]
async fn modelos_listar(app: AppHandle) -> Result<Vec<pasta_modelos::Arquivo>, String> {
    let Some(cfg) = comfy_da_config(&ler_config(&app)) else {
        return Ok(vec![]);
    };
    let pasta = cfg.pasta_modelos_efetiva();
    tauri::async_runtime::spawn_blocking(move || pasta_modelos::ler(&pasta))
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())
}

fn pasta_modelos_atual(app: &AppHandle) -> Result<PathBuf, String> {
    comfy_da_config(&ler_config(app))
        .map(|c| c.pasta_modelos_efetiva())
        .ok_or_else(|| "Escolha a pasta do ComfyUI primeiro.".to_string())
}

/// Move um modelo solto para a subpasta do tipo (a pessoa clicou em "Mover").
#[tauri::command]
async fn modelo_organizar(app: AppHandle, caminho: String, tipo: String) -> Result<String, String> {
    let raiz = pasta_modelos_atual(&app)?;
    tauri::async_runtime::spawn_blocking(move || pasta_modelos::organizar(&raiz, &caminho, &tipo))
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())
}

/// Tira o sufixo de cópia do nome (`.safetensors.1`), quando a pessoa clica em "Corrigir nome".
#[tauri::command]
async fn modelo_corrigir_nome(app: AppHandle, caminho: String) -> Result<String, String> {
    let raiz = pasta_modelos_atual(&app)?;
    tauri::async_runtime::spawn_blocking(move || pasta_modelos::corrigir_nome(&raiz, &caminho))
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())
}

#[derive(Clone, Serialize)]
struct EventoDownload {
    id: String,
    nome: String,
    progresso: Option<download::Progresso>,
    fim: Option<download::Fim>,
    /// Etapa em texto, para instalações que não são um download só (ex.: a voz).
    etapa: Option<String>,
}

fn pasta_dados(app: &AppHandle) -> Option<PathBuf> {
    app.path().app_data_dir().ok()
}

fn lugares_aria2(app: &AppHandle, c: &Config) -> aria2::Lugares {
    aria2::Lugares::desta_maquina(c.aria2c.clone(), pasta_dados(app))
}

#[derive(Serialize)]
struct EstadoAria2 {
    caminho: Option<String>,
    origem: Option<aria2::Origem>,
}

/// Qual aria2c o app vai usar (para mostrar no painel). Nada achado = instala no primeiro download.
#[tauri::command]
fn aria2_estado(app: AppHandle) -> EstadoAria2 {
    match aria2::localizar(&lugares_aria2(&app, &ler_config(&app))) {
        Some((p, o)) => EstadoAria2 {
            caminho: Some(p.display().to_string()),
            origem: Some(o),
        },
        None => EstadoAria2 {
            caminho: None,
            origem: None,
        },
    }
}

/// O aria2c a usar; sem nenhum no computador, instala a versão oficial (conferida) antes.
fn aria2_para_uso(lugares: &aria2::Lugares, dados: Option<&Path>) -> Result<PathBuf, String> {
    if let Some((p, _)) = aria2::localizar(lugares) {
        return Ok(p);
    }
    let dados = dados.ok_or("sem pasta de dados do app")?;
    aria2::instalar(dados).map_err(|e| format!("Não consegui instalar o aria2: {e}"))
}

/// Começa um download em segundo plano; o andamento chega à tela pelo evento "download".
#[tauri::command]
fn download_iniciar(
    app: AppHandle,
    id: String,
    url: String,
    tipo: String,
    nome: String,
) -> Result<(), String> {
    let c = ler_config(&app);
    let cfg = comfy_da_config(&c).ok_or("Escolha a pasta do ComfyUI antes de baixar.")?;
    if !pasta_modelos::SUBPASTAS.contains(&tipo.as_str()) {
        return Err(format!("Tipo de modelo desconhecido: {tipo}"));
    }
    if nome.contains(['/', '\\']) || nome.trim().is_empty() {
        return Err("Nome de arquivo inválido.".into());
    }
    let pasta = cfg.pasta_modelos_efetiva().join(&tipo);
    let lugares = lugares_aria2(&app, &c);
    let dados = pasta_dados(&app);
    std::thread::spawn(move || {
        let enviar = |progresso, fim| {
            let _ = app.emit(
                "download",
                EventoDownload {
                    id: id.clone(),
                    nome: nome.clone(),
                    progresso,
                    fim,
                    etapa: None,
                },
            );
        };
        let aria2c = match aria2_para_uso(&lugares, dados.as_deref()) {
            Ok(p) => p,
            Err(motivo) => {
                enviar(None, Some(download::Fim::Falhou { motivo }));
                return;
            }
        };
        let fim = download::baixar(&aria2c, &url, &pasta, &nome, |p| enviar(Some(p), None));
        enviar(None, Some(fim));
    });
    Ok(())
}

// ---------- Cérebro do chat ----------

fn dados_ou_erro(app: &AppHandle) -> Result<PathBuf, String> {
    pasta_dados(app).ok_or_else(|| "sem pasta de dados do app".to_string())
}

/// Pasta do projeto aberto. Por enquanto um só: Documentos\OZ AI Studio\Projetos\Novo projeto.
fn pasta_projetos(app: &AppHandle) -> PathBuf {
    app.path()
        .document_dir()
        .unwrap_or_else(|_| PathBuf::from("."))
        .join("OZ AI Studio")
        .join("Projetos")
}

/// Pasta do projeto aberto (o último escolhido na tela inicial; senão "Novo projeto").
fn pasta_projeto(app: &AppHandle) -> PathBuf {
    let nome = ler_config(app)
        .projeto_atual
        .unwrap_or_else(|| projetos::PADRAO.into());
    projetos::pasta(&pasta_projetos(app), &nome)
        .unwrap_or_else(|| pasta_projetos(app).join(projetos::PADRAO))
}

#[tauri::command]
async fn projetos_listar(app: AppHandle) -> Vec<projetos::Resumo> {
    let raiz = pasta_projetos(&app);
    tauri::async_runtime::spawn_blocking(move || projetos::listar(&raiz))
        .await
        .unwrap_or_default()
}

fn abrir_projeto(app: &AppHandle, nome: &str) -> Result<(), String> {
    if projetos::pasta(&pasta_projetos(app), nome).is_none() {
        return Err("Projeto não encontrado.".into());
    }
    let mut c = ler_config(app);
    c.projeto_atual = Some(nome.to_string());
    c.salvar(&arquivo_config(app)).map_err(|e| e.to_string())
}

/// Cria um projeto e já o deixa aberto. Devolve o nome final (repetido ganha " 2"…).
#[tauri::command]
fn projeto_criar(app: AppHandle, nome: String) -> Result<String, String> {
    let nome = projetos::criar(&pasta_projetos(&app), &nome).map_err(|e| e.to_string())?;
    abrir_projeto(&app, &nome)?;
    Ok(nome)
}

#[tauri::command]
fn projeto_abrir(app: AppHandle, nome: String) -> Result<(), String> {
    abrir_projeto(&app, &nome)
}

/// Chave guardada? Devolve só o começo e o fim dela.
#[tauri::command]
fn chave_estado(app: AppHandle, provedor: Option<cerebro::Provedor>) -> Option<String> {
    let p = provedor.unwrap_or(cerebro::Provedor::Anthropic);
    cofre::ler_de(p, &dados_ou_erro(&app).ok()?).map(|c| cofre::mascarar_de(p, &c))
}

#[tauri::command]
fn chave_salvar(
    app: AppHandle,
    chave: String,
    provedor: Option<cerebro::Provedor>,
) -> Result<String, String> {
    let p = provedor.unwrap_or(cerebro::Provedor::Anthropic);
    if !cofre::parece_chave_de(p, &chave) {
        return Err(match p {
            cerebro::Provedor::Anthropic => {
                "Isso não parece uma chave de API da Anthropic (começa com sk-ant-)."
            }
            cerebro::Provedor::Deepseek => {
                "Isso não parece uma chave de API da DeepSeek (começa com sk-)."
            }
        }
        .into());
    }
    cofre::salvar_de(p, &dados_ou_erro(&app)?, &chave)?;
    Ok(cofre::mascarar_de(p, &chave))
}

#[tauri::command]
fn chave_apagar(app: AppHandle, provedor: Option<cerebro::Provedor>) -> Result<(), String> {
    cofre::apagar_de(
        provedor.unwrap_or(cerebro::Provedor::Anthropic),
        &dados_ou_erro(&app)?,
    )
}

#[derive(Serialize)]
struct ModeloParaTela {
    id: cerebro::Modelo,
    nome: &'static str,
    descricao: &'static str,
    provedor: cerebro::Provedor,
}

#[tauri::command]
fn chat_modelos() -> Vec<ModeloParaTela> {
    cerebro::Modelo::TODOS
        .iter()
        .map(|m| ModeloParaTela {
            id: *m,
            nome: m.nome(),
            descricao: m.descricao(),
            provedor: m.provedor(),
        })
        .collect()
}

#[derive(Serialize)]
struct Projeto {
    pasta: String,
    memoria: String,
}

#[tauri::command]
async fn projeto_info(app: AppHandle) -> Result<Projeto, String> {
    let pasta = pasta_projeto(&app);
    let memoria = tauri::async_runtime::spawn_blocking({
        let p = pasta.clone();
        move || memoria::ler_ou_criar(&p)
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| e.to_string())?;
    Ok(Projeto {
        pasta: pasta.display().to_string(),
        memoria,
    })
}

#[derive(Clone, Serialize)]
struct EventoChat {
    id: String,
    /// Pedaço de texto que acabou de chegar.
    texto: Option<String>,
    /// Nome do modelo que respondeu (no fim).
    modelo: Option<String>,
    fim: bool,
    erro: Option<String>,
}

fn nome_do_modelo(id: &str) -> String {
    cerebro::Modelo::TODOS
        .iter()
        .find(|m| m.id() == id)
        .map(|m| m.nome().to_string())
        .unwrap_or_else(|| format!("IA local · {id}"))
}

/// Modelos instalados no Ollama (IA local). Vazio = Ollama fechado ou sem modelos.
#[tauri::command]
async fn chat_locais() -> Vec<String> {
    tauri::async_runtime::spawn_blocking(|| {
        cerebro_local::garantir_ligado(cerebro_local::ENDERECO_PADRAO);
        cerebro_local::modelos(cerebro_local::ENDERECO_PADRAO)
    })
    .await
    .unwrap_or_default()
}

/// Envia a conversa ao Claude. A resposta chega aos poucos pelo evento "chat"; depois a conversa
/// é anotada no conversa.md e a memória (projeto.md) é atualizada em segundo plano (evento "memoria").
// Cada argumento vem da tela (comando do Tauri); agrupar só para o lint não ajudaria a ler.
#[allow(clippy::too_many_arguments)]
#[tauri::command]
fn chat_enviar(
    app: AppHandle,
    id: String,
    modelo: cerebro::Modelo,
    modelo_local: Option<String>,
    mensagens: Vec<cerebro::Mensagem>,
    tela: String,
    arquivos_tela: Vec<Option<String>>,
    quando: String,
    opcoes: Option<geracao::Opcoes>,
) -> Result<(), String> {
    let opcoes = opcoes.unwrap_or_default();
    // Com IA local (Ollama) não precisa de chave; com o Claude ou a DeepSeek, a da conta certa.
    let provedor = modelo.provedor();
    let url = provedor.url();
    let chave = match &modelo_local {
        Some(_) => None,
        None => Some(
            cofre::ler_de(provedor, &dados_ou_erro(&app)?).ok_or(match provedor {
                cerebro::Provedor::Anthropic => "Cadastre sua chave de API da Anthropic primeiro.",
                cerebro::Provedor::Deepseek => "Cadastre sua chave de API da DeepSeek primeiro.",
            })?,
        ),
    };
    let pasta = pasta_projeto(&app);
    std::thread::spawn(move || {
        let avisar =
            |texto: Option<String>, modelo: Option<String>, fim: bool, erro: Option<String>| {
                let _ = app.emit(
                    "chat",
                    EventoChat {
                        id: id.clone(),
                        texto,
                        modelo,
                        fim,
                        erro,
                    },
                );
            };
        let mem = memoria::ler_ou_criar(&pasta).unwrap_or_default();
        let sistema = memoria::prompt_sistema(&mem, &tela);
        let resposta = match (&modelo_local, &chave) {
            (Some(local), _) => {
                cerebro_local::garantir_ligado(cerebro_local::ENDERECO_PADRAO);
                let pedido = cerebro_local::montar_pedido(
                    local,
                    &sistema,
                    &mensagens,
                    Some(&cerebro::ferramentas()),
                    true,
                );
                cerebro_local::conversar(cerebro_local::ENDERECO_PADRAO, &pedido, |t| {
                    avisar(Some(t.to_string()), None, false, None)
                })
            }
            (None, Some(chave)) => {
                let pedido = cerebro::com_ferramentas(cerebro::montar_pedido(
                    modelo, &sistema, &mensagens, true,
                ));
                cerebro::conversar(url, chave, &pedido, |t| {
                    avisar(Some(t.to_string()), None, false, None)
                })
            }
            (None, None) => Err("sem chave".into()),
        };
        let resposta = match resposta {
            Ok(r) => r,
            Err(e) => {
                avisar(None, None, true, Some(e));
                return;
            }
        };
        let nome = nome_do_modelo(if resposta.modelo.is_empty() {
            modelo.id()
        } else {
            &resposta.modelo
        });
        // Pedidos de imagem: começam já, cada um no seu bloco na tela.
        let mut anotacoes = Vec::new();
        for chamada in &resposta.ferramentas {
            if chamada.nome == "escrever_roteiro" {
                match roteiro::validar_pedido(chamada.entrada.as_ref()) {
                    Ok(r) => {
                        let _ = roteiro::salvar(&pasta, &r);
                        anotacoes.push(r.anotacao());
                        if resposta.texto.trim().is_empty() {
                            avisar(
                                Some(format!("Roteiro \"{}\" na tela.", r.titulo)),
                                None,
                                false,
                                None,
                            );
                        }
                        let _ = app.emit("roteiro", r);
                    }
                    Err(e) => avisar(
                        Some(format!("\n(Não consegui montar o roteiro: {e})")),
                        None,
                        false,
                        None,
                    ),
                }
                continue;
            }
            if chamada.nome == "escrever_textos" {
                match textos::validar_pedido(chamada.entrada.as_ref()) {
                    Ok(t) => {
                        let _ = textos::salvar(&pasta, &t);
                        anotacoes.push(t.anotacao());
                        if resposta.texto.trim().is_empty() {
                            avisar(
                                Some(format!("\"{}\" na tela.", t.titulo_do_bloco())),
                                None,
                                false,
                                None,
                            );
                        }
                        let _ = app.emit(
                            "textos",
                            EventoTextos {
                                titulo: t.titulo_do_bloco(),
                                texto: t.texto_do_bloco(),
                            },
                        );
                    }
                    Err(e) => avisar(
                        Some(format!("\n(Não consegui montar o texto: {e})")),
                        None,
                        false,
                        None,
                    ),
                }
                continue;
            }
            let pedido = match chamada.nome.as_str() {
                "gerar_imagem" => {
                    geracao::validar_pedido_imagem(chamada.entrada.as_ref()).map(Pedido::Imagem)
                }
                "gerar_video" => {
                    geracao::validar_pedido_video(chamada.entrada.as_ref()).map(Pedido::Video)
                }
                "gerar_musica" => {
                    geracao::validar_pedido_musica(chamada.entrada.as_ref()).map(Pedido::Musica)
                }
                "gerar_voz" => voz::validar_pedido(chamada.entrada.as_ref()).map(Pedido::Voz),
                _ => continue,
            };
            match pedido {
                Ok(p) => {
                    if resposta.texto.trim().is_empty() {
                        avisar(
                            Some(format!("Gerando \"{}\"…", p.titulo())),
                            None,
                            false,
                            None,
                        );
                    }
                    anotacoes.push(p.anotacao());
                    // Quantidade e esforço: o pedido manda; se não disser, vale o que está na tela.
                    let op = p.opcoes(opcoes);
                    for titulo in geracao::titulos_da_serie(p.titulo(), op.quantidade) {
                        let _ = gerar_na_tela(
                            app.clone(),
                            p.clone().com_titulo(titulo),
                            pasta.clone(),
                            arquivos_tela.clone(),
                            op.esforco,
                        );
                    }
                }
                Err(e) => avisar(
                    Some(format!("\n(Não consegui pedir: {e})")),
                    None,
                    false,
                    None,
                ),
            }
        }
        avisar(None, Some(nome.clone()), true, None);

        // Histórico e memória: depois da resposta, sem segurar a tela.
        let pergunta = mensagens
            .iter()
            .rev()
            .find(|m| m.papel == cerebro::Papel::Pessoa)
            .map(|m| m.texto.clone())
            .unwrap_or_default();
        let _ = memoria::anotar_conversa(&pasta, &quando, "Pessoa", &pergunta);
        let texto_ia = [resposta.texto.trim().to_string(), anotacoes.join("\n")]
            .join("\n")
            .trim()
            .to_string();
        let _ = memoria::anotar_conversa(&pasta, &quando, &nome, &texto_ia);
        let pedido_mem = memoria::pedido_atualizar(&mem, &pergunta, &texto_ia);
        let nova = match (&modelo_local, &chave) {
            (Some(local), _) => cerebro_local::perguntar(
                cerebro_local::ENDERECO_PADRAO,
                &cerebro_local::de_pedido_anthropic(local, &pedido_mem),
            ),
            (None, Some(chave)) => cerebro::perguntar(
                url,
                chave,
                &cerebro::para_provedor(provedor, pedido_mem.clone()),
            ),
            (None, None) => Err("sem chave".into()),
        };
        if let Ok(nova) = nova
            && memoria::memoria_valida(&nova)
            && memoria::salvar_memoria(&pasta, &nova).is_ok()
        {
            let _ = app.emit("memoria", nova);
        }
    });
    Ok(())
}

/// Textos prontos para a tela: vira uma nota.
#[derive(Clone, Serialize)]
struct EventoTextos {
    titulo: String,
    texto: String,
}

// ---------- Geração de imagem pedida pelo chat ----------

#[derive(Clone)]
enum Pedido {
    Imagem(geracao::PedidoImagem),
    Video(geracao::PedidoVideo),
    Musica(geracao::PedidoMusica),
    Voz(voz::PedidoVoz),
}

impl Pedido {
    /// Quantidade e esforço deste pedido (música e voz: sempre uma, sem esforço).
    fn opcoes(&self, tela: geracao::Opcoes) -> geracao::Opcoes {
        match self {
            Pedido::Imagem(p) => geracao::resolver_opcoes(p.quantidade, p.esforco, tela),
            Pedido::Video(p) => geracao::resolver_opcoes(p.quantidade, p.esforco, tela),
            Pedido::Musica(_) | Pedido::Voz(_) => geracao::Opcoes::default(),
        }
    }

    fn com_titulo(mut self, t: String) -> Self {
        match &mut self {
            Pedido::Imagem(p) => p.titulo = t,
            Pedido::Video(p) => p.titulo = t,
            Pedido::Musica(p) => p.titulo = t,
            Pedido::Voz(p) => p.titulo = t,
        }
        self
    }

    fn titulo(&self) -> &str {
        match self {
            Pedido::Imagem(p) => &p.titulo,
            Pedido::Video(p) => &p.titulo,
            Pedido::Musica(p) => &p.titulo,
            Pedido::Voz(p) => &p.titulo,
        }
    }

    fn descricao(&self) -> &str {
        match self {
            Pedido::Imagem(p) => &p.descricao,
            Pedido::Video(p) => &p.descricao,
            Pedido::Musica(p) => &p.estilo,
            Pedido::Voz(p) => &p.texto,
        }
    }

    fn anotacao(&self) -> String {
        match self {
            Pedido::Imagem(p) => format!("[gerou imagem: {} — {}]", p.titulo, p.descricao),
            Pedido::Video(p) => format!(
                "[gerou vídeo de {} s: {} — {}{}]",
                p.segundos,
                p.titulo,
                p.descricao,
                p.bloco_inicial
                    .map(|n| format!(" (a partir do bloco [{n}])"))
                    .unwrap_or_default()
            ),
            Pedido::Musica(p) => format!(
                "[gerou música de {} s: {} — estilo: {}; letra: {}]",
                p.segundos,
                p.titulo,
                p.estilo,
                if p.letra.trim().is_empty() {
                    "instrumental"
                } else {
                    p.letra.trim()
                }
            ),
            Pedido::Voz(p) => format!("[gerou narração: {} — \"{}\"]", p.titulo, p.texto),
        }
    }
}

#[derive(Clone, Serialize)]
struct EventoGeracao {
    id: String,
    titulo: String,
    /// O pedido usado (inglês), guardado no bloco para "Variar" depois.
    descricao: String,
    /// "imagem", "video" ou "audio".
    tipo: &'static str,
    /// "gerando", "pronto" ou "erro".
    estado: &'static str,
    arquivo: Option<String>,
    detalhe: Option<String>,
}

fn arquivos_presentes(modelos: &Path, lista: &[(&str, &str)]) -> bool {
    lista
        .iter()
        .all(|(pasta, nome)| modelos.join(pasta).join(nome).is_file())
}

/// Leva uma imagem do projeto para a pasta `input` do ComfyUI (o LoadImage lê de lá).
fn imagem_para_comfy(
    cfg: &comfy::Config,
    pasta_projeto: &Path,
    relativo: &str,
) -> Result<String, String> {
    let origem = pasta_projeto.join(relativo);
    let nome = tela::nome_seguro(relativo);
    let ext = nome.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
    if !["png", "jpg", "jpeg", "webp"].contains(&ext.as_str()) {
        return Err("o bloco escolhido não é uma imagem".into());
    }
    let destino = cfg.pasta_comfy.join("input").join("oz");
    std::fs::create_dir_all(&destino).map_err(|e| e.to_string())?;
    std::fs::copy(&origem, destino.join(&nome))
        .map_err(|e| format!("não achei a imagem do bloco: {e}"))?;
    Ok(format!("oz/{nome}"))
}

/// Liga o motor de voz se ainda não estiver respondendo (o servidor fica ligado até o app fechar).
fn garantir_voz(app: &AppHandle) -> Result<(), String> {
    if voz::pronto(&voz::endereco()) {
        return Ok(());
    }
    let dados = dados_ou_erro(app)?;
    let pastas = voz::Pastas::em(&dados);
    if !pastas.instalado() {
        return Err("Instale a voz (Chatterbox) na Loja de modelos (botão Modelos).".into());
    }
    let script = app
        .path()
        .resolve("voz/servidor_voz.py", tauri::path::BaseDirectory::Resource)
        .map_err(|e| e.to_string())?;
    let modelos_voz = pasta_modelos_atual(app)?.join("voz");
    {
        let estado = app.state::<Estado>();
        let mut guarda = estado.voz.lock().map_err(|e| e.to_string())?;
        let rodando = guarda
            .as_mut()
            .is_some_and(|f| matches!(f.try_wait(), Ok(None)));
        if !rodando {
            let (prog, args) = voz::comando_servidor(&pastas, &script, &modelos_voz);
            let log = app
                .path()
                .app_log_dir()
                .unwrap_or_else(|_| std::env::temp_dir())
                .join("voz.log");
            let _ = std::fs::create_dir_all(log.parent().unwrap_or(Path::new(".")));
            let saida = std::fs::File::create(&log).map_err(|e| e.to_string())?;
            let mut cmd = std::process::Command::new(prog);
            cmd.args(args)
                .stdin(std::process::Stdio::null())
                .stdout(saida.try_clone().map_err(|e| e.to_string())?)
                .stderr(saida);
            comfy::esconder_janela(&mut cmd);
            *guarda = Some(
                cmd.spawn()
                    .map_err(|e| format!("Não consegui ligar o motor de voz: {e}"))?,
            );
        }
    }
    let inicio = std::time::Instant::now();
    while inicio.elapsed() < Duration::from_secs(180) {
        if voz::pronto(&voz::endereco()) {
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(500));
    }
    Err("O motor de voz não respondeu em 3 minutos. Veja o voz.log.".into())
}

/// Narração pelo motor de voz; o áudio vai para a pasta do projeto.
fn narrar(
    app: &AppHandle,
    p: &voz::PedidoVoz,
    pasta_projeto: &Path,
    arquivos_tela: &[Option<String>],
) -> Result<String, String> {
    garantir_voz(app)?;
    let referencia = match p.bloco_voz {
        None => None,
        Some(n) => {
            let rel = arquivos_tela
                .get((n as usize).wrapping_sub(1))
                .cloned()
                .flatten()
                .ok_or(format!("o bloco [{n}] não tem áudio guardado"))?;
            Some(pasta_projeto.join(rel))
        }
    };
    let temp = dados_ou_erro(app)?.join("voz").join("ultima.wav");
    voz::falar(
        &voz::endereco(),
        &p.texto,
        &p.idioma,
        referencia.as_deref(),
        p.emocao,
        &temp,
    )?;
    let conteudo = std::fs::read(&temp).map_err(|e| e.to_string())?;
    tela::guardar_arquivo(pasta_projeto, &format!("{}.wav", p.titulo), &conteudo)
}

/// Começa a geração em segundo plano e devolve o identificador dela (o mesmo dos eventos "geracao").
fn gerar_na_tela(
    app: AppHandle,
    pedido: Pedido,
    pasta_projeto: PathBuf,
    arquivos_tela: Vec<Option<String>>,
    esforco: geracao::Esforco,
) -> String {
    let id = format!(
        "ger-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    );
    let tipo = match pedido {
        Pedido::Imagem(_) => "imagem",
        Pedido::Video(_) => "video",
        Pedido::Musica(_) | Pedido::Voz(_) => "audio",
    };
    let descricao = pedido.descricao().to_string();
    let id_devolvido = id.clone();
    let avisar = {
        let app = app.clone();
        let titulo = pedido.titulo().to_string();
        move |estado, arquivo, detalhe| {
            let _ = app.emit(
                "geracao",
                EventoGeracao {
                    id: id.clone(),
                    titulo: titulo.clone(),
                    descricao: descricao.clone(),
                    tipo,
                    estado,
                    arquivo,
                    detalhe,
                },
            );
        }
    };
    avisar("gerando", None, None);
    std::thread::spawn(move || {
        let resultado = (|| -> Result<String, String> {
            if let Pedido::Voz(p) = &pedido {
                return narrar(&app, p, &pasta_projeto, &arquivos_tela);
            }
            let cfg = comfy_da_config(&ler_config(&app))
                .ok_or("Escolha a pasta do ComfyUI no painel Motor.")?;
            let modelos = cfg.pasta_modelos_efetiva();
            if comfy_api::estado(&cfg.endereco()).is_none() {
                return Err("O ComfyUI está desligado. Ligue no painel Motor.".into());
            }
            // Nanossegundos: versões pedidas juntas saem com sementes diferentes.
            let semente = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| (d.as_nanos() % (1u128 << 53)) as u64)
                .unwrap_or(1);
            let (fluxo, nome, limite) = match &pedido {
                Pedido::Imagem(p) => {
                    let tem_z = arquivos_presentes(&modelos, &geracao::Z_IMAGE_ARQUIVOS);
                    let tem_klein = arquivos_presentes(&modelos, &geracao::FLUX2_KLEIN_ARQUIVOS);
                    // Com referência (personagem fixo) só o Klein serve; sem, o Z-Image (ou o
                    // Klein, se for o único instalado).
                    let fluxo = if !p.referencias.is_empty() || !tem_z {
                        if !tem_klein {
                            return Err(if p.referencias.is_empty() {
                                "Instale o Z-Image Turbo na Loja de modelos (botão Modelos)."
                            } else {
                                "Para manter o personagem, instale o FLUX.2 Klein 4B na Loja de modelos (botão Modelos)."
                            }
                            .into());
                        }
                        let mut refs = Vec::new();
                        for n in &p.referencias {
                            let rel = arquivos_tela
                                .get((*n as usize).wrapping_sub(1))
                                .cloned()
                                .flatten()
                                .ok_or(format!("o bloco [{n}] não tem imagem guardada"))?;
                            refs.push(imagem_para_comfy(&cfg, &pasta_projeto, &rel)?);
                        }
                        let refs: Vec<&str> = refs.iter().map(String::as_str).collect();
                        geracao::fluxo_flux2_klein_com(
                            &p.descricao,
                            p.proporcao,
                            esforco,
                            semente,
                            &refs,
                            "OZ",
                        )
                    } else {
                        geracao::fluxo_z_image_com(
                            &p.descricao,
                            p.proporcao,
                            esforco,
                            semente,
                            "OZ",
                        )
                    };
                    (fluxo, format!("{}.png", p.titulo), Duration::from_secs(900))
                }
                Pedido::Video(p) => {
                    if !arquivos_presentes(&modelos, &geracao::WAN_5B_ARQUIVOS) {
                        return Err(
                            "Instale o Wan 2.2 5B na Loja de modelos (botão Modelos).".into()
                        );
                    }
                    let inicial = match p.bloco_inicial {
                        None => None,
                        Some(n) => {
                            let rel = arquivos_tela
                                .get((n as usize).wrapping_sub(1))
                                .cloned()
                                .flatten()
                                .ok_or(format!("o bloco [{n}] não tem imagem guardada"))?;
                            Some(imagem_para_comfy(&cfg, &pasta_projeto, &rel)?)
                        }
                    };
                    (
                        geracao::fluxo_wan_5b_com(
                            &p.descricao,
                            p.proporcao,
                            esforco,
                            p.segundos,
                            semente,
                            inicial.as_deref(),
                            "OZ",
                        ),
                        format!("{}.mp4", p.titulo),
                        Duration::from_secs(3600),
                    )
                }
                Pedido::Voz(_) => return Err("voz vai pelo motor de voz".into()),
                Pedido::Musica(p) => {
                    if !arquivos_presentes(&modelos, &geracao::ACE_STEP_ARQUIVOS) {
                        return Err(
                            "Instale o ACE-Step 1.5 Turbo na Loja de modelos (botão Modelos)."
                                .into(),
                        );
                    }
                    (
                        geracao::fluxo_ace_step(
                            &p.estilo, &p.letra, p.segundos, p.bpm, &p.idioma, semente, "OZ",
                        ),
                        format!("{}.mp3", p.titulo),
                        Duration::from_secs(1800),
                    )
                }
            };
            let arquivos = geracao::gerar(&cfg.endereco(), &fluxo, "oz-ai-studio", limite)?;
            let (_, conteudo) = arquivos.into_iter().next().ok_or("terminou sem arquivo")?;
            tela::guardar_arquivo(&pasta_projeto, &nome, &conteudo)
        })();
        match resultado {
            Ok(rel) => avisar("pronto", Some(rel), None),
            Err(e) => avisar("erro", None, Some(e)),
        }
    });
    id_devolvido
}

/// Ação direta num bloco da tela, sem o chat: "animar" uma imagem (vídeo a partir dela) ou "variar"
/// (mesma descrição, outra semente). Devolve o identificador da geração.
#[tauri::command]
fn gerar_a_partir(
    app: AppHandle,
    acao: String,
    arquivo: Option<String>,
    descricao: Option<String>,
    titulo: String,
    proporcao: geracao::Proporcao,
) -> Result<String, String> {
    let pasta = pasta_projeto(&app);
    let titulo: String = titulo.trim().chars().take(70).collect();
    let pedido = match acao.as_str() {
        "animar" => {
            let arquivo = arquivo.ok_or("Este bloco não tem imagem guardada.")?;
            let extra = descricao.unwrap_or_default();
            let descricao = if extra.trim().is_empty() {
                "subtle natural motion, gentle slow camera push-in, cinematic lighting, high detail"
                    .to_string()
            } else {
                format!("{}, cinematic, natural motion", extra.trim())
            };
            let p = geracao::PedidoVideo {
                descricao,
                proporcao,
                segundos: 3,
                titulo: format!("{titulo} (animado)"),
                bloco_inicial: Some(1),
                quantidade: None,
                esforco: None,
            };
            return Ok(gerar_na_tela(
                app,
                Pedido::Video(p),
                pasta,
                vec![Some(arquivo)],
                geracao::Esforco::Normal,
            ));
        }
        "variar" => Pedido::Imagem(geracao::PedidoImagem {
            descricao: descricao
                .filter(|d| !d.trim().is_empty())
                .ok_or("Este bloco não tem a descrição usada.")?,
            proporcao,
            titulo: format!("{titulo} (variação)"),
            referencias: vec![],
            quantidade: None,
            esforco: None,
        }),
        _ => return Err("ação desconhecida".into()),
    };
    Ok(gerar_na_tela(
        app,
        pedido,
        pasta,
        vec![],
        geracao::Esforco::Normal,
    ))
}

// ---------- Tela do projeto ----------

#[tauri::command]
async fn tela_ler(app: AppHandle) -> Option<String> {
    let pasta = pasta_projeto(&app);
    tauri::async_runtime::spawn_blocking(move || tela::ler(&pasta))
        .await
        .ok()
        .flatten()
}

#[tauri::command]
async fn tela_salvar(app: AppHandle, json: String) -> Result<(), String> {
    let pasta = pasta_projeto(&app);
    tauri::async_runtime::spawn_blocking(move || tela::salvar(&pasta, &json))
        .await
        .map_err(|e| e.to_string())?
}

/// Guarda uma cópia de um arquivo solto na tela. O conteúdo vem cru (sem virar JSON, rápido
/// mesmo para vídeos) e o nome vem no cabeçalho `x-nome`.
#[tauri::command]
async fn arquivo_guardar(
    app: AppHandle,
    request: tauri::ipc::Request<'_>,
) -> Result<String, String> {
    let tauri::ipc::InvokeBody::Raw(conteudo) = request.body() else {
        return Err("conteúdo do arquivo não veio".into());
    };
    let nome = request
        .headers()
        .get("x-nome")
        .and_then(|v| v.to_str().ok())
        .map(tela::decodificar_nome)
        .unwrap_or_else(|| "arquivo".into());
    let conteudo = conteudo.clone();
    let pasta = pasta_projeto(&app);
    tauri::async_runtime::spawn_blocking(move || tela::guardar_arquivo(&pasta, &nome, &conteudo))
        .await
        .map_err(|e| e.to_string())?
}

// ---------- Mensagem de voz do chat ----------

/// Transcritor já carregado (abrir o modelo demora; fica na memória enquanto o app está aberto).
static TRANSCRITOR: Mutex<Option<std::sync::Arc<dyn oz_ai_motor::filmcraft_speech::Transcriber>>> =
    Mutex::new(None);

/// Pastas onde procurar o modelo de fala: a do app e a do OZ Vídeo (reaproveita o que já baixou).
fn pastas_escuta(app: &AppHandle) -> Vec<PathBuf> {
    let mut v = Vec::new();
    if let Some(d) = pasta_dados(app) {
        v.push(d.join("modelos-fala"));
    }
    if let Ok(a) = std::env::var("APPDATA") {
        v.push(PathBuf::from(a).join("oz-video").join("modelos"));
    }
    v
}

/// Progresso do download do modelo de fala (só na primeira vez).
#[derive(Clone, Serialize)]
struct ProgressoEscuta {
    feito: u64,
    total: u64,
}

/// Mensagem de voz → texto. O WAV chega cru (sem virar JSON). Na primeira vez baixa o modelo de
/// fala (avisa pelo evento "escuta"). Tudo fora da thread da tela.
#[tauri::command]
async fn voz_transcrever(app: AppHandle, request: tauri::ipc::Request<'_>) -> Result<String, String> {
    let tauri::ipc::InvokeBody::Raw(wav) = request.body() else {
        return Err("o áudio gravado não veio".into());
    };
    let wav = wav.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let audio = escuta::ler_wav(&wav)?;
        let pronto = TRANSCRITOR.lock().map_err(|e| e.to_string())?.clone();
        let tr = match pronto {
            Some(t) => t,
            None => {
                let pastas = pastas_escuta(&app);
                let (pasta, id) = match escuta::achar_modelo(&pastas) {
                    Some(achado) => achado,
                    None => {
                        let pasta = pastas.first().cloned().ok_or("sem pasta de dados do app")?;
                        escuta::baixar_padrao(&pasta, |feito, total| {
                            let _ = app.emit("escuta", ProgressoEscuta { feito, total });
                            true
                        })?;
                        (pasta, escuta::MODELO_PADRAO)
                    }
                };
                let t = escuta::carregar(&pasta, id)?;
                *TRANSCRITOR.lock().map_err(|e| e.to_string())? = Some(t.clone());
                t
            }
        };
        escuta::transcrever(tr.as_ref(), &audio, Some("pt"))
    })
    .await
    .map_err(|e| e.to_string())?
}

// ---------- Loja de modelos ----------

#[derive(Serialize)]
struct ItemLoja {
    pacote: loja::Pacote,
    tamanho_mb: u64,
    situacao: loja::NaMaquina,
}

#[tauri::command]
async fn loja_listar(app: AppHandle) -> Result<Vec<ItemLoja>, String> {
    let pasta = pasta_modelos_atual(&app)?;
    let dados = pasta_dados(&app);
    tauri::async_runtime::spawn_blocking(move || {
        let m = maquina::detectar();
        let no_ollama = cerebro_local::modelos(cerebro_local::ENDERECO_PADRAO);
        loja::situacao(&pasta, &m)
            .into_iter()
            .map(|(p, mut s)| {
                if let Some(modelo) = p.modelo_ollama() {
                    s.instalado = cerebro_local::tem_modelo(&no_ollama, modelo);
                    s.faltam_mb = if s.instalado { 0 } else { p.tamanho_mb() };
                }
                if p.instalador.as_deref() == Some("chatterbox") {
                    s.instalado = dados
                        .as_deref()
                        .is_some_and(|d| voz::Pastas::em(d).instalado());
                    s.faltam_mb = if s.instalado { 0 } else { p.tamanho_mb() };
                }
                (p, s)
            })
            .map(|(p, s)| ItemLoja {
                tamanho_mb: p.tamanho_mb(),
                pacote: p,
                situacao: s,
            })
            .collect()
    })
    .await
    .map_err(|e| e.to_string())
}

/// Baixa, um por vez, os arquivos que faltam de um pacote da Loja. Cada arquivo aparece na fila
/// de downloads (evento "download") e cai direto na subpasta certa.
#[tauri::command]
fn loja_instalar(app: AppHandle, id: String) -> Result<(), String> {
    let pasta = pasta_modelos_atual(&app)?;
    let pacote = loja::catalogo()
        .into_iter()
        .find(|p| p.id == id)
        .ok_or("Pacote não encontrado.")?;
    // IA local: o próprio Ollama baixa e guarda o modelo.
    if let Some(modelo) = pacote.modelo_ollama().map(str::to_string) {
        let id_fila = format!("{}:ollama", pacote.id);
        let nome = pacote.nome.clone();
        std::thread::spawn(move || {
            let enviar = |porcento: u8, etapa: Option<String>, fim: Option<download::Fim>| {
                let _ = app.emit(
                    "download",
                    EventoDownload {
                        id: id_fila.clone(),
                        nome: nome.clone(),
                        progresso: Some(download::Progresso {
                            baixado_mb: 0.0,
                            total_mb: 0.0,
                            porcento,
                            velocidade_mb_s: 0.0,
                            restante_s: None,
                        }),
                        fim,
                        etapa,
                    },
                );
            };
            let r = cerebro_local::baixar(cerebro_local::ENDERECO_PADRAO, &modelo, |p, etapa| {
                enviar(p, Some(etapa.to_string()), None)
            });
            match r {
                Ok(()) => enviar(100, Some("Pronto".into()), Some(download::Fim::Concluido)),
                Err(motivo) => enviar(0, None, Some(download::Fim::Falhou { motivo })),
            }
        });
        return Ok(());
    }
    if pacote.instalador.as_deref() == Some("chatterbox") {
        let pastas = voz::Pastas::em(&dados_ou_erro(&app)?);
        let id_fila = format!("{}:instalacao", pacote.id);
        let modelos_voz = pasta.join("voz");
        let lugares = lugares_aria2(&app, &ler_config(&app));
        let dados = pasta_dados(&app);
        std::thread::spawn(move || {
            let enviar = |porcento: u8, etapa: Option<String>, fim: Option<download::Fim>| {
                let progresso = Some(download::Progresso {
                    baixado_mb: 0.0,
                    total_mb: 0.0,
                    porcento,
                    velocidade_mb_s: 0.0,
                    restante_s: None,
                });
                let _ = app.emit(
                    "download",
                    EventoDownload {
                        id: id_fila.clone(),
                        nome: "Voz (Chatterbox)".into(),
                        progresso,
                        fim,
                        etapa,
                    },
                );
            };
            let r = aria2_para_uso(&lugares, dados.as_deref()).and_then(|aria2c| {
                voz::instalar(&pastas, &aria2c, &modelos_voz, |i, n, t| {
                    enviar(
                        ((i - 1) * 100 / n) as u8,
                        Some(format!("Passo {i} de {n}: {t}")),
                        None,
                    )
                })
            });
            match r {
                Ok(()) => enviar(100, Some("Pronto".into()), Some(download::Fim::Concluido)),
                Err(motivo) => enviar(0, None, Some(download::Fim::Falhou { motivo })),
            }
        });
        return Ok(());
    }
    let c = ler_config(&app);
    let lugares = lugares_aria2(&app, &c);
    let dados = pasta_dados(&app);
    std::thread::spawn(move || {
        let presentes = pasta_modelos::ler(&pasta).unwrap_or_default();
        let faltam = loja::na_maquina(&pacote, &maquina::detectar(), &presentes).faltam;
        for a in faltam {
            let id_arq = format!("{}:{}", pacote.id, a.nome);
            let enviar = |progresso, fim| {
                let _ = app.emit(
                    "download",
                    EventoDownload {
                        id: id_arq.clone(),
                        nome: a.nome.clone(),
                        progresso,
                        fim,
                        etapa: None,
                    },
                );
            };
            let aria2c = match aria2_para_uso(&lugares, dados.as_deref()) {
                Ok(p) => p,
                Err(motivo) => {
                    enviar(None, Some(download::Fim::Falhou { motivo }));
                    return;
                }
            };
            let fim = download::baixar(&aria2c, &a.url, &pasta.join(&a.pasta), &a.nome, |p| {
                enviar(Some(p), None)
            });
            let falhou = matches!(fim, download::Fim::Falhou { .. });
            enviar(None, Some(fim));
            if falhou {
                return;
            }
        }
    });
    Ok(())
}

fn main() {
    tauri::Builder::default()
        // Só uma cópia do app aberta: abrir de novo traz a janela que já existe para a frente
        // (cada cópia ligaria o próprio ComfyUI e disputaria a placa de vídeo).
        .plugin(tauri_plugin_single_instance::init(|app, _args, _pasta| {
            if let Some(janela) = app.get_webview_window("main") {
                let _ = janela.unminimize();
                let _ = janela.show();
                let _ = janela.set_focus();
            }
        }))
        .manage(Estado::default())
        .invoke_handler(tauri::generate_handler![
            maquina,
            config_ler,
            config_salvar,
            comfy_ligar,
            modelos_listar,
            modelo_organizar,
            modelo_corrigir_nome,
            aria2_estado,
            download_iniciar,
            chave_estado,
            chave_salvar,
            chave_apagar,
            chat_modelos,
            chat_locais,
            projeto_info,
            chat_enviar,
            tela_ler,
            tela_salvar,
            arquivo_guardar,
            voz_transcrever,
            loja_listar,
            projetos_listar,
            projeto_criar,
            projeto_abrir,
            gerar_a_partir,
            loja_instalar
        ])
        .build(tauri::generate_context!())
        .expect("não consegui abrir o OZ AI Studio")
        .run(|app, evento| {
            // Ao fechar o app, desliga o ComfyUI que ele ligou.
            if let tauri::RunEvent::Exit = evento {
                let estado = app.state::<Estado>();
                for trava in [&estado.comfy, &estado.voz] {
                    if let Ok(mut guarda) = trava.lock()
                        && let Some(mut filho) = guarda.take()
                    {
                        let _ = filho.kill();
                    }
                }
            }
        });
}
