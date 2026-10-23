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
