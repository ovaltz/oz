// Regras do painel do motor que não dependem da interface (testadas em motor.test.ts).
import type { ArquivoModelo, EstadoAria2, EventoDownload, Situacao } from "./ponte";

/** Nome do arquivo a partir do endereço de download (sem parâmetros como ?download=true). */
export function nomeDaUrl(url: string): string {
  try {
    const u = new URL(url);
    return decodeURIComponent(u.pathname.split("/").pop() ?? "");
  } catch {
    return "";
  }
}

/** Texto curto da situação de um modelo na pasta. */
export function textoSituacao(s: Situacao): string {
  switch (s.tipo) {
    case "ok":
      return "Pronto";
    case "incompleto":
      return "Download pela metade";
    case "nome_errado":
      return `Nome errado: renomeie para ${s.sugestao}`;
    case "pasta_desconhecida":
      return "Fora de uma subpasta: o ComfyUI pode não achar";
  }
}

/** Agrupa os modelos por tipo (subpasta), na ordem em que os tipos aparecem. */
export function agruparPorTipo(lista: ArquivoModelo[]): [string, ArquivoModelo[]][] {
  const grupos = new Map<string, ArquivoModelo[]>();
  for (const m of lista) {
    const chave = m.tipo ?? "outros";
    grupos.set(chave, [...(grupos.get(chave) ?? []), m]);
  }
  return [...grupos.entries()];
}

export function tamanhoLegivel(mb: number): string {
  return mb >= 1024 ? `${(mb / 1024).toFixed(1).replace(".", ",")} GB` : `${Math.round(mb)} MB`;
}

export function tempoLegivel(s: number | null): string {
  if (s === null) return "";
  if (s < 60) return `${s} s`;
  const min = Math.floor(s / 60);
  return min < 60 ? `${min} min` : `${Math.floor(min / 60)} h ${min % 60} min`;
}

export interface ItemFila {
  id: string;
  nome: string;
  porcento: number;
  detalhe: string;
  estado: "baixando" | "concluido" | "falhou";
}

/** Atualiza a fila de downloads com um evento vindo do motor. */
export function aplicarEvento(fila: ItemFila[], e: EventoDownload): ItemFila[] {
  const atual = fila.find((i) => i.id === e.id) ?? { id: e.id, nome: e.nome, porcento: 0, detalhe: "", estado: "baixando" as const };
  let novo: ItemFila = atual;
  if (e.progresso) {
    const p = e.progresso;
    const vel = p.velocidade_mb_s > 0 ? ` · ${p.velocidade_mb_s.toFixed(0)} MB/s` : "";
    const resta = p.restante_s !== null ? ` · faltam ${tempoLegivel(p.restante_s)}` : "";
    novo = { ...atual, porcento: p.porcento, detalhe: `${tamanhoLegivel(p.baixado_mb)} de ${tamanhoLegivel(p.total_mb)}${vel}${resta}` };
  }
  if (e.etapa) novo = { ...novo, detalhe: e.etapa };
  if (e.fim?.tipo === "concluido") novo = { ...novo, porcento: 100, estado: "concluido", detalhe: "Pronto" };
  if (e.fim?.tipo === "falhou") novo = { ...novo, estado: "falhou", detalhe: e.fim.motivo };
  return fila.some((i) => i.id === e.id) ? fila.map((i) => (i.id === e.id ? novo : i)) : [...fila, novo];
}

/** Frase sobre qual aria2c está em uso. */
export function textoAria2(e: EstadoAria2): string {
  switch (e.origem) {
    case "escolhido":
      return "Usando o aria2c que você escolheu";
    case "junto_do_app":
      return "Usando o aria2c que vem com o app";
    case "oz_downloader":
      return "Usando o aria2c do OZ Downloader";
    case "sistema":
      return "Usando o aria2c instalado no computador";
    case "instalado_pelo_app":
      return "Usando o aria2c que o app instalou";
    default:
      return "Não achei o aria2c: o app instala sozinho no primeiro download";
  }
}
