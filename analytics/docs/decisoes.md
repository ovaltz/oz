# Decisões — OZ Analytics

Formato: data · decisão · motivo. A mais nova no topo.
Decisão de produto é do dono; a IA registra.

## 2026-10-23 — Banco do OZ Analytics no Neon (não no Supabase)

- **Dono:** o plano grátis do Supabase só permite 2 projetos, já ocupados pelo OZ Suite e pelo
  App de Gestão (`oz-agencia`). O OZ Analytics vai para o **Neon** (projeto "oz analytic",
  ID `bold-tooth-95135412`, ramo `production`), continuando um banco por produto.
- O App de Gestão **fica no Supabase**: ele depende do login, das regras por usuário e do
  armazenamento de arquivos do Supabase. O OZ Analytics só precisa de PostgreSQL comum.
- Juntar o OZ Analytics no projeto do App de Gestão foi descartado: backup e espaço grátis seriam
  compartilhados (restaurar um app desfaria o outro).
- Acesso da IA ao Neon por chave de API **restrita ao projeto** (Project-scoped), guardada pelo
  dono nos segredos do ambiente como `NEON_API_KEY` (nunca no chat nem no repositório).
- Técnico (IA): mesma migração e mesma conferência de segurança (agora funcionam no Neon e no
  Supabase); o Neon não tem a Data API do Supabase, então não há porta de visitante.

## 2026-10-23 — Supabase: projeto separado, migração colada pelo dono, RLS trancado (substituído: ver Neon acima)

- **Dono:** mesma conta e organização "OZ" do app de agências, **projeto separado** `oz-analytics`
  (nunca o `oz-agencia`), região São Paulo, Data API ligada, "expor tabelas novas" desligado,
  RLS automático ligado, sem GitHub por enquanto. Senha do banco gerada e guardada pelo dono.
- **Dono (segurança):** só chave pública e endereço do projeto podem ir ao chat/código; chave
  secreta e senha do banco só nas configurações da Vercel, coladas pelo dono. O banco é entregue
  como migração para colar no SQL Editor, com RLS e um teste de que visitante sem conta não lê nada.
- **IA (técnico):** o app não usa nenhuma das chaves do Supabase; só `DATABASE_URL` (com a senha),
  na Vercel. Migração em `analytics/app/web/banco/migracoes/0001_oz_analytics.sql`, gerada de
  `lib/esquema.ts` (fonte única, a mesma que o app usa). RLS em todas as tabelas sem nenhuma policy,
  e `revoke` de tudo para `anon` e `authenticated`. O app conecta como dono das tabelas (não
  afetado pelo RLS). Conferência para colar: `0001_teste_visitante.sql`. Testes automáticos imitam
  o pior caso do Supabase (permissão automática para o visitante) e provam que fica trancado.

## 2026-10-23 — Hospedagem: como o app conversa com o Supabase e a Vercel

- O dono criou um projeto novo no Supabase (só do OZ Analytics) e a conta na Vercel.
- Técnico (IA): conexão pelo **Transaction pooler** do Supabase (porta 6543), que aguenta muitas
  conexões curtas da Vercel; para isso, comandos preparados desligados (`prepare: false`) e conexão
  sempre criptografada (SSL). Na Vercel, sem `DATABASE_URL` o app mostra um erro claro em vez de
  tentar usar o banco do PC.
- Vercel com pasta raiz `analytics/app/web`; a instalação roda na pasta `analytics/app` (núcleo + site juntos).
- Passo a passo para o dono em `no-ar.md`.

## 2026-10-23 — Login da agência e da equipe (como foi feito)

- **Quem tem login:** só agência e equipe (decisão do dono). Cliente continua só com o link do relatório.
- **Criar conta:** qualquer agência cria a sua; quem cria vira **Dono**.
- **Papéis:** Dono (tudo, inclusive Equipe e Agência), Pode editar (clientes, planilhas, envio de
  relatório), Só vê (painéis e relatórios). Conferido no servidor em toda tela e ação; a agência
  nunca fica sem dono.
- **Convite e "esqueci a senha":** o dono gera um link (7 dias, uso único) e manda pelo WhatsApp
  ou e-mail. Recuperação de senha por e-mail automático entra junto com o envio automático (Fase 2).
  Limite: se o único dono esquecer a senha, hoje precisa de ajuda técnica.
- Técnico (IA): e-mail + senha (mínimo 10 caracteres), senha guardada só como impressão (scrypt);
  sessão por cookie protegido de 30 dias, no banco só a impressão do código; 5 senhas erradas
  bloqueiam o e-mail por 15 minutos; nova senha derruba as sessões abertas; tirar alguém da equipe
  derruba o acesso na hora. Sem biblioteca de login de terceiros (menos peças, tudo testado aqui).
- Clientes de exemplo: criados uma vez por agência nova; se a agência apagar, não voltam.

## 2026-10-23 — Relatório OnePage: como foi feito

- Técnico (IA): ao enviar, o relatório é guardado como uma "fotografia" (JSON) e não muda mais,
  mesmo que a agência reimporte planilhas.
- O mês sugerido é o último mês fechado (o mês corrente aparece como "em andamento").
- **PDF pela impressão do navegador** ("Baixar PDF" → "Salvar como PDF"), com folha de estilo de
  impressão. Gerar PDF no servidor exigiria um navegador inteiro na hospedagem (pesado e caro);
  fica para depois se fizer falta.
- Logos (PNG/JPG/WEBP até 500 KB) guardados no próprio banco. SVG recusado (pode carregar código).
- Link do cliente: 24 caracteres aleatórios; página não aparece em buscadores; trocar o link
  invalida o antigo na hora.
- Envio ao cliente: botões de copiar, WhatsApp e e-mail (abrem o app da pessoa com a mensagem
  pronta). Envio automático por e-mail/WhatsApp fica para a Fase 2.
- Miniaturas dos criativos: por enquanto um quadro com as iniciais (a planilha não traz imagem);
  com as APIs entram as miniaturas reais.

## 2026-10-23 — Relatório mensal em formato OnePage (o que o cliente recebe)

- O cliente só acessa o **relatório**, em formato de **apresentação OnePage** (rola de cima para baixo):
  1. **Intro:** os dois logos, o período ("Relatório de outubro") e o comentário da agência.
  2. **Criativos em destaque:** os campeões do mês, grandes, com o motivo do destaque.
  3. **Relatório:** números do mês já interpretados (meta, mês anterior, lucro) e a frase de resumo.
  4. **Criativos rodados no mês:** galeria de todos os anúncios do período.
- **Uma vez por mês**, a agência envia (manualmente, pela tela "Enviar relatório").
- **Um link fixo por cliente**, que mostra sempre o último relatório enviado. Sem seletor de
  meses: se o cliente quiser um mês anterior, a agência manda o PDF (o histórico e o "Baixar PDF"
  de cada mês ficam do lado da agência).
- Botão "Baixar PDF" na OnePage do mês atual.
- Substitui a ideia anterior de uma página com "criativos no ar" separada.

## 2026-10-23 — Cliente não tem painel: página do cliente por link + envio de relatório

- **O cliente não vê números nem tem login.** Recebe um link fixo e secreto, com a marca da
  agência (senha opcional; a agência pode trocar o link), com duas partes:
  1. **Criativos no ar:** miniaturas, nome e desde quando rodam. Sem resultados. Só para ver
     (aprovação de criativo é do app de gestão).
  2. **Relatórios:** os relatórios que a agência enviou, do mais novo ao mais antigo, para abrir ou baixar em PDF.
- **Agência: tela "Enviar relatório"** (cliente e período → prévia com os dois logos, resumo e
  destaques → comentário da agência → Enviar). O cliente recebe aviso por e-mail ou WhatsApp com o link.
- **Login só para a agência e a equipe.**
- Mesmo modelo do app de gestão ("cliente sem conta, link com a marca da agência").

**Por quê (dono):** o cliente não entende os números, pode se confundir ou ficar angustiado e
pedir ajustes achando que está mal, quando muitas vezes está dentro da meta. Quem interpreta e
entrega o resultado é a agência, pelo relatório.

## 2026-10-23 — Banco de dados: SQL direto, PGlite no desenvolvimento

- Técnico (IA): PostgreSQL acessado com SQL direto (sem ORM), com dois "motores":
  PGlite (um PostgreSQL que roda dentro do Node, sem instalar nada) no desenvolvimento e nos
  testes, e o driver `postgres` no banco hospedado (`DATABASE_URL`).
- Os testes do banco rodam nos dois (`OZ_TESTE_URL` aponta para um PostgreSQL de verdade);
  foi assim que o BUG-0001 apareceu.
- Toda consulta passa pela agência (uma agência nunca vê dados de outra), com teste.
- Reimportar um período substitui os dias repetidos daquela plataforma (não soma em dobro).
- O período do painel termina no **último dia com dados**, não em "hoje" (a planilha pode ser do mês passado).
- Só CSV por enquanto (XLSX depois).

**Por quê:** menos peças para manter, testes rápidos sem servidor, e o mesmo SQL em todo lugar.

## 2026-10-23 — App web instalável, com QR Code; hospedagem aprovada

- **Formato:** app web instalável (ícone na tela inicial, tela cheia, notificações), no PC e
  no celular. Distribuição por link/QR Code, sem lojas e sem conta de desenvolvedor da Apple
  ou do Google. Lojas só se um dia fizer falta (o mesmo código é empacotado).
- **Hospedagem:** Vercel (site) + Supabase ou Neon (banco PostgreSQL), começando no plano grátis.

**Por quê:** QR Code com instalador funciona no Android mas não no iPhone (a Apple só aceita
App Store, US$ 99/ano); o app web instalável funciona nos dois sem conta. Um servidor é
necessário em qualquer formato: sincronizar e publicar com o PC desligado, dados de todos
num lugar só, link do relatório, conexão com as contas das plataformas.

## 2026-10-23 — Projeto separado, com documentos próprios

- O OZ Analytics fica na pasta `analytics/` do repositório `ovaltz/oz`, com regras
  (`analytics/AGENTS.md`) e documentos (`analytics/docs/`) próprios, como a `agencia/`.
- Segue as mesmas regras de trabalho do OZ Studio, sem as partes de vídeo e ArtCraft.
- Os documentos que estavam no `docs/` da raiz (plano, decisões, estado, sessão, roteiro de
  teste, link do protótipo) foram trazidos para cá; o `docs/` da raiz voltou a ser só do OZ Studio.
- Técnico (IA): o código saiu de `apps/analytics/` e foi para `analytics/app/` (`core` e `web`),
  para o produto ficar inteiro numa pasta só.

**Por quê:** evitar que decisões, bugs e histórico de produtos diferentes se confundam.

## 2026-10-23 — Versão do Next.js: 16.4.2

- Técnico (IA): a 16.4.0 tem falhas de segurança críticas conhecidas (execução remota de
  código); usar a 16.4.2, corrigida. `npm audit` limpo antes de cada push.

## 2026-10-23 — Protótipo aprovado; começar o site

- Dono aprovou o protótipo das 5 telas e pediu para começar.
- Antes do código da tela, o dono pediu um protótipo visual (como no OZ Vídeo).

## 2026-10-23 — Visão geral dos clientes e calendário de campanhas

- O painel é por cliente; nova tela de visão geral da agência, ordenada por quem precisa de atenção.
- Calendário de entregas por contrato (criativos/campanhas por semana), com aviso de atraso. Ideia do dono.
- Limite: só o lançamento de anúncios. Tarefas ficam no app de gestão da agência, que depois
  ganha um conector para cruzar os dados (filtro de visibilidade, avisos de tráfego).

**Por quê:** a agência precisa saber de manhã em qual cliente mexer primeiro e se o contrato
está sendo cumprido, sem o OZ Analytics virar um gerenciador de tarefas.

## 2026-10-23 — Acompanhar e ajustar, não criar campanhas

- Acompanha quase em tempo real (15–60 min, depois das conexões aprovadas).
- Ações rápidas (pausar/ativar, verba, duplicar) com confirmação e registro.
- Criar campanha do zero fica no gerenciador de cada plataforma.

**Por quê:** criar campanha é refazer quatro gerenciadores (app deixaria de ser simples),
exige aprovação mais rigorosa das plataformas e aumenta o risco com dinheiro do cliente.

## 2026-10-23 — Itens que faltavam (aprovados)

- Fase 1: acesso do cliente (login próprio, só os dados dele; níveis na equipe), segurança e
  página de privacidade (LGPD), botão "desconectar", cópia diária do histórico, cliente de
  exemplo, custo de hospedagem acompanhado.
- Depois: avisos por WhatsApp/e-mail, fuso e moeda por cliente, ligação com o app de gestão
  e com o OZ Vídeo.

## 2026-10-23 — Claude: conector + botão

- Conector MCP (o dono usa a assinatura dele no app do Claude) e botão "Levar para o Claude".
- API paga fica para depois; sem ela, textos automáticos por regras.
- O Claude sugere, uma pessoa aprova.

**Por quê:** o dono quer evitar custo extra; a assinatura não pode ser usada dentro de outro
app (termos da Anthropic), mas o conector deixa usar pelo próprio app do Claude.

## 2026-10-23 — Melhorias nos números (aprovadas)

- Verde/vermelho contra a **meta** (sugerida pelo segmento), não só contra o período anterior.
- **Lucro** pela margem do cliente ("ROAS mínimo para lucrar").
- **Frase de resumo** no topo e no relatório.
- **Objetivo por campanha** (o do cliente é o padrão).
- **Mínimo de dados** antes de qualquer alerta.
- Dados de público, funil, anotações; destaques (criativo campeão, recordes, oportunidade).
- Fora: previsão de resultados e criação de campanhas.

**Por quê:** "melhorou 10%" pode continuar ruim; ROAS bom pode dar prejuízo; alerta com
pouco dado assusta à toa.

## 2026-10-23 — Números do painel por objetivo

- O dono não é de tráfego e pediu ajuda. Cada cliente tem um objetivo (vender, contatos,
  alcance, orgânico) que decide o número principal e três de apoio; "?" explica cada número.

## 2026-10-23 — Relatório com os dois logos

- O relatório leva o logo da agência e o do cliente.

## 2026-10-23 — Proposta técnica aprovada

- Next.js + TypeScript, PostgreSQL, fila de tarefas.
- Fase 1 começa importando planilhas (CSV/XLSX), porque as APIs das plataformas exigem
  aprovação demorada.

## 2026-10-23 — Nome e escopo

- Nome: **OZ Analytics**.
- Separado do app de gestão da agência (estilo Runrun/Trello).

**Por quê:** juntar seria muita coisa e ficaria confuso; o app tem que ser simples de entender.

## 2026-10-23 — Novo app de análise e tráfego

- Analisar dados e criativos, ranquear, programar e publicar, relatórios, estratégia.
- **Web** (navegador, PC e celular), para publicação agendada rodar com o PC desligado.
- Plataformas: Meta (Instagram/Facebook + Ads), TikTok (+ Ads), YouTube / Google Ads, GA4.
- Uso próprio **e** agência com clientes.
- Fase 1: painel + relatórios.
