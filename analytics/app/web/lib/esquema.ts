// Estrutura do banco do OZ Analytics, num lugar só. A mesma lista de comandos:
// - roda quando o app abre (no PC e na hospedagem; tudo "se ainda não existir");
// - vira o arquivo de migração que o dono cola no SQL Editor do Supabase
//   (`npm run migracao` gera `supabase/migracoes/0001_oz_analytics.sql`).
//
// Segurança no Supabase: o app fala com o banco direto pelo servidor (DATABASE_URL), como dono
// das tabelas. A Data API do Supabase (chaves sb_publishable/anon) fica trancada: RLS ligado em
// todas as tabelas, nenhuma regra (policy) que libere linhas e nenhuma permissão para os papéis
// `anon` (visitante) e `authenticated`. Um visitante sem conta não lê nada.

export const TABELAS = [
  "agencias", "clientes", "importacoes", "linhas", "relatorios",
  "usuarios", "sessoes", "convites", "tentativas",
] as const;

export const COMANDOS: string[] = [
  `create table if not exists agencias (
  id uuid primary key default gen_random_uuid(),
  nome text not null,
  logo bytea,
  logo_tipo text,
  exemplo_criado boolean not null default false,
  criado_em timestamptz not null default now()
)`,
  `create table if not exists clientes (
  id uuid primary key default gen_random_uuid(),
  agencia_id uuid not null references agencias(id) on delete cascade,
  nome text not null,
  sigla text not null,
  objetivo text not null check (objetivo in ('vender','contatos','alcance','organico')),
  meta double precision,
  margem double precision check (margem is null or (margem > 0 and margem <= 1)),
  exemplo boolean not null default false,
  logo bytea,
  logo_tipo text,
  link text unique,
  criado_em timestamptz not null default now()
)`,
  `create index if not exists clientes_agencia on clientes(agencia_id)`,
  `create table if not exists importacoes (
  id uuid primary key default gen_random_uuid(),
  cliente_id uuid not null references clientes(id) on delete cascade,
  arquivo text not null,
  plataforma text not null,
  linhas integer not null,
  de date,
  ate date,
  criado_em timestamptz not null default now()
)`,
  `create index if not exists importacoes_cliente on importacoes(cliente_id)`,
  `create table if not exists linhas (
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
)`,
  `create index if not exists linhas_cliente_data on linhas(cliente_id, data)`,
  `create index if not exists linhas_importacao on linhas(importacao_id)`,
  `create table if not exists relatorios (
  id uuid primary key default gen_random_uuid(),
  cliente_id uuid not null references clientes(id) on delete cascade,
  mes text not null,
  comentario text not null default '',
  conteudo jsonb not null,
  enviado_em timestamptz not null default now()
)`,
  `create index if not exists relatorios_cliente on relatorios(cliente_id, enviado_em desc)`,
  `create table if not exists usuarios (
  id uuid primary key default gen_random_uuid(),
  agencia_id uuid not null references agencias(id) on delete cascade,
  nome text not null,
  email text not null unique,
  senha text not null,
  papel text not null check (papel in ('dono','edita','ve')),
  criado_em timestamptz not null default now()
)`,
  `create index if not exists usuarios_agencia on usuarios(agencia_id)`,
  `create table if not exists sessoes (
  id text primary key,
  usuario_id uuid not null references usuarios(id) on delete cascade,
  expira_em timestamptz not null
)`,
  `create index if not exists sessoes_usuario on sessoes(usuario_id)`,
  `create table if not exists convites (
  id text primary key,
  agencia_id uuid not null references agencias(id) on delete cascade,
  tipo text not null check (tipo in ('convite','senha')),
  papel text check (papel in ('dono','edita','ve')),
  usuario_id uuid references usuarios(id) on delete cascade,
  expira_em timestamptz not null,
  usado_em timestamptz
)`,
  `create index if not exists convites_agencia on convites(agencia_id)`,
  `create table if not exists tentativas (
  email text not null,
  quando timestamptz not null default now()
)`,
  `create index if not exists tentativas_email on tentativas(email, quando)`,
  // RLS em todas as tabelas, sem nenhuma regra que libere: pela Data API, ninguém lê nem grava.
  // (O app conecta como dono das tabelas e por isso não é afetado.)
  ...TABELAS.map((t) => `alter table ${t} enable row level security`),
  // Tira qualquer permissão dos papéis da Data API do Supabase (existem só lá; no PC é pulado).
  `do $$
begin
  if exists (select 1 from pg_roles where rolname = 'anon') and exists (select 1 from pg_roles where rolname = 'authenticated') then
    execute 'revoke all on ${TABELAS.join(", ")} from anon, authenticated';
    execute 'revoke all on sequence linhas_id_seq from anon, authenticated';
  end if;
end
$$`,
];

const CABECALHO = `-- OZ Analytics · migração 0001 (estrutura inicial + segurança)
-- Gerado por \`npm run migracao\` a partir de analytics/app/web/lib/esquema.ts. Não editar à mão.
--
-- Como usar: Supabase → projeto oz-analytics → SQL Editor → New query → colar tudo → Run.
-- Pode rodar de novo sem problema (tudo é "se ainda não existir").
--
-- Segurança: RLS ligado em todas as tabelas, sem nenhuma regra que libere linhas, e nenhuma
-- permissão para anon (visitante) e authenticated. O app usa só a conexão do servidor
-- (DATABASE_URL, guardada na Vercel). Depois de rodar, confira com 0001_teste_visitante.sql.
`;

export function migracaoSql(): string {
  return `${CABECALHO}\n${COMANDOS.map((c) => `${c};`).join("\n\n")}\n`;
}

// Conferência para colar no SQL Editor depois da migração: falha com mensagem clara se um
// visitante sem conta (anon) conseguir ler qualquer tabela. Não muda nada no banco.
export function testeVisitanteSql(): string {
  const lista = TABELAS.map((t) => `'${t}'`).join(", ");
  return `-- OZ Analytics · conferência: um visitante sem conta não lê nada
-- Gerado por \`npm run migracao\`. Cole no SQL Editor e clique em Run, depois da migração 0001.
-- Resultado esperado: "OK: visitante sem conta não lê nenhuma tabela (9 tabelas conferidas)".
-- Não altera nada no banco.

do $$
declare
  t text;
  n int;
  conferidas int := 0;
begin
  foreach t in array array[${lista}] loop
    if not (select relrowsecurity from pg_class where oid = ('public.' || t)::regclass) then
      raise exception 'FALHOU: a tabela % está sem RLS', t;
    end if;
    if has_table_privilege('anon', 'public.' || t, 'select')
       or has_table_privilege('anon', 'public.' || t, 'insert')
       or has_table_privilege('anon', 'public.' || t, 'update')
       or has_table_privilege('anon', 'public.' || t, 'delete') then
      raise exception 'FALHOU: o visitante (anon) tem permissão na tabela %', t;
    end if;
    if has_table_privilege('authenticated', 'public.' || t, 'select') then
      raise exception 'FALHOU: authenticated tem permissão na tabela %', t;
    end if;
    select count(*) into n from pg_policies where schemaname = 'public' and tablename = t;
    if n > 0 then
      raise exception 'FALHOU: a tabela % tem % regra(s) de acesso (policy); não deveria ter nenhuma', t, n;
    end if;
    conferidas := conferidas + 1;
  end loop;
  raise notice 'OK: visitante sem conta não lê nenhuma tabela (% tabelas conferidas)', conferidas;
end
$$;

-- Segunda prova, como o próprio visitante: tenta ler e precisa ser barrado.
begin;
set local role anon;
do $$
begin
  perform 1 from public.clientes limit 1;
  raise exception 'FALHOU: o visitante conseguiu ler a tabela clientes';
exception when insufficient_privilege then
  raise notice 'OK: o visitante foi barrado ao tentar ler clientes';
end
$$;
rollback;
`;
}
