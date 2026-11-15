// Ponte com o motor em Rust (Tauri). Fora do app (navegador, testes) devolve valores de exemplo.

export interface Maquina {
  resumo: string;
  vram_mb: number;
  ram_mb: number;
}

function dentroDoApp(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

export async function lerMaquina(): Promise<Maquina> {
  if (!dentroDoApp()) {
    return { resumo: "Modo navegador · sem motor", vram_mb: 0, ram_mb: 0 };
  }
  const { invoke } = await import("@tauri-apps/api/core");
  return invoke<Maquina>("maquina");
}
