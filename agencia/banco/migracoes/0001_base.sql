-- =============================================================================
-- 0001_base.sql — schema inicial do app de gestão para agências
--
-- Feito para Postgres no Supabase (usa auth.uid(), auth.users e os papéis
-- anon / authenticated / service_role). Para rodar fora do Supabase, os testes
-- criam versões simples dessas peças (ver testes/_apoio.sql).
--
-- Princípios:
--   * Toda proteção mora no banco. A interface só esconde; quem bloqueia é aqui.
--   * Usuário logado (authenticated) só mexe nas colunas que recebeu permissão.
--     Mudanças sensíveis (datas, status, aprovação) passam por funções que
--     conferem o perfil e gravam o histórico.
--   * Cliente da agência não tem conta: acessa por token, e só pelas funções
--     públicas (ver_job_publico, ver_aprovacao, decidir_aprovacao). O papel anon
--     não lê nenhuma tabela.
--   * Histórico e decisões de aprovação nunca mudam depois de gravados.
-- =============================================================================

create schema if not exists extensions;
create extension if not exists pgcrypto with schema extensions;

-- -----------------------------------------------------------------------------
-- Tipos
-- -----------------------------------------------------------------------------

create type perfil_membro as enum ('dono', 'atendimento', 'financeiro', 'criacao', 'freelancer');
create type status_job as enum ('entrada', 'briefing', 'producao', 'aprovacao', 'ajustes', 'entregue', 'cancelado');
create type culpa_atraso as enum ('cliente', 'agencia', 'externo');
-- Etiqueta simples que o cliente vê quando uma data muda (o motivo e a culpa ficam internos).
create type etiqueta_mudanca as enum ('briefing', 'ajustes', 'aprovacao', 'material', 'producao', 'terceiros');
create type status_orcamento as enum ('rascunho', 'enviado', 'aprovado', 'recusado', 'substituido');
create type status_contrato as enum ('rascunho', 'enviado', 'assinado', 'encerrado', 'cancelado');
create type status_cobranca as enum ('prevista', 'emitida', 'paga', 'atrasada', 'cancelada');
create type objeto_aprovacao as enum ('briefing', 'previa', 'orcamento', 'entrega');
create type status_rodada as enum ('aberta', 'aprovada', 'recusada', 'cancelada');
create type status_etapa as enum ('pendente', 'aprovada', 'recusada');
create type pasta_job as enum ('briefing', 'referencias', 'previas', 'entregas', 'orcamentos');
create type tipo_arquivo as enum ('imagem', 'pdf', 'link', 'drive');

-- -----------------------------------------------------------------------------
-- Tabelas
-- -----------------------------------------------------------------------------

create table agencias (
  id                  uuid primary key default gen_random_uuid(),
  nome                text not null check (length(trim(nome)) between 1 and 120),
  logo_url            text check (logo_url ~ '^https://'),
  cor_primaria        text check (cor_primaria ~ '^#[0-9a-fA-F]{6}$'),
  cor_secundaria      text check (cor_secundaria ~ '^#[0-9a-fA-F]{6}$'),
  endereco            text check (length(endereco) <= 300),
  email_contato       text check (length(email_contato) <= 200),
  -- Plano da assinatura: só o sistema de cobrança (service_role) muda.
  plano               text not null default 'basico' check (plano in ('basico', 'essencial', 'profissional')),
  plano_valido_ate    timestamptz,
  prox_numero_cliente integer not null default 1,
  criado_em           timestamptz not null default now()
);

create table membros (
  agencia_id  uuid not null references agencias (id),
  user_id     uuid not null references auth.users (id),
  perfil      perfil_membro not null,
  nome        text not null check (length(trim(nome)) between 1 and 120),
  ativo       boolean not null default true,
  -- Freelancer sempre tem data de fim do acesso.
  acesso_ate  timestamptz,
  criado_em   timestamptz not null default now(),
  primary key (agencia_id, user_id),
  check (perfil <> 'freelancer' or acesso_ate is not null)
);

create table clientes (
  id                    uuid primary key default gen_random_uuid(),
  agencia_id            uuid not null references agencias (id),
  numero                integer not null,
  codigo                text generated always as (
                          case when numero < 10000 then lpad(numero::text, 4, '0') else numero::text end
                        ) stored,
  nome                  text not null check (length(trim(nome)) between 1 and 160),
  documento             text check (length(documento) <= 30),
  contato_nome          text check (length(contato_nome) <= 120),
  contato_email         text check (length(contato_email) <= 200),
  contato_telefone      text check (length(contato_telefone) <= 40),
  prox_numero_job       integer not null default 1,
  prox_numero_contrato  integer not null default 1,
  criado_em             timestamptz not null default now(),
  unique (agencia_id, numero)
);

create table jobs (
  id                uuid primary key default gen_random_uuid(),
  agencia_id        uuid not null references agencias (id),
  cliente_id        uuid not null references clientes (id),
  numero            integer not null,
  codigo            text not null,               -- ex.: 0003-0007
  campanha          text not null check (length(trim(campanha)) between 1 and 160),
  descricao         text,
  status            status_job not null default 'entrada',
  chegada           date not null default current_date,
  inicio_previsto   date,
  inicio_real       date,
  entrega_prevista  date,
  entrega_real      date,
  criado_por        uuid,
  criado_em         timestamptz not null default now(),
  unique (cliente_id, numero)
);

create table job_equipe (
  job_id      uuid not null references jobs (id),
  user_id     uuid not null references auth.users (id),
  agencia_id  uuid not null references agencias (id),
  papel       text check (length(papel) <= 60),
  primary key (job_id, user_id)
);

create table job_historico (
  id               bigint generated always as identity primary key,
  agencia_id       uuid not null references agencias (id),
  job_id           uuid not null references jobs (id),
  autor            uuid,
  quando           timestamptz not null default now(),
  tipo             text not null check (tipo in ('criacao', 'campanha', 'data', 'status', 'orcamento', 'aprovacao')),
  campo            text,
  antes            text,
  depois           text,
  motivo           text,
  culpa            culpa_atraso,
  etiqueta         etiqueta_mudanca,
  visivel_cliente  boolean not null default false
);

create table tabela_servicos (
  id          uuid primary key default gen_random_uuid(),
  agencia_id  uuid not null references agencias (id),
  nome        text not null check (length(trim(nome)) between 1 and 160),
  unidade     text not null default 'un' check (length(unidade) <= 20),
  valor       numeric(14, 2) not null check (valor >= 0),
  ativo       boolean not null default true
);

create table valores_hora (
  id          uuid primary key default gen_random_uuid(),
  agencia_id  uuid not null references agencias (id),
  funcao      text not null check (length(trim(funcao)) between 1 and 80),
  valor_hora  numeric(14, 2) not null check (valor_hora >= 0),
  unique (agencia_id, funcao)
);

create table orcamentos (
  id                   uuid primary key default gen_random_uuid(),
  agencia_id           uuid not null references agencias (id),
  job_id               uuid not null references jobs (id),
  versao               integer not null,
  codigo               text not null,          -- ex.: ORC-0003-0007 (a versão fica em "versao")
  status               status_orcamento not null default 'rascunho',
  validade             date,
  condicoes_pagamento  text,
  observacoes          text,
  total                numeric(14, 2) not null default 0,
  enviado_em           timestamptz,
  aprovado_em          timestamptz,
  criado_por           uuid,
  criado_em            timestamptz not null default now(),
  unique (job_id, versao)
);

create table orcamento_itens (
  id              uuid primary key default gen_random_uuid(),
  orcamento_id    uuid not null references orcamentos (id) on delete cascade,
  agencia_id      uuid not null references agencias (id),
  ordem           integer not null default 0,
  descricao       text not null check (length(trim(descricao)) between 1 and 300),
  quantidade      numeric(12, 2) not null check (quantidade > 0),
  unidade         text not null default 'un' check (length(unidade) <= 20),
  valor_unitario  numeric(14, 2) not null check (valor_unitario >= 0),
  subtotal        numeric(14, 2) generated always as (round(quantidade * valor_unitario, 2)) stored,
  origem          text not null default 'livre' check (origem in ('horas', 'tabela', 'historico', 'livre')),
  servico_id      uuid references tabela_servicos (id)
);

-- Custo interno de cada item: é daqui que sai a margem.
-- Tabela separada porque só Dono e Financeiro podem ver.
create table orcamento_itens_custo (
  item_id         uuid primary key references orcamento_itens (id) on delete cascade,
  agencia_id      uuid not null references agencias (id),
  custo_unitario  numeric(14, 2) not null check (custo_unitario >= 0)
);

create table contratos (
  id           uuid primary key default gen_random_uuid(),
  agencia_id   uuid not null references agencias (id),
  cliente_id   uuid not null references clientes (id),
  numero       integer not null,
  codigo       text not null,                -- ex.: CTR-0003 (segundo contrato: CTR-0003-02)
  status       status_contrato not null default 'rascunho',
  titulo       text not null check (length(trim(titulo)) between 1 and 160),
  conteudo     text,
  valor_mensal numeric(14, 2) check (valor_mensal >= 0),
  inicio       date,
  fim          date,
  criado_em    timestamptz not null default now(),
  unique (cliente_id, numero)
);

create table cobrancas (
  id            uuid primary key default gen_random_uuid(),
  agencia_id    uuid not null references agencias (id),
  job_id        uuid references jobs (id),
  orcamento_id  uuid references orcamentos (id),
  contrato_id   uuid references contratos (id),
  descricao     text not null check (length(trim(descricao)) between 1 and 200),
  valor         numeric(14, 2) not null check (valor > 0),
  vencimento    date not null,
  status        status_cobranca not null default 'prevista',
  pago_em       date,
  criado_em     timestamptz not null default now()
);

create table aprovacao_rodadas (
  id            uuid primary key default gen_random_uuid(),
  agencia_id    uuid not null references agencias (id),
  job_id        uuid not null references jobs (id),
  objeto        objeto_aprovacao not null,
  orcamento_id  uuid references orcamentos (id),
  versao_ref    text not null check (length(trim(versao_ref)) between 1 and 120),
  status        status_rodada not null default 'aberta',
  criado_por    uuid,
  criado_em     timestamptz not null default now(),
  concluida_em  timestamptz,
  check ((objeto = 'orcamento') = (orcamento_id is not null))
);

create table aprovacao_etapas (
  id                   uuid primary key default gen_random_uuid(),
  rodada_id            uuid not null references aprovacao_rodadas (id),
  agencia_id           uuid not null references agencias (id),
  ordem                integer not null check (ordem >= 1),   -- mesma ordem = em paralelo
  aprovador_nome       text not null check (length(trim(aprovador_nome)) between 1 and 120),
  aprovador_email      text check (length(aprovador_email) <= 200),
  token_hash           bytea not null unique,                  -- guardamos só o hash do link
  expira_em            timestamptz not null default now() + interval '30 days',
  status               status_etapa not null default 'pendente',
  decidido_em          timestamptz,
  decidido_nome        text,
  decidido_ip          inet,
  decidido_user_agent  text,
  comentario           text
);

create table links_job (
  id          uuid primary key default gen_random_uuid(),
  agencia_id  uuid not null references agencias (id),
  job_id      uuid not null references jobs (id),
  token_hash  bytea not null unique,
  criado_em   timestamptz not null default now(),
  expira_em   timestamptz not null default now() + interval '180 days',
  revogado_em timestamptz
);

-- Só referências e prévias leves ficam no app; o pesado fica no Drive da agência.
-- A conferência do conteúdo real do arquivo (assinatura dos bytes) é feita no
-- servidor de upload; aqui o banco garante tipo, tamanho, nome e caminho.
create table arquivos (
  id               uuid primary key default gen_random_uuid(),
  agencia_id       uuid not null references agencias (id),
  job_id           uuid not null references jobs (id),
  pasta            pasta_job not null,
  tipo             tipo_arquivo not null,
  nome             text not null,
  mime             text,
  tamanho_bytes    bigint,
  caminho_storage  text,
  url              text,
  drive_file_id    text,
  versao           integer not null default 1 check (versao >= 1),
  final            boolean not null default false,
  enviado_por      uuid,
  criado_em        timestamptz not null default now(),
  check (length(nome) between 1 and 200),
  check (nome !~ '[/\\[:cntrl:]]' and nome !~ '^\.' and nome !~ '\.\.'),
  check (case tipo
    when 'imagem' then mime in ('image/jpeg', 'image/png', 'image/webp', 'image/gif')
                       and tamanho_bytes between 1 and 10 * 1024 * 1024
                       and caminho_storage is not null and url is null and drive_file_id is null
    when 'pdf'    then mime = 'application/pdf'
                       and tamanho_bytes between 1 and 20 * 1024 * 1024
                       and caminho_storage is not null and url is null and drive_file_id is null
    when 'link'   then url ~ '^https://[^\s]+$' and length(url) <= 2000
                       and caminho_storage is null and drive_file_id is null
    when 'drive'  then drive_file_id ~ '^[A-Za-z0-9_-]{10,200}$'
                       and caminho_storage is null and url is null
  end)
);

-- Pastas que o app criou no Google Drive da agência (escopo drive.file).
-- Só o servidor (service_role) grava; os tokens do Google nunca ficam aqui.
create table drive_pastas (
  id               uuid primary key default gen_random_uuid(),
  agencia_id       uuid not null references agencias (id),
  cliente_id       uuid references clientes (id),
  job_id           uuid references jobs (id),
  tipo             text not null check (tipo in ('raiz', 'cliente', 'job', 'briefing', 'referencias', 'previas', 'entregas', 'orcamentos')),
  drive_folder_id  text not null check (drive_folder_id ~ '^[A-Za-z0-9_-]{10,200}$'),
  criado_em        timestamptz not null default now(),
  unique (agencia_id, cliente_id, job_id, tipo)
);

create index on membros (user_id);
create index on clientes (agencia_id);
create index on jobs (agencia_id, status);
create index on jobs (cliente_id);
create index on job_equipe (user_id);
create index on job_historico (job_id, quando);
create index on orcamentos (job_id);
create index on orcamento_itens (orcamento_id);
create index on aprovacao_rodadas (job_id);
create index on aprovacao_etapas (rodada_id);
create index on arquivos (job_id, pasta);
create index on cobrancas (agencia_id, vencimento);

-- -----------------------------------------------------------------------------
-- Funções de acesso (quem é quem)
-- -----------------------------------------------------------------------------

-- Perfil do usuário logado numa agência; nulo se não for membro, estiver
-- desativado ou com o acesso vencido (freelancer).
create function perfil_em(p_agencia uuid) returns perfil_membro
language sql stable security definer set search_path = public as $$
  select perfil from membros
  where agencia_id = p_agencia and user_id = auth.uid() and ativo
    and (acesso_ate is null or acesso_ate > now())
$$;

create function tem_perfil(p_agencia uuid, variadic p_perfis perfil_membro[]) returns boolean
language sql stable security definer set search_path = public as $$
  select coalesce(perfil_em(p_agencia) = any (p_perfis), false)
$$;

create function e_membro(p_agencia uuid) returns boolean
language sql stable security definer set search_path = public as $$
  select perfil_em(p_agencia) is not null
$$;

-- Quem vê valores (preço): Dono, Atendimento, Financeiro.
create function ve_valores(p_agencia uuid) returns boolean
language sql stable security definer set search_path = public as $$
  select tem_perfil(p_agencia, 'dono', 'atendimento', 'financeiro')
$$;

-- Quem vê margem e custo interno: Dono e Financeiro.
create function ve_margem(p_agencia uuid) returns boolean
language sql stable security definer set search_path = public as $$
  select tem_perfil(p_agencia, 'dono', 'financeiro')
$$;

create function esta_na_equipe(p_job uuid) returns boolean
language sql stable security definer set search_path = public as $$
  select exists (select 1 from job_equipe where job_id = p_job and user_id = auth.uid())
$$;

-- Criação e Freelancer só veem os jobs em que estão escalados.
create function ve_job(p_job uuid) returns boolean
language sql stable security definer set search_path = public as $$
  select exists (
    select 1 from jobs j
    where j.id = p_job
      and (ve_valores(j.agencia_id)
           or (tem_perfil(j.agencia_id, 'criacao', 'freelancer') and esta_na_equipe(j.id)))
  )
$$;

-- IP de quem está chamando, lido dos cabeçalhos que o Supabase repassa.
-- cf-connecting-ip vem do Cloudflare e não pode ser forjado pelo navegador.
create function ip_da_requisicao() returns inet
language plpgsql stable as $$
declare
  h json;
  v text;
begin
  h := nullif(current_setting('request.headers', true), '')::json;
  v := coalesce(h ->> 'cf-connecting-ip', h ->> 'x-real-ip', split_part(h ->> 'x-forwarded-for', ',', 1));
  return nullif(trim(v), '')::inet;
exception when others then
  return null;
end $$;

create function user_agent_da_requisicao() returns text
language plpgsql stable as $$
begin
  return left(nullif(current_setting('request.headers', true), '')::json ->> 'user-agent', 400);
exception when others then
  return null;
end $$;

create function hash_token(p_token text) returns bytea
language sql immutable set search_path = public, extensions as $$
  select digest(p_token, 'sha256')
$$;

create function novo_token() returns text
language sql volatile set search_path = public, extensions as $$
  select encode(gen_random_bytes(24), 'hex')
$$;

-- -----------------------------------------------------------------------------
-- Histórico (só entra, nunca muda)
-- -----------------------------------------------------------------------------

create function registrar_historico(
  p_job uuid, p_tipo text, p_campo text, p_antes text, p_depois text,
  p_motivo text default null, p_culpa culpa_atraso default null, p_visivel boolean default false,
  p_etiqueta etiqueta_mudanca default null
) returns void
language sql security definer set search_path = public as $$
  insert into job_historico (agencia_id, job_id, autor, tipo, campo, antes, depois, motivo, culpa, etiqueta, visivel_cliente)
  select agencia_id, id, auth.uid(), p_tipo, p_campo, p_antes, p_depois, p_motivo, p_culpa, p_etiqueta, p_visivel
  from jobs where id = p_job
$$;

create function bloquear_alteracao() returns trigger
language plpgsql as $$
begin
  raise exception '% não pode ser alterado nem apagado.', tg_argv[0] using errcode = 'P0001';
end $$;

create trigger historico_imutavel before update or delete on job_historico
  for each row execute function bloquear_alteracao('O histórico');
create trigger historico_sem_truncate before truncate on job_historico
  for each statement execute function bloquear_alteracao('O histórico');

-- -----------------------------------------------------------------------------
-- Agências e membros
-- -----------------------------------------------------------------------------

-- Plano e numeração da agência: só o sistema muda. Reforça a falta de permissão
-- de coluna, para que um "grant" esquecido no futuro não abra a brecha.
create function agencia_guarda() returns trigger
language plpgsql as $$
begin
  if current_user in ('authenticated', 'anon')
     and ((new.plano, new.plano_valido_ate, new.prox_numero_cliente)
          is distinct from (old.plano, old.plano_valido_ate, old.prox_numero_cliente)) then
    raise exception 'Plano e numeração da agência só mudam pelo sistema.' using errcode = 'P0001';
  end if;
  return new;
end $$;

create trigger agencia_guarda before update on agencias
  for each row execute function agencia_guarda();

create function criar_agencia(p_nome text, p_nome_dono text) returns uuid
language plpgsql security definer set search_path = public as $$
declare
  v_id uuid;
begin
  if auth.uid() is null then
    raise exception 'É preciso estar logado.' using errcode = 'P0001';
  end if;
  insert into agencias (nome) values (p_nome) returning id into v_id;
  insert into membros (agencia_id, user_id, perfil, nome) values (v_id, auth.uid(), 'dono', p_nome_dono);
  return v_id;
end $$;

-- A agência nunca fica sem um Dono ativo.
create function membros_guarda() returns trigger
language plpgsql security definer set search_path = public as $$
begin
  if not exists (
    select 1 from membros
    where agencia_id = old.agencia_id and perfil = 'dono' and ativo and acesso_ate is null
  ) then
    raise exception 'A agência precisa de pelo menos um Dono ativo.' using errcode = 'P0001';
  end if;
  return null;
end $$;

create trigger membros_guarda after update or delete on membros
  for each row execute function membros_guarda();

-- -----------------------------------------------------------------------------
-- Numeração: cliente, job, orçamento, contrato
-- (a linha "pai" é travada durante a conta, então duas pessoas criando ao
-- mesmo tempo nunca recebem o mesmo número)
-- -----------------------------------------------------------------------------

create function cliente_numerar() returns trigger
language plpgsql security definer set search_path = public as $$
begin
  update agencias set prox_numero_cliente = prox_numero_cliente + 1
  where id = new.agencia_id
  returning prox_numero_cliente - 1 into new.numero;
  new.prox_numero_job := 1;
  new.prox_numero_contrato := 1;
  return new;
end $$;

create trigger cliente_numerar before insert on clientes
  for each row execute function cliente_numerar();

create function cliente_guarda() returns trigger
language plpgsql as $$
begin
  if (new.id, new.agencia_id, new.numero) is distinct from (old.id, old.agencia_id, old.numero) then
    raise exception 'O número do cliente não muda.' using errcode = 'P0001';
  end if;
  return new;
end $$;

create trigger cliente_guarda before update on clientes
  for each row execute function cliente_guarda();

create function job_numerar() returns trigger
language plpgsql security definer set search_path = public as $$
declare
  v_codigo_cliente text;
begin
  update clientes set prox_numero_job = prox_numero_job + 1
  where id = new.cliente_id
  returning prox_numero_job - 1, agencia_id, codigo into new.numero, new.agencia_id, v_codigo_cliente;
  if not found then
    raise exception 'Cliente não encontrado.' using errcode = 'P0001';
  end if;
  new.codigo := v_codigo_cliente || '-' ||
    case when new.numero < 10000 then lpad(new.numero::text, 4, '0') else new.numero::text end;
  new.status := 'entrada';
  new.inicio_real := null;
  new.entrega_real := null;
  new.criado_por := auth.uid();
  return new;
end $$;

create trigger job_numerar before insert on jobs
  for each row execute function job_numerar();

create function job_guarda() returns trigger
language plpgsql as $$
begin
  if (new.id, new.agencia_id, new.cliente_id, new.numero, new.codigo)
     is distinct from (old.id, old.agencia_id, old.cliente_id, old.numero, old.codigo) then
    raise exception 'O número do job não muda.' using errcode = 'P0001';
  end if;
  return new;
end $$;

create trigger job_guarda before update on jobs
  for each row execute function job_guarda();

create function job_registrar() returns trigger
language plpgsql security definer set search_path = public as $$
begin
  if tg_op = 'INSERT' then
    perform registrar_historico(new.id, 'criacao', null, null, new.codigo || ' ' || new.campanha, null, null, true);
  elsif new.campanha is distinct from old.campanha then
    perform registrar_historico(new.id, 'campanha', 'campanha', old.campanha, new.campanha);
  end if;
  return null;
end $$;

create trigger job_registrar after insert or update on jobs
  for each row execute function job_registrar();

-- -----------------------------------------------------------------------------
-- Datas e status do job (só por estas funções, sempre com histórico)
-- -----------------------------------------------------------------------------

create function alterar_data_job(
  p_job uuid, p_campo text, p_data date, p_motivo text default null, p_culpa culpa_atraso default null,
  p_etiqueta etiqueta_mudanca default null
) returns void
language plpgsql security definer set search_path = public as $$
declare
  v_agencia uuid;
  v_antes date;
begin
  if p_campo not in ('chegada', 'inicio_previsto', 'inicio_real', 'entrega_prevista', 'entrega_real') then
    raise exception 'Campo de data inválido: %', p_campo using errcode = 'P0001';
  end if;
  select agencia_id into v_agencia from jobs where id = p_job;
  if v_agencia is null or not tem_perfil(v_agencia, 'dono', 'atendimento') then
    raise exception 'Sem permissão para mudar datas deste job.' using errcode = '42501';
  end if;

  execute format('select %I from jobs where id = $1 for update', p_campo) into v_antes using p_job;
  if v_antes is not distinct from p_data then
    return;
  end if;

  -- Preencher pela primeira vez não é mudança; mudar uma data já definida é.
  if v_antes is not null then
    if length(trim(coalesce(p_motivo, ''))) < 3 then
      raise exception 'Mudança de data exige motivo.' using errcode = 'P0001';
    end if;
    if p_culpa is null then
      raise exception 'Mudança de data exige dizer de quem foi: cliente, agência ou externo.' using errcode = 'P0001';
    end if;
    -- O cliente vê que a data mudou; a etiqueta diz em que parte (briefing, ajustes...).
    if p_campo <> 'chegada' and p_etiqueta is null then
      raise exception 'Mudança de data exige uma etiqueta para o cliente (briefing, ajustes, aprovação, material, produção ou terceiros).' using errcode = 'P0001';
    end if;
  end if;

  execute format('update jobs set %I = $1 where id = $2', p_campo) using p_data, p_job;
  perform registrar_historico(p_job, 'data', p_campo, v_antes::text, p_data::text,
                              nullif(trim(p_motivo), ''), p_culpa, p_campo <> 'chegada', p_etiqueta);
end $$;

create function mudar_status_job(p_job uuid, p_status status_job) returns void
language plpgsql security definer set search_path = public as $$
declare
  v_agencia uuid;
  v_antes status_job;
begin
  select agencia_id, status into v_agencia, v_antes from jobs where id = p_job for update;
  if v_agencia is null
     or not (tem_perfil(v_agencia, 'dono', 'atendimento')
             or (tem_perfil(v_agencia, 'criacao', 'freelancer') and esta_na_equipe(p_job))) then
    raise exception 'Sem permissão para mudar o status deste job.' using errcode = '42501';
  end if;
  if v_antes = p_status then
    return;
  end if;
  update jobs set status = p_status where id = p_job;
  perform registrar_historico(p_job, 'status', 'status', v_antes::text, p_status::text, null, null, true);
end $$;

create function equipe_guarda() returns trigger
language plpgsql security definer set search_path = public as $$
begin
  select agencia_id into new.agencia_id from jobs where id = new.job_id;
  if not exists (select 1 from membros where agencia_id = new.agencia_id and user_id = new.user_id and ativo) then
    raise exception 'Só membros ativos da agência entram na equipe do job.' using errcode = 'P0001';
  end if;
  return new;
end $$;

create trigger equipe_guarda before insert or update on job_equipe
  for each row execute function equipe_guarda();

-- -----------------------------------------------------------------------------
-- Orçamentos: rascunho editável; enviado ou aprovado fica congelado
-- -----------------------------------------------------------------------------

create function orcamento_numerar() returns trigger
language plpgsql security definer set search_path = public as $$
declare
  v_codigo_job text;
begin
  select agencia_id, codigo into new.agencia_id, v_codigo_job from jobs where id = new.job_id for update;
  if not found then
    raise exception 'Job não encontrado.' using errcode = 'P0001';
  end if;
  select coalesce(max(versao), 0) + 1 into new.versao from orcamentos where job_id = new.job_id;
  new.codigo := 'ORC-' || v_codigo_job;
  new.status := 'rascunho';
  new.total := 0;
  new.enviado_em := null;
  new.aprovado_em := null;
  new.criado_por := auth.uid();

  -- A nova versão substitui as que ainda não foram aprovadas; os links de
  -- aprovação delas deixam de valer.
  update aprovacao_rodadas set status = 'cancelada', concluida_em = now()
  where status = 'aberta'
    and orcamento_id in (select id from orcamentos where job_id = new.job_id and status in ('rascunho', 'enviado'));
  update orcamentos set status = 'substituido'
  where job_id = new.job_id and status in ('rascunho', 'enviado');
  return new;
end $$;

create trigger orcamento_numerar before insert on orcamentos
  for each row execute function orcamento_numerar();

create function orcamento_guarda() returns trigger
language plpgsql as $$
begin
  if tg_op = 'DELETE' then
    if old.status <> 'rascunho' then
      raise exception 'Só orçamento em rascunho pode ser apagado.' using errcode = 'P0001';
    end if;
    return old;
  end if;

  if (new.id, new.agencia_id, new.job_id, new.versao, new.codigo, new.criado_por, new.criado_em)
     is distinct from (old.id, old.agencia_id, old.job_id, old.versao, old.codigo, old.criado_por, old.criado_em) then
    raise exception 'Número e versão do orçamento não mudam.' using errcode = 'P0001';
  end if;

  if old.status <> 'rascunho'
     and (new.validade, new.condicoes_pagamento, new.observacoes, new.total)
         is distinct from (old.validade, old.condicoes_pagamento, old.observacoes, old.total) then
    raise exception 'Orçamento % já foi % e não pode ser editado. Crie uma nova versão.',
      old.codigo, old.status using errcode = 'P0001';
  end if;

  if new.status <> old.status
     and old.status::text || '>' || new.status::text not in (
       'rascunho>enviado', 'enviado>aprovado', 'enviado>recusado',
       'rascunho>substituido', 'enviado>substituido', 'aprovado>substituido') then
    raise exception 'Orçamento não pode passar de % para %.', old.status, new.status using errcode = 'P0001';
  end if;
  return new;
end $$;

create trigger orcamento_guarda before update or delete on orcamentos
  for each row execute function orcamento_guarda();

-- Itens e custos só mudam enquanto o orçamento está em rascunho.
create function orcamento_filho_guarda() returns trigger
language plpgsql security definer set search_path = public as $$
declare
  v_orc uuid;
  v_status status_orcamento;
  v_agencia uuid;
begin
  if tg_table_name = 'orcamento_itens' then
    v_orc := case when tg_op = 'DELETE' then old.orcamento_id else new.orcamento_id end;
    if tg_op = 'UPDATE' and new.orcamento_id <> old.orcamento_id then
      raise exception 'Item não muda de orçamento.' using errcode = 'P0001';
    end if;
  else
    select i.orcamento_id into v_orc from orcamento_itens i
    where i.id = case when tg_op = 'DELETE' then old.item_id else new.item_id end;
    if tg_op = 'UPDATE' and new.item_id <> old.item_id then
      raise exception 'Custo não muda de item.' using errcode = 'P0001';
    end if;
  end if;

  select status, agencia_id into v_status, v_agencia from orcamentos where id = v_orc;
  -- Orçamento sumiu: é o próprio rascunho sendo apagado (cascata).
  if tg_op = 'DELETE' and v_status is null then
    return old;
  end if;
  if v_status is distinct from 'rascunho' then
    raise exception 'Orçamento já foi % e não pode ser editado. Crie uma nova versão.',
      coalesce(v_status::text, 'removido') using errcode = 'P0001';
  end if;
  if tg_op = 'DELETE' then
    return old;
  end if;
  new.agencia_id := v_agencia;
  return new;
end $$;

create trigger item_guarda before insert or update or delete on orcamento_itens
  for each row execute function orcamento_filho_guarda();
create trigger custo_guarda before insert or update or delete on orcamento_itens_custo
  for each row execute function orcamento_filho_guarda();

create function orcamento_somar() returns trigger
language plpgsql security definer set search_path = public as $$
declare
  v_orc uuid := case when tg_op = 'DELETE' then old.orcamento_id else new.orcamento_id end;
begin
  update orcamentos set total = (select coalesce(sum(subtotal), 0) from orcamento_itens where orcamento_id = v_orc)
  where id = v_orc and status = 'rascunho';
  return null;
end $$;

create trigger item_somar after insert or update or delete on orcamento_itens
  for each row execute function orcamento_somar();

-- -----------------------------------------------------------------------------
-- Contratos e cobranças
-- -----------------------------------------------------------------------------

create function contrato_numerar() returns trigger
language plpgsql security definer set search_path = public as $$
declare
  v_codigo_cliente text;
begin
  update clientes set prox_numero_contrato = prox_numero_contrato + 1
  where id = new.cliente_id
  returning prox_numero_contrato - 1, agencia_id, codigo into new.numero, new.agencia_id, v_codigo_cliente;
  if not found then
    raise exception 'Cliente não encontrado.' using errcode = 'P0001';
  end if;
  new.codigo := 'CTR-' || v_codigo_cliente || case when new.numero > 1 then '-' || lpad(new.numero::text, 2, '0') else '' end;
  new.status := 'rascunho';
  return new;
end $$;

create trigger contrato_numerar before insert on contratos
  for each row execute function contrato_numerar();

create function contrato_guarda() returns trigger
language plpgsql as $$
begin
  if (new.id, new.agencia_id, new.cliente_id, new.numero, new.codigo)
     is distinct from (old.id, old.agencia_id, old.cliente_id, old.numero, old.codigo) then
    raise exception 'O número do contrato não muda.' using errcode = 'P0001';
  end if;
  if old.status <> 'rascunho'
     and (new.titulo, new.conteudo, new.valor_mensal, new.inicio, new.fim)
         is distinct from (old.titulo, old.conteudo, old.valor_mensal, old.inicio, old.fim) then
    raise exception 'Contrato % já foi % e não pode ser editado.', old.codigo, old.status using errcode = 'P0001';
  end if;
  if new.status <> old.status
     and old.status::text || '>' || new.status::text not in (
       'rascunho>enviado', 'enviado>assinado', 'assinado>encerrado',
       'rascunho>cancelado', 'enviado>cancelado', 'assinado>cancelado') then
    raise exception 'Contrato não pode passar de % para %.', old.status, new.status using errcode = 'P0001';
  end if;
  return new;
end $$;

create trigger contrato_guarda before update on contratos
  for each row execute function contrato_guarda();

-- Tudo que uma cobrança aponta precisa ser da mesma agência.
-- Ajustes sensíveis numa cobrança já emitida só pela conta mestre (Dono):
-- cancelar, mudar valor ou vencimento, ou desfazer um pagamento.
create function cobranca_guarda() returns trigger
language plpgsql security definer set search_path = public as $$
begin
  if tg_op = 'UPDATE' and auth.uid() is not null
     and not tem_perfil(old.agencia_id, 'dono')
     and ((old.status <> 'prevista' and (new.valor, new.vencimento) is distinct from (old.valor, old.vencimento))
          or (new.status = 'cancelada' and old.status <> 'cancelada')
          or (old.status = 'paga' and new.status <> 'paga')) then
    raise exception 'Este ajuste na cobrança precisa da conta mestre (Dono).' using errcode = '42501';
  end if;
  if (new.job_id is not null and not exists (select 1 from jobs where id = new.job_id and agencia_id = new.agencia_id))
     or (new.orcamento_id is not null and not exists (select 1 from orcamentos where id = new.orcamento_id and agencia_id = new.agencia_id))
     or (new.contrato_id is not null and not exists (select 1 from contratos where id = new.contrato_id and agencia_id = new.agencia_id)) then
    raise exception 'A cobrança aponta para algo de outra agência.' using errcode = 'P0001';
  end if;
  return new;
end $$;

create trigger cobranca_guarda before insert or update on cobrancas
  for each row execute function cobranca_guarda();

-- -----------------------------------------------------------------------------
-- Arquivos
-- -----------------------------------------------------------------------------

create function arquivo_guarda() returns trigger
language plpgsql security definer set search_path = public as $$
begin
  if tg_op = 'UPDATE' then
    if (new.id, new.agencia_id, new.job_id, new.pasta, new.tipo, new.mime, new.tamanho_bytes,
        new.caminho_storage, new.url, new.drive_file_id, new.versao, new.enviado_por)
       is distinct from (old.id, old.agencia_id, old.job_id, old.pasta, old.tipo, old.mime, old.tamanho_bytes,
        old.caminho_storage, old.url, old.drive_file_id, old.versao, old.enviado_por) then
      raise exception 'Arquivo enviado não muda; envie uma nova versão.' using errcode = 'P0001';
    end if;
    return new;
  end if;

  select agencia_id into new.agencia_id from jobs where id = new.job_id;
  new.enviado_por := auth.uid();
  -- O arquivo precisa estar na "gaveta" da própria agência e do próprio job.
  if new.caminho_storage is not null
     and new.caminho_storage !~ ('^' || new.agencia_id || '/' || new.job_id || '/[A-Za-z0-9_-]+\.[a-z0-9]{2,5}$') then
    raise exception 'Caminho do arquivo fora da pasta do job.' using errcode = 'P0001';
  end if;
  return new;
end $$;

create trigger arquivo_guarda before insert or update on arquivos
  for each row execute function arquivo_guarda();

-- -----------------------------------------------------------------------------
-- Aprovação em etapas
-- -----------------------------------------------------------------------------

-- p_aprovadores: [{"nome": "...", "email": "...", "ordem": 1}, ...]
-- Devolve um token por aprovador. O token aparece só aqui; o banco guarda o hash.
create function criar_rodada_aprovacao(
  p_job uuid, p_objeto objeto_aprovacao, p_versao_ref text, p_aprovadores jsonb, p_orcamento uuid default null
) returns table (etapa_id uuid, ordem integer, aprovador_nome text, token text)
language plpgsql security definer set search_path = public as $$
declare
  v_agencia uuid;
  v_rodada uuid;
  v_orc_status status_orcamento;
  a jsonb;
  v_token text;
begin
  select j.agencia_id into v_agencia from jobs j where j.id = p_job;
  if v_agencia is null then
    raise exception 'Job não encontrado.' using errcode = 'P0001';
  end if;

  if p_objeto = 'orcamento' then
    if not ve_valores(v_agencia) then
      raise exception 'Sem permissão para enviar orçamento.' using errcode = '42501';
    end if;
    select o.status into v_orc_status from orcamentos o
    where o.id = p_orcamento and o.job_id = p_job for update;
    if v_orc_status is distinct from 'rascunho' then
      raise exception 'Só orçamento em rascunho pode ser enviado para aprovação.' using errcode = 'P0001';
    end if;
  elsif not (tem_perfil(v_agencia, 'dono', 'atendimento')
             or (tem_perfil(v_agencia, 'criacao', 'freelancer') and esta_na_equipe(p_job))) then
    raise exception 'Sem permissão para pedir aprovação neste job.' using errcode = '42501';
  end if;

  if jsonb_typeof(p_aprovadores) <> 'array' or jsonb_array_length(p_aprovadores) = 0 then
    raise exception 'Informe pelo menos um aprovador.' using errcode = 'P0001';
  end if;

  insert into aprovacao_rodadas (agencia_id, job_id, objeto, orcamento_id, versao_ref, criado_por)
  values (v_agencia, p_job, p_objeto, case when p_objeto = 'orcamento' then p_orcamento end, p_versao_ref, auth.uid())
  returning id into v_rodada;

  for a in select * from jsonb_array_elements(p_aprovadores) loop
    v_token := novo_token();
    insert into aprovacao_etapas (rodada_id, agencia_id, ordem, aprovador_nome, aprovador_email, token_hash)
    values (v_rodada, v_agencia, coalesce((a ->> 'ordem')::integer, 1), a ->> 'nome', a ->> 'email', hash_token(v_token))
    returning aprovacao_etapas.id, aprovacao_etapas.ordem, aprovacao_etapas.aprovador_nome
      into etapa_id, ordem, aprovador_nome;
    token := v_token;
    return next;
  end loop;

  if p_objeto = 'orcamento' then
    update orcamentos set status = 'enviado', enviado_em = now() where id = p_orcamento;
    perform registrar_historico(p_job, 'orcamento', 'status', 'rascunho', 'enviado', null, null, true);
  end if;
end $$;

create function cancelar_rodada_aprovacao(p_rodada uuid) returns void
language plpgsql security definer set search_path = public as $$
declare
  v_agencia uuid;
begin
  select agencia_id into v_agencia from aprovacao_rodadas where id = p_rodada and status = 'aberta' for update;
  if v_agencia is null or not tem_perfil(v_agencia, 'dono', 'atendimento') then
    raise exception 'Rodada não encontrada ou sem permissão.' using errcode = '42501';
  end if;
  update aprovacao_rodadas set status = 'cancelada', concluida_em = now() where id = p_rodada;
end $$;

-- Decisão gravada não muda. Só as funções de aprovação mexem nas etapas.
create function etapa_guarda() returns trigger
language plpgsql as $$
begin
  if tg_op = 'DELETE' then
    raise exception 'Registro de aprovação não pode ser apagado.' using errcode = 'P0001';
  end if;
  if old.status <> 'pendente' then
    raise exception 'Aprovação já registrada não pode ser alterada.' using errcode = 'P0001';
  end if;
  if (new.id, new.rodada_id, new.agencia_id, new.ordem, new.aprovador_nome, new.token_hash)
     is distinct from (old.id, old.rodada_id, old.agencia_id, old.ordem, old.aprovador_nome, old.token_hash) then
    raise exception 'Dados do aprovador não mudam.' using errcode = 'P0001';
  end if;
  return new;
end $$;

create trigger etapa_guarda before update or delete on aprovacao_etapas
  for each row execute function etapa_guarda();

create function rodada_guarda() returns trigger
language plpgsql as $$
begin
  if tg_op = 'DELETE' then
    raise exception 'Rodada de aprovação não pode ser apagada.' using errcode = 'P0001';
  end if;
  if old.status <> 'aberta' then
    raise exception 'Rodada de aprovação já concluída não pode ser alterada.' using errcode = 'P0001';
  end if;
  return new;
end $$;

create trigger rodada_guarda before update or delete on aprovacao_rodadas
  for each row execute function rodada_guarda();

-- -----------------------------------------------------------------------------
-- Funções públicas (cliente sem conta, por token)
-- -----------------------------------------------------------------------------

create function marca_agencia(p_agencia uuid) returns jsonb
language sql stable security definer set search_path = public as $$
  select jsonb_build_object('nome', nome, 'logo_url', logo_url, 'cor_primaria', cor_primaria,
                            'cor_secundaria', cor_secundaria, 'endereco', endereco, 'email', email_contato)
  from agencias where id = p_agencia
$$;

-- Linha do tempo que o cliente vê: sem autor, motivo nem culpa (só a etiqueta).
create function linha_do_tempo_publica(p_job uuid) returns jsonb
language sql stable security definer set search_path = public as $$
  select coalesce(jsonb_agg(jsonb_build_object('quando', quando, 'tipo', tipo, 'campo', campo, 'valor', depois,
                                               'etiqueta', etiqueta)
                            order by quando, id), '[]'::jsonb)
  from job_historico where job_id = p_job and visivel_cliente
$$;

create function ver_aprovacao(p_token text) returns jsonb
language plpgsql stable security definer set search_path = public as $$
declare
  e aprovacao_etapas;
  r aprovacao_rodadas;
  j jobs;
  v_orc jsonb;
begin
  select * into e from aprovacao_etapas where token_hash = hash_token(p_token);
  if e.id is null or e.expira_em < now() then
    raise exception 'Link inválido ou vencido.' using errcode = 'P0002';
  end if;
  select * into r from aprovacao_rodadas where id = e.rodada_id;
  select * into j from jobs where id = r.job_id;

  if r.orcamento_id is not null then
    select jsonb_build_object(
             'codigo', o.codigo, 'versao', o.versao, 'total', o.total, 'validade', o.validade,
             'condicoes_pagamento', o.condicoes_pagamento, 'observacoes', o.observacoes,
             'itens', coalesce((select jsonb_agg(jsonb_build_object(
                         'descricao', i.descricao, 'quantidade', i.quantidade, 'unidade', i.unidade,
                         'valor_unitario', i.valor_unitario, 'subtotal', i.subtotal) order by i.ordem, i.descricao)
                       from orcamento_itens i where i.orcamento_id = o.id), '[]'::jsonb))
      into v_orc
    from orcamentos o where o.id = r.orcamento_id;
  end if;

  return jsonb_build_object(
    'agencia', marca_agencia(j.agencia_id),
    'job', jsonb_build_object('codigo', j.codigo, 'campanha', j.campanha),
    'rodada', jsonb_build_object('objeto', r.objeto, 'versao', r.versao_ref, 'status', r.status),
    'minha_etapa', jsonb_build_object('ordem', e.ordem, 'nome', e.aprovador_nome, 'status', e.status,
                                      'decidido_em', e.decidido_em),
    'etapas', (select jsonb_agg(jsonb_build_object('ordem', x.ordem, 'nome', x.aprovador_nome,
                                                   'status', x.status, 'decidido_em', x.decidido_em)
                                order by x.ordem, x.aprovador_nome)
               from aprovacao_etapas x where x.rodada_id = r.id),
    'orcamento', v_orc,
    'linha_do_tempo', linha_do_tempo_publica(j.id)
  );
end $$;

create function decidir_aprovacao(p_token text, p_decisao status_etapa, p_nome text, p_comentario text default null)
returns jsonb
language plpgsql security definer set search_path = public as $$
declare
  e aprovacao_etapas;
  r aprovacao_rodadas;
  v_status_final status_rodada;
begin
  if p_decisao not in ('aprovada', 'recusada') then
    raise exception 'Decisão inválida.' using errcode = 'P0001';
  end if;
  if length(trim(coalesce(p_nome, ''))) < 2 then
    raise exception 'Informe seu nome.' using errcode = 'P0001';
  end if;
  if p_decisao = 'recusada' and length(trim(coalesce(p_comentario, ''))) < 3 then
    raise exception 'Diga o que precisa mudar.' using errcode = 'P0001';
  end if;

  select * into e from aprovacao_etapas where token_hash = hash_token(p_token);
  if e.id is null or e.expira_em < now() then
    raise exception 'Link inválido ou vencido.' using errcode = 'P0002';
  end if;
  -- Trava a rodada: dois aprovadores em paralelo decidem um de cada vez.
  select * into r from aprovacao_rodadas where id = e.rodada_id for update;
  select * into e from aprovacao_etapas where id = e.id;
  if r.status <> 'aberta' then
    raise exception 'Esta aprovação não está mais aberta.' using errcode = 'P0001';
  end if;
  if e.status <> 'pendente' then
    raise exception 'Você já respondeu esta aprovação.' using errcode = 'P0001';
  end if;
  if exists (select 1 from aprovacao_etapas
             where rodada_id = r.id and ordem < e.ordem and status <> 'aprovada') then
    raise exception 'Ainda falta a aprovação de uma etapa anterior.' using errcode = 'P0001';
  end if;

  update aprovacao_etapas
  set status = p_decisao, decidido_em = now(), decidido_nome = trim(p_nome),
      decidido_ip = ip_da_requisicao(), decidido_user_agent = user_agent_da_requisicao(),
      comentario = nullif(trim(p_comentario), '')
  where id = e.id;

  perform registrar_historico(r.job_id, 'aprovacao', r.objeto::text, r.versao_ref,
    p_decisao::text || ' por ' || trim(p_nome), null, null, true);

  if p_decisao = 'recusada' then
    v_status_final := 'recusada';
  elsif not exists (select 1 from aprovacao_etapas where rodada_id = r.id and status <> 'aprovada') then
    v_status_final := 'aprovada';
  end if;

  if v_status_final is not null then
    update aprovacao_rodadas set status = v_status_final, concluida_em = now() where id = r.id;
    if r.orcamento_id is not null then
      if v_status_final = 'aprovada' then
        update orcamentos set status = 'substituido'
        where job_id = r.job_id and status = 'aprovado' and id <> r.orcamento_id;
        update orcamentos set status = 'aprovado', aprovado_em = now() where id = r.orcamento_id;
      else
        update orcamentos set status = 'recusado' where id = r.orcamento_id;
      end if;
      perform registrar_historico(r.job_id, 'orcamento', 'status', 'enviado',
        case when v_status_final = 'aprovada' then 'aprovado' else 'recusado' end, null, null, true);
    end if;
  end if;

  return jsonb_build_object('etapa', p_decisao, 'rodada', coalesce(v_status_final::text, 'aberta'));
end $$;

-- Link de acompanhamento do job (linha do tempo para o cliente).
create function criar_link_job(p_job uuid) returns text
language plpgsql security definer set search_path = public as $$
declare
  v_agencia uuid;
  v_token text := novo_token();
begin
  select agencia_id into v_agencia from jobs where id = p_job;
  if v_agencia is null or not tem_perfil(v_agencia, 'dono', 'atendimento') then
    raise exception 'Sem permissão para criar link deste job.' using errcode = '42501';
  end if;
  insert into links_job (agencia_id, job_id, token_hash) values (v_agencia, p_job, hash_token(v_token));
  return v_token;
end $$;

create function revogar_link_job(p_link uuid) returns void
language plpgsql security definer set search_path = public as $$
declare
  v_agencia uuid;
begin
  select agencia_id into v_agencia from links_job where id = p_link;
  if v_agencia is null or not tem_perfil(v_agencia, 'dono', 'atendimento') then
    raise exception 'Sem permissão para revogar este link.' using errcode = '42501';
  end if;
  update links_job set revogado_em = coalesce(revogado_em, now()) where id = p_link;
end $$;

create function ver_job_publico(p_token text) returns jsonb
language plpgsql stable security definer set search_path = public as $$
declare
  l links_job;
  j jobs;
begin
  select * into l from links_job where token_hash = hash_token(p_token);
  if l.id is null or l.revogado_em is not null or l.expira_em < now() then
    raise exception 'Link inválido ou vencido.' using errcode = 'P0002';
  end if;
  select * into j from jobs where id = l.job_id;
  return jsonb_build_object(
    'agencia', marca_agencia(j.agencia_id),
    'job', jsonb_build_object('codigo', j.codigo, 'campanha', j.campanha, 'status', j.status,
                              'chegada', j.chegada, 'entrega_prevista', j.entrega_prevista,
                              'entrega_real', j.entrega_real),
    'aprovacoes', (select coalesce(jsonb_agg(jsonb_build_object('objeto', objeto, 'versao', versao_ref,
                                                                'status', status, 'criado_em', criado_em)
                                             order by criado_em), '[]'::jsonb)
                   from aprovacao_rodadas where job_id = j.id and status <> 'cancelada'),
    'linha_do_tempo', linha_do_tempo_publica(j.id)
  );
end $$;

-- -----------------------------------------------------------------------------
-- Regras de acesso por linha (RLS)
-- -----------------------------------------------------------------------------

alter table agencias              enable row level security;
alter table membros               enable row level security;
alter table clientes              enable row level security;
alter table jobs                  enable row level security;
alter table job_equipe            enable row level security;
alter table job_historico         enable row level security;
alter table tabela_servicos       enable row level security;
alter table valores_hora          enable row level security;
alter table orcamentos            enable row level security;
alter table orcamento_itens       enable row level security;
alter table orcamento_itens_custo enable row level security;
alter table contratos             enable row level security;
alter table cobrancas             enable row level security;
alter table aprovacao_rodadas     enable row level security;
alter table aprovacao_etapas      enable row level security;
alter table links_job             enable row level security;
alter table arquivos              enable row level security;
alter table drive_pastas          enable row level security;

create policy ver on agencias for select to authenticated using (e_membro(id));
create policy editar on agencias for update to authenticated
  using (tem_perfil(id, 'dono')) with check (tem_perfil(id, 'dono'));

create policy ver on membros for select to authenticated using (e_membro(agencia_id));
create policy incluir on membros for insert to authenticated with check (tem_perfil(agencia_id, 'dono'));
create policy editar on membros for update to authenticated
  using (tem_perfil(agencia_id, 'dono')) with check (tem_perfil(agencia_id, 'dono'));
create policy remover on membros for delete to authenticated using (tem_perfil(agencia_id, 'dono'));

create policy ver on clientes for select to authenticated using (
  ve_valores(agencia_id)
  or (tem_perfil(agencia_id, 'criacao', 'freelancer')
      and exists (select 1 from jobs j where j.cliente_id = clientes.id and esta_na_equipe(j.id))));
create policy incluir on clientes for insert to authenticated with check (tem_perfil(agencia_id, 'dono', 'atendimento'));
create policy editar on clientes for update to authenticated
  using (tem_perfil(agencia_id, 'dono', 'atendimento')) with check (tem_perfil(agencia_id, 'dono', 'atendimento'));

create policy ver on jobs for select to authenticated using (ve_job(id));
create policy incluir on jobs for insert to authenticated with check (tem_perfil(agencia_id, 'dono', 'atendimento'));
create policy editar on jobs for update to authenticated
  using (tem_perfil(agencia_id, 'dono', 'atendimento')) with check (tem_perfil(agencia_id, 'dono', 'atendimento'));

create policy ver on job_equipe for select to authenticated using (ve_job(job_id));
create policy incluir on job_equipe for insert to authenticated with check (tem_perfil(agencia_id, 'dono', 'atendimento'));
create policy remover on job_equipe for delete to authenticated using (tem_perfil(agencia_id, 'dono', 'atendimento'));

create policy ver on job_historico for select to authenticated using (ve_job(job_id));

create policy ver on tabela_servicos for select to authenticated using (ve_valores(agencia_id));
create policy incluir on tabela_servicos for insert to authenticated with check (ve_margem(agencia_id));
create policy editar on tabela_servicos for update to authenticated
  using (ve_margem(agencia_id)) with check (ve_margem(agencia_id));

create policy ver on valores_hora for select to authenticated using (ve_valores(agencia_id));
create policy incluir on valores_hora for insert to authenticated with check (ve_margem(agencia_id));
create policy editar on valores_hora for update to authenticated
  using (ve_margem(agencia_id)) with check (ve_margem(agencia_id));

create policy ver on orcamentos for select to authenticated using (ve_valores(agencia_id));
create policy incluir on orcamentos for insert to authenticated with check (ve_valores(agencia_id));
create policy editar on orcamentos for update to authenticated
  using (ve_valores(agencia_id)) with check (ve_valores(agencia_id));
create policy remover on orcamentos for delete to authenticated using (ve_valores(agencia_id));

create policy ver on orcamento_itens for select to authenticated using (ve_valores(agencia_id));
create policy incluir on orcamento_itens for insert to authenticated with check (ve_valores(agencia_id));
create policy editar on orcamento_itens for update to authenticated
  using (ve_valores(agencia_id)) with check (ve_valores(agencia_id));
create policy remover on orcamento_itens for delete to authenticated using (ve_valores(agencia_id));

create policy ver on orcamento_itens_custo for select to authenticated using (ve_margem(agencia_id));
create policy incluir on orcamento_itens_custo for insert to authenticated with check (ve_margem(agencia_id));
create policy editar on orcamento_itens_custo for update to authenticated
  using (ve_margem(agencia_id)) with check (ve_margem(agencia_id));
create policy remover on orcamento_itens_custo for delete to authenticated using (ve_margem(agencia_id));

create policy ver on contratos for select to authenticated using (ve_valores(agencia_id));
create policy incluir on contratos for insert to authenticated with check (ve_valores(agencia_id));
create policy editar on contratos for update to authenticated
  using (ve_valores(agencia_id)) with check (ve_valores(agencia_id));

create policy ver on cobrancas for select to authenticated using (ve_valores(agencia_id));
create policy incluir on cobrancas for insert to authenticated with check (ve_margem(agencia_id));
create policy editar on cobrancas for update to authenticated
  using (ve_margem(agencia_id)) with check (ve_margem(agencia_id));

create policy ver on aprovacao_rodadas for select to authenticated using (ve_job(job_id));
create policy ver on aprovacao_etapas for select to authenticated
  using (exists (select 1 from aprovacao_rodadas r where r.id = rodada_id and ve_job(r.job_id)));

create policy ver on links_job for select to authenticated using (tem_perfil(agencia_id, 'dono', 'atendimento'));

create policy ver on arquivos for select to authenticated
  using (ve_job(job_id) and (pasta <> 'orcamentos' or ve_valores(agencia_id)));
create policy incluir on arquivos for insert to authenticated
  with check (ve_job(job_id) and (pasta <> 'orcamentos' or ve_valores(agencia_id)));
create policy editar on arquivos for update to authenticated
  using (ve_job(job_id) and (pasta <> 'orcamentos' or ve_valores(agencia_id)))
  with check (ve_job(job_id) and (pasta <> 'orcamentos' or ve_valores(agencia_id)));
create policy remover on arquivos for delete to authenticated using (tem_perfil(agencia_id, 'dono', 'atendimento'));

create policy ver on drive_pastas for select to authenticated using (e_membro(agencia_id));

-- -----------------------------------------------------------------------------
-- Permissões de tabela e coluna
-- O Supabase dá acesso total às tabelas novas para anon e authenticated por
-- padrão. Aqui tiramos tudo e devolvemos só o necessário.
-- -----------------------------------------------------------------------------

revoke all on all tables in schema public from anon, authenticated;
revoke all on all sequences in schema public from anon, authenticated;
revoke all on all functions in schema public from public, anon, authenticated;

grant select on agencias to authenticated;
grant update (nome, logo_url, cor_primaria, cor_secundaria, endereco, email_contato) on agencias to authenticated;

grant select, delete on membros to authenticated;
grant insert (agencia_id, user_id, perfil, nome, ativo, acesso_ate) on membros to authenticated;
grant update (perfil, nome, ativo, acesso_ate) on membros to authenticated;

grant select on clientes to authenticated;
grant insert (agencia_id, nome, documento, contato_nome, contato_email, contato_telefone) on clientes to authenticated;
grant update (nome, documento, contato_nome, contato_email, contato_telefone) on clientes to authenticated;

grant select on jobs to authenticated;
grant insert (cliente_id, campanha, descricao, chegada, inicio_previsto, entrega_prevista) on jobs to authenticated;
grant update (campanha, descricao) on jobs to authenticated;

grant select, delete on job_equipe to authenticated;
grant insert (job_id, user_id, papel) on job_equipe to authenticated;

grant select on job_historico to authenticated;

grant select on tabela_servicos, valores_hora to authenticated;
grant insert (agencia_id, nome, unidade, valor, ativo) on tabela_servicos to authenticated;
grant update (nome, unidade, valor, ativo) on tabela_servicos to authenticated;
grant insert (agencia_id, funcao, valor_hora) on valores_hora to authenticated;
grant update (funcao, valor_hora) on valores_hora to authenticated;

grant select, delete on orcamentos to authenticated;
grant insert (job_id, validade, condicoes_pagamento, observacoes) on orcamentos to authenticated;
grant update (validade, condicoes_pagamento, observacoes) on orcamentos to authenticated;

grant select, delete on orcamento_itens to authenticated;
grant insert (orcamento_id, ordem, descricao, quantidade, unidade, valor_unitario, origem, servico_id) on orcamento_itens to authenticated;
grant update (ordem, descricao, quantidade, unidade, valor_unitario, origem, servico_id) on orcamento_itens to authenticated;

grant select, delete on orcamento_itens_custo to authenticated;
grant insert (item_id, custo_unitario) on orcamento_itens_custo to authenticated;
grant update (custo_unitario) on orcamento_itens_custo to authenticated;

grant select on contratos to authenticated;
grant insert (cliente_id, titulo, conteudo, valor_mensal, inicio, fim) on contratos to authenticated;
grant update (titulo, conteudo, valor_mensal, inicio, fim, status) on contratos to authenticated;

grant select on cobrancas to authenticated;
grant insert (agencia_id, job_id, orcamento_id, contrato_id, descricao, valor, vencimento, status, pago_em) on cobrancas to authenticated;
grant update (descricao, valor, vencimento, status, pago_em) on cobrancas to authenticated;

grant select on aprovacao_rodadas to authenticated;
-- Sem token_hash: nem a equipe vê o hash dos links.
grant select (id, rodada_id, agencia_id, ordem, aprovador_nome, aprovador_email, expira_em, status,
              decidido_em, decidido_nome, decidido_ip, decidido_user_agent, comentario)
  on aprovacao_etapas to authenticated;

grant select (id, agencia_id, job_id, criado_em, expira_em, revogado_em) on links_job to authenticated;

grant select, delete on arquivos to authenticated;
grant insert (job_id, pasta, tipo, nome, mime, tamanho_bytes, caminho_storage, url, drive_file_id, versao, final)
  on arquivos to authenticated;
grant update (nome, final) on arquivos to authenticated;

grant select on drive_pastas to authenticated;

-- Funções que o app chama diretamente.
grant execute on function criar_agencia(text, text) to authenticated;
grant execute on function alterar_data_job(uuid, text, date, text, culpa_atraso, etiqueta_mudanca) to authenticated;
grant execute on function mudar_status_job(uuid, status_job) to authenticated;
grant execute on function criar_rodada_aprovacao(uuid, objeto_aprovacao, text, jsonb, uuid) to authenticated;
grant execute on function cancelar_rodada_aprovacao(uuid) to authenticated;
grant execute on function criar_link_job(uuid) to authenticated;
grant execute on function revogar_link_job(uuid) to authenticated;

-- Funções usadas dentro das regras de acesso.
grant execute on function perfil_em(uuid), tem_perfil(uuid, perfil_membro[]), e_membro(uuid),
  ve_valores(uuid), ve_margem(uuid), esta_na_equipe(uuid), ve_job(uuid) to authenticated;

-- Páginas públicas do cliente (sem conta).
grant execute on function ver_aprovacao(text), decidir_aprovacao(text, status_etapa, text, text),
  ver_job_publico(text) to anon, authenticated;
