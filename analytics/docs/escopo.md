# Escopo — OZ Analytics

> Consolidado em 2026-10-23 a partir da conversa de planejamento com o dono.
> Decisões e motivos em `decisoes.md`.

## Visão

Um app web para **analisar, ranquear, planejar e reportar** redes sociais e tráfego pago.
Em vez de abrir Gerenciador de Anúncios, TikTok Ads, Google Ads, YouTube Studio e Analytics
separados, a pessoa abre o OZ Analytics e vê tudo junto: **como estou, o que está
funcionando e o que fazer agora**.

Princípios: **simples de entender**, **prático** (a resposta em um clique), **rápido**,
**completo** (orgânico + pago + site). Fala "este criativo cansou", não "CTR caiu 23% em 7d".

## Formato

App web **instalável** (PC e celular): ícone na tela inicial, tela cheia, notificações.
Distribuído por link ou QR Code; sem lojas. Precisa de servidor (hospedado) em qualquer caso.

## Para quem

- Uso próprio do dono **e** agência com clientes (várias contas, relatório por cliente).
- **Perfis com login:** dono e equipe da agência (níveis: quem vê, quem edita).
- **Cliente não tem login nem painel:** recebe, uma vez por mês, o link do relatório OnePage.

## Plataformas

Meta (Instagram/Facebook + Ads), TikTok (+ Ads), YouTube / Google Ads, Google Analytics (GA4).

## O que fica fora

- **Criar campanha do zero:** direto no gerenciador de cada plataforma.
- **Previsão de resultados futuros:** costuma errar e gera cobrança do cliente.
- **Tarefas, responsáveis e produção de criativos:** ficam no app de gestão da agência (`agencia/`).

## Telas

1. **Visão geral dos clientes** (primeira tela da agência): frase do dia ("2 clientes precisam
   de atenção"), totais (clientes, dentro da meta, investido, entregas atrasadas) e uma linha
   por cliente com o número principal contra a meta, entregas e o alerta principal, **ordenada
   por quem precisa de atenção**. Clique abre o painel do cliente.
2. **Painel do cliente:** frase de resumo; número principal grande; três números de apoio;
   gráfico por dia com anotações ("trocamos o criativo"); "O que fazer agora"; funil; público;
   destaques.
3. **Ranking de criativos:** cartões com miniatura, posição e etiqueta (Oportunidade, Saudável,
   Cansou, Poucos cliques); escolha da métrica que ordena.
4. **Relatórios (agência):** histórico dos relatórios mensais enviados por cliente, com
   "Baixar PDF" de cada mês (para mandar ao cliente quando ele pedir um anterior).
5. **Relatório do cliente (OnePage)** — a única coisa que o cliente vê. Uma por mês, enviada pela
   agência. Intro (dois logos, período, comentário da agência) → criativos em destaque do mês →
   números interpretados e frase de resumo → galeria dos criativos rodados no mês. **Um link fixo
   por cliente** (secreto, senha opcional, trocável) que mostra sempre o último relatório enviado;
   "Baixar PDF". Mês anterior: a agência manda o PDF.
6. **Enviar relatório** (agência, uma vez por mês): cliente e mês → prévia da OnePage → comentário
   da agência → Enviar; aviso por e-mail ou WhatsApp com o link.
7. **Calendário de campanhas:** entregas por cliente (Planejado, Feito, Atrasado) e andamento
   dos contratos.

Protótipo visual das 5 telas: https://claude.ai/artifact/PizhV5YjvENszqgF5NytEU (privado).

## Números

Cada cliente tem um **objetivo**, que decide o número principal (grande, verde/vermelho
**contra a meta**) e três de apoio. Cada **campanha** pode ter objetivo próprio (o do cliente é o padrão).

| Objetivo | Número principal | Apoio |
| --- | --- | --- |
| Vender | ROAS (cada R$ 1 investido voltou quanto) | Investimento, Vendas, Custo por venda |
| Contatos | Custo por contato | Investimento, Nº de contatos, Taxa de cliques |
| Alcance | Custo por mil pessoas (CPM) | Investimento, Alcance, Taxa de cliques |
| Orgânico | Engajamento por post | Alcance, Seguidores ganhos, Visualizações |

- **Meta** por cliente/campanha; se o dono não souber, o app sugere pelo segmento.
- **Lucro:** com a margem do cliente, o app mostra o "ROAS mínimo para lucrar" e
  "dando lucro / dando prejuízo".
- **Frase de resumo** no topo do painel e na abertura do relatório.
- **Mínimo de dados** antes de julgar qualquer coisa (hoje: R$ 50 ou 1.000 impressões).
- Aviso **"vendas segundo as plataformas"** (Meta e Google contam a mesma venda; somar infla).
  Conexão com a loja do cliente (Shopify, Nuvemshop) para vendas reais fica para depois.
- Todo número tem um **"?"** com a explicação em uma frase.

## Alertas e destaques

- **Alertas** (só quando há problema): poucos cliques, criativo cansou (frequência alta),
  ficando caro (CPM subindo), gancho fraco (retenção dos 3 primeiros segundos).
- **Oportunidade:** anúncio barato e escalando ("dá para pôr mais verba").
- **Destaques:** criativo campeão, recordes, melhor dia/horário. Também no relatório.

## Dados

- Público: idade, gênero, cidade, horário de compra/engajamento.
- Funil: viu → clicou → chamou/comprou.
- Anotações na linha do tempo.
- Ritmo do orçamento (Fase 2).
- Biblioteca de anúncios de concorrentes (Fase 5).
- **Cópia diária do histórico** (as plataformas apagam ou resumem dados antigos).

## Entrada dos dados

1. **Importar planilha (CSV/XLSX)** dos gerenciadores: funciona desde o primeiro dia.
2. **Conexão direta pelas APIs**, plataforma por plataforma conforme as aprovações saem.
   Sincroniza a cada 15–60 min (as próprias plataformas atrasam conversões em horas).

Tudo vira um **formato único** (data, plataforma, conta, campanha, conjunto, anúncio, métricas).

## Ações rápidas (fase própria, depois das aprovações de leitura)

Pausar/ativar, mudar verba e duplicar anúncio, pelo OZ, **sempre com confirmação** e registro
(quem, quando). Exige acesso de escrita das plataformas.

## Calendário de campanhas

- No cadastro do cliente entra o contrato (ex.: 8 criativos/mês, subir toda segunda) ou datas à mão.
- Cada entrega: **Planejada**, **Feita** (o app detecta o anúncio novo pelas APIs; antes disso, um
  clique) ou **Atrasada**. Avisos: "Cliente X: faltam 2 criativos desta semana".
- Relatório mostra "entregamos 8 de 8".
- **Limite:** marca só quando os anúncios sobem. Tarefas e produção ficam no app de gestão.

## Claude

- **Regra:** o Claude sugere, uma pessoa aprova. Nunca mexe sozinho em anúncio ou dinheiro.
- **Conector (MCP):** o dono adiciona o OZ Analytics no app do Claude e conversa com os dados
  usando a assinatura que já paga (estratégia, plano da semana, briefing de criativo, variações de texto).
- **Botão "Levar para o Claude":** copia um resumo pronto dos dados. Custo zero.
- **API paga:** fica para depois. Sem ela, a frase de resumo e os alertas saem por regras simples.
- A assinatura do Claude não pode ser usada por dentro de outro app (termos da Anthropic).

## Segurança e privacidade

- Só agência e equipe têm login; o link do cliente mostra só os relatórios enviados a ele,
  é secreto, pode ter senha e pode ser trocado. Bloqueio no servidor e no banco.
- Página de privacidade (LGPD; exigida pela Meta e pelo Google para aprovar o app).
- Botão "desconectar" apaga o acesso às contas do cliente.
- Cliente de exemplo para aprender e para mostrar a clientes novos.

## Ligação com outros produtos (futuro)

- **App de gestão da agência:** um conector cruza o calendário de campanhas com as tarefas;
  lá, filtro de visibilidade e pequenos avisos sobre as campanhas de tráfego.
- **OZ Vídeo:** o briefing do criativo campeão abre direto no editor.

## Fases

| Fase | Entrega |
| --- | --- |
| **1. Painel + relatórios** | Clientes, login da agência, relatório OnePage mensal, envio de relatório, importação de planilha, painel, ranking, relatório PDF/link, histórico diário, cliente de exemplo, privacidade. |
| 2. Alertas | Regras de alerta, resumo semanal, ritmo do orçamento, avisos por WhatsApp/e-mail. |
| 3. Criativos com IA | Nota e sugestões por criativo; conector do Claude completo; briefing. |
| 4. Calendário e publicação | Calendário de campanhas completo, agendamento de posts, aprovação do cliente. |
| 5. Estratégia | Recomendações de conteúdo, horário e orçamento; concorrentes. |
| — Ações rápidas | Pausar, verba, duplicar; depois das aprovações de escrita das plataformas. |

## O que depende do dono

- App de desenvolvedor na Meta (e revisão do app), conta TikTok for Business / developer,
  Google Ads developer token e projeto no Google Cloud (YouTube, GA4), domínio do app.
  As aprovações levam dias ou semanas; por isso a Fase 1 começa pela planilha.

## Custo de manter no ar

Começo perto de zero (planos grátis de hospedagem e banco); com muitos clientes, algo como
R$ 100 a 300 por mês.
