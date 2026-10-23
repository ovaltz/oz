import { fmt, reais, PRINCIPAL, type Metrica } from "@oz/analytics-core/analise";
import type { Objetivo } from "@oz/analytics-core/modelo";

export const NOME_OBJETIVO: Record<Objetivo, string> = {
  vender: "Vender",
  contatos: "Contatos",
  alcance: "Alcance",
  organico: "Orgânico",
};

// Explicação de uma frase para o "?" de cada número.
export const EXPLICA: Partial<Record<Metrica, string>> = {
  roas: "Para cada R$ 1 investido em anúncio, quanto voltou em vendas. Abaixo de 1 é prejuízo.",
  custoPorResultado: "Quanto custou, em média, cada pessoa que entrou em contato.",
  cpm: "Quanto custa aparecer para mil pessoas.",
  ctr: "De cada 100 pessoas que viram o anúncio, quantas clicaram.",
  frequencia: "Quantas vezes, em média, a mesma pessoa viu o anúncio. Acima de 3, o anúncio cansa.",
  engajamentoPorMil: "Curtidas, comentários e compartilhamentos a cada mil visualizações.",
};

export function valorMetrica(m: Metrica, v: number | null): string {
  if (v === null) return "—";
  if (m === "custoPorResultado" || m === "cpm" || m === "cpc" || m === "investimento") return reais(v);
  if (m === "ctr" || m === "taxaConversao") return `${fmt(v * 100, 1)}%`;
  if (m === "engajamentoPorMil") return fmt(v, 0);
  return fmt(v);
}

export function principal(o: Objetivo) {
  return PRINCIPAL[o];
}

export function reaisCurto(n: number): string {
  return `R$ ${n.toLocaleString("pt-BR", { maximumFractionDigits: 0 })}`;
}
