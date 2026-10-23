-- O cenário de teste monta sem erro.
begin;
select teste.semear();
select teste.ok((select codigo from jobs where id = teste.job('a2')) = '0001-0002', 'cenário montado');
rollback;
