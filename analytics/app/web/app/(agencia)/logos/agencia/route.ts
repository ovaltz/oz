import { contexto } from "@/lib/contexto.ts";
import { respostaLogo } from "@/lib/logo.ts";

export async function GET() {
  const { b, agenciaId } = await contexto();
  return respostaLogo(b, agenciaId, "agencia");
}
