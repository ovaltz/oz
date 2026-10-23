"use server";

import { cookies } from "next/headers";
import { redirect } from "next/navigation";
import { revalidatePath } from "next/cache";
import { banco } from "@/lib/banco.ts";
import { COOKIE, contexto, gravarCookie } from "@/lib/contexto.ts";
import {
  criarConta, criarConvite, criarLinkSenha, criarSessao, encerrarSessao, entrar, mudarPapel, removerPessoa,
  usarConvite, type Papel,
} from "@/lib/acesso.ts";
import { enderecoBase } from "@/lib/endereco.ts";

const PAPEIS: Papel[] = ["dono", "edita", "ve"];
const txt = (f: FormData, k: string) => String(f.get(k) ?? "");

export async function acaoEntrar(_: string | null, f: FormData): Promise<string | null> {
  const b = await banco();
  const r = await entrar(b, txt(f, "email"), txt(f, "senha"));
  if (!r.ok) return r.erro;
  await gravarCookie(await criarSessao(b, r.usuario.id));
  redirect("/");
}

export async function acaoCriarConta(_: string | null, f: FormData): Promise<string | null> {
  if (txt(f, "senha") !== txt(f, "senha2")) return "As duas senhas não são iguais.";
  const b = await banco();
  const u = await criarConta(b, { agencia: txt(f, "agencia"), nome: txt(f, "nome"), email: txt(f, "email"), senha: txt(f, "senha") });
  if (typeof u === "string") return u;
  await gravarCookie(await criarSessao(b, u.id));
  redirect("/");
}

export async function acaoUsarConvite(codigo: string, _: string | null, f: FormData): Promise<string | null> {
  if (txt(f, "senha") !== txt(f, "senha2")) return "As duas senhas não são iguais.";
  const b = await banco();
  const u = await usarConvite(b, codigo, { nome: txt(f, "nome"), email: txt(f, "email"), senha: txt(f, "senha") });
  if (typeof u === "string") return u;
  await gravarCookie(await criarSessao(b, u.id));
  redirect("/");
}

export async function acaoSair(): Promise<void> {
  const c = await cookies();
  await encerrarSessao(await banco(), c.get(COOKIE)?.value);
  c.delete(COOKIE);
  redirect("/entrar");
}

// ---------- Equipe (só o dono) ----------

export async function acaoConvidar(_: string | null, f: FormData): Promise<string | null> {
  const papel = txt(f, "papel") as Papel;
  if (!PAPEIS.includes(papel)) return null;
  const { b, agenciaId } = await contexto("dono");
  return `${await enderecoBase()}/convite/${await criarConvite(b, agenciaId, papel)}`;
}

export async function acaoLinkSenha(usuarioId: string, _: string | null): Promise<string | null> {
  const { b, agenciaId } = await contexto("dono");
  const c = await criarLinkSenha(b, agenciaId, usuarioId);
  return c ? `${await enderecoBase()}/convite/${c}` : null;
}

export async function acaoMudarPapel(usuarioId: string, f: FormData): Promise<void> {
  const papel = txt(f, "papel") as Papel;
  if (!PAPEIS.includes(papel)) return;
  const { b, agenciaId } = await contexto("dono");
  const erro = await mudarPapel(b, agenciaId, usuarioId, papel);
  revalidatePath("/equipe");
  redirect(erro ? `/equipe?erro=${encodeURIComponent(erro)}` : "/equipe");
}

export async function acaoRemover(usuarioId: string): Promise<void> {
  const { b, agenciaId, usuario } = await contexto("dono");
  const erro = await removerPessoa(b, agenciaId, usuarioId);
  revalidatePath("/equipe");
  if (!erro && usuarioId === usuario.id) redirect("/entrar");
  redirect(erro ? `/equipe?erro=${encodeURIComponent(erro)}` : "/equipe");
}
