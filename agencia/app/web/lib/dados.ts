// Lê a agência da pessoa logada. As regras do banco (RLS) já filtram o que cada perfil vê:
// a Criação, por exemplo, recebe só os jobs em que está.

import type { SupabaseClient } from "@supabase/supabase-js";
import type { Espaco, Membro } from "@oz/agencia-core/modelo";
import { montarEspaco, type Linhas } from "./mapear.ts";

async function lista<T>(p: PromiseLike<{ data: T[] | null; error: { message: string } | null }>): Promise<T[]> {
  const { data, error } = await p;
  if (error) throw new Error(error.message);
  return data ?? [];
}

/** Para o que é complemento: se falhar, a tela abre sem essa parte em vez de cair. */
async function talvez<T>(p: PromiseLike<{ data: T[] | null; error: { message: string } | null }>): Promise<T[]> {
  const { data, error } = await p;
  if (error) console.error("leitura opcional falhou:", error.message);
  return data ?? [];
}

/** Nulo quando a pessoa ainda não faz parte de nenhuma agência. */
export async function carregarEspaco(sb: SupabaseClient, userId: string): Promise<{ e: Espaco; eu: Membro; agenciaId: string } | null> {
  const minhas = await lista<{ agencia_id: string }>(
    sb.from("membros").select("agencia_id").eq("user_id", userId).eq("ativo", true).order("criado_em").limit(1),
  );
  if (minhas.length === 0) return null;
  const agenciaId = minhas[0].agencia_id;

  const [agencias, membros, clientes, jobs, equipe, historico, drive, orcamentos, itens, custos, rodadas, etapas, cobrancas, contratos, valoresHora] = await Promise.all([
    lista<Linhas["agencia"]>(sb.from("agencias").select("nome, cor_primaria, endereco, email_contato, plano").eq("id", agenciaId)),
    lista<Linhas["membros"][number]>(sb.from("membros").select("user_id, perfil, nome, ativo, acesso_ate").eq("agencia_id", agenciaId)),
    lista<Linhas["clientes"][number]>(sb.from("clientes").select("id, numero, nome").eq("agencia_id", agenciaId).order("numero")),
    lista<Linhas["jobs"][number]>(
      sb.from("jobs")
        .select("id, cliente_id, numero, campanha, descricao, status, chegada, inicio_previsto, inicio_real, entrega_prevista, entrega_real")
        .eq("agencia_id", agenciaId),
    ),
    lista<Linhas["equipe"][number]>(sb.from("job_equipe").select("job_id, user_id").eq("agencia_id", agenciaId)),
    lista<Linhas["historico"][number]>(
      sb.from("job_historico")
        .select("id, job_id, autor, quando, tipo, campo, antes, depois, motivo, culpa, etiqueta, visivel_cliente")
        .eq("agencia_id", agenciaId).order("quando", { ascending: false }).limit(500),
    ),
    lista<Linhas["drive"][number]>(sb.from("drive_pastas").select("cliente_id, tipo").eq("agencia_id", agenciaId)),
    // As regras do banco devolvem vazio para quem não pode ver valores, margem ou cobranças.
    talvez<NonNullable<Linhas["orcamentos"]>[number]>(
      sb.from("orcamentos").select("id, job_id, versao, status, validade, condicoes_pagamento, enviado_em, aprovado_em").eq("agencia_id", agenciaId),
    ),
    talvez<NonNullable<Linhas["itens"]>[number]>(
      sb.from("orcamento_itens").select("id, orcamento_id, ordem, descricao, quantidade, unidade, valor_unitario").eq("agencia_id", agenciaId),
    ),
    talvez<NonNullable<Linhas["custos"]>[number]>(sb.from("orcamento_itens_custo").select("item_id, custo_unitario").eq("agencia_id", agenciaId)),
    talvez<NonNullable<Linhas["rodadas"]>[number]>(
      sb.from("aprovacao_rodadas").select("id, job_id, objeto, orcamento_id, versao_ref, status, criado_em").eq("agencia_id", agenciaId),
    ),
    talvez<NonNullable<Linhas["etapas"]>[number]>(
      sb.from("aprovacao_etapas")
        .select("rodada_id, ordem, aprovador_nome, status, decidido_em, decidido_nome, decidido_ip, decidido_user_agent, comentario")
        .eq("agencia_id", agenciaId),
    ),
    talvez<NonNullable<Linhas["cobrancas"]>[number]>(
      sb.from("cobrancas").select("id, job_id, orcamento_id, contrato_id, descricao, valor, vencimento, status, pago_em").eq("agencia_id", agenciaId),
    ),
    talvez<NonNullable<Linhas["contratos"]>[number]>(sb.from("contratos").select("id, cliente_id, numero, titulo, status").eq("agencia_id", agenciaId)),
    talvez<NonNullable<Linhas["valoresHora"]>[number]>(sb.from("valores_hora").select("funcao, valor_hora").eq("agencia_id", agenciaId)),
  ]);
  if (agencias.length === 0) return null;

  const e = montarEspaco({
    agencia: agencias[0], membros, clientes, jobs, equipe, historico, drive,
    orcamentos, itens, custos, rodadas, etapas, cobrancas, contratos, valoresHora,
  });
  const eu = e.membros.find((m) => m.id === userId);
  if (!eu) return null;
  return { e, eu, agenciaId };
}
