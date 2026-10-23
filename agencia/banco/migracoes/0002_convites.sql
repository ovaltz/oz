-- =============================================================================
-- 0002_convites.sql — convidar pessoas para a agência
--
-- O Dono convida pelo e-mail, já com o perfil. Quando a pessoa entra no site com
-- esse e-mail (o link do e-mail prova que ela é dona dele), aceitar_convites()
-- coloca a pessoa na agência. Ninguém escolhe o próprio perfil.
-- =============================================================================

create table convites (
  id          uuid primary key default gen_random_uuid(),
  agencia_id  uuid not null references agencias (id),
  email       text not null check (email = lower(trim(email)) and email ~ '^[^@\s]+@[^@\s]+\.[^@\s]+$' and length(email) <= 200),
  nome        text not null check (length(trim(nome)) between 1 and 120),
  perfil      perfil_membro not null,
  acesso_ate  timestamptz,
  criado_por  uuid default auth.uid(),
  criado_em   timestamptz not null default now(),
  aceito_em   timestamptz,
  check (perfil <> 'freelancer' or acesso_ate is not null)
);

-- Um convite em aberto por e-mail em cada agência.
create unique index convites_um_aberto on convites (agencia_id, email) where aceito_em is null;

alter table convites enable row level security;

create policy ver on convites for select to authenticated using (tem_perfil(agencia_id, 'dono'));
create policy incluir on convites for insert to authenticated with check (tem_perfil(agencia_id, 'dono'));
create policy remover on convites for delete to authenticated using (tem_perfil(agencia_id, 'dono') and aceito_em is null);

-- Convite aceito não muda.
create function convite_guarda() returns trigger
language plpgsql as $$
begin
  if tg_op = 'INSERT' then
    new.aceito_em := null;
    new.criado_por := auth.uid();
    return new;
  end if;
  if old.aceito_em is not null and current_user in ('authenticated', 'anon') then
    raise exception 'Convite já aceito não pode ser apagado.' using errcode = 'P0001';
  end if;
  return old;
end $$;

create trigger convite_guarda before insert or delete on convites
  for each row execute function convite_guarda();

-- Chamada pelo site logo depois que a pessoa entra. Devolve quantos convites aceitou.
create function aceitar_convites() returns integer
language plpgsql security definer set search_path = public as $$
declare
  v_email text := lower(auth.jwt() ->> 'email');
  c convites;
  n integer := 0;
begin
  if auth.uid() is null or v_email is null or v_email = '' then
    return 0;
  end if;
  for c in select * from convites where email = v_email and aceito_em is null for update loop
    insert into membros (agencia_id, user_id, perfil, nome, acesso_ate)
    values (c.agencia_id, auth.uid(), c.perfil, c.nome, c.acesso_ate)
    on conflict (agencia_id, user_id) do update
      set perfil = excluded.perfil, nome = excluded.nome, acesso_ate = excluded.acesso_ate, ativo = true;
    update convites set aceito_em = now() where id = c.id;
    n := n + 1;
  end loop;
  return n;
end $$;

-- Permissões (o Supabase abre tudo por padrão; aqui só o necessário).
revoke all on convites from anon, authenticated;
revoke all on function convite_guarda(), aceitar_convites() from public, anon, authenticated;

grant select, delete on convites to authenticated;
grant insert (agencia_id, email, nome, perfil, acesso_ate) on convites to authenticated;
grant execute on function aceitar_convites() to authenticated;
