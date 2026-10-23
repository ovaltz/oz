// Quem está usando e qual é a agência. Por enquanto é a agência de exemplo, e
// "Ver como" troca a pessoa para conferir o que cada perfil enxerga.
// Quando o login (Supabase) entrar, isto passa a vir da conta da pessoa.

import { cookies } from "next/headers";
import { espacoExemplo } from "@oz/agencia-core/exemplo";
import type { Espaco, Membro } from "@oz/agencia-core/modelo";
import { escolherMembro, hojeIso } from "./espaco.ts";

export { hojeIso };

export async function sessao(): Promise<{ e: Espaco; eu: Membro; hoje: string }> {
  const hoje = hojeIso();
  const e = espacoExemplo(hoje);
  const id = (await cookies()).get("oz-como")?.value;
  return { e, eu: escolherMembro(e, id), hoje };
}
