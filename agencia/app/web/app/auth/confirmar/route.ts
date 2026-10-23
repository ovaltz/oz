// O link do e-mail volta para cá: troca o código pela sessão e entra no site.

import { NextResponse, type NextRequest } from "next/server";
import { supabaseServidor } from "@/lib/supabase.ts";

export async function GET(req: NextRequest) {
  const url = req.nextUrl;
  const codigo = url.searchParams.get("code");
  const destino = url.clone();
  destino.search = "";

  if (codigo) {
    const sb = await supabaseServidor();
    const { error } = await sb.auth.exchangeCodeForSession(codigo);
    if (!error) {
      // Quem foi convidado entra na agência agora (o banco confere o e-mail).
      await sb.rpc("aceitar_convites");
      destino.pathname = "/";
      return NextResponse.redirect(destino);
    }
  }
  destino.pathname = "/entrar";
  destino.searchParams.set("erro", "link");
  return NextResponse.redirect(destino);
}
