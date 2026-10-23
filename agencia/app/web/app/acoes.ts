"use server";

// Tudo que grava no banco passa por aqui. Quem confere permissão e regras é o banco;
// a mensagem de erro dele (em português) volta para a tela.

import { revalidatePath } from "next/cache";
import { cookies, headers } from "next/headers";
import { redirect } from "next/navigation";
import type { CampoData, Culpa, Etiqueta, StatusJob } from "@oz/agencia-core/modelo";
import { validarMudancaData } from "@oz/agencia-core/prazos";
import { COLUNA_DATA } from "@/lib/mapear.ts";
import { supabaseServidor } from "@/lib/supabase.ts";

export type Resultado = { erro?: string; ok?: boolean };

const ERRO_TECNICO = "Não deu para salvar agora. Tente de novo em instantes.";
function mensagem(e: { message?: string; code?: string } | null): string | undefined {
  if (!e) return undefined;
  if (e.code === "42501") return "Seu perfil não pode fazer isso.";
  // Erros das regras do banco já vêm em português (código P0001).
  return e.code === "P0001" || e.code === "P0002" ? e.message : ERRO_TECNICO;
}

async function logado() {
  const sb = await supabaseServidor();
  const { data } = await sb.auth.getUser();
  if (!data.user) redirect("/entrar");
  return sb;
}

// --- Entrar e sair ---------------------------------------------------------

export async function entrarComEmail(_: Resultado, form: FormData): Promise<Resultado> {
  const email = String(form.get("email") ?? "").trim().toLowerCase();
  if (!/^[^@\s]+@[^@\s]+\.[^@\s]+$/.test(email)) return { erro: "Confira o e-mail." };
  const sb = await supabaseServidor();
  const origem = (await headers()).get("origin") ?? "";
  const { error } = await sb.auth.signInWithOtp({ email, options: { emailRedirectTo: `${origem}/auth/confirmar` } });
  if (error) {
    return { erro: error.status === 429 ? "Muitos pedidos seguidos. Espere alguns minutos e tente de novo." : "Não deu para mandar o e-mail agora." };
  }
  return { ok: true };
}

export async function sair() {
  const sb = await supabaseServidor();
  await sb.auth.signOut();
  redirect("/entrar");
}

export async function abrirExemplo() {
  (await cookies()).set("oz-exemplo", "1", { path: "/", maxAge: 60 * 60 * 24 * 30, sameSite: "lax" });
  redirect("/");
}

export async function sairDoExemplo() {
  const jar = await cookies();
  jar.delete("oz-exemplo");
  jar.delete("oz-como");
  redirect("/entrar");
}

// --- Agência, clientes e jobs ---------------------------------------------

export async function criarAgencia(_: Resultado, form: FormData): Promise<Resultado> {
  const nome = String(form.get("agencia") ?? "").trim();
  const dono = String(form.get("nome") ?? "").trim();
  if (nome.length < 2 || dono.length < 2) return { erro: "Preencha o nome da agência e o seu nome." };
  const sb = await logado();
  const { error } = await sb.rpc("criar_agencia", { p_nome: nome, p_nome_dono: dono });
  if (error) return { erro: mensagem(error) };
  redirect("/");
}

export async function criarCliente(_: Resultado, form: FormData): Promise<Resultado> {
  const nome = String(form.get("nome") ?? "").trim();
  const agenciaId = String(form.get("agencia") ?? "");
  if (nome.length < 2) return { erro: "Escreva o nome do cliente." };
  const sb = await logado();
  const contato = (k: string) => String(form.get(k) ?? "").trim() || null;
  const { error } = await sb.from("clientes").insert({
    agencia_id: agenciaId, nome,
    contato_nome: contato("contato_nome"), contato_email: contato("contato_email"), contato_telefone: contato("contato_telefone"),
  });
  if (error) return { erro: mensagem(error) };
  revalidatePath("/clientes");
  return { ok: true };
}

export async function criarJob(_: Resultado, form: FormData): Promise<Resultado> {
  const cliente = String(form.get("cliente") ?? "");
  const campanha = String(form.get("campanha") ?? "").trim();
  const entrega = String(form.get("entrega") ?? "");
  if (!cliente) return { erro: "Escolha o cliente." };
  if (campanha.length < 2) return { erro: "Escreva o nome da campanha." };
  const sb = await logado();
  const { data, error } = await sb
    .from("jobs")
    .insert({ cliente_id: cliente, campanha, descricao: String(form.get("descricao") ?? "").trim() || null, entrega_prevista: entrega || null })
    .select("id")
    .single();
  if (error) return { erro: mensagem(error) };
  redirect(`/jobs/${data.id}`);
}

// --- Datas e status --------------------------------------------------------

export async function alterarData(m: {
  jobId: string; campo: CampoData; antes?: string; depois: string; motivo?: string; culpa?: Culpa; etiqueta?: Etiqueta;
}): Promise<Resultado> {
  const problemas = validarMudancaData(m);
  if (problemas.length) return { erro: problemas.join(" ") };
  const sb = await logado();
  const { error } = await sb.rpc("alterar_data_job", {
    p_job: m.jobId, p_campo: COLUNA_DATA[m.campo], p_data: m.depois,
    p_motivo: m.motivo?.trim() || null, p_culpa: m.culpa ?? null, p_etiqueta: m.etiqueta ?? null,
  });
  if (error) return { erro: mensagem(error) };
  revalidatePath(`/jobs/${m.jobId}`);
  return { ok: true };
}

export async function mudarStatus(jobId: string, status: StatusJob): Promise<Resultado> {
  const sb = await logado();
  const { error } = await sb.rpc("mudar_status_job", { p_job: jobId, p_status: status });
  if (error) return { erro: mensagem(error) };
  revalidatePath(`/jobs/${jobId}`);
  revalidatePath("/esteira");
  return { ok: true };
}
