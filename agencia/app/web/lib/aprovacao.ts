// O que a página de aprovação do cliente mostra. Vem do banco (ver_aprovacao, que já
// esconde motivo, culpa, custo e margem) ou da agência de exemplo.

import { NOME_CAMPO, NOME_STATUS, dataCurta } from "@oz/agencia-core/formato";
import { subtotal, total } from "@oz/agencia-core/preco";
import type { Espaco, Etiqueta, StatusJob } from "@oz/agencia-core/modelo";
import { codigoJob } from "@oz/agencia-core/formato";
import { horaLocal } from "./mapear.ts";

export interface PaginaAprovacao {
  agencia: { nome: string; cor: string; endereco: string; email: string };
  cliente?: string;
  job: { codigo: string; campanha: string };
  rodada: { objeto: string; versao: string; status: string; enviadaEm?: string };
  minha?: { ordem: number; nome: string; status: string };
  etapas: { ordem: number; nome: string; status: string; decididoEm?: string }[];
  orcamento?: { itens: { descricao: string; quantidade: number; unidade: string; subtotal: number }[]; total: number; validade?: string; condicoes?: string };
  linha: { quando: string; texto: string; etiqueta?: Etiqueta }[];
}

const OBJETO: Record<string, string> = { briefing: "Briefing", previa: "Prévia", orcamento: "Orçamento", entrega: "Entrega" };
const CAMPO: Record<string, string> = {
  chegada: NOME_CAMPO.chegada, inicio_previsto: NOME_CAMPO.inicioPrevisto, inicio_real: NOME_CAMPO.inicioReal,
  entrega_prevista: NOME_CAMPO.entregaPrevista, entrega_real: NOME_CAMPO.entregaReal,
};
const maiuscula = (t: string) => t.charAt(0).toUpperCase() + t.slice(1);

type Json = Record<string, any>;

/** Resposta de ver_aprovacao(token) → página. */
export function deBanco(j: Json): PaginaAprovacao {
  const linha = ((j.linha_do_tempo ?? []) as Json[])
    .map((ev) => {
      const quando = horaLocal(ev.quando);
      switch (ev.tipo) {
        case "criacao": return { quando, texto: "Job aberto" };
        case "data": return { quando, texto: `${maiuscula(CAMPO[ev.campo] ?? "data")} mudou para ${dataCurta(ev.valor)}`, etiqueta: ev.etiqueta ?? undefined };
        case "status": return { quando, texto: `Etapa: ${NOME_STATUS[ev.valor as StatusJob] ?? ev.valor}` };
        case "orcamento": return { quando, texto: `Orçamento ${ev.valor}` };
        case "aprovacao": return { quando, texto: `${OBJETO[ev.campo] ?? "Aprovação"}: ${ev.valor}` };
        default: return { quando, texto: String(ev.valor ?? ev.tipo) };
      }
    })
    .reverse();
  const o = j.orcamento as Json | null;
  return {
    agencia: { nome: j.agencia?.nome ?? "", cor: j.agencia?.cor_primaria ?? "#1a1a1a", endereco: j.agencia?.endereco ?? "", email: j.agencia?.email ?? "" },
    job: { codigo: j.job?.codigo ?? "", campanha: j.job?.campanha ?? "" },
    rodada: { objeto: j.rodada?.objeto, versao: j.rodada?.versao, status: j.rodada?.status },
    minha: j.minha_etapa ? { ordem: j.minha_etapa.ordem, nome: j.minha_etapa.nome, status: j.minha_etapa.status } : undefined,
    etapas: ((j.etapas ?? []) as Json[]).map((x) => ({ ordem: x.ordem, nome: x.nome, status: x.status, decididoEm: x.decidido_em ? horaLocal(x.decidido_em) : undefined })),
    orcamento: o
      ? {
          itens: ((o.itens ?? []) as Json[]).map((i) => ({ descricao: i.descricao, quantidade: Number(i.quantidade), unidade: i.unidade, subtotal: Number(i.subtotal) })),
          total: Number(o.total), validade: o.validade ?? undefined, condicoes: o.condicoes_pagamento ?? undefined,
        }
      : undefined,
    linha,
  };
}

/** Agência de exemplo → página (para o link de exemplo funcionar sem banco). */
export function deExemplo(e: Espaco, token: string): PaginaAprovacao | null {
  const r = e.rodadas.find((x) => x.token === token);
  if (!r) return null;
  const j = e.jobs.find((x) => x.id === r.jobId)!;
  const c = e.clientes.find((x) => x.id === j.clienteId)!;
  const pendente = r.etapas.filter((x) => x.status === "pendente").sort((a, b) => a.ordem - b.ordem)[0];
  const orc = r.objeto === "orcamento" ? e.orcamentos.find((o) => o.jobId === j.id && o.status === "enviado") : undefined;
  return {
    agencia: { nome: e.agencia.nome, cor: e.agencia.cor, endereco: e.agencia.endereco, email: e.agencia.email },
    cliente: c.nome,
    job: { codigo: codigoJob(c, j), campanha: j.campanha },
    rodada: { objeto: r.objeto, versao: r.versao, status: r.status, enviadaEm: r.enviadaEm },
    minha: pendente ? { ordem: pendente.ordem, nome: pendente.nome, status: pendente.status } : undefined,
    etapas: r.etapas.map((x) => ({ ordem: x.ordem, nome: x.nome, status: x.status, decididoEm: x.decididoEm })),
    orcamento: orc
      ? { itens: orc.itens.map((i) => ({ descricao: i.descricao, quantidade: i.quantidade, unidade: i.unidade, subtotal: subtotal(i) })), total: total(orc.itens) }
      : undefined,
    linha: e.eventos
      .filter((ev) => ev.jobId === j.id && ev.visivelCliente)
      .sort((a, b) => b.quando.localeCompare(a.quando))
      .map((ev) => ev.data
        ? { quando: ev.quando, texto: `${maiuscula(NOME_CAMPO[ev.data.campo])} mudou para ${dataCurta(ev.data.depois)}`, etiqueta: ev.data.etiqueta }
        : { quando: ev.quando, texto: ev.texto }),
  };
}
