# Ideia: metodologia de estratégia do OZ Analytics (15/11/2026)

Em debate, nada decidido. Origem: estudo `docs/estudos/metodo-estrategia-de-publico.md`
(método da "Ana"). O dono pediu para os agentes avaliarem e trazerem metodologias
para a estratégia ficar mais assertiva. Hoje o OZ Analytics só tem estratégia
baseada nos números de orgânico e pago, sem aprofundar.

Avaliado por: agente de pesquisa no papel de estrategista de tráfego pago (com busca
na web) e agente `ux-ui`. **Não existe agente de tráfego pago neste repositório**
(deve estar no do Analytics); a pesquisa foi parcial: só 95/5 e incrementalidade
foram conferidas na web, o resto veio do conhecimento do agente.

## 1. Avaliação do método da Ana

**Fortes:** pensa em dinheiro (LTV, ticket, CAC), não em curtida; divide por
motivação, não só por idade; cruza sazonalidade com o que a empresa aguenta;
jornada com critérios de escolha já dá mensagem e palavras de busca.

**Fracos:**
- Percentuais e perfis sem fonte: podem virar persona inventada com cara de ciência.
- Nenhum passo testa as hipóteses.
- Psicologia acadêmica usada como prova; deveria ser hipótese de criativo.
- Só fala com quem já quer comprar. Regra 95/5: a maior parte do público não está
  comprando agora; sem trabalho de marca, a estratégia fica presa no fundo do funil.
- Projeção sem conta à mostra nem cenários.
- Confia no ROAS da plataforma, que conta vendas que aconteceriam de qualquer jeito.

## 2. Metodologias que o app pode estruturar

| Metodologia | Para quê | Como fica no app |
|---|---|---|
| STP (segmentar, escolher, posicionar) | Forçar escolha de foco | Matriz de perfis com nota tamanho × LTV × facilidade |
| Jobs to be Done | Motivação verificável | Ficha: situação → tarefa → obstáculo → resultado |
| RFM (recência, frequência, valor) | Perfis com dado real | Importa pedidos e calcula grupos (Campeões, Em risco, Perdidos) |
| LTV:CAC e payback | Quanto pagar por cliente | Card por perfil; alvo LTV:CAC ≥ 3 |
| Momentos de compra (Ehrenberg-Bass) | Conteúdo por situação | Lista de momentos com conteúdo ligado |
| Regra 95/5 | Verba de marca × venda | Calcula quem compra agora e sugere divisão |
| See-Think-Do-Care / funil | Ligar jornada a campanhas | Etapa em cada campanha, verba e KPI por etapa |
| Incrementalidade (lift, holdout por cidade) | Venda que o anúncio realmente causou | Assistente de teste de 4–6 semanas |
| MMM | Retorno por canal | Futuro, só clientes grandes |
| ICE / RICE | Priorizar testes | Lista de hipóteses com nota e aprendizado |
| Matriz de criativos (ângulo × gancho × formato) | Psicologia vira teste | Etiquetas por anúncio, ranking de ângulos |
| Funil reverso | Projeção com conta | Calculadora com 3 cenários |

Fontes: LinkedIn B2B Institute (95/5), Dreamdata, Marketing Week, inbeat (momentos de
compra), Haus e Triple Whale (incrementalidade), Single Grain, Avinash Kaushik
(See-Think-Do-Care). Links no fim.

## 3. Proposta: Metodologia OZ em 7 etapas

1. **Diagnóstico** — importa orgânico, pago, pedidos/CRM; app calcula RFM, LTV, CAC, payback, verba por etapa.
2. **Perfis com prova** — grupos RFM viram base; agência põe a motivação (JTBD). Cada número com selo: dado / pesquisa / suposição.
3. **Foco (STP)** — nota por perfil e alerta de "foco errado" (verba/conteúdo fora de proporção com o valor do perfil).
4. **Momentos de compra e jornada** — gatilhos, critérios e palavras de busca por etapa; app mostra buracos sem conteúdo.
5. **Calendário × limitações** — demanda mês a mês (histórico, Google Trends) + limites da empresa → ação do mês (gerar demanda / converter / relacionamento).
6. **Projeção** — funil reverso em 3 cenários, com divisão marca/venda.
7. **Ciclo de testes** — hipóteses com nota ICE; teste de incrementalidade periódico; resultado atualiza a projeção e os selos dos perfis.

**Diferencial OZ:** todo número mostra de onde veio, e toda suposição vira teste.

## 4. Fórmulas (exemplo)

- LTV = ticket × compras/ano × anos × margem → 120 × 6 × 2 × 40% = R$ 576
- CAC = verba ÷ novos clientes → 10.000 ÷ 80 = R$ 125; LTV:CAC = 4,6
- Payback = CAC ÷ margem mensal → 125 ÷ 24 = 5,2 meses
- ROAS de empate = 1 ÷ margem → 40% ⇒ 2,5
- Funil reverso: R$ 60.000 ÷ 120 = 500 pedidos ÷ 2% = 25.000 visitas × R$ 0,80 = R$ 20.000
- Lift = (conv. exposto − conv. controle) ÷ controle → (2,4 − 2,0) ÷ 2,0 = 20%
- ROAS real = ROAS plataforma × parte causada → 4 × (0,4 ÷ 2,4) ≈ 0,7
- ICE = impacto × confiança × facilidade → 8 × 5 × 9 = 360

## 5. Como fica na tela (agente ux-ui)

Princípio: **nunca folha em branco.** O app abre com rascunho (modelo do segmento + números importados) e a agência só corrige.

1. **Começar:** só "Qual o segmento?" + importar dados → "Montar rascunho".
2. **Público:** 2–4 cartões de perfil com frequência, ticket e LTV; destaque "o que mais dá dinheiro".
3. **Motivações e jornada:** barra de % arrastável; jornada em 3 colunas; vieses como etiquetas.
4. **Calendário e limites:** mês × perfil em cores; limites escritos como frases; ação do mês ajustada com o motivo.
5. **Resumo:** foco, até 3 alertas (ordem de dinheiro em jogo), cartão grande "ação do mês", projeção com faixa mín–máx e controle "E se...".

Sem campo obrigatório; indicador "estratégia X% baseada em dados do cliente"; ponto de confiança em cada número; "Salvar como modelo" por segmento; botão **Apresentar** (PDF ou link, sem notas internas, com marca da agência).

## Perguntas para o dono

1. Modelos de segmento: só da agência, ou o app monta rascunho com IA a partir de estudos publicados?
2. Projeção: só dados importados, ou também conexão direta com Meta/Google Ads?
3. A agência costuma ter base de pedidos/CRM do cliente? (RFM e LTV reais dependem disso.)
4. Incrementalidade: vale para os clientes de vocês, ou a verba costuma ser pequena demais?
5. Isso deve ser registrado também no repositório do OZ Analytics (onde está o agente de tráfego)?

## Links

- https://business.linkedin.com/advertise/resources/b2b-institute/b2b-research/trends/95-5-rule
- https://dreamdata.io/blog/the-95-5-rule-john-dawes
- https://www.marketingweek.com/b2b-growth-physical-availability/
- https://inbeat.agency/blog/category-entry-points
- https://haus.io/article/meta-incrementality-testing
- https://www.triplewhale.com/blog/geolift-geo-based-incrementality-testing
- https://www.singlegrain.com/blog-posts/analytics/incrementality-testing-playbook-math-types-runbook/
- https://www.kaushik.net/avinash/see-think-do-content-marketing-measurement-business-framework/
