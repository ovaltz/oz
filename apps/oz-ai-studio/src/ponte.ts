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
  /** Etapa em texto (instalações em vários passos, como a voz). */
  etapa?: string | null;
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

// ---------- Cérebro do chat ----------

export type IdModelo = "opus" | "sonnet" | "haiku" | "deepseek_pro" | "deepseek_flash";

/** De quem é a conta (e a chave) do modelo. */
export type Provedor = "anthropic" | "deepseek";

export interface ModeloChat {
  id: IdModelo;
  nome: string;
  descricao: string;
  provedor: Provedor;
}

export interface MensagemChat {
  papel: "pessoa" | "ia";
  texto: string;
}

export interface EventoChat {
  id: string;
  texto: string | null;
  modelo: string | null;
  fim: boolean;
  erro: string | null;
}

const EXEMPLO_MODELOS_CHAT: ModeloChat[] = [
  { id: "opus", nome: "Claude Opus 5.5", descricao: "O mais capaz. Melhor para criar e planejar.", provedor: "anthropic" },
  { id: "sonnet", nome: "Claude Sonnet 5.5", descricao: "Rápido e esperto. Bom para o dia a dia.", provedor: "anthropic" },
  { id: "haiku", nome: "Claude Haiku 5.5", descricao: "O mais rápido e barato. Bom para pedidos simples.", provedor: "anthropic" },
  { id: "deepseek_pro", nome: "DeepSeek V4 Pro", descricao: "Bom e barato. Servidores na China: evite material de cliente.", provedor: "deepseek" },
  { id: "deepseek_flash", nome: "DeepSeek V4 Flash", descricao: "O mais barato. Servidores na China: evite material de cliente.", provedor: "deepseek" },
];

export async function lerChave(provedor: Provedor = "anthropic"): Promise<string | null> {
  if (!dentroDoApp()) return provedor === "anthropic" ? "sk-ant-…demo" : null;
  return chamar<string | null>("chave_estado", { provedor });
}

export async function salvarChave(chave: string, provedor: Provedor = "anthropic"): Promise<string> {
  if (!dentroDoApp()) return provedor === "anthropic" ? "sk-ant-…demo" : "sk-…demo";
  return chamar<string>("chave_salvar", { chave, provedor });
}

export async function apagarChave(provedor: Provedor = "anthropic"): Promise<void> {
  if (!dentroDoApp()) return;
  return chamar<void>("chave_apagar", { provedor });
}

/** Modelos de IA local instalados no Ollama (vazio = Ollama fechado ou sem modelos). */
export async function listarModelosLocais(): Promise<string[]> {
  if (!dentroDoApp()) return ["qwen3.5:9b"];
  return chamar<string[]>("chat_locais");
}

export async function listarModelosChat(): Promise<ModeloChat[]> {
  if (!dentroDoApp()) return EXEMPLO_MODELOS_CHAT;
  return chamar<ModeloChat[]>("chat_modelos");
}

export async function lerProjeto(): Promise<{ pasta: string; memoria: string }> {
  if (!dentroDoApp()) return { pasta: "Documentos\\OZ AI Studio\\Projetos\\Novo projeto", memoria: "# Novo projeto\n\n## Objetivo e briefing\n\n(nada ainda)\n" };
  return chamar("projeto_info");
}

/** Envia a conversa. Fora do app, simula uma resposta (para ver a tela sem o motor). */
export async function enviarChat(d: {
  id: string;
  modelo: IdModelo;
  /** Nome do modelo no Ollama, quando a escolha é a IA local. */
  modeloLocal: string | null;
  mensagens: MensagemChat[];
  tela: string;
  /** Arquivo de cada bloco, na mesma ordem dos números [1], [2]… do resumo da tela. */
  arquivosTela: (string | null)[];
  quando: string;
  /** Quantidade e esforço escolhidos no chat (valem quando o pedido não diz outra coisa). */
  opcoes: import("./conversa").OpcoesGeracao;
}, simular?: (e: EventoChat) => void): Promise<void> {
  if (!dentroDoApp()) {
    const pedacos = ["Modo navegador: ", "aqui o Claude responderia ", "aos poucos."];
    pedacos.forEach((t, i) => setTimeout(() => simular?.({ id: d.id, texto: t, modelo: null, fim: false, erro: null }), 80 * (i + 1)));
    setTimeout(() => simular?.({ id: d.id, texto: null, modelo: "Claude Opus 5.5", fim: true, erro: null }), 400);
    return;
  }
  return chamar<void>("chat_enviar", d);
}

export const ouvirChat = (fn: (e: EventoChat) => void) => ouvir<EventoChat>("chat", fn);
export const ouvirMemoria = (fn: (m: string) => void) => ouvir<string>("memoria", fn);

// ---------- Tela do projeto ----------

export async function lerTela(): Promise<string | null> {
  if (!dentroDoApp()) return null;
  return chamar<string | null>("tela_ler");
}

export async function salvarTela(json: string): Promise<void> {
  if (!dentroDoApp()) return;
  return chamar<void>("tela_salvar", { json });
}

/** Guarda uma cópia do arquivo na pasta do projeto; devolve o caminho relativo (arquivos/…). */
export async function guardarArquivo(f: File): Promise<string> {
  const { invoke } = await import("@tauri-apps/api/core");
  const bytes = new Uint8Array(await f.arrayBuffer());
  return invoke<string>("arquivo_guardar", bytes, { headers: { "x-nome": encodeURIComponent(f.name) } });
}

/** Mensagem de voz → texto (Whisper no motor). Fora do app devolve um texto de exemplo. */
export async function transcreverVoz(wav: Uint8Array): Promise<string> {
  if (!dentroDoApp()) return "faz uma imagem de um urso na praia";
  const { invoke } = await import("@tauri-apps/api/core");
  return invoke<string>("voz_transcrever", wav);
}

/** Progresso do download do modelo de fala (só na primeira mensagem de voz). */
export const ouvirEscuta = (fn: (p: { feito: number; total: number }) => void) => ouvir<{ feito: number; total: number }>("escuta", fn);

/** Endereço para mostrar um arquivo do projeto na tela. */
export async function urlDoArquivo(pastaProjeto: string, relativo: string): Promise<string> {
  const { convertFileSrc } = await import("@tauri-apps/api/core");
  return convertFileSrc(`${pastaProjeto}\\${relativo.replaceAll("/", "\\")}`);
}

// ---------- Loja de modelos ----------

export type Selo = "verde" | "amarelo" | "vermelho";

export interface ArquivoLoja {
  url: string;
  pasta: string;
  nome: string;
  tamanho_mb: number;
}

export interface Pacote {
  id: string;
  nome: string;
  tipo: string;
  descricao: string;
  estrelas: number;
  estrelas_medidas: boolean;
  licenca: string;
  uso_comercial: boolean | null;
  alternativa?: string | null;
  arquivos: ArquivoLoja[];
}

export interface ItemLoja {
  pacote: Pacote;
  tamanho_mb: number;
  situacao: { selo: Selo; faltam: ArquivoLoja[]; faltam_mb: number; instalado: boolean };
}

const ex = (id: string, nome: string, tipo: string, estrelas: number, selo: Selo, mb: number, instalado = false, alternativa?: string): ItemLoja => ({
  pacote: { id, nome, tipo, descricao: "Exemplo do modo navegador.", estrelas, estrelas_medidas: false, licenca: "Apache-2.0", uso_comercial: true, alternativa, arquivos: [] },
  tamanho_mb: mb,
  situacao: { selo, faltam: [], faltam_mb: instalado ? 0 : mb, instalado },
});
const EXEMPLO_LOJA: ItemLoja[] = [
  ex("z-image-turbo", "Z-Image Turbo", "imagem", 4, "verde", 11605),
  ex("flux2-klein-4b", "FLUX.2 Klein 4B", "imagem", 3, "verde", 15385),
  ex("wan22-5b", "Wan 2.2 5B", "video", 3, "verde", 17304),
  ex("minimax-h3", "MiniMax H3", "video", 5, "vermelho", 53293, true, "wan22-5b"),
  ex("ace-step-15", "ACE-Step 1.5 Turbo", "musica", 4, "verde", 9561),
  ex("chatterbox", "Chatterbox (voz)", "voz", 5, "verde", 7000),
];

export async function listarLoja(): Promise<ItemLoja[]> {
  if (!dentroDoApp()) return EXEMPLO_LOJA;
  return chamar<ItemLoja[]>("loja_listar");
}

export async function instalarDaLoja(id: string): Promise<void> {
  if (!dentroDoApp()) return;
  return chamar<void>("loja_instalar", { id });
}

// ---------- Geração pedida pelo chat ----------

export interface EventoGeracao {
  id: string;
  titulo: string;
  descricao: string;
  tipo: "imagem" | "video" | "audio";
  estado: "gerando" | "pronto" | "erro";
  arquivo: string | null;
  detalhe: string | null;
}

export const ouvirGeracao = (fn: (e: EventoGeracao) => void) => ouvir<EventoGeracao>("geracao", fn);

/** Ação direta num bloco (sem o chat). Devolve o identificador da geração. */
export async function gerarAPartir(d: {
  acao: "animar" | "variar";
  arquivo: string | null;
  descricao: string | null;
  titulo: string;
  proporcao: "quadrado" | "paisagem" | "retrato";
}): Promise<string> {
  if (!dentroDoApp()) return `ger-demo-${Date.now()}`;
  return chamar<string>("gerar_a_partir", d);
}

// ---------- Projetos ----------

export interface ResumoProjeto {
  nome: string;
  /** Segundos desde 1970. */
  modificado: number;
  capa: string | null;
  blocos: number;
}

export async function listarProjetos(): Promise<ResumoProjeto[]> {
  if (!dentroDoApp()) {
    const agora = Math.floor(Date.now() / 1000);
    return [
      { nome: "Curta O Guardião", modificado: agora - 7200, capa: null, blocos: 12 },
      { nome: "Vinheta do canal", modificado: agora - 86400, capa: null, blocos: 4 },
    ];
  }
  return chamar<ResumoProjeto[]>("projetos_listar");
}

export async function criarProjeto(nome: string): Promise<string> {
  if (!dentroDoApp()) return nome.trim() || "Novo projeto";
  return chamar<string>("projeto_criar", { nome });
}

export async function abrirProjeto(nome: string): Promise<void> {
  if (!dentroDoApp()) return;
  return chamar<void>("projeto_abrir", { nome });
}

// ---------- Roteiro escrito pelo chat ----------

export const ouvirRoteiro = (fn: (r: import("./projeto").Roteiro) => void) =>
  ouvir<import("./projeto").Roteiro>("roteiro", fn);

/** Textos prontos (descrição, post, títulos…) escritos pelo chat: viram uma nota. */
export interface TextosProntos {
  titulo: string;
  texto: string;
}

export const ouvirTextos = (fn: (t: TextosProntos) => void) => ouvir<TextosProntos>("textos", fn);
