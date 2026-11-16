//! Motor do OZ AI Studio.
//!
//! Tudo aqui roda sem interface e é testável por linha de comando (`oz-ai`):
//! - [`maquina`]: placa de vídeo e memória do computador;
//! - [`selo`]: o selo 🟢🟡🔴 de um modelo nessa máquina;
//! - [`pasta_modelos`]: a pasta fácil onde ficam os modelos (baixados pelo app ou colocados à mão);
//! - [`aria2`]: acha o aria2c (do OZ Downloader, do sistema ou do app) e instala se faltar;
//! - [`download`]: downloads rápidos com o aria2c (vários pedaços ao mesmo tempo, retomada);
//! - [`comfy`]: achar o ComfyUI já instalado e ligá-lo escondido, usando a nossa pasta de modelos;
//! - [`comfy_api`]: conversar com o ComfyUI ligado (está pronto? que modelos ele vê?);
//! - [`config`]: as escolhas da pessoa (pasta do ComfyUI, pasta de modelos), salvas em arquivo.

pub mod aria2;
pub mod comfy;
pub mod comfy_api;
pub mod config;
pub mod download;
pub mod maquina;
pub mod pasta_modelos;
pub mod selo;
