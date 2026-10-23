// Traduz as linhas do banco (nomes com "_", horários em UTC) para o formato que as
// telas usam (core/src/modelo.ts). Sem acesso ao Supabase: dá para testar sozinho.

import { NOME_CAMPO, NOME_PERFIL, NOME_STATUS, dataCurta } from "@oz/agencia-core/formato";
import type { CampoData, Culpa, Espaco, Etiqueta, Evento, Perfil, StatusJob } from "@oz/agencia-core/modelo";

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
    // Ainda não lidos do banco nesta etapa: aprovações, orçamentos, cobranças, contratos e arquivos.
    rodadas: [], orcamentos: [], cobrancas: [], contratos: [], arquivos: [], valoresHora: [],
  };
}
