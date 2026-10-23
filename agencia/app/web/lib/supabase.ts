// Conexão com o Supabase pelo servidor do site, com a sessão da pessoa nos cookies.
// Só a chave pública: quem decide o que cada um vê são as regras do banco.

import { createServerClient } from "@supabase/ssr";
import { cookies } from "next/headers";

export const SUPABASE_URL = process.env.NEXT_PUBLIC_SUPABASE_URL ?? "";
export const SUPABASE_CHAVE = process.env.NEXT_PUBLIC_SUPABASE_PUBLISHABLE_KEY ?? "";
export const supabaseConfigurado = () => SUPABASE_URL !== "" && SUPABASE_CHAVE !== "";

export async function supabaseServidor() {
  const jar = await cookies();
  return createServerClient(SUPABASE_URL, SUPABASE_CHAVE, {
    cookies: {
      getAll: () => jar.getAll(),
      setAll: (lista) => {
        try {
          for (const { name, value, options } of lista) jar.set(name, value, options);
        } catch {
          // Página (não ação): não dá para gravar cookie aqui; o proxy renova a sessão.
        }
      },
    },
  });
}
