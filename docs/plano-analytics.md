# Plano do OZ Analytics

> Criado em 2026-10-23. Primeira versão, para o dono revisar.

## Visão

Um app só para **analisar, ranquear, planejar, publicar e reportar** tudo de redes
sociais e tráfego pago. Em vez de abrir Gerenciador de Anúncios, TikTok Ads, Google
Ads, YouTube Studio e Analytics separados, a pessoa abre o OZ e vê tudo junto, sabe
**o que está funcionando, o que não está e o que fazer agora**.

Princípios: **prático** (a resposta em 1 clique), **rápido** (painel abre em menos de
1 segundo com dados em cache), **intuitivo** (fala "este criativo cansou", não "CTR
caiu 23% em 7d"), **completo** (orgânico + pago + site + conteúdo).

## Decisões do dono (2026-10-23)

- **Web**, no navegador (PC e celular). Publicação agendada roda no servidor, com o PC desligado.
- **Plataformas:** Meta (Instagram/Facebook + Ads), TikTok (+ Ads), YouTube / Google Ads, Google Analytics.
- **Público:** uso próprio **e** agência com clientes (várias contas, relatórios por cliente).
- **Fase 1:** painel + relatórios.
- **Nome: OZ Analytics.**
- **App separado** do app de gestão da agência (estilo Runrun/Trello): juntar seria muita coisa e ficaria confuso. O OZ Analytics tem que ser **simples de entender**.

## Módulos

1. **Contas e clientes** — espaço de trabalho → clientes → contas conectadas de cada plataforma. Permissões: dono, equipe, cliente (só vê).
2. **Painel** — números do período (investimento, alcance, cliques, CTR, CPC, CPM, conversões, CPA, ROAS, seguidores, engajamento) com comparação ao período anterior; tudo junto ou por plataforma.
3. **Ranking** — posts, anúncios, criativos e campanhas ordenados pelo que importa (escolhe a métrica); "melhores", "piores", "cansando" (queda ao longo dos dias).
4. **Alertas e recomendações** — regras simples primeiro (CPA subiu X%, frequência alta, orçamento acabando, criativo cansado), depois sugestões por IA.
5. **Relatórios** — modelo por cliente, gera PDF e link, com a marca do cliente/agência; envio automático semanal/mensal por e-mail.
6. **Análise de criativos (IA)** — sobe imagem/vídeo (ou puxa do anúncio): nota de gancho (primeiros 3 s), legibilidade do texto, área segura, ritmo, chamada para ação, comparação com os criativos que mais venderam da conta. Reaproveita a "Análise" do OZ Vídeo.
7. **Estratégia e conteúdo** — temas e formatos que mais performam, melhores horários, frequência ideal, ideias de próximos posts a partir do histórico.
8. **Calendário e publicação** — agendar posts (Instagram, Facebook, TikTok, YouTube), arrastar no calendário, aprovação do cliente antes de publicar.

## Fases

| Fase | Entrega |
| --- | --- |
| **1. Painel + relatórios** | Contas/clientes, importação de dados, painel, ranking, relatório em PDF/link. |
| 2. Alertas | Regras de alerta + resumo semanal automático. |
| 3. Criativos com IA | Nota e sugestões por criativo; ranking visual. |
| 4. Publicação | Calendário, agendamento, aprovação do cliente. |
| 5. Estratégia | Recomendações de conteúdo, horário e orçamento. |

### Fase 1 em detalhe

1. **Entrada de dados em dois caminhos:**
   - **Importar planilha (CSV/XLSX)** exportada do Gerenciador de Anúncios, TikTok Ads, Google Ads e YouTube. Funciona no primeiro dia, sem esperar aprovação das plataformas.
   - **Conexão direta pelas APIs** (Meta Marketing/Graph, TikTok Business, Google Ads, YouTube Analytics, GA4), entrando plataforma por plataforma conforme as aprovações saem.
2. Todos os dados viram um **formato único** (data, plataforma, conta, campanha, conjunto, anúncio/post, criativo, métricas). Painel, ranking e relatório só leem esse formato — assim cada parte é testável sozinha, por linha de comando.
3. Painel com filtro por cliente, plataforma e período.
4. Ranking com escolha de métrica e mínimo de gasto/impressões (para um anúncio com 10 impressões não "ganhar").
5. Relatório: escolher cliente + período → PDF e link público com senha opcional. Leva **os dois logos** (agência e cliente).

## Proposta técnica (decisão com impacto; o dono aprova)

- **Interface:** Next.js (React) + TypeScript; gráficos leves; funciona bem no celular.
- **Servidor e banco:** Node/TypeScript + PostgreSQL; fila de tarefas para sincronizar dados e publicar posts fora da tela (a tela nunca trava).
- **Hospedagem:** Vercel (tela) + Supabase ou Neon (banco), custo inicial perto de zero.
- **Pasta:** `apps/analytics/` neste repositório, separado dos apps desktop em Rust.
- **Testes:** cada importador e cada cálculo com teste automático usando planilhas de exemplo inventadas (sem dados reais de clientes no repositório).

## O que depende do dono (contas que só ele pode criar)

- App de desenvolvedor na **Meta** (e revisão do app para publicar e ler anúncios de clientes).
- Conta **TikTok for Business** / developer.
- **Google Ads developer token** (aprovação do Google) e projeto no Google Cloud (YouTube, GA4).
- Domínio do app.

Essas aprovações levam dias ou semanas; por isso a Fase 1 começa pela importação de planilhas.

## Dúvidas para o dono

1. Aprova a proposta técnica acima?
2. Aprova a proposta de números abaixo?

## Números do painel (proposta da IA, o dono não é de tráfego)

Cada cliente recebe um **objetivo** ao ser cadastrado. O objetivo decide o
**número principal** (grande, no topo, com verde/vermelho contra o período anterior)
e três números de apoio. O resto fica em "ver mais".

| Objetivo do cliente | Número principal | Apoio |
| --- | --- | --- |
| **Vender** (loja, e-commerce) | **ROAS** — cada R$ 1 investido voltou quanto em vendas | Investimento, Vendas (R$), Custo por venda |
| **Contatos** (WhatsApp, formulário) | **Custo por contato** (CPL) | Investimento, Nº de contatos, Taxa de conversão |
| **Crescer / alcance** (marca, perfil) | **Custo por mil pessoas alcançadas** (CPM) | Alcance, Seguidores ganhos, Engajamento |
| **Orgânico** (sem anúncio) | **Engajamento por post** | Alcance, Seguidores ganhos, Visualizações |

Sinais de saúde que aparecem em todos (só quando há problema):
- **CTR** baixo (menos de 1%): o criativo não chama clique.
- **Frequência** alta (acima de 3 em 7 dias): o público já viu demais, o criativo cansou.
- **CPC/CPM** subindo: está ficando caro alcançar as pessoas.
- **Retenção dos 3 primeiros segundos** (vídeo): o gancho segura ou não.

Cada número tem um "?" com explicação de uma frase, para quem não é de tráfego.

## Aprovado em 2026-10-23 (entra no plano)

- **Meta por cliente/campanha:** verde/vermelho contra a meta (sugerida pelo segmento se o dono não souber).
- **Lucro:** margem do cliente → "ROAS mínimo para lucrar" → "dando lucro / dando prejuízo".
- **Frase de resumo** no topo do painel e na abertura do relatório.
- **Objetivo por campanha** (o do cliente é o padrão).
- **Mínimo de dados** antes de qualquer alerta.
- Aviso "vendas segundo as plataformas"; conexão com a loja do cliente fica para depois.
- **Dados:** público (idade, gênero, cidade, horário), funil, anotações na linha do tempo (Fase 1); ritmo do orçamento (Fase 2); biblioteca de anúncios de concorrentes (Fase 5).
- **Destaques:** criativo campeão, recordes, melhor dia/horário, alerta de oportunidade; tudo também no relatório.
- **Fora do app:** previsão de resultados e criação/gestão de campanhas.
- **Claude:** sugere, o dono aprova; nunca mexe sozinho em anúncio ou dinheiro.
- **Técnica aprovada:** Next.js + TypeScript, PostgreSQL, fila de tarefas, pasta `apps/analytics/`.

## Claude sem custo extra (aprovado: conector + botão; API fica para depois)

A assinatura do Claude (Pro/Max) não pode ser usada por dentro de outro app: os termos da
Anthropic não permitem. Caminhos:

1. **Conector (MCP):** o OZ Analytics oferece um conector; o dono adiciona no Claude
   (Configurações → Conectores) e conversa com os dados **pelo próprio app do Claude**, usando a
   assinatura que já paga. Serve para chat de estratégia, briefings e variações de texto.
2. **Botão "Levar para o Claude":** copia um resumo pronto dos dados para colar no Claude. Custo zero, funciona no primeiro dia.
3. **Chave de API** (paga por uso, centavos) só para o que roda sozinho: frase de resumo e plano da semana. Opcional: sem chave, o app usa frases por regras simples.

## Também aprovado (2026-10-23)

- **Fase 1:** acesso do cliente (login próprio, só os dados dele; níveis na equipe), segurança + página de privacidade (LGPD; exigida pela Meta/Google) e botão "desconectar" que apaga o acesso, cópia diária do histórico, cliente de exemplo, custo de hospedagem acompanhado.
- **Depois:** avisos por WhatsApp/e-mail (Fase 2), fuso e moeda por cliente, ação do plano da semana → tarefa no app de gestão da agência, briefing → OZ Vídeo.

## Campanhas (aprovado em 2026-10-23)

- **Acompanhar:** sincroniza com as plataformas a cada 15–60 min (as plataformas também atrasam conversões em horas). Na Fase 1, enquanto só há importação de planilhas, atualiza quando uma planilha nova é importada.
- **Ações rápidas pelo OZ:** pausar/ativar, mudar verba, duplicar anúncio; sempre com confirmação e registro (quem, quando). Fase própria, depois das aprovações de leitura (exige acesso de escrita das plataformas).
- **Criar campanha do zero:** direto no gerenciador de cada plataforma, fora do OZ.

## Visão geral e calendário de campanhas (aprovado em 2026-10-23)

- **Visão geral dos clientes:** primeira tela da agência; uma linha por cliente (número principal contra a meta, investimento, alerta principal), ordenada por "quem precisa de atenção". Clique abre o painel do cliente. O cliente com login próprio vê só o painel dele.
- **Calendário de campanhas:** no cadastro do cliente entra o contrato (ex.: 8 criativos/mês, subir toda segunda) ou datas marcadas à mão. Cada entrega fica Planejada, Feita (o app detecta o anúncio novo pelas APIs; antes disso, um clique) ou Atrasada. Avisos: "faltam 2 criativos desta semana". Relatório mostra "entregamos 8 de 8".
- **Limite:** o calendário marca só quando os anúncios sobem. Tarefas, responsáveis e produção ficam no app de gestão da agência.
- **Futuro:** um conector cruza o calendário com o app de gestão; lá, filtro de visibilidade para tarefas e pequenos avisos sobre as campanhas de tráfego.
