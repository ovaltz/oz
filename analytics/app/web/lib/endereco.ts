import { headers } from "next/headers";

// Endereço público do app (para montar o link que vai para o cliente).
export async function enderecoBase(): Promise<string> {
  if (process.env.OZ_ENDERECO) return process.env.OZ_ENDERECO.replace(/\/$/, "");
  const h = await headers();
  const host = h.get("x-forwarded-host") ?? h.get("host") ?? "localhost:3000";
  const proto = h.get("x-forwarded-proto") ?? (host.startsWith("localhost") ? "http" : "https");
  return `${proto}://${host}`;
}
