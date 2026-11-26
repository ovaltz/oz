//! Motor do OZ AI Studio.
//!
//! Tudo aqui roda sem interface e é testável por linha de comando (`oz-ai`):
//! - [`maquina`]: placa de vídeo e memória do computador;
//! - [`selo`]: o selo 🟢🟡🔴 de um modelo nessa máquina;
//! - [`pasta_modelos`]: a pasta fácil onde ficam os modelos (baixados pelo app ou colocados à mão);
//! - [`cerebro`]: conversa com o Claude (API da Anthropic), com resposta chegando aos poucos;
//! - [`cerebro_local`]: o mesmo chat com uma IA que roda no PC (Ollama), para quando o Claude não estiver disponível;
//! - [`cofre`]: guarda a chave de API no cofre do Windows;
//! - [`memoria`]: a memória do projeto (`projeto.md`) e o histórico (`conversa.md`);
//! - [`projetos`]: os projetos da pessoa (listar, criar, abrir), cada um numa pasta;
//! - [`tela`]: guarda a tela infinita do projeto (`tela.json`) e os arquivos soltos nela;
//! - [`loja`]: catálogo curado de modelos (estrelas, selo, licença, arquivos) e o que falta baixar;
//! - [`geracao`]: monta os fluxos do ComfyUI (ex.: imagem com Z-Image Turbo), envia e busca o resultado;
//! - [`textos`]: textos prontos (descrição, post, títulos, anúncio, legenda, e-mail) escritos pelo chat;
//! - [`voz`]: voz falada (Chatterbox) num ambiente Python próprio, instalado pelo app;
//! - [`aria2`]: acha o aria2c (do OZ Downloader, do sistema ou do app) e instala se faltar;
//! - [`download`]: downloads rápidos com o aria2c (vários pedaços ao mesmo tempo, retomada);
//! - [`comfy`]: achar o ComfyUI já instalado e ligá-lo escondido, usando a nossa pasta de modelos;
//! - [`comfy_api`]: conversar com o ComfyUI ligado (está pronto? que modelos ele vê?);
//! - [`config`]: as escolhas da pessoa (pasta do ComfyUI, pasta de modelos), salvas em arquivo.

pub mod aria2;
pub mod cerebro;
pub mod cerebro_local;
pub mod cofre;
pub mod escuta;
/// O transcritor de fala (para quem usa o motor guardar o modelo carregado).
pub use filmcraft_speech;
pub mod comfy;
pub mod comfy_api;
pub mod config;
pub mod download;
pub mod geracao;
pub mod loja;
pub mod maquina;
pub mod memoria;
pub mod pasta_modelos;
pub mod projetos;
pub mod roteiro;
pub mod selo;
pub mod tela;
pub mod textos;
pub mod voz;
