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
- **Site** (`analytics/app/web`, Next.js 16.4.2): visão geral dos clientes (ordenada por quem
  precisa de atenção) e painel do cliente (resumo, número principal contra meta e lucro,
  números de apoio, gráfico de 14 dias com a meta, alertas, ranking), com 4 clientes de
  exemplo inventados. Funciona no celular.
- Testes: 17 no núcleo + 3 no site (`npm test` em `analytics/app`). Roteiro manual:
  `docs/testes/roteiro-fase1-painel.md`.

## Pela metade

- Nada no código. Do protótipo, ainda não viraram tela: ranking de criativos, relatório PDF,
  calendário de campanhas, funil, público, anotações.

## Limites conhecidos

- Frequência calculada somando o alcance de cada dia fica menor que a real (a mesma pessoa
  conta em dias diferentes). Corrigir quando as APIs entrarem (elas dão o alcance do período).

## Próximo passo

Banco de dados (PostgreSQL) + cadastro de cliente (objetivo, meta, margem) + importar a
planilha pela tela. Depois: ranking de criativos, relatório PDF, calendário, login.

## Dúvidas para o dono

- Contas de desenvolvedor (Meta, TikTok, Google Ads, Google Cloud): **ainda não**. As
  plataformas só aprovam com o site no ar, endereço próprio, login e página de privacidade.
  A IA avisa o dono quando chegar a hora, com o passo a passo. Opcional agora: criar a conta
  de desenvolvedor da Meta (grátis, sem compromisso).
- Hospedagem: a proposta é Vercel (site) + Supabase ou Neon (banco), começando no plano grátis. Aprova?
- Para alguém da equipe abrir o protótipo, ele precisa ser compartilhado pelo menu Share.
