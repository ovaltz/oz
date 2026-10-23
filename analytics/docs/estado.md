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
- **Relatório mensal OnePage** (o que o cliente recebe): intro com os dois logos, mês, resumo
  em linguagem de cliente e comentário da agência; criativos em destaque (campeão + 2); resultados
  do mês contra meta e mês anterior, lucro; galeria dos criativos do mês; "Baixar PDF".
- **Tela "Relatório do mês"** (agência): escolher o mês, comentário com prévia ao vivo, enviar;
  link fixo do cliente com copiar / WhatsApp / e-mail / trocar link; histórico com "Abrir / Baixar PDF".
- **Página do cliente** `/r/<link>`: só o último relatório enviado, sem menu da agência, fora dos buscadores.
- Menu **Agência** (nome e logo) e logo do cliente em "Editar".
- **Login da agência e da equipe:** criar conta (vira Dono), entrar, sair; **Equipe** (convite por
  link com papel Dono / Pode editar / Só vê, mudar papel, link de nova senha, tirar da equipe);
  bloqueio após 5 senhas erradas; quem "só vê" não vê botões de editar e é barrado no servidor.
- **Banco de dados** PostgreSQL: PGlite no PC (pasta `web/.dados/`), driver `postgres` na hospedagem.
- **Migração do banco** (`web/banco/migracoes/`): estrutura + RLS trancado + conferência de visitante.
- Testes: 27 no núcleo + 32 no site, os do banco também contra PostgreSQL de verdade
  (`OZ_TESTE_URL=… npm test`). Fluxo completo testado no navegador (criar, importar, reimportar, painel).
  Roteiro manual: `docs/testes/roteiro-fase1-painel.md`.
- Bugs: BUG-0001 (importação travava no PostgreSQL de produção) e BUG-0002 (banco do PC não
  abria no primeiro uso) corrigidos.

## Pela metade

- Nada no código. Do protótipo, ainda não viraram tela: ranking de criativos, relatório PDF,
  calendário de campanhas, funil, público, anotações. Importar XLSX.
- Ainda não está no ar: banco no Neon a configurar (ver Próximo passo), Vercel depois.

## Limites conhecidos

- Frequência calculada somando o alcance de cada dia fica menor que a real (a mesma pessoa
  conta em dias diferentes). Corrigir quando as APIs entrarem (elas dão o alcance do período).

## Próximo passo

1. **Pôr no ar — banco no Neon** (decisão em `decisoes.md`). Feito: `neon init` (arquivo
   `web/neon.ts`; projeto `bold-tooth-95135412`, ramo `production`). `neon login` pelo navegador
   não funciona na máquina da nuvem (volta para 127.0.0.1 e expira em 60 s). **Retomar assim:**
   com `NEON_API_KEY` nos segredos do ambiente (o dono criou uma chave Project-scoped), na pasta
   `analytics/app/web`: `neon deploy` (puxa as variáveis para `.env.local`, fora do repositório),
   ligar o banco pelo `DATABASE_URL` (driver `postgres` já usado; conferir na skill neon-postgres
   se o endereço com pooler é o indicado para a Vercel), aplicar a migração
   `banco/migracoes/0001_oz_analytics.sql`, rodar a conferência `0001_teste_visitante.sql`,
   `npm run build`, subir o app e testar de ponta a ponta (criar conta, cliente, importar,
   relatório, link do cliente). Depois: Vercel com `DATABASE_URL` (`no-ar.md`, atualizar para Neon).
2. Ranking de criativos, calendário de campanhas.
3. Fase 2: envio automático por e-mail/WhatsApp (e recuperação de senha por e-mail).

## Dúvidas para o dono

- Lembrete ao pôr no ar: criar um **segundo acesso de Dono** com outro e-mail (convite pela
  Equipe, nome "… (reserva)", senha guardada em outro lugar). É a forma de recuperar a senha
  enquanto não há recuperação por e-mail.

- No relatório do cliente, os números de apoio mostram a comparação com o mês anterior
  (ex.: "▼ 6% vendas" num mês com investimento menor). Mostrar sempre, ou esconder as setas
  dos números de apoio e deixar só a do número principal, para não preocupar o cliente?

- Contas de desenvolvedor (Meta, TikTok, Google Ads, Google Cloud): **ainda não**. As
  plataformas só aprovam com o site no ar, endereço próprio, login e página de privacidade.
  A IA avisa o dono quando chegar a hora, com o passo a passo. Opcional agora: criar a conta
  de desenvolvedor da Meta (grátis, sem compromisso).
- Para alguém da equipe abrir o protótipo, ele precisa ser compartilhado pelo menu Share.
