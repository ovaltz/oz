// Casca do OZ AI Studio: abre a janela com a tela infinita e expõe o motor (oz-ai-motor) para ela.
// Esconde a janela de terminal no Windows (versão final).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use oz_ai_motor::maquina;
use serde::Serialize;

#[derive(Serialize)]
struct MaquinaParaTela {
    resumo: String,
    vram_mb: u64,
    ram_mb: u64,
}

/// Lê a máquina fora da thread da tela (o `nvidia-smi` pode demorar um pouco).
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

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![maquina])
        .run(tauri::generate_context!())
        .expect("não consegui abrir o OZ AI Studio");
}
