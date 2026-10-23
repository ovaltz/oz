// Banco de dados do OZ Analytics (PostgreSQL).
// - Produção: DATABASE_URL aponta para o PostgreSQL hospedado (Supabase ou Neon).
// - Desenvolvimento e testes: PGlite, um PostgreSQL de verdade que roda dentro do Node,
//   guardado na pasta `.dados/` (ou só na memória com OZ_BANCO=memoria).
// Toda leitura e escrita passa pela agência: uma agência nunca enxerga dados de outra.

import { randomBytes } from "node:crypto";
import type { Linha, Objetivo, Plataforma } from "@oz/analytics-core/modelo";
import type { ConteudoRelatorio } from "@oz/analytics-core/relatorio";
import { ESQUEMA_ACESSO } from "./acesso.ts";

export interface Banco {
  query<T = Record<string, unknown>>(sql: string, params?: unknown[]): Promise<T[]>;
  // Tudo dentro de `fn` vai junto (numa conexão só) ou nada vai (BUG-0001).
  transacao<R>(fn: (tx: Banco) => Promise<R>): Promise<R>;
  fechar(): Promise<void>;
}

const ESQUEMA = `
create table if not exists agencias (
  id uuid primary key default gen_random_uuid(),
  nome text not null,
  criado_em timestamptz not null default now()
);
create table if not exists clientes (
  id uuid primary key default gen_random_uuid(),
  agencia_id uuid not null references agencias(id) on delete cascade,
  nome text not null,
  sigla text not null,
  objetivo text not null check (objetivo in ('vender','contatos','alcance','organico')),
  meta double precision,
  margem double precision check (margem is null or (margem > 0 and margem <= 1)),
  exemplo boolean not null default false,
  criado_em timestamptz not null default now()
);
create index if not exists clientes_agencia on clientes(agencia_id);
create table if not exists importacoes (
  id uuid primary key default gen_random_uuid(),
  cliente_id uuid not null references clientes(id) on delete cascade,
  arquivo text not null,
  plataforma text not null,
  linhas integer not null,
  de date,
  ate date,
  criado_em timestamptz not null default now()
);
create table if not exists linhas (
  id bigserial primary key,
  cliente_id uuid not null references clientes(id) on delete cascade,
  importacao_id uuid references importacoes(id) on delete set null,
  data date not null,
  plataforma text not null,
  campanha text not null default '',
  conjunto text not null default '',
  anuncio text not null default '',
  investimento double precision not null default 0,
  impressoes double precision not null default 0,
  alcance double precision not null default 0,
  cliques double precision not null default 0,
  resultados double precision not null default 0,
  valor_vendas double precision not null default 0,
  engajamento double precision not null default 0,
  seguidores double precision not null default 0
);
create index if not exists linhas_cliente_data on linhas(cliente_id, data);
alter table agencias add column if not exists logo bytea;
alter table agencias add column if not exists logo_tipo text;
alter table clientes add column if not exists logo bytea;
alter table clientes add column if not exists logo_tipo text;
alter table clientes add column if not exists link text unique;
alter table agencias add column if not exists exemplo_criado boolean not null default false;
create table if not exists relatorios (
  id uuid primary key default gen_random_uuid(),
  cliente_id uuid not null references clientes(id) on delete cascade,
  mes text not null,
  comentario text not null default '',
  conteudo jsonb not null,
  enviado_em timestamptz not null default now()
);
create index if not exists relatorios_cliente on relatorios(cliente_id, enviado_em desc);
`;

async function abrirPglite(pasta?: string): Promise<Banco> {
  const { PGlite } = await import("@electric-sql/pglite");
  // O PGlite não cria pastas intermediárias: no primeiro uso, `.dados/` ainda não existe.
  if (pasta) (await import("node:fs")).mkdirSync(pasta, { recursive: true });
  const db = pasta ? new PGlite(pasta) : new PGlite();
  const banco: Banco = {
    async query<T>(sql: string, params: unknown[] = []) {
      return (await db.query(sql, params)).rows as T[];
    },
    async transacao(fn) {
      return db.transaction(async (tx) => fn({
        async query<T>(sql: string, params: unknown[] = []) { return (await tx.query(sql, params)).rows as T[]; },
        transacao: () => { throw new Error("transação dentro de transação"); },
        fechar: async () => {},
      }));
    },
    async fechar() { await db.close(); },
  };
  return banco;
}

async function abrirPostgres(url: string): Promise<Banco> {
  const { default: postgres } = await import("postgres");
  const local = /@(localhost|127\.0\.0\.1)[:/]/.test(url);
  const sql = postgres(url, {
    max: 5,
    // O "Transaction pooler" do Supabase (porta 6543) e o pooler do Neon não aceitam
    // comandos preparados guardados na conexão: sem isto, o app trava na hospedagem.
    prepare: false,
    // Banco hospedado sempre por conexão criptografada.
    ssl: local ? false : "require",
    onnotice: () => {},
  });
  return {
    async query<T>(texto: string, params: unknown[] = []) {
      return (await sql.unsafe(texto, params as never[])) as unknown as T[];
    },
    async transacao(fn) {
      // sql.begin prende uma conexão só do grupo para a transação inteira.
      return (await sql.begin(async (tx) => fn({
        async query<T>(texto: string, params: unknown[] = []) {
          return (await tx.unsafe(texto, params as never[])) as unknown as T[];
        },
        transacao: () => { throw new Error("transação dentro de transação"); },
        fechar: async () => {},
      }))) as never;
    },
    async fechar() { await sql.end(); },
  };
}

export async function criarBanco(opcoes: { url?: string; pasta?: string } = {}): Promise<Banco> {
  const b = opcoes.url ? await abrirPostgres(opcoes.url) : await abrirPglite(opcoes.pasta);
  // Um comando por vez: o driver de produção não aceita vários num só envio com parâmetros.
  for (const cmd of (ESQUEMA + ";" + ESQUEMA_ACESSO).split(";").map((c) => c.trim()).filter(Boolean)) await b.query(cmd);
  return b;
}

// Um banco por processo do servidor (guardado no globalThis para sobreviver ao recarregar do Next).
const global = globalThis as unknown as { __ozBanco?: Promise<Banco> };
export function banco(): Promise<Banco> {
  // Na hospedagem não existe "banco do PC": sem o endereço do banco, avisa claramente.
  if (!process.env.DATABASE_URL && process.env.VERCEL) {
    throw new Error("DATABASE_URL não configurado na Vercel (Settings → Environment Variables).");
  }
  global.__ozBanco ??= criarBanco(
    process.env.DATABASE_URL
      ? { url: process.env.DATABASE_URL }
      : { pasta: process.env.OZ_BANCO === "memoria" ? undefined : ".dados/banco" },
  );
  return global.__ozBanco;
}

// ---------- Clientes ----------

export interface ClienteBanco {
  id: string;
  nome: string;
  sigla: string;
  objetivo: Objetivo;
  meta?: number;
  margem?: number;
  exemplo: boolean;
  temLogo: boolean;
}

interface LinhaCliente { id: string; nome: string; sigla: string; objetivo: Objetivo; meta: number | null; margem: number | null; exemplo: boolean; tem_logo: boolean }
const paraCliente = (r: LinhaCliente): ClienteBanco => ({
  id: r.id, nome: r.nome, sigla: r.sigla, objetivo: r.objetivo,
  meta: r.meta ?? undefined, margem: r.margem ?? undefined, exemplo: r.exemplo, temLogo: !!r.tem_logo,
});
const COLUNAS_CLIENTE = "id, nome, sigla, objetivo, meta, margem, exemplo, logo is not null as tem_logo";

export async function listarClientes(b: Banco, agenciaId: string): Promise<ClienteBanco[]> {
  const rs = await b.query<LinhaCliente>(
    `select ${COLUNAS_CLIENTE} from clientes where agencia_id = $1 order by exemplo, nome`,
    [agenciaId]);
  return rs.map(paraCliente);
}

export async function obterCliente(b: Banco, agenciaId: string, id: string): Promise<ClienteBanco | undefined> {
  if (!/^[0-9a-f-]{36}$/i.test(id)) return undefined;
  const rs = await b.query<LinhaCliente>(
    `select ${COLUNAS_CLIENTE} from clientes where agencia_id = $1 and id = $2`,
    [agenciaId, id]);
  return rs[0] ? paraCliente(rs[0]) : undefined;
}

export function siglaDe(nome: string): string {
  const partes = nome.trim().split(/\s+/).filter(Boolean);
  const s = partes.length > 1 ? partes[0][0] + partes[1][0] : (partes[0] ?? "?").slice(0, 2);
  return s.toUpperCase();
}

export interface DadosCliente { nome: string; objetivo: Objetivo; meta?: number; margem?: number; exemplo?: boolean }

export async function criarCliente(b: Banco, agenciaId: string, d: DadosCliente): Promise<ClienteBanco> {
  const rs = await b.query<LinhaCliente>(
    `insert into clientes (agencia_id, nome, sigla, objetivo, meta, margem, exemplo)
     values ($1, $2, $3, $4, $5, $6, $7)
     returning ${COLUNAS_CLIENTE}`,
    [agenciaId, d.nome.trim(), siglaDe(d.nome), d.objetivo, d.meta ?? null, d.margem ?? null, d.exemplo ?? false]);
  return paraCliente(rs[0]);
}

export async function atualizarCliente(b: Banco, agenciaId: string, id: string, d: DadosCliente): Promise<boolean> {
  const rs = await b.query(
    `update clientes set nome = $3, sigla = $4, objetivo = $5, meta = $6, margem = $7
     where agencia_id = $1 and id = $2 returning id`,
    [agenciaId, id, d.nome.trim(), siglaDe(d.nome), d.objetivo, d.meta ?? null, d.margem ?? null]);
  return rs.length > 0;
}

export async function apagarCliente(b: Banco, agenciaId: string, id: string): Promise<boolean> {
  const rs = await b.query("delete from clientes where agencia_id = $1 and id = $2 returning id", [agenciaId, id]);
  return rs.length > 0;
}

// ---------- Dados (linhas) ----------

interface LinhaBanco {
  data: string; plataforma: Plataforma; campanha: string; conjunto: string; anuncio: string;
  investimento: number; impressoes: number; alcance: number; cliques: number; resultados: number;
  valor_vendas: number; engajamento: number; seguidores: number;
}

export async function linhasDoCliente(b: Banco, agenciaId: string, clienteId: string): Promise<Linha[]> {
  const rs = await b.query<LinhaBanco>(
    `select l.data::text as data, l.plataforma, l.campanha, l.conjunto, l.anuncio, l.investimento, l.impressoes,
            l.alcance, l.cliques, l.resultados, l.valor_vendas, l.engajamento, l.seguidores
     from linhas l join clientes c on c.id = l.cliente_id
     where c.agencia_id = $1 and l.cliente_id = $2
     order by l.data`,
    [agenciaId, clienteId]);
  return rs.map((r) => ({
    data: r.data, plataforma: r.plataforma, campanha: r.campanha, conjunto: r.conjunto, anuncio: r.anuncio,
    investimento: r.investimento, impressoes: r.impressoes, alcance: r.alcance, cliques: r.cliques,
    resultados: r.resultados, valorVendas: r.valor_vendas, engajamento: r.engajamento, seguidores: r.seguidores,
  }));
}

export interface ResultadoGravacao { importacaoId: string; gravadas: number; substituidas: number; de: string; ate: string }

// Grava as linhas de uma planilha. Reimportar o mesmo período (ou um período que se sobrepõe)
// substitui os dias repetidos daquela plataforma, em vez de contar duas vezes.
export async function gravarImportacao(
  b: Banco, agenciaId: string, clienteId: string, arquivo: string, plataforma: Plataforma, linhas: Linha[],
): Promise<ResultadoGravacao | null> {
  const c = await obterCliente(b, agenciaId, clienteId);
  if (!c) return null;
  const validas = linhas.filter((l) => l.data);
  const datas = validas.map((l) => l.data).sort();
  const de = datas[0] ?? "", ate = datas[datas.length - 1] ?? "";
  return b.transacao(async (t) => {
    const imp = await t.query<{ id: string }>(
      "insert into importacoes (cliente_id, arquivo, plataforma, linhas, de, ate) values ($1, $2, $3, $4, $5, $6) returning id",
      [clienteId, arquivo, plataforma, validas.length, de || null, ate || null]);
    const importacaoId = imp[0].id;
    let substituidas = 0;
    if (de) {
      const dias = [...new Set(datas)];
      const apagadas = await t.query(
        "delete from linhas where cliente_id = $1 and plataforma = $2 and data = any($3::date[]) returning id",
        [clienteId, plataforma, dias]);
      substituidas = apagadas.length;
    }
    // Em blocos, para planilhas grandes não virarem um comando gigante.
    for (let i = 0; i < validas.length; i += 500) {
      const bloco = validas.slice(i, i + 500);
      const params: unknown[] = [];
      const valores = bloco.map((l) => {
        const base = params.length;
        params.push(clienteId, importacaoId, l.data, plataforma, l.campanha, l.conjunto, l.anuncio, l.investimento,
          l.impressoes, l.alcance, l.cliques, l.resultados, l.valorVendas, l.engajamento, l.seguidores);
        return `(${Array.from({ length: 15 }, (_, k) => `$${base + k + 1}`).join(",")})`;
      });
      await t.query(
        `insert into linhas (cliente_id, importacao_id, data, plataforma, campanha, conjunto, anuncio, investimento,
           impressoes, alcance, cliques, resultados, valor_vendas, engajamento, seguidores) values ${valores.join(",")}`,
        params);
    }
    return { importacaoId, gravadas: validas.length, substituidas, de, ate };
  });
}

export interface Importacao { id: string; arquivo: string; plataforma: Plataforma; linhas: number; de: string | null; ate: string | null; criado_em: string }

export async function importacoesDoCliente(b: Banco, agenciaId: string, clienteId: string): Promise<Importacao[]> {
  return b.query<Importacao>(
    `select i.id, i.arquivo, i.plataforma, i.linhas, i.de::text as de, i.ate::text as ate, i.criado_em::text as criado_em
     from importacoes i join clientes c on c.id = i.cliente_id
     where c.agencia_id = $1 and i.cliente_id = $2 order by i.criado_em desc limit 20`,
    [agenciaId, clienteId]);
}

// ---------- Agência ----------

// Usado nos testes: a primeira agência do banco (cria uma se não houver).
export async function agenciaPadrao(b: Banco): Promise<string> {
  const rs = await b.query<{ id: string }>("select id from agencias order by criado_em limit 1");
  if (rs[0]) return rs[0].id;
  const novo = await b.query<{ id: string }>("insert into agencias (nome) values ('Minha agência') returning id");
  return novo[0].id;
}

// ---------- Relatórios e link do cliente ----------


// 24 caracteres aleatórios: impossível de adivinhar.
export function novoLink(): string {
  return randomBytes(18).toString("base64url");
}

export async function linkDoCliente(b: Banco, agenciaId: string, clienteId: string): Promise<string | null> {
  const c = await b.query<{ link: string | null }>("select link from clientes where agencia_id = $1 and id = $2", [agenciaId, clienteId]);
  if (!c[0]) return null;
  if (c[0].link) return c[0].link;
  const link = novoLink();
  await b.query("update clientes set link = $3 where agencia_id = $1 and id = $2", [agenciaId, clienteId, link]);
  return link;
}

// O link antigo para de funcionar na hora (para quando vazou).
export async function trocarLink(b: Banco, agenciaId: string, clienteId: string): Promise<string | null> {
  const link = novoLink();
  const rs = await b.query("update clientes set link = $3 where agencia_id = $1 and id = $2 returning id", [agenciaId, clienteId, link]);
  return rs.length ? link : null;
}

export interface Relatorio { id: string; mes: string; comentario: string; conteudo: ConteudoRelatorio; enviado_em: string }

// O conteúdo sai do banco como texto (os dois drivers tratam JSON de jeitos diferentes).
function lerRelatorio<T extends { conteudo: unknown }>(r: T): T & { conteudo: ConteudoRelatorio } {
  return { ...r, conteudo: typeof r.conteudo === "string" ? JSON.parse(r.conteudo) : r.conteudo } as T & { conteudo: ConteudoRelatorio };
}

export async function enviarRelatorio(
  b: Banco, agenciaId: string, clienteId: string, conteudo: ConteudoRelatorio, comentario: string,
): Promise<Relatorio | null> {
  if (!(await obterCliente(b, agenciaId, clienteId))) return null;
  const rs = await b.query<Relatorio>(
    `insert into relatorios (cliente_id, mes, comentario, conteudo) values ($1, $2, $3, $4::text::jsonb)
     returning id, mes, comentario, conteudo::text as conteudo, enviado_em::text as enviado_em`,
    [clienteId, conteudo.mes, comentario.trim(), JSON.stringify(conteudo)]);
  return lerRelatorio(rs[0]);
}

export async function relatoriosDoCliente(b: Banco, agenciaId: string, clienteId: string): Promise<Relatorio[]> {
  const rs = await b.query<Relatorio>(
    `select r.id, r.mes, r.comentario, r.conteudo::text as conteudo, r.enviado_em::text as enviado_em
     from relatorios r join clientes c on c.id = r.cliente_id
     where c.agencia_id = $1 and r.cliente_id = $2 order by r.enviado_em desc`,
    [agenciaId, clienteId]);
  return rs.map(lerRelatorio);
}

export async function obterRelatorio(b: Banco, agenciaId: string, id: string): Promise<(Relatorio & { cliente_id: string }) | undefined> {
  if (!/^[0-9a-f-]{36}$/i.test(id)) return undefined;
  const rs = await b.query<Relatorio & { cliente_id: string }>(
    `select r.id, r.cliente_id, r.mes, r.comentario, r.conteudo::text as conteudo, r.enviado_em::text as enviado_em
     from relatorios r join clientes c on c.id = r.cliente_id where c.agencia_id = $1 and r.id = $2`,
    [agenciaId, id]);
  return rs[0] && lerRelatorio(rs[0]);
}

export interface RelatorioPublico extends Relatorio { cliente_id: string; agencia_id: string; agencia: string; tem_logo_agencia: boolean; tem_logo_cliente: boolean }

// O que o cliente vê pelo link: só o último relatório enviado a ele, nada mais.
export async function relatorioPeloLink(b: Banco, link: string): Promise<RelatorioPublico | null | undefined> {
  if (!/^[A-Za-z0-9_-]{20,40}$/.test(link)) return undefined;
  const c = await b.query<{ id: string }>("select id from clientes where link = $1", [link]);
  if (!c[0]) return undefined; // link não existe (ou foi trocado)
  const rs = await b.query<RelatorioPublico>(
    `select r.id, r.cliente_id, c.agencia_id, r.mes, r.comentario, r.conteudo::text as conteudo, r.enviado_em::text as enviado_em,
            a.nome as agencia, a.logo is not null as tem_logo_agencia, c.logo is not null as tem_logo_cliente
     from relatorios r join clientes c on c.id = r.cliente_id join agencias a on a.id = c.agencia_id
     where c.link = $1 order by r.enviado_em desc limit 1`,
    [link]);
  return rs[0] ? lerRelatorio(rs[0]) : null; // null: o link existe, mas ainda não há relatório enviado
}

// ---------- Logos ----------

export const LOGO_MAX = 500 * 1024;
export const LOGO_TIPOS = ["image/png", "image/jpeg", "image/webp"];

export async function salvarLogo(
  b: Banco, agenciaId: string, alvo: { cliente: string } | "agencia", dados: Uint8Array | null, tipo: string | null,
): Promise<boolean> {
  if (dados && (dados.byteLength > LOGO_MAX || !LOGO_TIPOS.includes(tipo ?? ""))) return false;
  const rs = alvo === "agencia"
    ? await b.query("update agencias set logo = $2, logo_tipo = $3 where id = $1 returning id", [agenciaId, dados, tipo])
    : await b.query("update clientes set logo = $3, logo_tipo = $4 where agencia_id = $1 and id = $2 returning id", [agenciaId, alvo.cliente, dados, tipo]);
  return rs.length > 0;
}

export async function obterLogo(
  b: Banco, agenciaId: string, alvo: { cliente: string } | "agencia",
): Promise<{ dados: Uint8Array; tipo: string } | null> {
  const rs = alvo === "agencia"
    ? await b.query<{ logo: Uint8Array | null; logo_tipo: string | null }>("select logo, logo_tipo from agencias where id = $1", [agenciaId])
    : await b.query<{ logo: Uint8Array | null; logo_tipo: string | null }>("select logo, logo_tipo from clientes where agencia_id = $1 and id = $2", [agenciaId, alvo.cliente]);
  const r = rs[0];
  return r?.logo && r.logo_tipo ? { dados: r.logo, tipo: r.logo_tipo } : null;
}

export async function nomeAgencia(b: Banco, agenciaId: string): Promise<{ nome: string; temLogo: boolean }> {
  const rs = await b.query<{ nome: string; tem: boolean }>("select nome, logo is not null as tem from agencias where id = $1", [agenciaId]);
  return { nome: rs[0]?.nome ?? "", temLogo: !!rs[0]?.tem };
}

export async function renomearAgencia(b: Banco, agenciaId: string, nome: string): Promise<void> {
  await b.query("update agencias set nome = $2 where id = $1", [agenciaId, nome.trim()]);
}
