# BUG-0001 — Importar planilha trava no PostgreSQL de produção

- **Status:** corrigido
- **Aberto em:** 2026-10-23 · por: IA (teste contra PostgreSQL de verdade)
- **Corrigido em:** 2026-10-23
- **Módulo:** importação
- **Gravidade:** perde trabalho (a importação nunca termina; dados podiam ficar pela metade)

## Sintoma
No banco de desenvolvimento (PGlite) tudo funcionava. No PostgreSQL de verdade (o mesmo tipo
usado na hospedagem), importar uma planilha ficava parado para sempre.

## Como reproduzir
1. Subir um PostgreSQL e rodar os testes do site contra ele:
   `OZ_TESTE_URL=postgres://… npm test` (em `analytics/app/web`).
2. Resultado esperado: todos passam.
3. Resultado obtido: os testes que importam (3 a 6 de `test/banco.test.ts`) falham ou travam.

Dados de teste: gerados pelo `gerarExemplo` do núcleo (inventados).

## Teste que reproduz
`analytics/app/web/test/banco.test.ts`, com `OZ_TESTE_URL` definido:
"importar grava as linhas…", "reimportar período que se sobrepõe…", "planilha de exemplo do núcleo…"
e "BUG-0001: importação que falha no meio não deixa nada pela metade".

## Causa
A importação abria uma transação ("begin … commit") com comandos soltos. O driver de produção
guarda várias conexões com o banco e manda cada comando pela que estiver livre: o "begin" ia por
uma, o resto por outras, e um comando ficava esperando o outro. O PGlite tem uma conexão só, por
isso escondia o problema.

## Tentativas que não funcionaram
- Nenhuma; a primeira correção resolveu. O teste de "falha no meio" usava uma data impossível
  (31/02) para forçar o erro e revelou um segundo problema (abaixo).

## Correção
- O banco ganhou `transacao(fn)`: no PostgreSQL usa `sql.begin`, que prende uma conexão só para a
  transação inteira; no PGlite usa a transação dele. A importação grava tudo dentro dela: ou entra
  tudo, ou nada.
- Achado junto: o driver de produção transformava a data impossível "31/02/2026" em "03/03/2026" sem
  avisar. Agora o importador recusa datas impossíveis (a linha é ignorada e contada como "sem dia").
  Teste: `core/test/core.test.ts`, "data impossível é recusada (não vira outro dia)".

- **Commit:** ver o commit "OZ Analytics: banco de dados, cadastro de cliente e importar planilha pela tela"
- **Teste que impede voltar:** os testes de `web/test/banco.test.ts` rodados com `OZ_TESTE_URL`.
