-- OZ Analytics · conferência: ninguém além do app lê o banco (visitante sem conta não lê nada)
-- Gerado por `npm run migracao`. Cole no SQL Editor e clique em Run, depois da migração 0001.
-- Funciona no Neon e no Supabase. Não altera nada no banco.
-- Resultado esperado: "OK: só o dono das tabelas tem acesso (9 tabelas conferidas)".
-- Se aparecer FALHOU, pare e mande a mensagem para a IA.

do $$
declare
  t text;
  n int;
  quem text;
  conferidas int := 0;
begin
  foreach t in array array['agencias', 'clientes', 'importacoes', 'linhas', 'relatorios', 'usuarios', 'sessoes', 'convites', 'tentativas'] loop
    if not (select relrowsecurity from pg_class where oid = ('public.' || t)::regclass) then
      raise exception 'FALHOU: a tabela % está sem RLS', t;
    end if;
    select count(*) into n from pg_policies where schemaname = 'public' and tablename = t;
    if n > 0 then
      raise exception 'FALHOU: a tabela % tem % regra(s) de acesso (policy); não deveria ter nenhuma', t, n;
    end if;
    -- Ninguém além do dono da tabela (o app) pode ter permissão; "public" é qualquer um.
    select coalesce(nullif(a.grantee, 0)::regrole::text, 'public') into quem
    from pg_class c, aclexplode(c.relacl) a
    where c.oid = ('public.' || t)::regclass and a.grantee <> c.relowner
    limit 1;
    if quem is not null then
      raise exception 'FALHOU: % tem permissão na tabela %', quem, t;
    end if;
    conferidas := conferidas + 1;
  end loop;
  raise notice 'OK: só o dono das tabelas tem acesso (% tabelas conferidas)', conferidas;

  -- No Supabase existe o papel do visitante (anon): tenta ler como ele e precisa ser barrado.
  if exists (select 1 from pg_roles where rolname = 'anon') then
    begin
      execute 'set local role anon';
      perform 1 from public.clientes limit 1;
      raise exception 'FALHOU: o visitante (anon) conseguiu ler a tabela clientes';
    exception when insufficient_privilege then
      raise notice 'OK: o visitante (anon) foi barrado ao tentar ler clientes';
    end;
  end if;
end
$$;
