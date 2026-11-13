# Aprendizados vindos do OZ Analytics

> Escrito em 2026-11-13 pela sessão do OZ Analytics (`ovaltz/oz-analytics`).
> Serve de base para o OZ Agência não repetir erros nem refazer escolhas já testadas.
> É referência, não regra: o que for adotado aqui entra em `decisoes.md`.

## 1. Como os dois apps vão conversar (ideia do dono)

- Objetivo: dentro do **calendário do OZ Analytics** ver e marcar **jobs** do OZ Agência
  (ex.: job de tráfego, peças de social media), com **status** (marcado, em produção, feito).
- O OZ Analytics já tem um calendário por cliente com "entregas" (tabela `entregas`, com
  data, tipo, briefing em JSON e status). É o ponto natural de encontro.
- Proposta de caminho (a decidir com o dono):
  1. O **OZ Agência é a fonte dos jobs**; o Analytics só mostra e muda o status.
  2. Ligação por uma **API pequena** (ex.: `GET /api/jobs?cliente=…&de=…&ate=…` e
     `PATCH /api/jobs/:id {status}`), protegida por chave guardada só na Vercel.
  3. Os clientes dos dois apps se ligam por um **identificador comum** (ex.: id da conta
     de anúncio da Meta ou @ do Instagram), nunca só pelo nome.
  4. Cada app continua com seu próprio banco; nada de um app lê o banco do outro direto.
- Para isso, o OZ Agência precisa definir cedo: o que é um job, seus tipos, a lista
  fechada de status e quem pode mudar o status.

## 2. Escolhas técnicas que deram certo

- **Next.js (App Router) + React**, publicado na **Vercel**.
- Banco **Neon (PostgreSQL)** em produção e **PGlite** (Postgres em memória) nos testes e
  no desenvolvimento: os testes rodam sem banco externo.
- Núcleo sem tela em pasta própria (`core`), testado com `node --test`; site em `web`.
- **Migrações** geradas de um arquivo de esquema; o dono roda o SQL no painel do Neon.
  Toda migração precisa ser repetível (`if not exists`).
- Rodar os testes **também num Postgres real** de vez em quando: o PGlite deixou passar
  um bug que só o Postgres real mostrou (ver §3).

## 3. Erros que já custaram caro

- **JSON gravado como texto** (BUG-0018 do Analytics): passar parâmetro como `$1::jsonb`
  gravou uma string em vez de um objeto no Postgres real. Use `$1::text::jsonb`.
- **Dois apps/sessões no mesmo repositório**: sempre `git pull` antes de começar e antes
  do push; conflitos aconteceram quando duas sessões mexeram junto.
- **Publicar com teste falhando** aconteceu uma vez: rodar todos os testes antes do push.
- CSS que define `display` em um elemento anula o atributo `hidden`: adicionar
  `[hidden]{display:none!important}` quando usar etapas escondidas.

## 4. Meta (anúncios e Instagram)

- Conexão pela **API da Meta com login da própria agência**; a Meta pede um app criado no
  painel de desenvolvedores, com casos de uso de anúncios e de Instagram.
- **Somente leitura**: o app nunca cria, pausa, edita nem muda verba.
- Instagram/Facebook dá para ligar **sem Business Manager**, pelo acesso à Página ou pela
  conexão da própria conta do cliente.
- Dados **orgânicos** devem ser buscados sempre, mesmo sem anúncio pago no mês.

## 5. Segurança

- Senhas, tokens e chaves **só na Vercel ou no GitHub**, colados pelo dono. Nunca no
  código, nos documentos nem na conversa.
- Dados reais de clientes nunca entram no repositório; testes usam dados inventados.
- Isolamento entre agências **no banco e no servidor**, com teste provando o que cada
  perfil vê e não vê.

## 6. Visual e uso (o que o dono aprovou no Analytics)

- Fonte **Inter**; títulos de cartão em negrito; fonte mono só em rótulos de número.
- Largura única das páginas (máx. ~1328px) e blocos alinhados entre telas.
- **Calendário de data próprio** (o do navegador não segue o visual e muda de fonte).
- Componentes inspirados no React Bits, refeitos sem biblioteca: lista animada com brilho
  leve, etapas (Stepper) para cadastros longos, carrossel, seletor "borracha".
- Escolhas de tema precisam continuar legíveis no botão selecionado.
- Tela responde: como estou, o que funciona, o que fazer agora.

## 7. Jeito de trabalhar que funcionou

- Commit pequeno por marco, em português, e `estado.md` sempre atualizado.
- Todo bug: arquivo em `docs/bugs/` + teste que falha antes da correção.
- Conferir telas no navegador (Playwright) antes de dizer que está pronto.
