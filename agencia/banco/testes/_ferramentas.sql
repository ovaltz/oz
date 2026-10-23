-- Ferramentas dos testes. Rodado como superusuário, DEPOIS das migrações.

create schema teste;
grant usage on schema teste to anon, authenticated;

create function teste.email_de(p_user uuid) returns text
language sql stable security definer as $$ select email from auth.users where id = p_user $$;

-- Passa a agir como um usuário logado (dentro da transação atual).
create function teste.como(p_user uuid) returns void
language plpgsql as $$
begin
  perform set_config('request.jwt.claims', json_build_object('sub', p_user, 'role', 'authenticated',
    'email', teste.email_de(p_user))::text, true);
  execute 'set local role authenticated';
end $$;

-- Passa a agir como visitante sem conta (cliente abrindo um link).
create function teste.anonimo() returns void
language plpgsql as $$
begin
  perform set_config('request.jwt.claims', '{"role": "anon"}', true);
  execute 'set local role anon';
end $$;

create function teste.ok(p_condicao boolean, p_msg text) returns void
language plpgsql as $$
begin
  if p_condicao is not true then
    raise exception 'FALHOU: %', p_msg;
  end if;
  raise notice 'ok - %', p_msg;
end $$;

-- O comando precisa dar erro; se p_trecho vier, a mensagem precisa contê-lo.
create function teste.erro(p_sql text, p_trecho text, p_msg text) returns void
language plpgsql as $$
begin
  begin
    execute p_sql;
  exception when others then
    if p_trecho is null or sqlerrm ilike '%' || p_trecho || '%' then
      raise notice 'ok - %', p_msg;
      return;
    end if;
    raise exception 'FALHOU: % (erro diferente: %)', p_msg, sqlerrm;
  end;
  raise exception 'FALHOU: % (deveria ter dado erro)', p_msg;
end $$;

-- Quantas linhas o comando afetou (as regras de acesso escondem em silêncio).
create function teste.linhas(p_sql text) returns integer
language plpgsql as $$
declare
  n integer;
begin
  execute p_sql;
  get diagnostics n = row_count;
  return n;
end $$;

-- Atalhos para os ids fixos do cenário.
create function teste.u(p text) returns uuid language sql immutable as $$
  select (case p
    when 'dono_a' then '00000000-0000-0000-0000-0000000000a1'
    when 'atendimento_a' then '00000000-0000-0000-0000-0000000000a2'
    when 'financeiro_a' then '00000000-0000-0000-0000-0000000000a3'
    when 'criacao_a' then '00000000-0000-0000-0000-0000000000a4'
    when 'freela_a' then '00000000-0000-0000-0000-0000000000a5'
    when 'criacao2_a' then '00000000-0000-0000-0000-0000000000a6'
    when 'freela_vencido_a' then '00000000-0000-0000-0000-0000000000a7'
    when 'novo' then '00000000-0000-0000-0000-0000000000a8'
    when 'dono_b' then '00000000-0000-0000-0000-0000000000b1'
  end)::uuid
$$;
create function teste.como(p_nome text) returns void language sql as $$ select teste.como(teste.u(p_nome)) $$;
create function teste.ag(p text) returns uuid language sql immutable as $$ select ('10000000-0000-0000-0000-00000000000' || p)::uuid $$;
create function teste.cli(p text) returns uuid language sql immutable as $$ select ('20000000-0000-0000-0000-00000000000' || p)::uuid $$;
create function teste.job(p text) returns uuid language sql immutable as $$ select ('30000000-0000-0000-0000-0000000000' || p)::uuid $$;
create function teste.orc(p text) returns uuid language sql immutable as $$ select ('40000000-0000-0000-0000-0000000000' || p)::uuid $$;
create function teste.item(p text) returns uuid language sql immutable as $$ select ('50000000-0000-0000-0000-0000000000' || p)::uuid $$;

grant execute on all functions in schema teste to anon, authenticated;

-- Cenário padrão:
--   Agência A: dono, atendimento, financeiro, criação (no job A1), freelancer (no job A1),
--              criação fora do job, freelancer vencido (no job A1)
--   Agência B: dono
--   Cliente A 0001 com jobs 0001-0001 (A1) e 0001-0002 (A2); cliente B 0001 com job B1.
--   Orçamento rascunho no job A1 com um item (2 × 1000) e custo interno 600.
create function teste.semear() returns void
language plpgsql as $$
begin
  insert into auth.users (id, email) values
    ('00000000-0000-0000-0000-0000000000a1', 'dono.a@teste.com'),
    ('00000000-0000-0000-0000-0000000000a2', 'atendimento.a@teste.com'),
    ('00000000-0000-0000-0000-0000000000a3', 'financeiro.a@teste.com'),
    ('00000000-0000-0000-0000-0000000000a4', 'criacao.a@teste.com'),
    ('00000000-0000-0000-0000-0000000000a5', 'freela.a@teste.com'),
    ('00000000-0000-0000-0000-0000000000a6', 'criacao2.a@teste.com'),
    ('00000000-0000-0000-0000-0000000000a7', 'freela.vencido.a@teste.com'),
    ('00000000-0000-0000-0000-0000000000a8', 'novo@teste.com'),
    ('00000000-0000-0000-0000-0000000000b1', 'dono.b@teste.com');

  insert into agencias (id, nome, cor_primaria) values
    ('10000000-0000-0000-0000-00000000000a', 'Agência A', '#112233'),
    ('10000000-0000-0000-0000-00000000000b', 'Agência B', '#445566');

  insert into membros (agencia_id, user_id, perfil, nome, acesso_ate) values
    ('10000000-0000-0000-0000-00000000000a', '00000000-0000-0000-0000-0000000000a1', 'dono', 'Dono A', null),
    ('10000000-0000-0000-0000-00000000000a', '00000000-0000-0000-0000-0000000000a2', 'atendimento', 'Atendimento A', null),
    ('10000000-0000-0000-0000-00000000000a', '00000000-0000-0000-0000-0000000000a3', 'financeiro', 'Financeiro A', null),
    ('10000000-0000-0000-0000-00000000000a', '00000000-0000-0000-0000-0000000000a4', 'criacao', 'Criação A', null),
    ('10000000-0000-0000-0000-00000000000a', '00000000-0000-0000-0000-0000000000a5', 'freelancer', 'Freela A', now() + interval '10 days'),
    ('10000000-0000-0000-0000-00000000000a', '00000000-0000-0000-0000-0000000000a6', 'criacao', 'Criação 2 A', null),
    ('10000000-0000-0000-0000-00000000000a', '00000000-0000-0000-0000-0000000000a7', 'freelancer', 'Freela vencido', now() - interval '1 day'),
    ('10000000-0000-0000-0000-00000000000b', '00000000-0000-0000-0000-0000000000b1', 'dono', 'Dono B', null);

  insert into clientes (id, agencia_id, nome) values
    ('20000000-0000-0000-0000-00000000000a', '10000000-0000-0000-0000-00000000000a', 'Cliente A'),
    ('20000000-0000-0000-0000-00000000000b', '10000000-0000-0000-0000-00000000000b', 'Cliente B');

  insert into jobs (id, cliente_id, campanha, entrega_prevista) values
    ('30000000-0000-0000-0000-0000000000a1', '20000000-0000-0000-0000-00000000000a', 'Campanha A1', '2026-11-10'),
    ('30000000-0000-0000-0000-0000000000a2', '20000000-0000-0000-0000-00000000000a', 'Campanha A2', null),
    ('30000000-0000-0000-0000-0000000000b1', '20000000-0000-0000-0000-00000000000b', 'Campanha B1', null);

  insert into job_equipe (job_id, user_id) values
    ('30000000-0000-0000-0000-0000000000a1', '00000000-0000-0000-0000-0000000000a4'),
    ('30000000-0000-0000-0000-0000000000a1', '00000000-0000-0000-0000-0000000000a5'),
    ('30000000-0000-0000-0000-0000000000a1', '00000000-0000-0000-0000-0000000000a7');

  insert into orcamentos (id, job_id) values
    ('40000000-0000-0000-0000-0000000000a1', '30000000-0000-0000-0000-0000000000a1');
  insert into orcamento_itens (id, orcamento_id, descricao, quantidade, valor_unitario) values
    ('50000000-0000-0000-0000-0000000000a1', '40000000-0000-0000-0000-0000000000a1', 'Key visual', 2, 1000);
  insert into orcamento_itens_custo (item_id, custo_unitario) values
    ('50000000-0000-0000-0000-0000000000a1', 600);

  insert into cobrancas (agencia_id, job_id, descricao, valor, vencimento) values
    ('10000000-0000-0000-0000-00000000000a', '30000000-0000-0000-0000-0000000000a1', 'Sinal', 1000, '2026-11-01');
end $$;
