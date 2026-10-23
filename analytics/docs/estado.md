# Estado do projeto — OZ Analytics

> Atualizado em: 2026-10-23 · por: Claude Code

## Onde estamos

Fase 1 (painel + relatórios) começada. O projeto mora na pasta `analytics/` do repositório
`ovaltz/oz`, com regras e documentos próprios. Escopo em `escopo.md`.

## Pronto

- Escopo e decisões registrados (`escopo.md`, `decisoes.md`).
- Protótipo visual das 5 telas, aprovado pelo dono: https://claude.ai/artifact/PizhV5YjvENszqgF5NytEU (privado).
- **Núcleo sem tela** (`analytics/app/core`, Node 22 + TypeScript, sem dependências):
  - importa CSV dos gerenciadores (português ou inglês, `;` ou `,`, números no formato brasileiro, ignora a linha de totais);
  - calcula ROAS, custo por resultado, CPM, CTR, CPC, frequência, lucro pela margem, meta;
  - ranking com mínimo de dados; alertas (criativo cansou, poucos cliques, ficando caro, oportunidade);
  - frase de resumo por regras; visão geral do cliente (para ordenar por atenção);
  - gerador de dados inventados para o cliente de exemplo e os testes.
  - Teste pela linha de comando: `npm run analisar -w core -- exemplos/meta-exemplo.csv --margem 0.4 --meta 3` (dentro de `analytics/app`).
- **Site** (`analytics/app/web`, Next.js 16.4.2), **instalável** (ícone, tela cheia):
  - visão geral dos clientes (ordenada por quem precisa de atenção; cliente sem dados pede a primeira planilha);
  - cadastro e edição de cliente (nome, objetivo, meta, margem; apagar) com mensagens em português;
  - importar planilha CSV pela tela (Meta, TikTok, Google Ads, YouTube, GA4), com histórico;
    reimportar o mesmo período atualiza em vez de somar;
  - painel do cliente (resumo, número principal contra meta e lucro, apoio, gráfico de 14 dias,
    alertas, ranking), no período que termina no último dia com dados;
  - 4 clientes de exemplo (inventados), criados na primeira abertura e atualizados para "hoje".
- **Banco de dados** PostgreSQL: PGlite no PC (pasta `web/.dados/`), driver `postgres` na hospedagem.
- Testes: 19 no núcleo + 11 no site, os do banco também contra PostgreSQL de verdade
  (`OZ_TESTE_URL=… npm test`). Fluxo completo testado no navegador (criar, importar, reimportar, painel).
  Roteiro manual: `docs/testes/roteiro-fase1-painel.md`.
- Bugs: BUG-0001 (importação travava no PostgreSQL de produção) corrigido.

## Pela metade

- Nada no código. Do protótipo, ainda não viraram tela: ranking de criativos, relatório PDF,
  calendário de campanhas, funil, público, anotações. Importar XLSX.
- Ainda não está no ar (hospedagem aprovada, contas ainda não criadas).

## Limites conhecidos

- Frequência calculada somando o alcance de cada dia fica menor que a real (a mesma pessoa
  conta em dias diferentes). Corrigir quando as APIs entrarem (elas dão o alcance do período).

## Próximo passo

1. **Login da agência e da equipe** (o cliente não tem login) — necessário antes de pôr no ar.
2. **Relatório** (PDF com os dois logos), tela **Enviar relatório** e **página do cliente**
   (link com criativos no ar e relatórios recebidos).
3. **Pôr no ar** na Vercel + Supabase/Neon (o dono cria as contas; a IA passa o passo a passo).
4. Ranking de criativos, calendário de campanhas.

## Dúvidas para o dono

- Contas de desenvolvedor (Meta, TikTok, Google Ads, Google Cloud): **ainda não**. As
  plataformas só aprovam com o site no ar, endereço próprio, login e página de privacidade.
  A IA avisa o dono quando chegar a hora, com o passo a passo. Opcional agora: criar a conta
  de desenvolvedor da Meta (grátis, sem compromisso).
- Para alguém da equipe abrir o protótipo, ele precisa ser compartilhado pelo menu Share.
