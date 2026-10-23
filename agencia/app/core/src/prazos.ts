// Prazos, esteira e "o que fazer agora".

import { diasEntre, somarDias } from "./formato.ts";
import type { CampoData, Culpa, Espaco, Etiqueta, Job, Membro, StatusJob } from "./modelo.ts";
import { mexerEmCobrancas, verJob } from "./permissoes.ts";

export const ORDEM_ESTEIRA: StatusJob[] = ["entrada", "briefing", "producao", "aprovacao", "ajustes", "entregue"];

export type Prazo =
  | { tipo: "sem_data" }
  | { tipo: "no_prazo"; dias: number }
  | { tipo: "hoje" }
  | { tipo: "atrasado"; dias: number }
  | { tipo: "entregue"; diasDepois: number };

export function prazo(job: Job, hoje: string): Prazo {
  if (job.status === "entregue" && job.entregaReal) {
    return { tipo: "entregue", diasDepois: job.entregaPrevista ? Math.max(0, diasEntre(job.entregaPrevista, job.entregaReal)) : 0 };
  }
  if (!job.entregaPrevista) return { tipo: "sem_data" };
  const d = diasEntre(hoje, job.entregaPrevista);
  if (d === 0) return { tipo: "hoje" };
  if (d < 0) return { tipo: "atrasado", dias: -d };
  return { tipo: "no_prazo", dias: d };
}

export const ativo = (j: Job) => j.status !== "entregue" && j.status !== "cancelado";

/**
 * Confere uma mudança de data com as mesmas regras do banco (alterar_data_job).
 * Devolve a lista de problemas; vazia quando pode salvar.
 */
export function validarMudancaData(m: {
  campo: CampoData;
  antes?: string;
  depois: string;
  motivo?: string;
  culpa?: Culpa;
  etiqueta?: Etiqueta;
}): string[] {
  const erros: string[] = [];
  if (!/^\d{4}-\d{2}-\d{2}$/.test(m.depois)) return ["Escolha a nova data."];
  if (!m.antes || m.antes === m.depois) return erros;
  if ((m.motivo ?? "").trim().length < 3) erros.push("Escreva o motivo.");
  if (!m.culpa) erros.push("Diga de quem foi: cliente, agência ou externo.");
  if (m.campo !== "chegada" && !m.etiqueta) erros.push("Escolha a etiqueta que o cliente vai ver.");
  return erros;
}

export function esteira(jobs: Job[], hoje: string, entreguesDesde = somarDias(hoje, -7)) {
  return ORDEM_ESTEIRA.map((status) => ({
    status,
    jobs: jobs
      .filter((j) => j.status === status && (status !== "entregue" || (j.entregaReal ?? "") >= entreguesDesde))
      .sort((a, b) => (a.entregaPrevista ?? "9999").localeCompare(b.entregaPrevista ?? "9999")),
  }));
}

export interface Alerta {
  tipo: "atraso" | "aprovacao_parada" | "orcamento_aprovado" | "esperando_cliente";
  jobId: string;
  titulo: string;
  texto: string;
  peso: number;
}

/** As coisas que precisam de alguém hoje, da mais urgente para a menos. */
export function oQueFazer(e: Espaco, quem: Membro, hoje: string): Alerta[] {
  const alertas: Alerta[] = [];
  const nomeCliente = (j: Job) => e.clientes.find((c) => c.id === j.clienteId)?.nome ?? "";
  const nomes = (ids: string[]) => ids.map((id) => e.membros.find((m) => m.id === id)?.nome).filter(Boolean).join(", ");
  const visiveis = e.jobs.filter((j) => verJob(quem, j, hoje));

  for (const j of visiveis.filter(ativo)) {
    const p = prazo(j, hoje);
    if (p.tipo === "atrasado") {
      alertas.push({
        tipo: "atraso", jobId: j.id, peso: 100 + p.dias,
        titulo: p.dias === 1 ? "Atrasado 1 dia" : `Atrasado ${p.dias} dias`,
        texto: `${nomeCliente(j)} · “${j.campanha}”. Com ${nomes(j.equipe) || "ninguém"}.`,
      });
    }
  }

  for (const r of e.rodadas.filter((r) => r.status === "aberta")) {
    const j = visiveis.find((x) => x.id === r.jobId);
    if (!j) continue;
    const parado = diasEntre(r.enviadaEm, hoje);
    if (parado < 2) continue;
    const pendente = r.etapas.filter((x) => x.status === "pendente").sort((a, b) => a.ordem - b.ordem)[0];
    const total = Math.max(...r.etapas.map((x) => x.ordem));
    alertas.push({
      tipo: "aprovacao_parada", jobId: j.id, peso: 60 + parado,
      titulo: `Aprovação parada há ${parado} dias`,
      texto: `${nomeCliente(j)} · ${r.versao}. Falta ${pendente?.nome ?? "alguém"} (etapa ${pendente?.ordem ?? total} de ${total}).`,
    });
  }

  if (mexerEmCobrancas(quem.perfil)) {
    for (const o of e.orcamentos.filter((o) => o.status === "aprovado" && o.aprovadoEm && diasEntre(o.aprovadoEm, hoje) <= 7)) {
      if (e.cobrancas.some((c) => c.jobId === o.jobId)) continue;
      const j = e.jobs.find((x) => x.id === o.jobId);
      if (!j) continue;
      alertas.push({
        tipo: "orcamento_aprovado", jobId: j.id, peso: 40,
        titulo: "Orçamento aprovado",
        texto: `${nomeCliente(j)} aprovou “${j.campanha}”. Já dá para registrar a cobrança.`,
      });
    }
  }

  for (const j of visiveis.filter((j) => ativo(j) && j.esperandoCliente)) {
    const d = diasEntre(j.esperandoCliente!.desde, hoje);
    if (d < 2) continue;
    alertas.push({
      tipo: "esperando_cliente", jobId: j.id, peso: 30 + d,
      titulo: `Esperando o cliente há ${d} dias`,
      texto: `${nomeCliente(j)} · ${j.esperandoCliente!.oque}.`,
    });
  }

  return alertas.sort((a, b) => b.peso - a.peso);
}

/** O que está esperando resposta do cliente (aprovações abertas e pendências). */
export function esperandoCliente(e: Espaco, quem: Membro, hoje: string) {
  const visiveis = e.jobs.filter((j) => verJob(quem, j, hoje));
  const itens: { jobId: string; texto: string; desde: string }[] = [];
  for (const r of e.rodadas.filter((r) => r.status === "aberta")) {
    if (visiveis.some((j) => j.id === r.jobId)) itens.push({ jobId: r.jobId, texto: r.versao, desde: r.enviadaEm });
  }
  for (const j of visiveis.filter((j) => ativo(j) && j.esperandoCliente)) {
    itens.push({ jobId: j.id, texto: j.esperandoCliente!.oque, desde: j.esperandoCliente!.desde });
  }
  return itens.sort((a, b) => a.desde.localeCompare(b.desde));
}

/** Prazos do mês: quanto foi entregue no prazo e de quem foram os atrasos. */
export function prazosDoMes(e: Espaco, hoje: string) {
  const mes = hoje.slice(0, 7);
  const entregues = e.jobs.filter((j) => j.status === "entregue" && j.entregaReal?.startsWith(mes));
  const noPrazo = entregues.filter((j) => !j.entregaPrevista || j.entregaReal! <= j.entregaPrevista).length;
  const culpa: Record<Culpa, number> = { cliente: 0, agencia: 0, externo: 0 };
  for (const ev of e.eventos) {
    if (ev.data && ev.quando.startsWith(mes) && ev.data.campo === "entregaPrevista" && ev.data.depois > ev.data.antes) {
      culpa[ev.data.culpa]++;
    }
  }
  return { entregues: entregues.length, noPrazo, taxa: entregues.length ? noPrazo / entregues.length : null, culpa };
}
