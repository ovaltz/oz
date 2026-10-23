-- Perfis: só o Dono gerencia a equipe; ninguém se coloca em outra agência.
begin;
select teste.semear();

select teste.como('dono_a');
select teste.ok(teste.linhas($$insert into membros (agencia_id, user_id, perfil, nome)
  values (teste.ag('a'), teste.u('novo'), 'criacao', 'Novo')$$) = 1, 'Dono adiciona membro');
select teste.erro($$insert into membros (agencia_id, user_id, perfil, nome)
  values (teste.ag('a'), teste.u('dono_b'), 'freelancer', 'Sem data')$$,
  'membros_check', 'freelancer precisa de data de fim do acesso');
select teste.erro($$delete from membros where user_id = teste.u('dono_a')$$,
  'pelo menos um Dono', 'agência não fica sem Dono (apagar)');
select teste.erro($$update membros set ativo = false where user_id = teste.u('dono_a')$$,
  'pelo menos um Dono', 'agência não fica sem Dono (desativar)');
select teste.erro($$update membros set perfil = 'criacao' where user_id = teste.u('dono_a')$$,
  'pelo menos um Dono', 'agência não fica sem Dono (rebaixar)');

select teste.como('atendimento_a');
select teste.erro($$insert into membros (agencia_id, user_id, perfil, nome)
  values (teste.ag('a'), teste.u('novo'), 'dono', 'Golpe')$$,
  'row-level security', 'Atendimento não adiciona membros');
select teste.ok(teste.linhas($$update membros set perfil = 'dono' where user_id = teste.u('atendimento_a')$$) = 0,
  'Atendimento não se promove a Dono');

select teste.como('dono_b');
select teste.erro($$insert into membros (agencia_id, user_id, perfil, nome)
  values (teste.ag('a'), teste.u('dono_b'), 'dono', 'Invasor')$$,
  'row-level security', 'Dono de B não se coloca na agência A');
select teste.ok((select count(*) from membros) = 1, 'Dono de B só vê a equipe de B');

select teste.como('freela_vencido_a');
select teste.ok((select count(*) from membros) = 0 and (select count(*) from jobs) = 0,
  'freelancer com acesso vencido não vê nada');
rollback;
