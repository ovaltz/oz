-- OZ Analytics · conferência: um visitante sem conta não lê nada
-- Gerado por `npm run migracao`. Cole no SQL Editor e clique em Run, depois da migração 0001.
-- Resultado esperado: "OK: visitante sem conta não lê nenhuma tabela (9 tabelas conferidas)".
-- Não altera nada no banco.

do $$
declare
  t text;
  n int;
  conferidas int := 0;
begin
  foreach t in array array['agencias', 'clientes', 'importacoes', 'linhas', 'relatorios', 'usuarios', 'sessoes', 'convites', 'tentativas'] loop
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
