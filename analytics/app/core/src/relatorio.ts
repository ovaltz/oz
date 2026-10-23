// Relatório mensal que o cliente recebe (OnePage). Gera uma "fotografia" em JSON:
// depois de enviado, o relatório não muda mesmo que a agência reimporte planilhas.
// Linguagem para o cliente: resultado e comparação, sem alertas internos da agência.

import { somar, type Linha, type Objetivo } from "./modelo.ts";
import {
  contraMeta, indicadores, lucroDosAnuncios, PRINCIPAL, ranking, temDadosSuficientes, variacao,
  fmt, reais, pct, type Cliente, type Metrica, type Situacao,
} from "./analise.ts";

const MESES = ["janeiro", "fevereiro", "março", "abril", "maio", "junho", "julho", "agosto",
  "setembro", "outubro", "novembro", "dezembro"];

export function nomeMes(mes: string): string {
  const [a, m] = mes.split("-").map(Number);
  return `${MESES[m - 1]} de ${a}`;
}

export function mesAnterior(mes: string): string {
  const [a, m] = mes.split("-").map(Number);
  return m === 1 ? `${a - 1}-12` : `${a}-${String(m - 1).padStart(2, "0")}`;
}

// Meses (AAAA-MM) que têm dados, do mais recente ao mais antigo.
export function mesesComDados(linhas: Linha[]): string[] {
  return [...new Set(linhas.map((l) => l.data.slice(0, 7)).filter(Boolean))].sort().reverse();
}

export interface NumeroRelatorio { nome: string; valor: number | null; metrica?: Metrica; reais?: boolean; variacao: number | null; maiorMelhor: boolean }

export interface CriativoRelatorio {
  anuncio: string;
  campanha: string;
  investimento: number;
  dias: number;
  valor: number | null; // número principal do criativo
}

export interface Destaque extends CriativoRelatorio { motivo: string }

export interface ConteudoRelatorio {
  versao: 1;
  mes: string;
  nomeMes: string;
  cliente: string;
  objetivo: Objetivo;
  resumo: string;
  principal: NumeroRelatorio & { situacao: Situacao; meta?: number };
  apoio: NumeroRelatorio[];
  lucro: number | null;
  destaques: Destaque[];
  criativos: CriativoRelatorio[];
  diasComDados: number;
}

const MOTIVO: Record<Objetivo, (v: string) => string> = {
  vender: (v) => `Maior retorno do mês: cada R$ 1 investido voltou R$ ${v}`,
  contatos: (v) => `Contato mais barato do mês: ${v} por contato`,
  alcance: (v) => `Alcance mais barato do mês: ${v} por mil pessoas`,
  organico: (v) => `Mais engajamento do mês: ${v} interações a cada mil visualizações`,
};

function formatarPrincipal(o: Objetivo, v: number): string {
  if (o === "vender") return fmt(v);
  if (o === "organico") return fmt(v, 0);
  return reais(v);
}

export function montarRelatorio(cliente: Cliente, linhas: Linha[], mes: string): ConteudoRelatorio {
  const doMes = linhas.filter((l) => l.data.startsWith(mes));
  const ant = linhas.filter((l) => l.data.startsWith(mesAnterior(mes)));
  const t = somar(doMes), ta = somar(ant);
  const i = indicadores(t), ia = indicadores(ta);
  const p = PRINCIPAL[cliente.objetivo];
  const suficiente = temDadosSuficientes(t);
  const antSuficiente = temDadosSuficientes(ta);
  const valor = suficiente ? i[p.metrica] : null;
  const d = antSuficiente ? variacao(valor, ia[p.metrica]) : null;
  const situacao = suficiente ? contraMeta(valor, cliente.meta, p.maiorMelhor) : "poucos_dados";
  const v = (a: number, b: number) => (antSuficiente ? variacao(a, b) : null);

  const apoio: NumeroRelatorio[] =
    cliente.objetivo === "vender"
      ? [
          { nome: "Vendas", valor: t.valorVendas, reais: true, variacao: v(t.valorVendas, ta.valorVendas), maiorMelhor: true },
          { nome: "Investimento", valor: t.investimento, reais: true, variacao: v(t.investimento, ta.investimento), maiorMelhor: true },
          { nome: "Compras", valor: t.resultados, variacao: v(t.resultados, ta.resultados), maiorMelhor: true },
        ]
      : cliente.objetivo === "contatos"
        ? [
            { nome: "Contatos", valor: t.resultados, variacao: v(t.resultados, ta.resultados), maiorMelhor: true },
            { nome: "Investimento", valor: t.investimento, reais: true, variacao: v(t.investimento, ta.investimento), maiorMelhor: true },
            { nome: "Pessoas alcançadas", valor: t.alcance, variacao: v(t.alcance, ta.alcance), maiorMelhor: true },
          ]
        : [
            { nome: "Pessoas alcançadas", valor: t.alcance, variacao: v(t.alcance, ta.alcance), maiorMelhor: true },
            { nome: "Investimento", valor: t.investimento, reais: true, variacao: v(t.investimento, ta.investimento), maiorMelhor: true },
            { nome: "Cliques", valor: t.cliques, variacao: v(t.cliques, ta.cliques), maiorMelhor: true },
          ];

  // Criativos rodados no mês: todos que tiveram investimento ou impressões, do maior investimento ao menor.
  const porAnuncio = new Map<string, Linha[]>();
  for (const l of doMes) {
    const k = `${l.campanha}\u0000${l.anuncio}`;
    (porAnuncio.get(k) ?? porAnuncio.set(k, []).get(k)!).push(l);
  }
  const criativos: CriativoRelatorio[] = [...porAnuncio.values()]
    .map((ls) => {
      const tt = somar(ls);
      return {
        anuncio: ls[0].anuncio, campanha: ls[0].campanha, investimento: tt.investimento,
        dias: new Set(ls.map((l) => l.data)).size,
        valor: temDadosSuficientes(tt) ? indicadores(tt)[p.metrica] : null,
      };
    })
    .filter((c) => c.investimento > 0 || c.dias > 0)
    .sort((a, b) => b.investimento - a.investimento);

  // Destaques: os 3 melhores pelo número principal (com dados suficientes).
  const destaques: Destaque[] = ranking(doMes, p.metrica).slice(0, 3).map((r, n) => {
    const c = criativos.find((x) => x.anuncio === r.anuncio && x.campanha === r.campanha)!;
    const motivo = n === 0 ? MOTIVO[cliente.objetivo](formatarPrincipal(cliente.objetivo, r.valor)) : `${n + 1}º melhor resultado do mês`;
    return { ...c, motivo };
  });

  const lucro = cliente.objetivo === "vender" && cliente.margem && suficiente ? lucroDosAnuncios(t, cliente.margem) : null;

  return {
    versao: 1,
    mes,
    nomeMes: nomeMes(mes),
    cliente: cliente.nome,
    objetivo: cliente.objetivo,
    resumo: resumoCliente(cliente, mes, t, valor, d, situacao, lucro),
    principal: { nome: p.nome, valor, metrica: p.metrica, variacao: d, maiorMelhor: p.maiorMelhor, situacao, meta: cliente.meta },
    apoio,
    lucro,
    destaques,
    criativos,
    diasComDados: new Set(doMes.map((l) => l.data)).size,
  };
}

function resumoCliente(
  c: Cliente, mes: string, t: ReturnType<typeof somar>, valor: number | null, d: number | null,
  situacao: Situacao, lucro: number | null,
): string {
  const Mes = nomeMes(mes).split(" ")[0];
  const titulo = Mes[0].toUpperCase() + Mes.slice(1);
  if (valor === null) return `${titulo}: ainda há poucos dados para um resultado confiável.`;
  const p = PRINCIPAL[c.objetivo];
  let s: string;
  if (c.objetivo === "vender") s = `${titulo} teve ${reais(t.valorVendas)} em vendas com ${reais(t.investimento)} investidos em anúncios`;
  else if (c.objetivo === "contatos") s = `${titulo} trouxe ${fmt(t.resultados, 0)} contatos, a ${reais(valor)} cada`;
  else if (c.objetivo === "alcance") s = `${titulo} alcançou ${fmt(t.alcance, 0)} pessoas`;
  else s = `${titulo} teve ${fmt(t.engajamento, 0)} interações e ${fmt(t.seguidores, 0)} seguidores novos`;
  if (d !== null && Math.abs(d) >= 0.01) {
    const melhor = (d >= 0) === p.maiorMelhor;
    s += melhor ? `, com resultado ${pct(Math.abs(d))} melhor que o mês anterior` : `; o resultado ficou ${pct(Math.abs(d))} abaixo do mês anterior`;
  }
  s += ".";
  if (situacao === "dentro") s += " Dentro da meta combinada.";
  if (situacao === "fora") s += " Ainda abaixo da meta combinada; seguimos ajustando.";
  if (lucro !== null && lucro > 0) s += ` Lucro estimado com os anúncios: ${reais(lucro)}.`;
  return s;
}
