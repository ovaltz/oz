// Partes da sessão que não dependem do Next (dá para testar pela linha de comando).

import type { Espaco, Membro } from "@oz/agencia-core/modelo";

export function hojeIso(): string {
  // Data de São Paulo, para "hoje" não virar no meio da noite.
  return new Intl.DateTimeFormat("en-CA", { timeZone: "America/Sao_Paulo" }).format(new Date());
}

export function escolherMembro(e: Espaco, id: string | undefined): Membro {
  return e.membros.find((m) => m.id === id) ?? e.membros.find((m) => m.perfil === "dono")!;
}
