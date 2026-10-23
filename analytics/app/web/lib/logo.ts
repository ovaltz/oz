import type { Banco } from "./banco.ts";
import { obterLogo } from "./banco.ts";

export async function respostaLogo(b: Banco, agenciaId: string, alvo: { cliente: string } | "agencia"): Promise<Response> {
  const l = await obterLogo(b, agenciaId, alvo);
  if (!l) return new Response("Sem logo", { status: 404 });
  return new Response(new Uint8Array(l.dados), {
    headers: { "content-type": l.tipo, "cache-control": "private, max-age=60", "x-content-type-options": "nosniff" },
  });
}
