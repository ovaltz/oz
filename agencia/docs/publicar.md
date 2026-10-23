# Publicar o site (Vercel + Supabase)

Faça uma vez. Depois, todo envio para o GitHub publica sozinho.

## 1. Banco: colar a migração dos convites

No Supabase (`oz-agencia`) → **SQL Editor** → **New query**, cole o arquivo
`agencia/banco/migracoes/0002_convites.sql` (no GitHub: botão **Copy raw file**) e clique em **Run**.
Esperado: "Success. No rows returned".

## 2. Vercel

1. Entre em **vercel.com** com a conta do GitHub (**Continue with GitHub**).
2. **Add New… → Project** → escolha o repositório **ovaltz/oz** → **Import**.
   Se ele não aparecer, clique em **Adjust GitHub App Permissions** e libere o repositório.
3. Em **Root Directory**, clique em **Edit** e escolha **`agencia/app/web`**.
   (O resto a Vercel lê do arquivo `vercel.json` que já está lá.)
4. Abra **Environment Variables** e adicione as duas (são públicas):

   | Name | Value |
   | --- | --- |
   | `NEXT_PUBLIC_SUPABASE_URL` | `https://amynbltsbbuzyferhjne.supabase.co` |
   | `NEXT_PUBLIC_SUPABASE_PUBLISHABLE_KEY` | `sb_publishable_kYjEkGhi2mjLq4UnWgyb-g_9CRNbY-P` |

   **Não** precisa da chave secreta: o site não usa.
5. Em **Branch**, se perguntar, use `claude/awesome-hopper-zr07du` (é onde o código está por enquanto).
   Depois de publicar: **Settings → Git → Production Branch**.
6. Clique em **Deploy**. Leva uns 2 minutos. No fim aparece o endereço, algo como
   `https://oz-xxxx.vercel.app`.

## 3. Supabase: avisar o endereço do site

No Supabase → **Authentication → URL Configuration**:

- **Site URL:** o endereço da Vercel (ex.: `https://oz-xxxx.vercel.app`).
- **Redirect URLs → Add URL:** `https://oz-xxxx.vercel.app/**` e `http://localhost:3000/**`.

Sem isso, o link do e-mail não volta para o site.

## 4. Testar

Roteiro em `docs/testes/roteiro-site-fase2.md`.

## Sobre os e-mails

O Supabase manda os e-mails de entrada por conta própria, mas com limite baixo (poucos por hora)
e, pelo que a IA sabe, só para pessoas da organização do Supabase. Para convidar a equipe de
verdade vai ser preciso ligar um serviço de e-mail próprio (ex.: Resend, que tem plano grátis).
A IA confere e passa o passo a passo quando chegar a hora.
