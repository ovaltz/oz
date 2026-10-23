# Estado do projeto — App de gestão para agências

> Atualizado em: 2026-10-23 · por: Claude Code

## Onde estamos

**Site ligado ao Supabase** (`app/`): entrar pelo e-mail, criar a agência, convidar a equipe,
clientes, jobs, datas e etapas, orçamentos, aprovações pelo link do cliente e cobranças, tudo
gravando no banco. A agência de exemplo continua disponível sem login.
Falta publicar na internet (Vercel) para o dono testar o login de verdade.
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
- **Supabase no ar:** projeto `oz-agencia` (São Paulo) com o banco `0001_base.sql` aplicado
  pelo dono em 23/10. Conferido de fora, só com a chave pública (`banco/conferir-supabase.sh`,
  27 verificações): visitante não lê nenhuma tabela, não cria nada, não chama funções internas,
  e link inventado dá "Link inválido".
- **Site** (`app/`, Next.js 16.4.2, mesma estrutura do OZ Analytics):
  - `app/core`: prazos, esteira, "o que fazer agora", prazos do mês por culpa, calculadora de
    preço, permissões (espelho do banco), agência de exemplo; resumo pela linha de comando.
  - `app/web`: as 6 telas do protótipo funcionando, com "Ver como" para trocar de perfil;
    formulário de mudar data com motivo, culpa e etiqueta; página de aprovação do cliente.
  - 15 testes (11 núcleo + 4 site), build sem erros, `npm audit` limpo; conferido no navegador
    (computador e celular). Roteiro manual: `docs/testes/roteiro-site-fase1.md`.
- **Site + Supabase** (23/10): login por link no e-mail (`/entrar`), criar agência (`/comecar`),
  novo cliente, novo job (`/jobs/novo`), mudar data (motivo, culpa, etiqueta) e etapa gravando
  pelas funções do banco. `proxy.ts` renova a sessão e manda quem não entrou para `/entrar`.
  Leitura real de clientes, jobs, equipe e histórico (a Criação recebe só os jobs dela, pelo banco).
  19 testes; conferido no navegador o que dá sem e-mail (redirecionamentos, exemplo, link falso).
  **Não testado ainda:** receber o e-mail e entrar de verdade (precisa do site publicado).
- **Equipe, orçamentos, aprovações e cobranças reais** (23/10): convites por e-mail
  (migração 0002, 16 verificações; 174 no banco), tela Equipe, escalar no job; editor de
  orçamento com custo e cálculo por horas; pedir aprovação com etapas e links (copiar, e-mail,
  WhatsApp); página do cliente lendo o banco, decisão gravada pelo navegador do cliente;
  registrar e mudar cobranças. 22 testes no site e núcleo. Passo a passo de publicação em
  `docs/publicar.md`; `app/web/vercel.json` já configura a Vercel.

## Pela metade

- **Migração 0002 (convites)** pronta e testada; falta o dono colar no SQL Editor do Supabase.
- **Segurança:** a chave secreta foi colada no chat em 23/10; o dono deve apagá-la no Supabase
  (Project Settings → API Keys) e criar outra só na hora de publicar, direto na Vercel.

## Próximo passo

1. Dono segue `docs/publicar.md`: colar a migração 0002, publicar na Vercel, pôr o endereço
   do site no Supabase.
2. Dono testa com `docs/testes/roteiro-site-fase2.md`.
3. Depois: e-mail próprio (Resend) para convidar a equipe; arquivos (Supabase Storage +
   Google Drive); PDF do orçamento; link de acompanhamento do job para o cliente;
   conector com o OZ Analytics.

## Dúvidas para o dono

1. Ajustes de cobrança que só o Dono faz: cancelar, mudar valor ou vencimento de cobrança já
   emitida, desfazer pagamento. Falta algum? Algum sobra?
2. O diagnóstico inicial citava 6 problemas de segurança e o resumo só descreve 4.
   Os itens 5 e 6 do anexo do escopo foram deduzidos. Confirmar.
3. Nome definitivo do produto (provisório: "oz agência") e tipo de agência para o teste (por projeto ou recorrente).
