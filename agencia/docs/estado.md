# Estado do projeto — App de gestão para agências

> Atualizado em: 2026-10-23 · por: Claude Code

## Onde estamos

**Site funcionando com dados de exemplo** (`app/`), em cima do banco já pronto e testado (`banco/`).
Ainda não está ligado ao Supabase: nada é gravado e não há login.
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
- **156 verificações automáticas passando** (`banco/testar.sh`), incluindo as respostas do dono de 23/10
  (etiqueta na mudança de data, cobranças vistas pelo Atendimento com ajustes só pelo Dono, planos).
- **Protótipo navegável das 6 telas**, no mesmo visual do OZ Analytics (aprovado):
  https://claude.ai/artifact/63hyqrrg7Ek8UdLn8kpHhy (privado). Telas: Hoje, Esteira, Job,
  Clientes, Financeiro e a página de aprovação que o cliente vê (com a marca da agência).
- **Site** (`app/`, Next.js 16.4.2, mesma estrutura do OZ Analytics):
  - `app/core`: prazos, esteira, "o que fazer agora", prazos do mês por culpa, calculadora de
    preço, permissões (espelho do banco), agência de exemplo; resumo pela linha de comando.
  - `app/web`: as 6 telas do protótipo funcionando, com "Ver como" para trocar de perfil;
    formulário de mudar data com motivo, culpa e etiqueta; página de aprovação do cliente.
  - 15 testes (11 núcleo + 4 site), build sem erros, `npm audit` limpo; conferido no navegador
    (computador e celular). Roteiro manual: `docs/testes/roteiro-site-fase1.md`.

## Pela metade

- **Supabase:** projeto `oz-agencia` criado pelo dono (São Paulo, tabelas não expostas
  automaticamente, RLS automático ligado). Falta confirmar que o banco (`0001_base.sql`) foi
  colado no SQL Editor (conferência: 18 tabelas). O ambiente da IA ainda não alcança
  `*.supabase.co` (rede bloqueada); o dono precisa liberar o domínio nas configurações.
- **Segurança:** a chave secreta foi colada no chat em 23/10; o dono deve apagá-la no Supabase
  (Project Settings → API Keys) e criar outra só na hora de publicar, direto na Vercel.

## Próximo passo

Ligar o site ao Supabase: o dono cria a conta e o projeto (a IA passa o passo a passo), a IA
aplica o banco, liga o login e passa a gravar mudança de data, status e aprovação. Depois:
regras do armazenamento de arquivos e conexão com o Google Drive.

## Dúvidas para o dono

1. Ajustes de cobrança que só o Dono faz: cancelar, mudar valor ou vencimento de cobrança já
   emitida, desfazer pagamento. Falta algum? Algum sobra?
2. O diagnóstico inicial citava 6 problemas de segurança e o resumo só descreve 4.
   Os itens 5 e 6 do anexo do escopo foram deduzidos. Confirmar.
3. Nome definitivo do produto (provisório: "oz agência") e tipo de agência para o teste (por projeto ou recorrente).
