import { contexto } from "@/lib/contexto.ts";
import { respostaLogo } from "@/lib/logo.ts";

export async function GET(_: Request, { params }: { params: Promise<{ id: string }> }) {
  const { id } = await params;
  if (!/^[0-9a-f-]{36}$/i.test(id)) return new Response("Não encontrado", { status: 404 });
  const { b, agenciaId } = await contexto();
  return respostaLogo(b, agenciaId, { cliente: id });
}
