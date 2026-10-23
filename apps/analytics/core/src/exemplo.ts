// Dados inventados para o "cliente de exemplo" e para testes. Determinístico
// (mesma semente → mesmos números), sem nenhum dado real de cliente.

import type { Linha, Plataforma } from "./modelo.ts";

export interface AnuncioExemplo {
  campanha: string;
  anuncio: string;
  impressoesDia: number;
  ctr: number; // cliques ÷ impressões
  roas: number; // vendas ÷ investimento
  cpm: number; // R$ por mil impressões
  cansaco?: number; // quanto a frequência sobe até o fim do período
  custoContato?: number; // para clientes de contatos
}

// Gerador simples e previsível (mulberry32).
function aleatorio(semente: number) {
  let a = semente >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

function somarDias(iso: string, n: number): string {
  const d = new Date(`${iso}T12:00:00Z`);
  d.setUTCDate(d.getUTCDate() + n);
  return d.toISOString().slice(0, 10);
}

export function gerarExemplo(
  anuncios: AnuncioExemplo[],
  opcoes: { inicio: string; dias: number; semente: number; plataforma?: Plataforma },
): Linha[] {
  const r = aleatorio(opcoes.semente);
  const linhas: Linha[] = [];
  for (let d = 0; d < opcoes.dias; d++) {
    const progresso = opcoes.dias > 1 ? d / (opcoes.dias - 1) : 0;
    for (const a of anuncios) {
      const impressoes = Math.round(a.impressoesDia * (0.8 + r() * 0.4));
      const frequencia = 1.2 + progresso * (a.cansaco ?? 0.3);
      const investimento = Math.round(impressoes * a.cpm) / 1000;
      const valorVendas = Math.round(investimento * a.roas * (0.85 + r() * 0.3) * 100) / 100;
      const resultados = a.custoContato
        ? Math.round(investimento / (a.custoContato * (0.85 + r() * 0.3)))
        : Math.round(valorVendas / 120);
      linhas.push({
        data: somarDias(opcoes.inicio, d),
        plataforma: opcoes.plataforma ?? "meta",
        campanha: a.campanha,
        conjunto: "",
        anuncio: a.anuncio,
        investimento,
        impressoes,
        alcance: Math.round(impressoes / frequencia),
        cliques: Math.round(impressoes * a.ctr * (0.9 + r() * 0.2)),
        resultados,
        valorVendas: a.custoContato ? 0 : valorVendas,
        engajamento: Math.round(impressoes * 0.02 * (0.8 + r() * 0.4)),
        seguidores: Math.round(impressoes * 0.0008 * r()),
      });
    }
  }
  return linhas;
}
