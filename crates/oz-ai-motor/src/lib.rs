//! Motor do OZ AI Studio.
//!
//! Tudo aqui roda sem interface e é testável por linha de comando (`oz-ai`):
//! - [`maquina`]: placa de vídeo e memória do computador;
//! - [`selo`]: o selo 🟢🟡🔴 de um modelo nessa máquina;
//! - [`pasta_modelos`]: a pasta fácil onde ficam os modelos (baixados pelo app ou colocados à mão);
//! - [`download`]: downloads rápidos com o aria2c (vários pedaços ao mesmo tempo, retomada);
//! - [`comfy`]: como ligar o ComfyUI escondido, usando a nossa pasta de modelos.

pub mod comfy;
pub mod download;
pub mod maquina;
pub mod pasta_modelos;
pub mod selo;
