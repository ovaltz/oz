"use client";

// Conexão com o Supabase feita pelo navegador de quem está usando (só a chave pública).
// Usada na aprovação do cliente: assim o banco registra o IP de quem aprovou, e não o do site.

import { createBrowserClient } from "@supabase/ssr";

export function supabaseNavegador() {
  return createBrowserClient(process.env.NEXT_PUBLIC_SUPABASE_URL!, process.env.NEXT_PUBLIC_SUPABASE_PUBLISHABLE_KEY!);
}
