# BUG-0002 — Banco do PC não abre no primeiro uso

- **Status:** corrigido
- **Aberto em:** 2026-10-23 · por: IA (ao montar o app do zero)
- **Corrigido em:** 2026-10-23
- **Módulo:** outro (banco de dados local)
- **Gravidade:** perde trabalho (o app não abre na primeira vez no PC do dono)

## Sintoma
`Error: ENOENT: no such file or directory, mkdir '.../web/.dados/banco'` ao abrir o app pela
primeira vez num computador (sem a pasta `.dados/`).

## Como reproduzir
1. Apagar a pasta `analytics/app/web/.dados/` (ou usar um clone novo).
2. Rodar `npm run dev` e abrir o app (ou `npx next build`, que tentava montar uma tela).
3. Resultado esperado: o app cria o banco e abre.
4. Resultado obtido: o erro acima.

## Teste que reproduz
`analytics/app/web/test/banco.test.ts`: "banco no PC abre numa pasta que ainda não existe (primeiro uso)".

## Causa
O PGlite (banco do PC) não cria as pastas intermediárias. Os testes anteriores usavam o banco na
memória ou um PostgreSQL de verdade, por isso o caminho do primeiro uso nunca tinha rodado.

## Tentativas que não funcionaram
- Nenhuma.

## Correção
Criar a pasta (com as intermediárias) antes de abrir o PGlite. Junto: a tela "Novo cliente"
passou a ser montada a cada visita (precisa saber quem está logado), e o build não toca mais no banco.

- **Commit:** ver o commit "OZ Analytics: login da agência e da equipe"
- **Teste que impede voltar:** o teste acima.
