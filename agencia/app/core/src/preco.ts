// Calculadora de preço e contas do orçamento.

import type { ItemOrcamento } from "./modelo.ts";

const centavos = (n: number) => Math.round(n * 100) / 100;

export const subtotal = (i: ItemOrcamento) => centavos(i.quantidade * i.valorUnitario);

export function total(itens: ItemOrcamento[]): number {
  return centavos(itens.reduce((s, i) => s + subtotal(i), 0));
}

/** Margem sobre o preço (0,38 = 38%). Nula se faltar custo em algum item. */
export function margem(itens: ItemOrcamento[]): number | null {
  const t = total(itens);
  if (t === 0 || itens.some((i) => i.custoUnitario === undefined)) return null;
  const custo = itens.reduce((s, i) => s + i.quantidade * (i.custoUnitario ?? 0), 0);
  return (t - custo) / t;
}

/** Preço por horas: cada função com as horas estimadas e o valor da hora. */
export function porHoras(linhas: { funcao: string; horas: number; valorHora: number }[]): ItemOrcamento[] {
  return linhas
    .filter((l) => l.horas > 0)
    .map((l) => ({ descricao: `${l.funcao} (h)`, quantidade: l.horas, unidade: "h", valorUnitario: l.valorHora }));
}

/** Faixa de preço de jobs parecidos, para conferir se o valor está fora da curva. */
export function faixaHistorico(valores: number[]): { min: number; max: number; mediana: number } | null {
  if (valores.length === 0) return null;
  const v = [...valores].sort((a, b) => a - b);
  const meio = Math.floor(v.length / 2);
  return { min: v[0], max: v[v.length - 1], mediana: v.length % 2 ? v[meio] : (v[meio - 1] + v[meio]) / 2 };
}
