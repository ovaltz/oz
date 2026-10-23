# Estado do projeto — App de gestão para agências

> Atualizado em: 2026-10-23 · por: Claude Code

## Onde estamos

**Banco de dados, primeira versão pronta e testada** (`banco/`). Ainda não há telas nem servidor.
O projeto mora provisoriamente na pasta `agencia/` do repositório `ovaltz/oz`.

## Pronto

- Escopo refeito a partir do resumo da conversa anterior (`docs/escopo.md`).
- Regras do projeto (`AGENTS.md`) e estrutura de documentos.
- **Banco** (`banco/migracoes/0001_base.sql`), feito para Postgres no Supabase:
  - agências, membros e os 5 perfis; clientes, jobs, equipe do job, histórico;
  - numeração automática: cliente `0001`, job `0001-0001`, `ORC-0001-0001` (com versão), `CTR-0001`;
  - datas com motivo e culpa obrigatórios; histórico que ninguém altera;
  - orçamentos com itens e custo interno separado (margem só para Dono e Financeiro), congelados ao enviar;
  - aprovação em etapas (em sequência ou em paralelo) por link, registrando nome, data, versão, IP e navegador;
  - link de acompanhamento do job para o cliente, com a marca da agência e sem nada interno;
  - arquivos com tipo, tamanho, nome e caminho validados; contratos, cobranças, tabela de serviços, valor/hora.
- **Os 6 problemas de segurança corrigidos**, cada um com testes que tentam burlar a proteção.
- **142 verificações automáticas passando** (`banco/testar.sh`).
- **Protótipo navegável das 6 telas**, no mesmo visual do OZ Analytics (aguarda o OK do dono):
  https://claude.ai/artifact/63hyqrrg7Ek8UdLn8kpHhy (privado). Telas: Hoje, Esteira, Job,
  Clientes, Financeiro e a página de aprovação que o cliente vê (com a marca da agência).

## Pela metade

- Nada.

## Próximo passo

Dono revisa o protótipo. Depois: criar o projeto no Supabase, as regras do armazenamento de
arquivos e começar as telas de verdade (Next.js, como o OZ Analytics).

## Dúvidas para o dono

1. **Supabase** como banco e hospedagem do servidor (proposta; ver `docs/decisoes.md`). Aprova?
2. Colunas da Esteira: Entrada, Briefing, Produção, Aprovação, Ajustes, Entregue, Cancelado. Servem?
3. A Criação (e o freelancer) pode mudar o status do próprio job (mover na Esteira)? Hoje pode.
4. O cliente vê na linha do tempo quando a data de entrega muda (sem motivo nem culpa). Pode?
5. Atendimento não vê cobranças (só Dono e Financeiro). Correto?
6. Segundo contrato do mesmo cliente: `CTR-0001-02`. Pode ser assim?
7. Nomes dos planos (hoje provisórios: teste, essencial, profissional).
8. O diagnóstico inicial citava 6 problemas de segurança e o resumo só descreve 4.
   Os itens 5 e 6 do anexo do escopo foram deduzidos. Confirmar.
9. Nome do produto e tipo de agência para o teste (por projeto ou recorrente).
   No protótipo o nome provisório é "oz agência".
10. Mesma pilha do OZ Analytics (Next.js + TypeScript, Vercel + Supabase), para os dois
    produtos dividirem visual, login e, no futuro, o conector entre eles. Aprova?
