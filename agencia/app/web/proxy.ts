// Roda antes de cada página: renova a sessão do Supabase e manda quem não entrou para /entrar.

import { createServerClient } from "@supabase/ssr";
import { NextResponse, type NextRequest } from "next/server";

const ABERTAS = ["/entrar", "/auth", "/a/", "/exemplo"];

export async function proxy(req: NextRequest) {
  let res = NextResponse.next({ request: req });
  const url = process.env.NEXT_PUBLIC_SUPABASE_URL;
  const chave = process.env.NEXT_PUBLIC_SUPABASE_PUBLISHABLE_KEY;
  const aberta = ABERTAS.some((p) => req.nextUrl.pathname.startsWith(p));
  const exemplo = req.cookies.get("oz-exemplo")?.value === "1";
  if (!url || !chave) return res;

  const supabase = createServerClient(url, chave, {
    cookies: {
      getAll: () => req.cookies.getAll(),
      setAll: (lista, cabecalhos) => {
        for (const { name, value } of lista) req.cookies.set(name, value);
        res = NextResponse.next({ request: req });
        for (const { name, value, options } of lista) res.cookies.set(name, value, options);
        for (const [k, v] of Object.entries(cabecalhos ?? {})) res.headers.set(k, v);
      },
    },
  });
  const { data } = await supabase.auth.getClaims();

  if (!data?.claims && !aberta && !exemplo) {
    const destino = req.nextUrl.clone();
    destino.pathname = "/entrar";
    destino.search = "";
    return NextResponse.redirect(destino);
  }
  return res;
}

export const config = {
  matcher: ["/((?!_next/static|_next/image|favicon.ico).*)"],
};
