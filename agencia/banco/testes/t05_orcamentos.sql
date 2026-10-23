-- Problema 2: orçamento enviado ou aprovado não pode ser editado; muda só com nova versão.
-- Margem e custo interno só para Dono e Financeiro.
begin;
select teste.semear();

select teste.como('atendimento_a');
select teste.ok((select total from orcamentos where id = teste.orc('a1')) = 2000, 'total soma os itens (2 × 1000)');
select teste.ok((select count(*) from orcamento_itens_custo) = 0, 'Atendimento não vê custo interno (margem)');
select teste.erro($$insert into orcamento_itens_custo (item_id, custo_unitario) values (teste.item('a1'), 1)$$,
  'row-level security', 'Atendimento não grava custo interno');
insert into orcamento_itens (orcamento_id, descricao, quantidade, valor_unitario, origem)
  values (teste.orc('a1'), 'Direção de arte (h)', 10, 150, 'horas');
select teste.ok((select total from orcamentos where id = teste.orc('a1')) = 3500, 'total acompanha item novo no rascunho');
select teste.erro($$update orcamentos set status = 'aprovado' where id = teste.orc('a1')$$,
  'permission denied', 'ninguém aprova orçamento na mão');
select teste.erro($$update orcamentos set total = 1 where id = teste.orc('a1')$$,
  'permission denied', 'total não é digitado, é a soma dos itens');

select teste.como('financeiro_a');
select teste.ok((select custo_unitario from orcamento_itens_custo where item_id = teste.item('a1')) = 600,
  'Financeiro vê o custo interno');

select teste.como('criacao_a');
select teste.ok((select count(*) from orcamentos) = 0 and (select count(*) from orcamento_itens) = 0,
  'Criação não vê orçamentos nem valores');
select teste.ok((select count(*) from cobrancas) = 0, 'Criação não vê cobranças');
select teste.como('atendimento_a');
select teste.ok((select count(*) from cobrancas) = 1, 'Atendimento vê as cobranças');
select teste.erro($$insert into cobrancas (agencia_id, descricao, valor, vencimento) values (teste.ag('a'), 'x', 1, current_date)$$,
  'row-level security', 'Atendimento não cria cobrança');
select teste.como('financeiro_a');
select teste.ok((select count(*) from cobrancas) = 1, 'Financeiro vê cobranças');

-- Envia para aprovação: congela.
select teste.como('atendimento_a');
select count(*) from criar_rodada_aprovacao(teste.job('a1'), 'orcamento', 'v1',
  '[{"nome": "Cliente", "ordem": 1}]', teste.orc('a1'));
select teste.ok((select status from orcamentos where id = teste.orc('a1')) = 'enviado', 'orçamento enviado');
select teste.erro($$update orcamento_itens set valor_unitario = 1 where orcamento_id = teste.orc('a1')$$,
  'não pode ser editado', 'item de orçamento enviado não muda');
select teste.erro($$insert into orcamento_itens (orcamento_id, descricao, quantidade, valor_unitario)
  values (teste.orc('a1'), 'Extra escondido', 1, 999)$$, 'não pode ser editado', 'não entra item em orçamento enviado');
select teste.erro($$delete from orcamento_itens where orcamento_id = teste.orc('a1')$$,
  'não pode ser editado', 'não sai item de orçamento enviado');
select teste.erro($$update orcamentos set condicoes_pagamento = 'à vista' where id = teste.orc('a1')$$,
  'não pode ser editado', 'condições de orçamento enviado não mudam');
select teste.erro($$delete from orcamentos where id = teste.orc('a1')$$, 'rascunho', 'orçamento enviado não é apagado');
select teste.como('financeiro_a');
select teste.erro($$update orcamento_itens_custo set custo_unitario = 1 where item_id = teste.item('a1')$$,
  'não pode ser editado', 'custo de orçamento enviado não muda');
reset role;
select teste.erro($$update orcamento_itens set valor_unitario = 1 where orcamento_id = teste.orc('a1')$$,
  'não pode ser editado', 'nem o administrador edita orçamento enviado');

-- Nova versão: a anterior vira "substituído" e o link antigo deixa de valer.
select teste.como('atendimento_a');
insert into orcamentos (job_id) values (teste.job('a1'));
select teste.ok((select string_agg(versao || ':' || status, ',' order by versao) from orcamentos where job_id = teste.job('a1'))
  = '1:substituido,2:rascunho', 'versão 2 criada e versão 1 substituída');
select teste.ok((select status from aprovacao_rodadas where orcamento_id = teste.orc('a1')) = 'cancelada',
  'aprovação da versão antiga foi cancelada');
rollback;
