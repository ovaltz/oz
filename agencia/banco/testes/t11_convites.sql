-- Convites: só o Dono convida; a pessoa entra na agência ao entrar no site com o e-mail convidado.
begin;
select teste.semear();

select teste.como('dono_a');
insert into convites (agencia_id, email, nome, perfil) values (teste.ag('a'), 'novo@teste.com', 'Novo', 'atendimento');
select teste.erro($$insert into convites (agencia_id, email, nome, perfil) values (teste.ag('a'), 'novo@teste.com', 'De novo', 'criacao')$$,
  'convites_um_aberto', 'um convite em aberto por e-mail');
select teste.erro($$insert into convites (agencia_id, email, nome, perfil) values (teste.ag('a'), 'freela@x.com', 'Freela', 'freelancer')$$,
  'convites_check', 'convite de freelancer precisa de data de fim');
select teste.erro($$insert into convites (agencia_id, email, nome, perfil) values (teste.ag('a'), 'Maiusculo@X.com', 'X', 'criacao')$$,
  'convites_email_check', 'e-mail guardado sempre em minúsculas');

select teste.como('atendimento_a');
select teste.erro($$insert into convites (agencia_id, email, nome, perfil) values (teste.ag('a'), 'x@x.com', 'X', 'dono')$$,
  'row-level security', 'Atendimento não convida ninguém');
select teste.ok((select count(*) from convites) = 0, 'Atendimento não vê os convites');

select teste.como('dono_b');
select teste.erro($$insert into convites (agencia_id, email, nome, perfil) values (teste.ag('a'), 'dono.b@teste.com', 'Invasor', 'dono')$$,
  'row-level security', 'Dono de outra agência não convida na agência A');
select teste.ok(aceitar_convites() = 0, 'quem não foi convidado não entra em nada');

select teste.como('novo');
select teste.ok((select count(*) from jobs) = 0, 'antes de aceitar, o convidado não vê nada');
select teste.ok(aceitar_convites() = 1, 'ao entrar com o e-mail convidado, o convite é aceito');
select teste.ok((select perfil from membros where user_id = teste.u('novo')) = 'atendimento',
  'entra com o perfil escolhido pelo Dono');
select teste.ok((select count(*) from jobs) = 2, 'e passa a ver o que o perfil permite');
select teste.ok(aceitar_convites() = 0, 'aceitar de novo não faz nada');

select teste.como('dono_a');
select teste.ok(teste.linhas($$delete from convites$$) = 0, 'convite aceito não é apagado');
select teste.ok((select aceito_em from convites) is not null, 'fica registrado quando foi aceito');
rollback;

-- Convite apagado antes de aceitar não vale mais.
begin;
select teste.semear();
select teste.como('dono_a');
insert into convites (agencia_id, email, nome, perfil) values (teste.ag('a'), 'novo@teste.com', 'Novo', 'criacao');
select teste.ok(teste.linhas($$delete from convites$$) = 1, 'Dono apaga convite ainda não aceito');
select teste.como('novo');
select teste.ok(aceitar_convites() = 0, 'convite apagado não coloca ninguém na agência');
rollback;
