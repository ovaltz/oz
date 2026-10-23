# 2026-10-23 — Planejamento, protótipo e primeiro site

## Feito
- O dono pediu um app novo de análise e tráfego. Planejamento por perguntas e respostas:
  web; Meta, TikTok, YouTube/Google Ads, GA4; uso próprio + agência; Fase 1 painel + relatórios.
- Nome definido: **OZ Analytics**, separado do app de gestão da agência.
- Números do painel por objetivo do cliente (o dono não é de tráfego), meta, lucro, frase de
  resumo, alertas, destaques, Claude por conector + botão, acompanhar e ajustar (não criar
  campanhas), visão geral dos clientes e calendário de campanhas.
- Núcleo sem tela (`analytics/app/core`) com testes.
- Protótipo visual com 5 telas, aprovado.
- Primeiro site (`analytics/app/web`): visão geral dos clientes e painel do cliente.
- Projeto movido para a pasta `analytics/`, com regras e documentos próprios; o `docs/` da
  raiz voltou a ser só do OZ Studio.
- Formato: app web instalável, distribuído por link/QR Code (sem lojas); hospedagem aprovada.
- Banco de dados, cadastro/edição de cliente, importar planilha pela tela, app instalável.
- Contas de desenvolvedor das plataformas: só quando o site estiver no ar.

- Cliente sem painel e sem login: recebe só o relatório mensal OnePage por um link fixo.
- Relatório OnePage, tela "Relatório do mês", página do cliente, logos da agência e do cliente.

- Login da agência e da equipe (papéis, convite por link, nova senha por link, bloqueio).

## Decisões
- Todas em `decisoes.md` (2026-10-23).

## Bugs
- BUG-0001 (importação travava no PostgreSQL de produção; data impossível virava outro dia): corrigido.
- BUG-0002 (banco do PC não abria no primeiro uso): corrigido.
- Encontrado e corrigido antes de existir a pasta de bugs: o resumo dizia "Período bom"
  para cliente fora da meta e com variação de 0%. Teste: `core/test/core.test.ts`,
  "resumo: fora da meta nunca abre com 'Período bom'…". Nenhum aberto.
- Next.js 16.4.0 tinha falha de segurança crítica; trocado pela 16.4.2.

## Próximo passo
- Pôr no ar (Vercel + Supabase/Neon).
