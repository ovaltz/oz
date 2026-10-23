-- Datas: mudar exige motivo e culpa; tudo vai para o histórico, que nunca muda.
begin;
select teste.semear();

select teste.como('atendimento_a');
select teste.erro($$update jobs set entrega_prevista = '2026-12-01' where id = teste.job('a1')$$,
  'permission denied', 'data não muda direto na tabela (sem motivo)');
select teste.erro($$select alterar_data_job(teste.job('a1'), 'entrega_prevista', '2026-12-01')$$,
  'exige motivo', 'mudar data já definida sem motivo é bloqueado');
select teste.erro($$select alterar_data_job(teste.job('a1'), 'entrega_prevista', '2026-12-01', 'Cliente atrasou o material')$$,
  'de quem foi', 'mudar data sem dizer de quem foi é bloqueado');
select teste.erro($$select alterar_data_job(teste.job('a1'), 'entrega_prevista', '2026-12-01', 'Cliente atrasou o material', 'cliente')$$,
  'etiqueta', 'mudar data sem etiqueta para o cliente é bloqueado');
select alterar_data_job(teste.job('a1'), 'entrega_prevista', '2026-12-01', 'Cliente atrasou o material', 'cliente', 'material');
select teste.ok((select entrega_prevista from jobs where id = teste.job('a1')) = '2026-12-01', 'data mudou com motivo e culpa');
select teste.ok(exists (select 1 from job_historico where job_id = teste.job('a1') and tipo = 'data'
    and campo = 'entrega_prevista' and antes = '2026-11-10' and depois = '2026-12-01'
    and motivo = 'Cliente atrasou o material' and culpa = 'cliente' and etiqueta = 'material'
    and autor = teste.u('atendimento_a')),
  'histórico guarda antes, depois, motivo, culpa, etiqueta e autor');

select alterar_data_job(teste.job('a2'), 'inicio_real', '2026-10-23');
select teste.ok((select inicio_real from jobs where id = teste.job('a2')) = '2026-10-23',
  'preencher uma data vazia não exige motivo');
select teste.erro($$select alterar_data_job(teste.job('a1'), 'criado_em', '2026-01-01', 'x', 'agencia')$$,
  'inválido', 'só os campos de data do job podem ser mudados');

select teste.erro($$update job_historico set motivo = 'outro' where job_id = teste.job('a1')$$,
  'permission denied', 'ninguém edita o histórico');
select teste.erro($$delete from job_historico$$, 'permission denied', 'ninguém apaga o histórico');
select teste.erro($$insert into job_historico (agencia_id, job_id, tipo) values (teste.ag('a'), teste.job('a1'), 'data')$$,
  'permission denied', 'ninguém escreve histórico falso');

select teste.como('criacao_a');
select teste.erro($$select alterar_data_job(teste.job('a1'), 'entrega_prevista', '2027-01-01', 'quero mais prazo', 'agencia')$$,
  'Sem permissão', 'Criação não muda datas');
select mudar_status_job(teste.job('a1'), 'producao');
select teste.ok((select status from jobs where id = teste.job('a1')) = 'producao', 'Criação muda o status do próprio job');
select teste.erro($$select mudar_status_job(teste.job('a2'), 'producao')$$, 'Sem permissão', 'Criação não mexe em job em que não está');

select teste.como('dono_b');
select teste.erro($$select alterar_data_job(teste.job('a1'), 'entrega_prevista', '2027-01-01', 'sabotagem', 'agencia')$$,
  'Sem permissão', 'outra agência não muda datas');
reset role;

select teste.erro($$update job_historico set motivo = 'outro'$$, 'não pode ser alterado', 'histórico não muda nem pelo administrador');
select teste.erro($$delete from job_historico$$, 'não pode ser alterado', 'histórico não é apagado nem pelo administrador');
select teste.erro($$truncate job_historico$$, 'não pode ser alterado', 'histórico não é esvaziado nem pelo administrador');
rollback;
