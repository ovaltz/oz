# Pôr o OZ Analytics no ar (Vercel + Supabase)

Passo a passo para o dono. Nenhuma senha ou endereço de banco entra no repositório nem no chat.

## 1. Supabase (banco) — feito: projeto novo, só do OZ Analytics

1. No projeto do Supabase, clicar em **Connect** (topo da página).
2. Na lista, escolher **Transaction pooler** e copiar o endereço
   (`postgresql://postgres.xxxx:[YOUR-PASSWORD]@aws-…pooler.supabase.com:6543/postgres`).
3. Trocar `[YOUR-PASSWORD]` pela senha do banco (a que foi definida ao criar o projeto;
   se esqueceu: Project Settings → Database → Reset database password).
4. Guardar esse endereço completo num lugar seguro (gerenciador de senhas). Ele é a chave do banco.

As tabelas são criadas sozinhas na primeira vez que o app abre.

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
