// Importa planilhas CSV exportadas dos gerenciadores de anúncios.
// As colunas são reconhecidas pelo nome (português ou inglês), em qualquer ordem.

import type { Linha, Plataforma } from "./modelo.ts";

type Campo = Exclude<keyof Linha, "plataforma">;

// Nomes de coluna conhecidos, já normalizados (minúsculas, sem acento, sem moeda).
const APELIDOS: Record<Campo, string[]> = {
  data: ["dia", "data", "day", "date", "inicio dos relatorios", "reporting starts", "by day"],
  campanha: ["nome da campanha", "campanha", "campaign name", "campaign"],
  conjunto: ["nome do conjunto de anuncios", "conjunto de anuncios", "ad set name", "ad group name", "grupo de anuncios", "ad group"],
  anuncio: ["nome do anuncio", "anuncio", "ad name", "ad"],
  investimento: ["valor usado", "valor gasto", "custo", "amount spent", "spend", "cost", "total cost"],
  impressoes: ["impressoes", "impressions", "impr."],
  alcance: ["alcance", "reach"],
  cliques: ["cliques no link", "cliques", "link clicks", "clicks"],
  resultados: ["resultados", "results", "conversoes", "conversions", "compras", "purchases", "leads"],
  valorVendas: ["valor de conversao de compras", "valor de conversao", "purchases conversion value", "conversion value", "conv. value", "total purchase value"],
  engajamento: ["engajamento com a publicacao", "engajamento", "post engagement", "engagement"],
  seguidores: ["seguidores", "followers", "novos seguidores", "new followers"],
};

export function normalizarNome(s: string): string {
  return s
    .toLowerCase()
    .normalize("NFD").replace(/[̀-ͯ]/g, "")
    .replace(/\(.*?\)/g, "") // tira "(BRL)"
    .replace(/\s+/g, " ")
    .trim();
}

// Lê uma linha CSV respeitando aspas. Separador: vírgula, ponto e vírgula ou tab.
function dividir(linha: string, sep: string): string[] {
  const out: string[] = [];
  let atual = "";
  let aspas = false;
  for (let i = 0; i < linha.length; i++) {
    const c = linha[i];
    if (aspas) {
      if (c === '"' && linha[i + 1] === '"') { atual += '"'; i++; }
      else if (c === '"') aspas = false;
      else atual += c;
    } else if (c === '"') aspas = true;
    else if (c === sep) { out.push(atual); atual = ""; }
    else atual += c;
  }
  out.push(atual);
  return out.map((s) => s.trim());
}

function separador(cabecalho: string): string {
  const conta = (c: string) => cabecalho.split(c).length - 1;
  return [";", "\t", ","].reduce((a, b) => (conta(b) > conta(a) ? b : a), ",");
}

// "1.234,56" (BR), "1,234.56" (US), "R$ 12", "3%", "" → número.
export function numero(s: string): number {
  let t = s.replace(/[^\d,.\-]/g, "");
  if (!t || t === "-") return 0;
  const v = t.lastIndexOf(","), p = t.lastIndexOf(".");
  if (v > p) t = t.replace(/\./g, "").replace(",", "."); // decimal com vírgula
  else t = t.replace(/,/g, "");
  const n = Number(t);
  return Number.isFinite(n) ? n : 0;
}

// "23/10/2026", "2026-10-23", "10/23/2026" (só se o dia > 12) → AAAA-MM-DD.
// Data impossível (31/02) vira "" e a linha é ignorada, em vez de cair em outro dia.
export function dataIso(s: string): string {
  let a: number, m: number, d: number;
  const m1 = s.match(/^(\d{4})-(\d{2})-(\d{2})/);
  const m2 = s.match(/^(\d{1,2})\/(\d{1,2})\/(\d{4})/);
  if (m1) [a, m, d] = [Number(m1[1]), Number(m1[2]), Number(m1[3])];
  else if (m2) {
    [d, m, a] = [Number(m2[1]), Number(m2[2]), Number(m2[3])];
    if (m > 12 && d <= 12) [d, m] = [m, d];
  } else return "";
  const t = new Date(Date.UTC(a, m - 1, d));
  if (t.getUTCFullYear() !== a || t.getUTCMonth() !== m - 1 || t.getUTCDate() !== d) return "";
  return `${a}-${String(m).padStart(2, "0")}-${String(d).padStart(2, "0")}`;
}

export interface ResultadoImportacao {
  linhas: Linha[];
  colunasReconhecidas: Campo[];
  avisos: string[];
}

export function importarCsv(texto: string, plataforma: Plataforma): ResultadoImportacao {
  const brutas = texto.replace(/^﻿/, "").split(/\r?\n/).filter((l) => l.trim());
  const avisos: string[] = [];
  if (brutas.length < 2) return { linhas: [], colunasReconhecidas: [], avisos: ["A planilha está vazia."] };

  const sep = separador(brutas[0]);
  const cab = dividir(brutas[0], sep).map(normalizarNome);
  const indice: Partial<Record<Campo, number>> = {};
  for (const campo of Object.keys(APELIDOS) as Campo[]) {
    // Primeiro nome da lista ganha (ex.: "cliques no link" antes de "cliques").
    for (const apelido of APELIDOS[campo]) {
      const i = cab.indexOf(apelido);
      if (i >= 0) { indice[campo] = i; break; }
    }
  }
  if (indice.investimento === undefined && indice.impressoes === undefined) {
    avisos.push("Não achei colunas de investimento nem de impressões. Esta planilha é de anúncios?");
  }
  if (indice.data === undefined) avisos.push("Sem coluna de dia: exporte a planilha dividida por dia para ver a evolução.");

  const linhas: Linha[] = [];
  for (const bruta of brutas.slice(1)) {
    const cel = dividir(bruta, sep);
    const pega = (c: Campo) => (indice[c] === undefined ? "" : cel[indice[c]!] ?? "");
    const primeira = normalizarNome(cel[0] ?? "");
    if (primeira === "total" || primeira.startsWith("total ")) continue; // linha de totais do gerenciador
    linhas.push({
      data: dataIso(pega("data")),
      plataforma,
      campanha: pega("campanha"),
      conjunto: pega("conjunto"),
      anuncio: pega("anuncio"),
      investimento: numero(pega("investimento")),
      impressoes: numero(pega("impressoes")),
      alcance: numero(pega("alcance")),
      cliques: numero(pega("cliques")),
      resultados: numero(pega("resultados")),
      valorVendas: numero(pega("valorVendas")),
      engajamento: numero(pega("engajamento")),
      seguidores: numero(pega("seguidores")),
    });
  }
  return { linhas, colunasReconhecidas: Object.keys(indice) as Campo[], avisos };
}
