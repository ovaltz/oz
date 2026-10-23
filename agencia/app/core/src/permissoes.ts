// Quem pode o quê. Espelha as regras do banco (agencia/banco), que é quem de fato
// bloqueia; aqui serve só para a tela não mostrar botão que o banco vai recusar.

import type { Job, Membro, Perfil } from "./modelo.ts";

const em = (p: Perfil, ...lista: Perfil[]) => lista.includes(p);

export const verValores = (p: Perfil) => em(p, "dono", "atendimento", "financeiro");
export const verMargem = (p: Perfil) => em(p, "dono", "financeiro");
export const verCobrancas = (p: Perfil) => em(p, "dono", "atendimento", "financeiro");
export const mexerEmCobrancas = (p: Perfil) => em(p, "dono", "financeiro");
/** Cancelar, mudar valor ou vencimento de cobrança emitida, desfazer pagamento. */
export const ajusteSensivelEmCobranca = (p: Perfil) => p === "dono";
export const mudarDatas = (p: Perfil) => em(p, "dono", "atendimento");
export const criarLinkCliente = (p: Perfil) => em(p, "dono", "atendimento");
export const criarJob = (p: Perfil) => em(p, "dono", "atendimento");
export const gerenciarEquipe = (p: Perfil) => p === "dono";

export function acessoValido(m: Membro, hoje: string): boolean {
  return !m.acessoAte || m.acessoAte >= hoje;
}

export function estaNaEquipe(job: Job, m: Membro): boolean {
  return job.equipe.includes(m.id);
}

/** Criação e Freelancer só veem os jobs em que estão escalados. */
export function verJob(m: Membro, job: Job, hoje: string): boolean {
  if (!acessoValido(m, hoje)) return false;
  return verValores(m.perfil) || estaNaEquipe(job, m);
}

export function moverJob(m: Membro, job: Job, hoje: string): boolean {
  if (!acessoValido(m, hoje)) return false;
  return em(m.perfil, "dono", "atendimento") || (em(m.perfil, "criacao", "freelancer") && estaNaEquipe(job, m));
}

export function pedirAprovacao(m: Membro, job: Job, objeto: "briefing" | "previa" | "orcamento" | "entrega", hoje: string): boolean {
  if (!acessoValido(m, hoje)) return false;
  if (objeto === "orcamento") return verValores(m.perfil);
  return moverJob(m, job, hoje);
}
