# Pôr o OZ Analytics no ar (Vercel + Supabase)

Passo a passo para o dono. Nenhuma senha ou endereço de banco entra no repositório nem no chat.

## 1. Supabase (banco)

O OZ Analytics usa a mesma conta e organização **"OZ"** do app de agências, mas um **projeto
separado** (`oz-analytics`). Nunca usar o projeto `oz-agencia`: um projeto por produto.

### 1a. Criar o projeto `oz-analytics`

1. Em supabase.com, entrar e escolher a organização **OZ**.
2. **New project**.
3. **Project name:** `oz-analytics`.
4. **Database password:** clicar em **Generate a password**, copiar e guardar no seu gerenciador
   de senhas. Nunca mandar no chat nem pôr no repositório.
5. **Region:** South America (São Paulo).
6. **Security / Data API** (pode estar em "Advanced" ou "Security options"):
   - **Enable Data API:** marcado.
   - **Automatically expose new tables:** **desmarcado**.
   - **Enable automatic RLS:** marcado.
7. **Não** conectar ao GitHub agora.
8. **Create new project** e esperar ficar pronto (1 a 2 minutos).

### 1b. Criar as tabelas (migração)

1. No projeto `oz-analytics`: **SQL Editor → New query**.
2. Abrir no repositório `analytics/app/web/supabase/migracoes/0001_oz_analytics.sql`, copiar tudo,
   colar e clicar em **Run**. Resultado: "Success. No rows returned".
3. **New query** de novo, colar `0001_teste_visitante.sql` e **Run**. Resultado esperado nas
   mensagens: "OK: visitante sem conta não lê nenhuma tabela (9 tabelas conferidas)" e
   "OK: o visitante foi barrado ao tentar ler clientes". Se aparecer **FALHOU**, parar e mandar a
   mensagem para a IA.

### 1c. Endereço do banco (só para a Vercel)

1. No projeto: **Connect** (no topo) → **Transaction pooler** → copiar o endereço
   (`postgresql://postgres.xxxx:[YOUR-PASSWORD]@aws-…pooler.supabase.com:6543/postgres`).
2. Trocar `[YOUR-PASSWORD]` pela senha do passo 1a.4.
3. Esse endereço contém a senha: vai **só** na Vercel (passo 2), colado por você.

**Chaves do Supabase:** o OZ Analytics **não usa** a chave pública (`sb_publishable_…`) nem a
secreta (`sb_secret_…`); o app fala com o banco direto pelo servidor. A Data API fica ligada, mas
trancada (RLS em tudo, nenhuma regra que libere, nenhuma permissão para visitante).

## 2. Vercel (site) — conta criada

1. Em vercel.com: **Add New… → Project → Import Git Repository**.
2. Se o repositório `ovaltz/oz` não aparecer: **Adjust GitHub App Permissions** e liberar o acesso a ele.
3. Antes de clicar em Deploy, ajustar:
   - **Root Directory:** `analytics/app/web` (botão "Edit").
   - **Framework Preset:** Next.js (aparece sozinho).
   - **Environment Variables:** nome `DATABASE_URL`, valor = o endereço do passo 1.
4. **Deploy.** Leva 1 a 3 minutos.
5. O código do OZ Analytics ainda está no ramo `ccr-fcb91e2f-q8inlc` (não no `main`).
   Em **Settings → Git → Production Branch**, pôr `ccr-fcb91e2f-q8inlc` até o código ir para o `main`
   (ou fazer o primeiro teste pela prévia desse ramo, em **Deployments**).

## 3. Primeiro acesso no ar

1. Abrir o endereço que a Vercel mostrar (ex.: `oz-analytics.vercel.app`).
2. **Criar conta** da agência (você vira Dono).
3. Em **Equipe**, criar o **segundo acesso de Dono** ("… (reserva)", outro e-mail, senha guardada em outro lugar).
4. Seguir o roteiro `testes/roteiro-fase1-painel.md`.
5. No celular: abrir o endereço e "Adicionar à tela inicial".

## Se der erro

- Página com erro e, nos **Logs** da Vercel, "DATABASE_URL não configurado": faltou o passo 2.3
  (depois de adicionar, **Redeploy**).
- "password authentication failed": a senha no endereço está errada (passo 1.3).
- Mande à IA a mensagem de erro dos Logs (sem a senha).
