// Números, datas e nomes do jeito que aparecem na tela.

import type { Cliente, Contrato, Culpa, Etiqueta, Job, Orcamento, Perfil, StatusJob } from "./modelo.ts";

const quatro = (n: number) => (n < 10000 ? String(n).padStart(4, "0") : String(n));

export const codigoCliente = (c: Pick<Cliente, "numero">) => quatro(c.numero);
export const codigoJob = (c: Pick<Cliente, "numero">, j: Pick<Job, "numero">) => `${quatro(c.numero)}-${quatro(j.numero)}`;
export const codigoOrcamento = (c: Pick<Cliente, "numero">, j: Pick<Job, "numero">, o: Pick<Orcamento, "versao">) =>
  `ORC-${codigoJob(c, j)} v${o.versao}`;
export const codigoContrato = (c: Pick<Cliente, "numero">, k: Pick<Contrato, "numero">) =>
  `CTR-${quatro(c.numero)}${k.numero > 1 ? "-" + String(k.numero).padStart(2, "0") : ""}`;

/** Como chamar a pessoa: "Paula Reis" → "Paula"; "Dra. Renata Lima" → "Dra. Renata". */
export function primeiroNome(nome: string): string {
  const p = nome.trim().split(/\s+/);
  return /^(dr|dra|sr|sra|prof|profa)\.?$/i.test(p[0]) && p[1] ? `${p[0]} ${p[1]}` : p[0];
}

export function reais(n: number): string {
  return `R$ ${n.toLocaleString("pt-BR", { minimumFractionDigits: 0, maximumFractionDigits: 0 })}`;
}

export function porcento(n: number): string {
  return `${Math.round(n * 100)}%`;
}

/** "2026-10-23" ou "2026-10-23T15:42" → "23/10" */
export function dataCurta(iso: string): string {
  return `${iso.slice(8, 10)}/${iso.slice(5, 7)}`;
}

export function hora(iso: string): string {
  return iso.length > 10 ? iso.slice(11, 16).replace(":", "h") : "";
}

const DIAS = ["dom", "seg", "ter", "qua", "qui", "sex", "sáb"];
const DIAS_LONGOS = ["domingo", "segunda", "terça", "quarta", "quinta", "sexta", "sábado"];
const MESES = ["janeiro", "fevereiro", "março", "abril", "maio", "junho", "julho", "agosto", "setembro", "outubro", "novembro", "dezembro"];

export function diaDaSemana(iso: string): number {
  return new Date(iso.slice(0, 10) + "T12:00:00Z").getUTCDay();
}

/** Data relativa a hoje: "hoje", "ontem", "amanhã", "sex 24/10". */
export function quando(iso: string, hoje: string): string {
  const d = diasEntre(hoje, iso);
  if (d === 0) return "hoje";
  if (d === -1) return "ontem";
  if (d === 1) return "amanhã";
  return `${DIAS[diaDaSemana(iso)]} ${dataCurta(iso)}`;
}

export function dataPorExtenso(iso: string): string {
  return `${DIAS_LONGOS[diaDaSemana(iso)]}, ${Number(iso.slice(8, 10))} de ${MESES[Number(iso.slice(5, 7)) - 1]}`;
}

export function nomeMes(iso: string): string {
  return MESES[Number(iso.slice(5, 7)) - 1];
}

/** Dias de a até b (b - a). */
export function diasEntre(a: string, b: string): number {
  const ms = Date.parse(b.slice(0, 10) + "T00:00:00Z") - Date.parse(a.slice(0, 10) + "T00:00:00Z");
  return Math.round(ms / 86400000);
}

export function somarDias(iso: string, dias: number): string {
  const d = new Date(iso.slice(0, 10) + "T00:00:00Z");
  d.setUTCDate(d.getUTCDate() + dias);
  return d.toISOString().slice(0, 10);
}

export const NOME_STATUS: Record<StatusJob, string> = {
  entrada: "Entrada",
  briefing: "Briefing",
  producao: "Produção",
  aprovacao: "Aprovação",
  ajustes: "Ajustes",
  entregue: "Entregue",
  cancelado: "Cancelado",
};

export const NOME_ETIQUETA: Record<Etiqueta, string> = {
  briefing: "briefing",
  ajustes: "ajustes",
  aprovacao: "aprovação",
  material: "material",
  producao: "produção",
  terceiros: "terceiros",
};

export const NOME_CULPA: Record<Culpa, string> = { cliente: "cliente", agencia: "agência", externo: "externo" };

export const NOME_PERFIL: Record<Perfil, string> = {
  dono: "Dono",
  atendimento: "Atendimento",
  financeiro: "Financeiro",
  criacao: "Criação",
  freelancer: "Freelancer",
};

export const NOME_CAMPO = {
  chegada: "chegada",
  inicioPrevisto: "início previsto",
  inicioReal: "início real",
  entregaPrevista: "entrega prevista",
  entregaReal: "entrega real",
} as const;
