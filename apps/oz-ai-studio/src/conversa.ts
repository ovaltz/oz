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
  /** Contexto que vai junto ao cérebro mas não aparece na bolha (ex.: blocos escolhidos na tela). */
  contexto?: string;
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
    .map((b) => ({ papel: b.papel, texto: b.contexto ? `${b.texto}\n\n${b.contexto}` : b.texto }));
}

const CHAVE_MODELO = "oz-ai-studio.modelo-chat";

/** Escolha do seletor: um modelo de nuvem ("opus"…), uma IA local ("local:qwen3.5:9b") ou "auto". */
export type Escolha = IdModelo | `local:${string}` | "auto";

const NUVEM: IdModelo[] = ["opus", "sonnet", "haiku", "deepseek_pro", "deepseek_flash"];

/** Separa a escolha (já resolvida, nunca "auto") no que vai para o motor. */
export function separarEscolha(e: Exclude<Escolha, "auto">): { modelo: IdModelo; modeloLocal: string | null } {
  return e.startsWith("local:") ? { modelo: "opus", modeloLocal: e.slice(6) } : { modelo: e as IdModelo, modeloLocal: null };
}

/** Pedidos que pedem o Claude: site, app, código, roteiro, planejamento, textos longos. */
const PEDIDO_COMPLEXO =
  /\b(sites?|p[aá]ginas?|landing|apps?|aplicativos?|c[oó]digos?|html|css|javascript|prot[oó]tipos?|roteiros?|planej\w*|estrat[eé]gias?|campanhas?|briefings?|epis[oó]dios?)\b/i;

/** O pedido é complexo o bastante para o Claude? */
export function pedidoComplexo(texto: string): boolean {
  return texto.length > 500 || PEDIDO_COMPLEXO.test(texto);
}

/** A melhor IA local instalada: a com mais parâmetros ("14b" > "9b"); empate fica com a primeira. */
export function melhorLocal(locais: string[]): string | null {
  const tamanho = (n: string) => Number(/(\d+(?:\.\d+)?)b\b/i.exec(n.split(":").pop() ?? "")?.[1] ?? 0);
  return locais.reduce<string | null>((melhor, l) => (melhor === null || tamanho(l) > tamanho(melhor) ? l : melhor), null);
}

/**
 * Modo Automático (pedido do dono): coisas rápidas vão para a IA local (grátis); site, código,
 * roteiro e textos importantes vão para o Claude Opus. Sem a IA local, usa o Haiku; sem chave
 * do Claude, tudo vai para a IA local. `null` = não há cérebro nenhum ligado.
 */
export function resolverAuto(texto: string, temChaveClaude: boolean, locais: string[]): Exclude<Escolha, "auto"> | null {
  const local = melhorLocal(locais);
  if (temChaveClaude && (pedidoComplexo(texto) || !local)) return pedidoComplexo(texto) ? "opus" : "haiku";
  return local ? `local:${local}` : null;
}

/** Modelo escolhido da última vez (padrão: Automático). */
export function modeloSalvo(): Escolha {
  try {
    const v = localStorage.getItem(CHAVE_MODELO);
    if (v === "auto" || NUVEM.includes(v as IdModelo) || (v && v.startsWith("local:") && v.length > 6)) return v as Escolha;
  } catch {
    /* sem armazenamento: usa o padrão */
  }
  return "auto";
}

export function guardarModelo(m: Escolha): void {
  try {
    localStorage.setItem(CHAVE_MODELO, m);
  } catch {
    /* sem armazenamento: só não lembra */
  }
}

/** Quantidade e esforço das imagens e vídeos (pedido do dono, 26/11). */
export type Esforco = "rapido" | "normal" | "caprichado";
export interface OpcoesGeracao {
  quantidade: number;
  esforco: Esforco;
}
const CHAVE_OPCOES = "oz-ai-opcoes";
export const OPCOES_PADRAO: OpcoesGeracao = { quantidade: 1, esforco: "normal" };

/** Confere opções vindas de fora (armazenamento): quantidade 1–4 e esforço conhecido. */
export function opcoesValidas(v: unknown): OpcoesGeracao {
  const o = (v ?? {}) as Partial<OpcoesGeracao>;
  const q = Number(o.quantidade);
  return {
    quantidade: Number.isInteger(q) ? Math.min(4, Math.max(1, q)) : 1,
    esforco: o.esforco === "rapido" || o.esforco === "caprichado" ? o.esforco : "normal",
  };
}

export function opcoesSalvas(): OpcoesGeracao {
  try {
    return opcoesValidas(JSON.parse(localStorage.getItem(CHAVE_OPCOES) ?? "null"));
  } catch {
    return OPCOES_PADRAO;
  }
}

export function guardarOpcoes(o: OpcoesGeracao): void {
  try {
    localStorage.setItem(CHAVE_OPCOES, JSON.stringify(o));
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
