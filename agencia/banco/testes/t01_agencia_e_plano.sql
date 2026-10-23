-- Problema 1: o plano da assinatura só muda pelo sistema de cobrança.
begin;
select teste.semear();

select teste.como('dono_a');
select teste.erro($$update agencias set plano = 'pro' where id = teste.ag('a')$$,
  'permission denied', 'Dono não muda o próprio plano');
select teste.erro($$update agencias set plano_valido_ate = now() + interval '10 years' where id = teste.ag('a')$$,
  'permission denied', 'Dono não estica a validade do plano');
select teste.erro($$update agencias set prox_numero_cliente = 1 where id = teste.ag('a')$$,
  'permission denied', 'Dono não mexe na numeração de clientes');
select teste.erro($$insert into agencias (nome, plano) values ('Nova', 'pro')$$,
  'permission denied', 'ninguém cria agência direto na tabela (com plano escolhido)');
select teste.ok(teste.linhas($$update agencias set nome = 'Agência A Ltda', cor_primaria = '#000000' where id = teste.ag('a')$$) = 1,
  'Dono muda nome e cor da agência');
select teste.ok(teste.linhas($$update agencias set nome = 'Invadida' where id = teste.ag('b')$$) = 0,
  'Dono de A não mexe na agência B');
select teste.ok((select count(*) from agencias) = 1, 'Dono de A só enxerga a própria agência');

select teste.como('atendimento_a');
select teste.ok(teste.linhas($$update agencias set nome = 'X' where id = teste.ag('a')$$) = 0,
  'Atendimento não muda dados da agência');

select teste.anonimo();
select teste.erro($$select * from agencias$$, 'permission denied', 'visitante sem conta não lê agências');
reset role;

-- Mesmo que alguém dê permissão de coluna por engano no futuro, o gatilho segura.
grant update (plano) on agencias to authenticated;
select teste.como('dono_a');
select teste.erro($$update agencias set plano = 'pro' where id = teste.ag('a')$$,
  'só mudam pelo sistema', 'gatilho segura o plano mesmo com permissão dada por engano');
reset role;

-- Criar agência pela função: quem cria vira Dono, plano começa em "teste".
select teste.como('novo');
select criar_agencia('Estúdio Novo', 'Fulano');
select teste.ok((select plano from agencias where nome = 'Estúdio Novo') = 'basico',
  'agência nova começa no plano básico');
select teste.ok((select perfil from membros where user_id = teste.u('novo')) = 'dono',
  'quem cria a agência vira Dono');
reset role;
select teste.erro($$update agencias set plano = 'profissional' where id = teste.ag('a')$$,
  'agencias_plano_check', 'planos válidos: basico, essencial, pro');
select teste.ok(teste.linhas($$update agencias set plano = 'pro' where id = teste.ag('a')$$) = 1,
  'sistema de cobrança muda o plano para PRO');
rollback;
