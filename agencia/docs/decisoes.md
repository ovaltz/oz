# Decisões — App de gestão para agências

Formato: data · decisão · motivo. A mais nova no topo.
Decisão de produto é do dono; a IA registra.

## 2026-10-23 — Supabase: uma conta, um projeto por produto

- O dono já tem conta no Supabase. Usar a mesma conta e organização; criar um **projeto só
  para este app** (`oz-agencia`), separado do OZ Analytics e dos outros produtos.
- Correção da IA: com projetos separados, cada produto tem os **próprios usuários** (não é
  "o mesmo login" de verdade). Com "Entrar com Google" nos dois, para a pessoa parece igual.
  Conta única para todos os produtos OZ fica para depois, se o dono quiser.
- Chaves: a pública (publishable) pode ir no código; a secreta e a senha do banco **nunca**
  vão para o chat nem para o repositório (ficam no Supabase e nas configurações da Vercel).

**Por quê:** isola os dados de cada produto e mantém tudo num painel e numa cobrança só.

## 2026-10-23 — Respostas do dono: esteira, datas, cobranças, contratos, planos

- **Esteira:** Entrada, Briefing, Produção, Aprovação, Ajustes, Entregue, Cancelado. Aprovado.
- **Criação e freelancer** podem mover o próprio job na Esteira.
- **Mudança de data:** o cliente vê que mudou, com uma **etiqueta simples** escolhida pelo
  Atendimento (briefing, ajustes, aprovação, material, produção, terceiros). Motivo e culpa
  continuam só internos. A etiqueta é obrigatória ao mudar uma data que o cliente vê.
- **Cobranças:** Atendimento passa a **ver** as cobranças (não cria nem edita). Dono e Financeiro
  cuidam do dia a dia; ajustes sensíveis numa cobrança já emitida ficam só com a **conta mestre
  (Dono)**: cancelar, mudar valor ou vencimento, desfazer um pagamento. (Quais ajustes são esses
  foi interpretação da IA; o dono pode mudar a lista.)
- **Contratos:** segundo contrato do mesmo cliente vira `CTR-0001-02`. Aprovado.
- **Planos:** básico, essencial e **PRO** (o dono trocou "profissional" por "PRO"). Agência nova começa no básico.

## 2026-10-23 — Nome provisório e pilha técnica (o dono aprovou)

- Nome provisório: **oz agência** (o definitivo continua em aberto).
- Mesma pilha do OZ Analytics: **Next.js + TypeScript**, site na **Vercel**, banco e login no
  **Supabase** (aprova também a proposta do banco registrada abaixo).

**Por quê:** os dois produtos dividem visual, ferramentas e, no futuro, o conector entre eles.

## 2026-10-23 — Protótipo no visual do OZ Analytics

- Pedido do dono: protótipo "alinhado ao OZ Analytics".
- Mesmo visual: fundo preto, cartões arredondados, abas em pílula, botão branco, Inter e
  JetBrains Mono, laranja para atraso e azul para "esperando o cliente".
- Mesmos clientes de exemplo inventados (Loja Verão, Clínica Sorriso, Academia Força,
  Café Aurora, Moda Rio), para os dois produtos parecerem da mesma família.
- A página do cliente usa a marca **da agência** (fundo claro, cor da agência), não a da OZ.
- Ponte com o OZ Analytics mostrada na tela Hoje ("criativo cansou → criar job"), seguindo a
  decisão do Analytics de que tarefas ficam neste app.
- Link: https://claude.ai/artifact/63hyqrrg7Ek8UdLn8kpHhy (privado).

## 2026-10-23 — Banco de dados: Postgres no formato do Supabase

### Técnico (a IA decidiu; Supabase aprovado pelo dono em 2026-10-23)
- **Postgres com regras de acesso por linha (RLS)**: o bloqueio de cada perfil fica no banco,
  como pedido. Escrito no formato do Supabase (login pronto, armazenamento de arquivos, plano
  gratuito para começar); sai do Supabase sem reescrever, porque é Postgres comum.
- **Colunas sensíveis só por função**: datas (`alterar_data_job`, com motivo e culpa), status
  (`mudar_status_job`), aprovação (`criar_rodada_aprovacao`, `decidir_aprovacao`). O usuário
  logado não tem permissão de escrever nelas direto.
- **Custo interno em tabela separada** (`orcamento_itens_custo`): é a forma segura de esconder a
  margem do Atendimento, já que as regras por linha não escondem colunas por perfil.
- **Links do cliente guardados só como hash** (como senha): quem lê o banco não consegue abrir os links.
- **IP da aprovação** lido do cabeçalho do Cloudflare (`cf-connecting-ip`), que o navegador não
  consegue forjar. Conferir no projeto Supabase de verdade.
- **Nova versão de orçamento substitui as não aprovadas** e cancela os links de aprovação delas.
  A versão aprovada continua valendo até a nova ser aprovada.
- **Arquivos no app**: imagens JPG/PNG/WebP/GIF até 10 MB e PDF até 20 MB; SVG recusado (pode
  esconder código). O resto vai para o Drive.
- Testes rodam num Postgres temporário (`banco/testar.sh`), sem precisar de conta no Supabase.

## 2026-10-23 — Projeto separado, com documentos próprios

- O app fica na pasta `agencia/` do repositório `ovaltz/oz` por enquanto; vai para um
  repositório próprio quando ganhar nome.
- Segue as mesmas regras de trabalho do OZ Studio, mas com documentos próprios
  (`agencia/AGENTS.md`, `agencia/docs/`), para não misturar.
- É um produto à parte do OZ Vídeo e do OZ Design, assim como o OZ Analytics.
  Os produtos vão conversar entre si no futuro, mas cada um é independente.

**Por quê:** evitar que decisões, bugs e histórico de produtos diferentes se confundam.

## Antes de 2026-10-23 — Requisitos fechados na conversa anterior (chat)

- **Um único objeto: o Job.** Telas: Hoje, Esteira, Job, Clientes, Financeiro.
- **Cliente sem conta**, acessa por links públicos com a marca da agência.
- **Perfis:** Dono, Atendimento, Financeiro, Criação/Produção, Freelancer (temporário).
  Bloqueio no banco, não na interface.
- **Numeração:** cliente `0001`; job `0001-0001`; orçamento `ORC-0003-0007`; contrato `CTR-0003`.
  Nome da campanha editável, número imutável.
- **Datas:** chegada, início previsto/real, entrega prevista/real. Mudança exige motivo e
  culpa (cliente/agência/externo). Histórico nunca editado.
- **Financeiro beta:** orçamentos, contratos, aprovação e registro de cobrança; não recebe dinheiro.
- **Arquivos:** leves no app; pesados no Google Drive da agência, com pastas criadas pelo app
  (`Cliente > Job > Briefing/Referências/Prévias/Entregas/Orçamentos`), upload só pelo app,
  acesso `drive.file`.
- **Plataforma:** web (Mac e Windows pelo navegador).

**Por quê:** simplicidade (um objeto só), segurança (bloqueio no banco) e organização
automática dos arquivos sem tirar a liberdade do designer no Drive.
