-- Problema 4: cada perfil enxerga só o que pode, e uma agência nunca vê outra.
begin;
select teste.semear();

select teste.como('criacao_a');
select teste.ok((select array_agg(codigo) from jobs) = '{0001-0001}', 'Criação vê só o job em que está');
select teste.ok((select count(*) from clientes) = 1, 'Criação vê o cliente do seu job');
select teste.ok((select count(*) from tabela_servicos) = 0 and (select count(*) from valores_hora) = 0,
  'Criação não vê tabela de preços');
select teste.ok(teste.linhas($$update jobs set campanha = 'x' where id = teste.job('a1')$$) = 0,
  'Criação não renomeia o job');

select teste.como('criacao2_a');
select teste.ok((select count(*) from jobs) = 0 and (select count(*) from clientes) = 0,
  'Criação sem job não vê jobs nem clientes');

select teste.como('freela_a');
select teste.ok((select count(*) from jobs) = 1 and (select count(*) from orcamentos) = 0,
  'Freelancer vê o seu job, sem valores');

select teste.como('financeiro_a');
select teste.ok((select count(*) from jobs) = 2, 'Financeiro vê todos os jobs da agência');

select teste.como('atendimento_a');
select teste.ok((select count(*) from jobs) = 2 and (select count(*) from orcamentos) = 1,
  'Atendimento vê todos os jobs e orçamentos');
select teste.erro($$insert into job_equipe (job_id, user_id) values (teste.job('a1'), teste.u('dono_b'))$$,
  'membros ativos', 'não escala na equipe alguém de outra agência');
select teste.ok(teste.linhas($$insert into job_equipe (job_id, user_id) values (teste.job('a2'), teste.u('criacao2_a'))$$) = 1,
  'Atendimento escala a Criação num job');

select teste.como('criacao2_a');
select teste.ok((select array_agg(codigo) from jobs) = '{0001-0002}', 'escalada, a Criação passa a ver o job');

select teste.como('dono_b');
select teste.ok((select count(*) from jobs) = 1 and (select count(*) from clientes) = 1
                and (select count(*) from orcamentos) = 0 and (select count(*) from arquivos) = 0,
  'Agência B não vê nada da agência A');
select teste.erro($$insert into cobrancas (agencia_id, job_id, descricao, valor, vencimento)
  values (teste.ag('b'), teste.job('a1'), 'x', 1, current_date)$$, 'outra agência', 'cobrança não aponta para job de outra agência');
rollback;
