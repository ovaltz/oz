// Traduz as linhas do banco (nomes com "_", horários em UTC) para o formato que as
// telas usam (core/src/modelo.ts). Sem acesso ao Supabase: dá para testar sozinho.

import { NOME_CAMPO, NOME_PERFIL, NOME_STATUS, dataCurta } from "@oz/agencia-core/formato";
import type {
  CampoData, Culpa, Espaco, Etiqueta, Evento, Perfil, StatusCobranca, StatusContrato, StatusJob, StatusOrcamento,
} from "@oz/agencia-core/modelo";

export interface Linhas {
  agencia: { nome: string; cor_primaria: string | null; endereco: string | null; email_contato: string | null; plano: string };
  membros: { user_id: string; perfil: Perfil; nome: string; ativo: boolean; acesso_ate: string | null }[];
  clientes: { id: string; numero: number; nome: string }[];
  jobs: {
    id: string; cliente_id: string; numero: number; campanha: string; descricao: string | null; status: StatusJob;
    chegada: string; inicio_previsto: string | null; inicio_real: string | null; entrega_prevista: string | null; entrega_real: string | null;
  }[];
  equipe: { job_id: string; user_id: string }[];
  historico: {
    id: number; job_id: string; autor: string | null; quando: string; tipo: string; campo: string | null;
    antes: string | null; depois: string | null; motivo: string | null; culpa: Culpa | null; etiqueta: Etiqueta | null; visivel_cliente: boolean;
  }[];
  drive: { cliente_id: string | null; tipo: string }[];
  orcamentos?: {
    id: string; job_id: string; versao: number; status: StatusOrcamento; validade: string | null;
    condicoes_pagamento: string | null; enviado_em: string | null; aprovado_em: string | null;
  }[];
  itens?: { id: string; orcamento_id: string; ordem: number; descricao: string; quantidade: number; unidade: string; valor_unitario: number }[];
  custos?: { item_id: string; custo_unitario: number }[];
  rodadas?: { id: string; job_id: string; objeto: "briefing" | "previa" | "orcamento" | "entrega"; orcamento_id: string | null; versao_ref: string; status: "aberta" | "aprovada" | "recusada" | "cancelada"; criado_em: string }[];
  etapas?: {
    rodada_id: string; ordem: number; aprovador_nome: string; status: "pendente" | "aprovada" | "recusada";
    decidido_em: string | null; decidido_nome: string | null; decidido_ip: string | null; decidido_user_agent: string | null; comentario: string | null;
  }[];
  cobrancas?: {
    id: string; job_id: string | null; orcamento_id: string | null; contrato_id: string | null; descricao: string;
    valor: number; vencimento: string; status: StatusCobranca; pago_em: string | null;
  }[];
  contratos?: { id: string; cliente_id: string; numero: number; titulo: string; status: StatusContrato }[];
  valoresHora?: { funcao: string; valor_hora: number }[];
}

/** "Mozilla/5.0 (Windows NT 10.0…) … Chrome/…" → "Chrome no Windows". */
export function navegador(ua: string | null): string | undefined {
  if (!ua) return undefined;
  const nav = /Edg\//.test(ua) ? "Edge" : /Chrome\//.test(ua) ? "Chrome" : /Firefox\//.test(ua) ? "Firefox" : /Safari\//.test(ua) ? "Safari" : "navegador";
  const so = /iPhone|iPad/.test(ua) ? "iPhone" : /Android/.test(ua) ? "Android" : /Windows/.test(ua) ? "Windows" : /Mac OS/.test(ua) ? "Mac" : /Linux/.test(ua) ? "Linux" : "";
  return so ? `${nav} no ${so}` : nav;
}

const CAMPO: Record<string, CampoData> = {
  chegada: "chegada", inicio_previsto: "inicioPrevisto", inicio_real: "inicioReal",
  entrega_prevista: "entregaPrevista", entrega_real: "entregaReal",
};
export const COLUNA_DATA: Record<CampoData, string> = Object.fromEntries(Object.entries(CAMPO).map(([k, v]) => [v, k])) as Record<CampoData, string>;

/** "2026-10-23T18:42:10.123+00:00" → "2026-10-23T15:42", no horário de São Paulo. */
export function horaLocal(iso: string): string {
  const p = Object.fromEntries(
    new Intl.DateTimeFormat("en-CA", {
      timeZone: "America/Sao_Paulo", year: "numeric", month: "2-digit", day: "2-digit", hour: "2-digit", minute: "2-digit", hourCycle: "h23",
    }).formatToParts(new Date(iso)).map((x) => [x.type, x.value]),
  );
  return `${p.year}-${p.month}-${p.day}T${p.hour}:${p.minute}`;
}

const nulo = <T,>(v: T | null): T | undefined => (v === null ? undefined : v);

export function evento(h: Linhas["historico"][number], nomeDe: (id: string | null) => string): Evento {
  const autor = h.autor ? nomeDe(h.autor) : h.tipo === "aprovacao" ? "Cliente" : "Sistema";
  const base = { jobId: h.job_id, quando: horaLocal(h.quando), autor, visivelCliente: h.visivel_cliente };
  const campo = h.campo ? CAMPO[h.campo] : undefined;
  switch (h.tipo) {
    case "criacao":
      return { ...base, texto: `${autor} criou o job` };
    case "campanha":
      return { ...base, texto: `${autor} mudou o nome de “${h.antes}” para “${h.depois}”` };
    case "status":
      return { ...base, texto: `${autor} moveu de ${NOME_STATUS[h.antes as StatusJob] ?? h.antes} para ${NOME_STATUS[h.depois as StatusJob] ?? h.depois}` };
    case "data":
      if (campo && h.antes && h.depois && h.culpa) {
        return {
          ...base, texto: `${autor} mudou a ${NOME_CAMPO[campo]}`,
          data: { campo, antes: h.antes, depois: h.depois, motivo: h.motivo ?? "", culpa: h.culpa, etiqueta: nulo(h.etiqueta) },
        };
      }
      return { ...base, texto: `${autor} marcou a ${campo ? NOME_CAMPO[campo] : "data"} para ${h.depois ? dataCurta(h.depois) : "—"}` };
    case "orcamento":
      return { ...base, texto: `Orçamento ${h.depois}` };
    case "aprovacao":
      return { ...base, texto: `${h.antes}: ${h.depois}` };
    default:
      return { ...base, texto: h.depois ?? h.tipo };
  }
}

export function montarEspaco(l: Linhas): Espaco {
  const nomeDe = (id: string | null) => l.membros.find((m) => m.user_id === id)?.nome ?? "Alguém";
  const comDrive = new Set(l.drive.filter((d) => d.tipo === "cliente").map((d) => d.cliente_id));
  return {
    agencia: {
      nome: l.agencia.nome,
      cor: l.agencia.cor_primaria ?? "#1a1a1a",
      endereco: l.agencia.endereco ?? "",
      email: l.agencia.email_contato ?? "",
      plano: (["basico", "essencial", "pro"].includes(l.agencia.plano) ? l.agencia.plano : "basico") as Espaco["agencia"]["plano"],
    },
    membros: l.membros
      .filter((m) => m.ativo)
      .map((m) => ({ id: m.user_id, nome: m.nome, perfil: m.perfil, papel: NOME_PERFIL[m.perfil], acessoAte: nulo(m.acesso_ate)?.slice(0, 10) })),
    clientes: l.clientes.map((c) => ({ id: c.id, numero: c.numero, nome: c.nome, driveConectado: comDrive.has(c.id), analytics: false })),
    jobs: l.jobs.map((j) => ({
      id: j.id, clienteId: j.cliente_id, numero: j.numero, campanha: j.campanha, descricao: j.descricao ?? "", status: j.status,
      equipe: l.equipe.filter((e) => e.job_id === j.id).map((e) => e.user_id),
      chegada: j.chegada, inicioPrevisto: nulo(j.inicio_previsto), inicioReal: nulo(j.inicio_real),
      entregaPrevista: nulo(j.entrega_prevista), entregaReal: nulo(j.entrega_real),
    })),
    eventos: l.historico.map((h) => evento(h, nomeDe)),
    orcamentos: (l.orcamentos ?? []).map((o) => ({
      id: o.id, jobId: o.job_id, versao: o.versao, status: o.status, validade: nulo(o.validade),
      condicoesPagamento: nulo(o.condicoes_pagamento),
      enviadoEm: o.enviado_em ? horaLocal(o.enviado_em).slice(0, 10) : undefined,
      aprovadoEm: o.aprovado_em ? horaLocal(o.aprovado_em).slice(0, 10) : undefined,
      itens: (l.itens ?? [])
        .filter((i) => i.orcamento_id === o.id)
        .sort((a, b) => a.ordem - b.ordem)
        .map((i) => ({
          id: i.id, descricao: i.descricao, quantidade: Number(i.quantidade), unidade: i.unidade, valorUnitario: Number(i.valor_unitario),
          custoUnitario: (() => { const c = l.custos?.find((x) => x.item_id === i.id); return c ? Number(c.custo_unitario) : undefined; })(),
        })),
    })),
    rodadas: (l.rodadas ?? []).map((r) => ({
      id: r.id, jobId: r.job_id, orcamentoId: nulo(r.orcamento_id), objeto: r.objeto, versao: r.versao_ref, status: r.status,
      enviadaEm: horaLocal(r.criado_em), token: "",
      etapas: (l.etapas ?? [])
        .filter((x) => x.rodada_id === r.id)
        .sort((a, b) => a.ordem - b.ordem)
        .map((x) => ({
          ordem: x.ordem, nome: x.aprovador_nome, cargo: "", status: x.status,
          decididoEm: x.decidido_em ? horaLocal(x.decidido_em) : undefined, ip: nulo(x.decidido_ip) ?? undefined,
          navegador: navegador(x.decidido_user_agent), comentario: nulo(x.comentario),
        })),
    })),
    cobrancas: (l.cobrancas ?? []).map((c) => {
      const job = l.jobs.find((j) => j.id === c.job_id);
      const contrato = l.contratos?.find((k) => k.id === c.contrato_id);
      return {
        id: c.id, clienteId: job?.cliente_id ?? contrato?.cliente_id ?? "", jobId: nulo(c.job_id), orcamentoId: nulo(c.orcamento_id),
        descricao: c.descricao, valor: Number(c.valor), vencimento: c.vencimento, status: c.status, pagoEm: nulo(c.pago_em),
      };
    }),
    contratos: (l.contratos ?? []).map((k) => ({ clienteId: k.cliente_id, numero: k.numero, titulo: k.titulo, status: k.status })),
    valoresHora: (l.valoresHora ?? []).map((v) => ({ funcao: v.funcao, valorHora: Number(v.valor_hora) })),
    arquivos: [],
  };
}
