-- OZ Analytics · migração 0001 (estrutura inicial + segurança)
-- Gerado por `npm run migracao` a partir de analytics/app/web/lib/esquema.ts. Não editar à mão.
--
-- Como usar: Neon → projeto oz-analytics → SQL Editor → colar tudo → Run.
-- Pode rodar de novo sem problema (tudo é "se ainda não existir").
--
-- Segurança: RLS ligado em todas as tabelas, sem nenhuma regra que libere linhas, e nenhuma
-- permissão para outros papéis (no Supabase, anon e authenticated). O app usa só a conexão do servidor
-- (DATABASE_URL, guardada na Vercel). Depois de rodar, confira com 0001_teste_visitante.sql.

create table if not exists agencias (
  id uuid primary key default gen_random_uuid(),
  nome text not null,
  logo bytea,
  logo_tipo text,
  exemplo_criado boolean not null default false,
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
  logo bytea,
  logo_tipo text,
  link text unique,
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

create index if not exists importacoes_cliente on importacoes(cliente_id);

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

create index if not exists linhas_importacao on linhas(importacao_id);

create table if not exists relatorios (
  id uuid primary key default gen_random_uuid(),
  cliente_id uuid not null references clientes(id) on delete cascade,
  mes text not null,
  comentario text not null default '',
  conteudo jsonb not null,
  enviado_em timestamptz not null default now()
);

create index if not exists relatorios_cliente on relatorios(cliente_id, enviado_em desc);

create table if not exists usuarios (
  id uuid primary key default gen_random_uuid(),
  agencia_id uuid not null references agencias(id) on delete cascade,
  nome text not null,
  email text not null unique,
  senha text not null,
  papel text not null check (papel in ('dono','edita','ve')),
  criado_em timestamptz not null default now()
);

create index if not exists usuarios_agencia on usuarios(agencia_id);

create table if not exists sessoes (
  id text primary key,
  usuario_id uuid not null references usuarios(id) on delete cascade,
  expira_em timestamptz not null
);

create index if not exists sessoes_usuario on sessoes(usuario_id);

create table if not exists convites (
  id text primary key,
  agencia_id uuid not null references agencias(id) on delete cascade,
  tipo text not null check (tipo in ('convite','senha')),
  papel text check (papel in ('dono','edita','ve')),
  usuario_id uuid references usuarios(id) on delete cascade,
  expira_em timestamptz not null,
  usado_em timestamptz
);

create index if not exists convites_agencia on convites(agencia_id);

create table if not exists tentativas (
  email text not null,
  quando timestamptz not null default now()
);

create index if not exists tentativas_email on tentativas(email, quando);

alter table agencias enable row level security;

alter table clientes enable row level security;

alter table importacoes enable row level security;

alter table linhas enable row level security;

alter table relatorios enable row level security;

alter table usuarios enable row level security;

alter table sessoes enable row level security;

alter table convites enable row level security;

alter table tentativas enable row level security;

do $$
begin
  if exists (select 1 from pg_roles where rolname = 'anon') and exists (select 1 from pg_roles where rolname = 'authenticated') then
    execute 'revoke all on agencias, clientes, importacoes, linhas, relatorios, usuarios, sessoes, convites, tentativas from anon, authenticated';
    execute 'revoke all on sequence linhas_id_seq from anon, authenticated';
  end if;
end
$$;
