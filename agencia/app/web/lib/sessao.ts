// Quem está usando e qual é a agência.
//  - Modo real: a pessoa entrou pelo e-mail; os dados vêm do Supabase (com as regras do banco).
//  - Modo exemplo: agência inventada, e "Ver como" troca a pessoa para conferir cada perfil.

import { cookies } from "next/headers";
import { redirect } from "next/navigation";
import { espacoExemplo } from "@oz/agencia-core/exemplo";
import type { Espaco, Membro } from "@oz/agencia-core/modelo";
import { carregarEspaco } from "./dados.ts";
import { escolherMembro, hojeIso } from "./espaco.ts";
import { supabaseConfigurado, supabaseServidor } from "./supabase.ts";

export { hojeIso };

export type Sessao = { e: Espaco; eu: Membro; hoje: string } & (
  | { modo: "exemplo" }
  | { modo: "real"; agenciaId: string; email: string }
);

export async function emExemplo(): Promise<boolean> {
  return (await cookies()).get("oz-exemplo")?.value === "1" || !supabaseConfigurado();
}

export async function usuario() {
  if (!supabaseConfigurado()) return null;
  const sb = await supabaseServidor();
  const { data } = await sb.auth.getUser();
  return data.user ? { sb, user: data.user } : null;
}

export async function sessao(): Promise<Sessao> {
  const hoje = hojeIso();
  if (await emExemplo()) {
    const e = espacoExemplo(hoje);
    const id = (await cookies()).get("oz-como")?.value;
    return { modo: "exemplo", e, eu: escolherMembro(e, id), hoje };
  }
  const u = await usuario();
  if (!u) redirect("/entrar");
  let carregado = await carregarEspaco(u.sb, u.user.id);
  if (!carregado) {
    // Convite feito depois que a pessoa entrou: aceita agora.
    const { data: aceitos } = await u.sb.rpc("aceitar_convites");
    if (aceitos) carregado = await carregarEspaco(u.sb, u.user.id);
  }
  if (!carregado) redirect("/comecar");
  return { modo: "real", ...carregado, hoje, email: u.user.email ?? "" };
}
