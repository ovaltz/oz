// Banco de dados do OZ Analytics (PostgreSQL).
// - Produção: DATABASE_URL aponta para o PostgreSQL hospedado (Supabase ou Neon).
// - Desenvolvimento e testes: PGlite, um PostgreSQL de verdade que roda dentro do Node,
//   guardado na pasta `.dados/` (ou só na memória com OZ_BANCO=memoria).
// Toda leitura e escrita passa pela agência: uma agência nunca enxerga dados de outra.

import type { Linha, Objetivo, Plataforma } from "@oz/analytics-core/modelo";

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
`;

async function abrirPglite(pasta?: string): Promise<Banco> {
  const { PGlite } = await import("@electric-sql/pglite");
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
  const sql = postgres(url, { max: 5, onnotice: () => {} });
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
  for (const cmd of ESQUEMA.split(";").map((c) => c.trim()).filter(Boolean)) await b.query(cmd);
  return b;
}

// Um banco por processo do servidor (guardado no globalThis para sobreviver ao recarregar do Next).
const global = globalThis as unknown as { __ozBanco?: Promise<Banco> };
export function banco(): Promise<Banco> {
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
}

interface LinhaCliente { id: string; nome: string; sigla: string; objetivo: Objetivo; meta: number | null; margem: number | null; exemplo: boolean }
const paraCliente = (r: LinhaCliente): ClienteBanco => ({
  id: r.id, nome: r.nome, sigla: r.sigla, objetivo: r.objetivo,
  meta: r.meta ?? undefined, margem: r.margem ?? undefined, exemplo: r.exemplo,
});

export async function listarClientes(b: Banco, agenciaId: string): Promise<ClienteBanco[]> {
  const rs = await b.query<LinhaCliente>(
    "select id, nome, sigla, objetivo, meta, margem, exemplo from clientes where agencia_id = $1 order by exemplo, nome",
    [agenciaId]);
  return rs.map(paraCliente);
}

export async function obterCliente(b: Banco, agenciaId: string, id: string): Promise<ClienteBanco | undefined> {
  if (!/^[0-9a-f-]{36}$/i.test(id)) return undefined;
  const rs = await b.query<LinhaCliente>(
    "select id, nome, sigla, objetivo, meta, margem, exemplo from clientes where agencia_id = $1 and id = $2",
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
     returning id, nome, sigla, objetivo, meta, margem, exemplo`,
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

// Até o login existir, há uma agência só ("Minha agência").
export async function agenciaPadrao(b: Banco): Promise<string> {
  const rs = await b.query<{ id: string }>("select id from agencias order by criado_em limit 1");
  if (rs[0]) return rs[0].id;
  const novo = await b.query<{ id: string }>("insert into agencias (nome) values ('Minha agência') returning id");
  return novo[0].id;
}
