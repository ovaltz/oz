// Números do painel, ranking, alertas e frase de resumo (por regras, sem IA).

import { somar, type Linha, type Objetivo, type Totais } from "./modelo.ts";

export interface Indicadores {
  investimento: number;
  roas: number | null; // vendas ÷ investimento
  custoPorResultado: number | null;
  cpm: number | null; // custo por mil impressões
  ctr: number | null; // cliques ÷ impressões (0–1)
  cpc: number | null;
  frequencia: number | null; // impressões ÷ alcance
  taxaConversao: number | null; // resultados ÷ cliques
  engajamentoPorMil: number | null;
}

const div = (a: number, b: number) => (b > 0 ? a / b : null);

export function indicadores(t: Totais): Indicadores {
  return {
    investimento: t.investimento,
    roas: div(t.valorVendas, t.investimento),
    custoPorResultado: div(t.investimento, t.resultados),
    cpm: t.impressoes > 0 ? (t.investimento / t.impressoes) * 1000 : null,
    ctr: div(t.cliques, t.impressoes),
    cpc: div(t.investimento, t.cliques),
    frequencia: div(t.impressoes, t.alcance),
    taxaConversao: div(t.resultados, t.cliques),
    engajamentoPorMil: t.impressoes > 0 ? (t.engajamento / t.impressoes) * 1000 : null,
  };
}

export type Metrica = keyof Indicadores;

// Número principal e se "maior é melhor", por objetivo.
export const PRINCIPAL: Record<Objetivo, { metrica: Metrica; maiorMelhor: boolean; nome: string }> = {
  vender: { metrica: "roas", maiorMelhor: true, nome: "ROAS" },
  contatos: { metrica: "custoPorResultado", maiorMelhor: false, nome: "Custo por contato" },
  alcance: { metrica: "cpm", maiorMelhor: false, nome: "Custo por mil" },
  organico: { metrica: "engajamentoPorMil", maiorMelhor: true, nome: "Engajamento" },
};

export const MAIOR_MELHOR: Record<Metrica, boolean> = {
  investimento: true, roas: true, custoPorResultado: false, cpm: false, ctr: true,
  cpc: false, frequencia: false, taxaConversao: true, engajamentoPorMil: true,
};

// Mínimo de dados antes de julgar qualquer coisa (evita alarme com 1 dia de anúncio).
export const MINIMO = { investimento: 50, impressoes: 1000 };

export function temDadosSuficientes(t: Totais): boolean {
  return t.investimento >= MINIMO.investimento || t.impressoes >= MINIMO.impressoes;
}

export type Situacao = "dentro" | "fora" | "sem_meta" | "poucos_dados";

export function contraMeta(valor: number | null, meta: number | undefined, maiorMelhor: boolean): Situacao {
  if (valor === null) return "poucos_dados";
  if (meta === undefined) return "sem_meta";
  return (maiorMelhor ? valor >= meta : valor <= meta) ? "dentro" : "fora";
}

// Margem 0,3 (30%) → precisa de ROAS 3,33 só para empatar.
export function roasMinimoParaLucrar(margem: number): number | null {
  return margem > 0 ? 1 / margem : null;
}

export function lucroDosAnuncios(t: Totais, margem: number): number {
  return t.valorVendas * margem - t.investimento;
}

export function variacao(atual: number | null, anterior: number | null): number | null {
  if (atual === null || anterior === null || anterior === 0) return null;
  return (atual - anterior) / anterior;
}

export interface ItemRanking { anuncio: string; campanha: string; totais: Totais; valor: number }

// Agrupa por anúncio e ordena pela métrica escolhida; quem não tem dados mínimos fica de fora.
export function ranking(linhas: Linha[], metrica: Metrica): ItemRanking[] {
  const grupos = new Map<string, Linha[]>();
  for (const l of linhas) {
    const chave = `${l.campanha}\u0000${l.anuncio}`;
    (grupos.get(chave) ?? grupos.set(chave, []).get(chave)!).push(l);
  }
  const itens: ItemRanking[] = [];
  for (const ls of grupos.values()) {
    const t = somar(ls);
    const v = indicadores(t)[metrica];
    if (v === null || !temDadosSuficientes(t)) continue;
    itens.push({ anuncio: ls[0].anuncio, campanha: ls[0].campanha, totais: t, valor: v });
  }
  const sinal = MAIOR_MELHOR[metrica] ? -1 : 1;
  return itens.sort((a, b) => sinal * (a.valor - b.valor));
}

export type TipoAlerta = "poucos_cliques" | "criativo_cansou" | "ficando_caro" | "oportunidade";
export interface Alerta { tipo: TipoAlerta; anuncio: string; texto: string }

// Compara a última semana com a anterior para cada anúncio.
export function alertas(atual: Linha[], anterior: Linha[], objetivo: Objetivo): Alerta[] {
  const porAnuncio = (ls: Linha[]) => {
    const m = new Map<string, Linha[]>();
    for (const l of ls) (m.get(l.anuncio) ?? m.set(l.anuncio, []).get(l.anuncio)!).push(l);
    return m;
  };
  const a = porAnuncio(atual), b = porAnuncio(anterior);
  const out: Alerta[] = [];
  const principal = PRINCIPAL[objetivo];
  for (const [nome, ls] of a) {
    const t = somar(ls);
    if (!temDadosSuficientes(t)) continue;
    const i = indicadores(t);
    const ant = b.get(nome);
    const ia = ant && temDadosSuficientes(somar(ant)) ? indicadores(somar(ant)) : null;
    if (i.ctr !== null && i.ctr < 0.01) {
      out.push({ tipo: "poucos_cliques", anuncio: nome, texto: `"${nome}" quase não recebe cliques: o criativo não chama atenção.` });
    }
    if (i.frequencia !== null && i.frequencia > 3) {
      out.push({ tipo: "criativo_cansou", anuncio: nome, texto: `"${nome}" cansou: cada pessoa já viu ${fmt(i.frequencia, 1)} vezes. Troque o criativo.` });
    }
    if (ia) {
      const dc = variacao(i.cpm, ia.cpm);
      if (dc !== null && dc > 0.25) {
        out.push({ tipo: "ficando_caro", anuncio: nome, texto: `"${nome}" está ${pct(dc)} mais caro para aparecer que na semana anterior.` });
      }
      const dp = variacao(i[principal.metrica], ia[principal.metrica]);
      const melhorou = dp !== null && (principal.maiorMelhor ? dp > 0.2 : dp < -0.2);
      if (melhorou && (i.frequencia ?? 0) < 2) {
        out.push({ tipo: "oportunidade", anuncio: nome, texto: `"${nome}" melhorou ${pct(Math.abs(dp!))} e ainda tem público novo: dá para pôr mais verba.` });
      }
    }
  }
  return out;
}

export function fmt(n: number, casas = 2): string {
  return n.toLocaleString("pt-BR", { minimumFractionDigits: casas, maximumFractionDigits: casas });
}
export function reais(n: number): string { return `R$ ${fmt(n)}`; }
export function pct(n: number): string { return `${fmt(n * 100, 0)}%`; }

export interface Cliente { nome: string; objetivo: Objetivo; meta?: number; margem?: number }

// Frase de resumo do topo do painel e da abertura do relatório.
export function resumo(cliente: Cliente, atual: Linha[], anterior: Linha[]): string {
  const t = somar(atual);
  if (!temDadosSuficientes(t)) return "Ainda há poucos dados neste período para tirar conclusões.";
  const p = PRINCIPAL[cliente.objetivo];
  const i = indicadores(t);
  const ia = indicadores(somar(anterior));
  const valor = i[p.metrica];
  const d = variacao(valor, ia[p.metrica]);
  const estavel = d !== null && Math.abs(d) < 0.01;
  const bom = d === null || estavel ? null : p.maiorMelhor ? d > 0 : d < 0;
  const sit = contraMeta(valor, cliente.meta, p.maiorMelhor);

  const partes: string[] = [];
  const abertura =
    sit === "fora" ? (bom ? "Melhorando, mas fora da meta" : "Atenção")
    : estavel ? "Período estável"
    : bom === null ? "Período" : bom ? "Período bom" : "Período mais fraco";
  if (cliente.objetivo === "vender") {
    partes.push(`${abertura}: ${reais(t.valorVendas)} em vendas com ${reais(t.investimento)} investidos (ROAS ${fmt(valor ?? 0)})`);
  } else if (cliente.objetivo === "contatos") {
    partes.push(`${abertura}: ${fmt(t.resultados, 0)} contatos a ${reais(valor ?? 0)} cada`);
  } else if (cliente.objetivo === "alcance") {
    partes.push(`${abertura}: ${fmt(t.alcance, 0)} pessoas alcançadas a ${reais(valor ?? 0)} por mil`);
  } else {
    partes.push(`${abertura}: ${fmt(t.engajamento, 0)} interações e ${fmt(t.seguidores, 0)} seguidores novos`);
  }
  if (d !== null && !estavel) partes[0] += `, ${pct(Math.abs(d))} ${(d >= 0) === p.maiorMelhor ? "melhor" : "pior"} que o período anterior`;
  partes[0] += ".";

  if (cliente.objetivo === "vender" && cliente.margem) {
    const lucro = lucroDosAnuncios(t, cliente.margem);
    partes.push(lucro >= 0 ? `Dando lucro: ${reais(lucro)}.` : `Dando prejuízo: ${reais(-lucro)}.`);
  }
  if (sit === "fora") partes.push(`Fora da meta (${p.nome} ${fmt(cliente.meta!)}).`);
  if (sit === "dentro") partes.push(`Dentro da meta.`);

  const al = alertas(atual, anterior, cliente.objetivo);
  const prioridade: TipoAlerta[] = ["criativo_cansou", "poucos_cliques", "ficando_caro", "oportunidade"];
  al.sort((x, y) => prioridade.indexOf(x.tipo) - prioridade.indexOf(y.tipo));
  if (al[0]) partes.push(al[0].texto);
  return partes.join(" ");
}

export interface VisaoCliente {
  valor: number | null;
  variacao: number | null; // contra o período anterior
  situacao: Situacao;
  investimento: number;
  alertaPrincipal: Alerta | null;
  atencao: number; // maior = precisa mais de atenção (para ordenar a lista)
}

// Uma linha da visão geral da agência.
export function visaoCliente(cliente: Cliente, atual: Linha[], anterior: Linha[]): VisaoCliente {
  const t = somar(atual);
  const p = PRINCIPAL[cliente.objetivo];
  const suficiente = temDadosSuficientes(t);
  const valor = suficiente ? indicadores(t)[p.metrica] : null;
  const ant = somar(anterior);
  const d = temDadosSuficientes(ant) ? variacao(valor, indicadores(ant)[p.metrica]) : null;
  const situacao = suficiente ? contraMeta(valor, cliente.meta, p.maiorMelhor) : "poucos_dados";
  const al = alertas(atual, anterior, cliente.objetivo);
  const prioridade: TipoAlerta[] = ["criativo_cansou", "poucos_cliques", "ficando_caro", "oportunidade"];
  al.sort((x, y) => prioridade.indexOf(x.tipo) - prioridade.indexOf(y.tipo));
  const piorou = d !== null && (p.maiorMelhor ? d < 0 : d > 0) ? Math.abs(d) : 0;
  const atencao =
    (situacao === "fora" ? 100 : 0) +
    al.filter((a) => a.tipo !== "oportunidade").length * 10 +
    (al.some((a) => a.tipo === "oportunidade") ? 3 : 0) +
    piorou;
  return { valor, variacao: d, situacao, investimento: t.investimento, alertaPrincipal: al[0] ?? null, atencao };
}
