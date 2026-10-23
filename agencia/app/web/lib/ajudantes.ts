// Atalhos para as telas: nomes, códigos e prazo em texto.

import { codigoJob, codigoOrcamento, dataCurta, quando } from "@oz/agencia-core/formato";
import { prazo } from "@oz/agencia-core/prazos";
import type { Cliente, Espaco, Job, Orcamento } from "@oz/agencia-core/modelo";

export function cliente(e: Espaco, id: string): Cliente {
  return e.clientes.find((c) => c.id === id)!;
}

/** Nome do cliente, ou "—" quando não há (ex.: cobrança avulsa). */
export function nomeCliente(e: Espaco, id: string): string {
  return e.clientes.find((c) => c.id === id)?.nome ?? "—";
}

export function codigo(e: Espaco, j: Job): string {
  return codigoJob(cliente(e, j.clienteId), j);
}

export function codigoOrc(e: Espaco, o: Orcamento): string {
  const j = e.jobs.find((x) => x.id === o.jobId)!;
  return codigoOrcamento(cliente(e, j.clienteId), j, o);
}

export function nomesEquipe(e: Espaco, j: Job): string {
  return j.equipe
    .map((id) => e.membros.find((m) => m.id === id))
    .filter((m) => m !== undefined)
    .map((m) => (m.perfil === "freelancer" ? `${m.nome} (freela)` : m.nome))
    .join(", ");
}

/** Texto e cor do prazo: "atrasado 1 dia" (laranja), "entrega hoje", "entrega 31/10". */
export function textoPrazo(j: Job, hoje: string): { texto: string; classe: string } {
  const p = prazo(j, hoje);
  switch (p.tipo) {
    case "atrasado":
      return { texto: p.dias === 1 ? "atrasado 1 dia" : `atrasado ${p.dias} dias`, classe: "ruim" };
    case "hoje":
      return { texto: "entrega hoje", classe: "" };
    case "no_prazo":
      return { texto: `entrega ${dataCurta(j.entregaPrevista!)}`, classe: "suave" };
    case "entregue":
      return p.diasDepois === 0
        ? { texto: `no prazo · ${dataCurta(j.entregaReal!)}`, classe: "bom" }
        : { texto: `${p.diasDepois} ${p.diasDepois === 1 ? "dia" : "dias"} depois`, classe: "ruim" };
    default:
      return { texto: "sem data de entrega", classe: "suave" };
  }
}

export function quandoEntrega(j: Job, hoje: string): string {
  return j.entregaPrevista ? quando(j.entregaPrevista, hoje) : "—";
}
