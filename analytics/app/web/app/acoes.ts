"use server";

import { redirect } from "next/navigation";
import { revalidatePath } from "next/cache";
import { importarCsv } from "@oz/analytics-core/importar";
import type { Objetivo, Plataforma } from "@oz/analytics-core/modelo";
import { contexto } from "@/lib/contexto.ts";
import { apagarCliente, atualizarCliente, criarCliente, gravarImportacao, type DadosCliente } from "@/lib/banco.ts";

const OBJETIVOS: Objetivo[] = ["vender", "contatos", "alcance", "organico"];
const PLATAFORMAS: Plataforma[] = ["meta", "tiktok", "google_ads", "youtube", "ga4"];
const LIMITE_ARQUIVO = 20 * 1024 * 1024; // 20 MB

// "15", "15,50", "R$ 15" → número; vazio → undefined.
function numeroOpcional(v: FormDataEntryValue | null): number | undefined {
  const t = String(v ?? "").replace(/[^\d,.-]/g, "").replace(",", ".");
  if (!t) return undefined;
  const n = Number(t);
  return Number.isFinite(n) ? n : undefined;
}

export type ErroCliente = string | null;

function lerCliente(f: FormData): DadosCliente | string {
  const nome = String(f.get("nome") ?? "").trim();
  const objetivo = String(f.get("objetivo") ?? "") as Objetivo;
  if (!nome) return "Escreva o nome do cliente.";
  if (nome.length > 80) return "Nome muito longo (até 80 letras).";
  if (!OBJETIVOS.includes(objetivo)) return "Escolha o objetivo do cliente.";
  const meta = numeroOpcional(f.get("meta"));
  if (meta !== undefined && meta <= 0) return "A meta precisa ser maior que zero.";
  const margemPct = objetivo === "vender" ? numeroOpcional(f.get("margem")) : undefined;
  if (margemPct !== undefined && (margemPct <= 0 || margemPct > 100)) return "A margem fica entre 1% e 100%.";
  return { nome, objetivo, meta, margem: margemPct === undefined ? undefined : margemPct / 100 };
}

export async function acaoCriarCliente(_: ErroCliente, f: FormData): Promise<ErroCliente> {
  const d = lerCliente(f);
  if (typeof d === "string") return d;
  const { b, agenciaId } = await contexto();
  const c = await criarCliente(b, agenciaId, d);
  revalidatePath("/");
  redirect(`/clientes/${c.id}/importar?novo=1`);
}

export async function acaoEditarCliente(id: string, _: ErroCliente, f: FormData): Promise<ErroCliente> {
  const d = lerCliente(f);
  if (typeof d === "string") return d;
  const { b, agenciaId } = await contexto();
  if (!(await atualizarCliente(b, agenciaId, id, d))) return "Cliente não encontrado.";
  revalidatePath("/");
  redirect(`/clientes/${id}`);
}

export async function acaoApagarCliente(id: string): Promise<void> {
  const { b, agenciaId } = await contexto();
  await apagarCliente(b, agenciaId, id);
  revalidatePath("/");
  redirect("/");
}

export interface ResultadoImportar {
  ok: boolean;
  mensagem: string;
  avisos: string[];
  colunas: string[];
}

export async function acaoImportar(clienteId: string, _: ResultadoImportar | null, f: FormData): Promise<ResultadoImportar> {
  const arquivo = f.get("arquivo");
  const plataforma = String(f.get("plataforma") ?? "") as Plataforma;
  if (!(arquivo instanceof File) || arquivo.size === 0) return { ok: false, mensagem: "Escolha a planilha (.csv).", avisos: [], colunas: [] };
  if (arquivo.size > LIMITE_ARQUIVO) return { ok: false, mensagem: "Planilha maior que 20 MB. Exporte um período menor.", avisos: [], colunas: [] };
  if (!PLATAFORMAS.includes(plataforma)) return { ok: false, mensagem: "Escolha de qual plataforma é a planilha.", avisos: [], colunas: [] };
  if (/\.(xlsx|xls)$/i.test(arquivo.name)) {
    return { ok: false, mensagem: "Por enquanto só .csv. No gerenciador, escolha exportar como CSV.", avisos: [], colunas: [] };
  }
  const r = importarCsv(await arquivo.text(), plataforma);
  const comData = r.linhas.filter((l) => l.data);
  if (comData.length === 0) {
    return { ok: false, mensagem: "Não achei nenhuma linha com dia. Exporte a planilha dividida por dia.", avisos: r.avisos, colunas: r.colunasReconhecidas };
  }
  const { b, agenciaId } = await contexto();
  const g = await gravarImportacao(b, agenciaId, clienteId, arquivo.name, plataforma, r.linhas);
  if (!g) return { ok: false, mensagem: "Cliente não encontrado.", avisos: [], colunas: [] };
  revalidatePath("/");
  revalidatePath(`/clientes/${clienteId}`);
  const br = (d: string) => `${d.slice(8, 10)}/${d.slice(5, 7)}/${d.slice(0, 4)}`;
  const sem = r.linhas.length - comData.length;
  return {
    ok: true,
    mensagem: `${g.gravadas} linhas importadas, de ${br(g.de)} a ${br(g.ate)}.` +
      (g.substituidas ? ` ${g.substituidas} linhas de dias que já existiam foram atualizadas.` : "") +
      (sem ? ` ${sem} linhas sem dia foram ignoradas.` : ""),
    avisos: r.avisos,
    colunas: r.colunasReconhecidas,
  };
}
