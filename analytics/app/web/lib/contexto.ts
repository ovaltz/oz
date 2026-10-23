import "server-only";
import { cache } from "react";
import { cookies } from "next/headers";
import { redirect } from "next/navigation";
import { banco } from "./banco.ts";
import { pode, usuarioDaSessao, type Nivel, type Usuario } from "./acesso.ts";
import { hojeIso, semearExemplo } from "./demo.ts";

export const COOKIE = "oz_sessao";

// Banco + quem está usando. Sem login, vai para "Entrar"; sem permissão, para o aviso.
// Toda tela e toda ação da agência passam por aqui.
// Uma vez por carregamento de página, mesmo que o menu e a tela perguntem.
const sessaoAtual = cache(async () => {
  const b = await banco();
  const usuario = await usuarioDaSessao(b, (await cookies()).get(COOKIE)?.value);
  if (usuario) await semearExemplo(b, usuario.agenciaId, hojeIso());
  return { b, usuario };
});

export async function contexto(nivel: Nivel = "ver"): Promise<{ b: Awaited<ReturnType<typeof banco>>; agenciaId: string; usuario: Usuario }> {
  const { b, usuario } = await sessaoAtual();
  if (!usuario) redirect("/entrar");
  if (!pode(usuario.papel, nivel)) redirect("/sem-permissao");
  return { b, agenciaId: usuario.agenciaId, usuario };
}

export async function gravarCookie(codigo: string): Promise<void> {
  (await cookies()).set(COOKIE, codigo, {
    httpOnly: true,
    secure: process.env.NODE_ENV === "production",
    sameSite: "lax",
    path: "/",
    maxAge: 60 * 60 * 24 * 30,
  });
}
