-- Cobranças: Financeiro cuida do dia a dia; ajustes sensíveis numa cobrança emitida só pelo Dono.
begin;
select teste.semear();

select teste.como('financeiro_a');
select teste.ok(teste.linhas($$update cobrancas set valor = 1200, vencimento = '2026-11-05'$$) = 1,
  'cobrança ainda prevista: Financeiro ajusta valor e vencimento');
select teste.ok(teste.linhas($$update cobrancas set status = 'emitida'$$) = 1, 'Financeiro emite a cobrança');
select teste.erro($$update cobrancas set valor = 900$$, 'conta mestre', 'valor de cobrança emitida só o Dono muda');
select teste.erro($$update cobrancas set vencimento = '2026-12-31'$$, 'conta mestre', 'vencimento de cobrança emitida só o Dono muda');
select teste.erro($$update cobrancas set status = 'cancelada'$$, 'conta mestre', 'cancelar cobrança só o Dono');
select teste.ok(teste.linhas($$update cobrancas set status = 'paga', pago_em = '2026-11-04'$$) = 1, 'Financeiro marca como paga');
select teste.erro($$update cobrancas set status = 'emitida', pago_em = null$$, 'conta mestre', 'desfazer pagamento só o Dono');

select teste.como('atendimento_a');
select teste.ok(teste.linhas($$update cobrancas set descricao = 'x'$$) = 0, 'Atendimento vê, mas não mexe nas cobranças');

select teste.como('dono_a');
select teste.ok(teste.linhas($$update cobrancas set status = 'emitida', pago_em = null$$) = 1, 'Dono desfaz um pagamento');
select teste.ok(teste.linhas($$update cobrancas set valor = 900$$) = 1, 'Dono muda valor de cobrança emitida');
select teste.ok(teste.linhas($$update cobrancas set status = 'cancelada'$$) = 1, 'Dono cancela a cobrança');

select teste.como('criacao_a');
select teste.ok((select count(*) from cobrancas) = 0, 'Criação não vê cobranças');
rollback;
