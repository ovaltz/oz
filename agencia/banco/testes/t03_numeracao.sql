-- Numeração: cliente 0001, job 0001-0001, ORC-0001-0001, CTR-0001. Número nunca muda.
begin;
select teste.semear();

select teste.como('atendimento_a');
insert into clientes (agencia_id, nome) values (teste.ag('a'), 'Cliente Dois');
select teste.ok((select codigo from clientes where nome = 'Cliente Dois') = '0002', 'segundo cliente da agência é 0002');
select teste.erro($$insert into clientes (agencia_id, nome, numero) values (teste.ag('a'), 'Furão', 1)$$,
  'permission denied', 'ninguém escolhe o número do cliente');

insert into jobs (cliente_id, campanha) values (teste.cli('a'), 'Natal');
select teste.ok((select codigo from jobs where campanha = 'Natal') = '0001-0003', 'terceiro job do cliente 0001 é 0001-0003');
insert into jobs (cliente_id, campanha) select id, 'Primeiro' from clientes where nome = 'Cliente Dois';
select teste.ok((select codigo from jobs where campanha = 'Primeiro') = '0002-0001', 'numeração de job recomeça em cada cliente');

select teste.erro($$update jobs set numero = 99 where id = teste.job('a1')$$, 'permission denied', 'número do job não muda');
select teste.erro($$update jobs set codigo = '9999-9999' where id = teste.job('a1')$$, 'permission denied', 'código do job não muda');
select teste.erro($$update clientes set numero = 99 where id = teste.cli('a')$$, 'permission denied', 'número do cliente não muda');

select teste.ok(teste.linhas($$update jobs set campanha = 'Campanha A1 nova' where id = teste.job('a1')$$) = 1,
  'nome da campanha pode mudar');
select teste.ok(exists (select 1 from job_historico where job_id = teste.job('a1') and tipo = 'campanha'
                        and antes = 'Campanha A1' and depois = 'Campanha A1 nova'),
  'mudança de nome da campanha vai para o histórico');

select teste.erro($$insert into jobs (cliente_id, campanha) values (teste.cli('b'), 'Intruso')$$,
  'row-level security', 'não cria job em cliente de outra agência');

insert into orcamentos (job_id) values (teste.job('a2'));
select teste.ok((select codigo || ' v' || versao from orcamentos where job_id = teste.job('a2')) = 'ORC-0001-0002 v1',
  'orçamento leva o número do job');

insert into contratos (cliente_id, titulo) values (teste.cli('a'), 'Fee mensal');
insert into contratos (cliente_id, titulo) values (teste.cli('a'), 'Aditivo');
select teste.ok((select string_agg(codigo, ',' order by numero) from contratos) = 'CTR-0001,CTR-0001-02',
  'contratos: CTR-0001, depois CTR-0001-02');
reset role;

-- Gatilho segura o número mesmo para quem tem acesso total ao banco.
select teste.erro($$update jobs set numero = 99 where id = teste.job('a1')$$, 'não muda', 'número do job não muda nem pelo administrador');
rollback;
