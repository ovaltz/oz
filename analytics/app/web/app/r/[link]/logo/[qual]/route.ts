import { banco } from "@/lib/banco.ts";
import { respostaLogo } from "@/lib/logo.ts";

// Logos da página do cliente: só abrem com um link válido.
export async function GET(_: Request, { params }: { params: Promise<{ link: string; qual: string }> }) {
  const { link, qual } = await params;
  if (!/^[A-Za-z0-9_-]{20,40}$/.test(link)) return new Response("Não encontrado", { status: 404 });
  const b = await banco();
  const c = await b.query<{ id: string; agencia_id: string }>("select id, agencia_id from clientes where link = $1", [link]);
  if (!c[0]) return new Response("Não encontrado", { status: 404 });
  if (qual === "agencia") return respostaLogo(b, c[0].agencia_id, "agencia");
  if (qual === "cliente") return respostaLogo(b, c[0].agencia_id, { cliente: c[0].id });
  return new Response("Não encontrado", { status: 404 });
}
