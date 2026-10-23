// Formato único: toda plataforma vira uma lista de Linha. Painel, ranking e
// relatório só leem este formato.

export type Plataforma = "meta" | "tiktok" | "google_ads" | "youtube" | "ga4";

export type Objetivo = "vender" | "contatos" | "alcance" | "organico";

export interface Linha {
  data: string; // AAAA-MM-DD
  plataforma: Plataforma;
  campanha: string;
  conjunto: string;
  anuncio: string;
  investimento: number; // R$
  impressoes: number;
  alcance: number;
  cliques: number;
  resultados: number; // vendas ou contatos, conforme o objetivo
  valorVendas: number; // R$
  engajamento: number;
  seguidores: number;
}

export interface Totais {
  investimento: number;
  impressoes: number;
  alcance: number;
  cliques: number;
  resultados: number;
  valorVendas: number;
  engajamento: number;
  seguidores: number;
  linhas: number;
}

export function somar(linhas: Linha[]): Totais {
  const t: Totais = {
    investimento: 0, impressoes: 0, alcance: 0, cliques: 0, resultados: 0,
    valorVendas: 0, engajamento: 0, seguidores: 0, linhas: linhas.length,
  };
  for (const l of linhas) {
    t.investimento += l.investimento;
    t.impressoes += l.impressoes;
    t.alcance += l.alcance;
    t.cliques += l.cliques;
    t.resultados += l.resultados;
    t.valorVendas += l.valorVendas;
    t.engajamento += l.engajamento;
    t.seguidores += l.seguidores;
  }
  return t;
}

function somarDias(iso: string, n: number): string {
  const d = new Date(`${iso}T12:00:00Z`);
  d.setUTCDate(d.getUTCDate() + n);
  return d.toISOString().slice(0, 10);
}

export interface Periodo { atual: Linha[]; anterior: Linha[]; de: string; ate: string }

// Últimos `dias` dias que têm dados (termina no último dia da planilha, não em "hoje")
// e o mesmo tanto de dias logo antes, para comparar.
export function dividirPeriodo(linhas: Linha[], dias = 7): Periodo {
  const datas = linhas.map((l) => l.data).filter(Boolean).sort();
  if (datas.length === 0) return { atual: [], anterior: [], de: "", ate: "" };
  const ate = datas[datas.length - 1];
  const de = somarDias(ate, -(dias - 1));
  const deAnterior = somarDias(de, -dias);
  return {
    atual: linhas.filter((l) => l.data >= de && l.data <= ate),
    anterior: linhas.filter((l) => l.data >= deAnterior && l.data < de),
    de,
    ate,
  };
}
