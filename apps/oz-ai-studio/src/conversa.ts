// Regras do chat que não dependem da interface (testadas em chat.test.ts).
import type { EventoChat, IdModelo, MensagemChat } from "./ponte";

export interface Bolha {
  id: string;
  papel: "pessoa" | "ia";
  texto: string;
  /** Modelo que respondeu (só nas respostas). */
  modelo?: string;
  escrevendo?: boolean;
  erro?: string;
}

/** Aplica um evento do motor à lista de bolhas: junta os pedaços, marca o fim ou o erro. */
export function aplicarEventoChat(bolhas: Bolha[], e: EventoChat): Bolha[] {
  return bolhas.map((b) => {
    if (b.id !== e.id) return b;
    let n: Bolha = { ...b };
    if (e.texto) n.texto += e.texto;
    if (e.fim) n = { ...n, escrevendo: false, modelo: e.modelo ?? n.modelo };
    if (e.erro) n = { ...n, escrevendo: false, erro: e.erro };
    return n;
  });
}

/** Mensagens que vão para o Claude: sem a boas-vindas, sem as que falharam ou estão vazias. */
export function historicoParaEnviar(bolhas: Bolha[]): MensagemChat[] {
  return bolhas
    .filter((b) => b.id !== "boas-vindas" && !b.erro && b.texto.trim() !== "")
    .map((b) => ({ papel: b.papel, texto: b.texto }));
}

const CHAVE_MODELO = "oz-ai-studio.modelo-chat";

/** Escolha do seletor: um Claude ("opus"…) ou uma IA local ("local:qwen3.5:9b"). */
export type Escolha = IdModelo | `local:${string}`;

/** Separa a escolha no que vai para o motor. */
export function separarEscolha(e: Escolha): { modelo: IdModelo; modeloLocal: string | null } {
  return e.startsWith("local:") ? { modelo: "opus", modeloLocal: e.slice(6) } : { modelo: e as IdModelo, modeloLocal: null };
}

/** Modelo escolhido da última vez (padrão: Opus). */
export function modeloSalvo(): Escolha {
  try {
    const v = localStorage.getItem(CHAVE_MODELO);
    if (v === "opus" || v === "sonnet" || v === "haiku" || (v && v.startsWith("local:") && v.length > 6)) return v as Escolha;
  } catch {
    /* sem armazenamento: usa o padrão */
  }
  return "opus";
}

export function guardarModelo(m: Escolha): void {
  try {
    localStorage.setItem(CHAVE_MODELO, m);
  } catch {
    /* sem armazenamento: só não lembra */
  }
}

/** Data e hora para o histórico (conversa.md). */
export function agoraLegivel(d = new Date()): string {
  const dois = (n: number) => String(n).padStart(2, "0");
  return `${dois(d.getDate())}/${dois(d.getMonth() + 1)}/${d.getFullYear()} ${dois(d.getHours())}:${dois(d.getMinutes())}`;
}

/** No chat, Enter pula linha; Ctrl+Enter (ou Cmd+Enter no Mac) envia (pedido do dono). */
export function deveEnviar(e: { key: string; ctrlKey: boolean; metaKey: boolean; isComposing?: boolean }): boolean {
  return e.key === "Enter" && (e.ctrlKey || e.metaKey) && !e.isComposing;
}
