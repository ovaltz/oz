# 2026-10-23 — Estrutura do projeto e escopo

## Feito
- Conversa sobre o app de gestão para agências trazida para o repositório `ovaltz/oz`.
- Escopo refeito a partir do resumo da conversa anterior (`docs/escopo.md`); o original não estava no repositório.
- Projeto separado na pasta `agencia/`, com regras (`AGENTS.md`) e documentos próprios.

## Decisões
- Projeto à parte do OZ Studio e do OZ Analytics; documentos próprios para não misturar.

## Bugs
- Nenhum.

## Próximo passo
- O dono escolhe: schema do banco (recomendado), protótipo, plano por fases ou decisões em aberto.

---

## Continuação: banco de dados

### Feito
- Banco completo da primeira versão (`banco/migracoes/0001_base.sql`) com regras de acesso por perfil.
- 9 arquivos de teste, 142 verificações, todas passando (`banco/testar.sh`).
- Os 6 problemas de segurança do schema antigo corrigidos, cada um com teste.

### Decisões
- Postgres no formato do Supabase (proposta, aguarda OK do dono). Detalhes em `decisoes.md`.

### Bugs
- Nenhum no banco. Três testes estavam escritos errado e foram corrigidos; num deles o
  próprio banco barrou um atalho do teste, o que confirmou a proteção.

### Próximo passo
- Dono responde as dúvidas em `estado.md`; sugestão: protótipo navegável das telas.

---

## Continuação: protótipo

- Protótipo navegável das 6 telas no visual do OZ Analytics: https://claude.ai/artifact/63hyqrrg7Ek8UdLn8kpHhy
- Aguarda revisão do dono.

---

## Continuação: respostas do dono

- Esteira aprovada; Criação move o próprio job; `CTR-0001-02` aprovado.
- Mudança de data: o cliente vê, com etiqueta simples (briefing, ajustes, aprovação, material,
  produção, terceiros). Etiqueta obrigatória; motivo e culpa seguem internos.
- Cobranças: Atendimento vê; ajustes sensíveis em cobrança emitida só pelo Dono.
- Planos: básico, essencial, profissional.
- Banco e testes atualizados (156 verificações); protótipo mostra a etiqueta.
- Terceiro plano renomeado para PRO.

---

## Continuação: site com dados de exemplo

- `agencia/app/core` (sem tela) e `agencia/app/web` (Next.js), no modelo do OZ Analytics.
- 6 telas funcionando com a agência de exemplo; "Ver como" para conferir cada perfil.
- 15 testes, build OK, sem falhas de segurança nas bibliotecas; conferido no navegador.
- Achado na conferência: a Esteira cortava a última coluna e as datas quebravam linha nos
  cards; corrigido. Um erro 500 durante o teste era de um servidor antigo ainda rodando, não do código.
- Próximo: Supabase (precisa do dono criar a conta).

---

## Continuação: Supabase

- Projeto `oz-agencia` criado pelo dono; banco aplicado e conferido de fora (27 verificações).
- Site ligado: login por e-mail, criar agência, clientes, jobs, mudar data e etapa no banco.
- A chave secreta foi colada no chat; pedido ao dono para apagá-la.
- Próximo: publicar na Vercel para testar o login de verdade.

---

## Continuação: adiantando sem o dono

- Convites (migração 0002 + tela Equipe), orçamentos, aprovações e cobranças reais.
- Página do cliente lê o banco; a decisão sai do navegador do cliente (IP certo).
- Passo a passo de publicação (`docs/publicar.md`) e roteiro de teste da fase 2.
- Achados na conferência: cumprimento "Olá, Dra.." (corrigido com primeiroNome) e cobrança
  avulsa sem cliente quebraria o Financeiro (corrigido antes de publicar).
