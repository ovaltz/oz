// Ponte com o motor em Rust (Tauri). Fora do app (navegador, testes) usa dados de exemplo,
// para dar para ver e testar a tela sem o motor.

export interface Maquina {
  resumo: string;
  vram_mb: number;
  ram_mb: number;
}

export interface ConfigMotor {
  pasta_comfy: string | null;
  pasta_modelos: string | null;
  aria2c: string | null;
  pasta_modelos_efetiva: string | null;
  comfy_achado: boolean;
}

export type Situacao =
  | { tipo: "ok" }
  | { tipo: "incompleto" }
  | { tipo: "nome_errado"; sugestao: string }
  | { tipo: "pasta_desconhecida" };

export interface ArquivoModelo {
  caminho: string;
  tipo: string | null;
  tamanho_mb: number;
  situacao: Situacao;
  sugestao_tipo: string | null;
}

export interface EventoComfy {
  fase: "ligando" | "pronto" | "erro";
  detalhe: string;
}

export interface Progresso {
  baixado_mb: number;
  total_mb: number;
  porcento: number;
  velocidade_mb_s: number;
  restante_s: number | null;
}

export type Fim = { tipo: "concluido" } | { tipo: "falhou"; motivo: string };

export interface EventoDownload {
  id: string;
  nome: string;
  progresso: Progresso | null;
  fim: Fim | null;
}

export function dentroDoApp(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

async function chamar<T>(comando: string, args?: Record<string, unknown>): Promise<T> {
  const { invoke } = await import("@tauri-apps/api/core");
  return invoke<T>(comando, args);
}

async function ouvir<T>(evento: string, fn: (dados: T) => void): Promise<() => void> {
  if (!dentroDoApp()) return () => {};
  const { listen } = await import("@tauri-apps/api/event");
  return listen<T>(evento, (e) => fn(e.payload));
}

// ---- Dados de exemplo para o modo navegador ----
const EXEMPLO_CONFIG: ConfigMotor = {
  pasta_comfy: "C:\\ComfyUI_windows_portable",
  pasta_modelos: null,
  aria2c: null,
  pasta_modelos_efetiva: "C:\\ComfyUI_windows_portable\\ComfyUI\\models",
  comfy_achado: true,
};
const EXEMPLO_MODELOS: ArquivoModelo[] = [
  { caminho: "diffusion_models/minimax_h3_fl2va_pruned_int8_convrot.safetensors", tipo: "diffusion_models", tamanho_mb: 21504, situacao: { tipo: "ok" }, sugestao_tipo: null },
  { caminho: "loras/minimax_h3_fl2v_turbo_8step_v1.0_comfyui_bf16.safetensors", tipo: "loras", tamanho_mb: 2007, situacao: { tipo: "ok" }, sugestao_tipo: null },
  { caminho: "text_encoders/qwen3vl_32b_minimax_h3_nvfp4_awq.safetensors", tipo: "text_encoders", tamanho_mb: 19800, situacao: { tipo: "ok" }, sugestao_tipo: null },
  { caminho: "vae/minimax_h3_audio_vae_fp32.safetensors", tipo: "vae", tamanho_mb: 310, situacao: { tipo: "ok" }, sugestao_tipo: null },
  { caminho: "vae/minimax_h3_video_vae_fp16.safetensors.1", tipo: "vae", tamanho_mb: 1400, situacao: { tipo: "nome_errado", sugestao: "minimax_h3_video_vae_fp16.safetensors" }, sugestao_tipo: null },
  { caminho: "minimax_h3_audio_vae_fp32.safetensors", tipo: null, tamanho_mb: 310, situacao: { tipo: "pasta_desconhecida" }, sugestao_tipo: "vae" },
];

export async function lerMaquina(): Promise<Maquina> {
  if (!dentroDoApp()) return { resumo: "Modo navegador · sem motor", vram_mb: 0, ram_mb: 0 };
  return chamar<Maquina>("maquina");
}

export async function lerConfig(): Promise<ConfigMotor> {
  if (!dentroDoApp()) return EXEMPLO_CONFIG;
  return chamar<ConfigMotor>("config_ler");
}

export async function salvarConfig(c: { pastaComfy: string; pastaModelos: string; aria2c: string }): Promise<ConfigMotor> {
  if (!dentroDoApp()) return { ...EXEMPLO_CONFIG, pasta_comfy: c.pastaComfy };
  return chamar<ConfigMotor>("config_salvar", { pastaComfy: c.pastaComfy, pastaModelos: c.pastaModelos, aria2c: c.aria2c });
}

export async function ligarComfy(): Promise<void> {
  if (!dentroDoApp()) return;
  return chamar<void>("comfy_ligar");
}

export async function listarModelos(): Promise<ArquivoModelo[]> {
  if (!dentroDoApp()) return EXEMPLO_MODELOS;
  return chamar<ArquivoModelo[]>("modelos_listar");
}

export async function organizarModelo(caminho: string, tipo: string): Promise<string> {
  if (!dentroDoApp()) return `${tipo}/${caminho}`;
  return chamar<string>("modelo_organizar", { caminho, tipo });
}

export async function corrigirNomeModelo(caminho: string): Promise<string> {
  if (!dentroDoApp()) return caminho.replace(/\.\d+$/, "");
  return chamar<string>("modelo_corrigir_nome", { caminho });
}

export interface EstadoAria2 {
  caminho: string | null;
  origem: "escolhido" | "junto_do_app" | "oz_downloader" | "sistema" | "instalado_pelo_app" | null;
}

export async function lerAria2(): Promise<EstadoAria2> {
  if (!dentroDoApp()) return { caminho: "C:\\Users\\Você\\AppData\\Local\\OZ Downloader\\bin\\aria2c.exe", origem: "oz_downloader" };
  return chamar<EstadoAria2>("aria2_estado");
}

export async function iniciarDownload(d: { id: string; url: string; tipo: string; nome: string }): Promise<void> {
  if (!dentroDoApp()) return;
  return chamar<void>("download_iniciar", d);
}

export const ouvirComfy = (fn: (e: EventoComfy) => void) => ouvir<EventoComfy>("comfy", fn);
export const ouvirDownload = (fn: (e: EventoDownload) => void) => ouvir<EventoDownload>("download", fn);
