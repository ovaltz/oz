# Banco de dados

Postgres no formato do Supabase. Todas as regras de acesso moram aqui, não na interface.

```
banco/
  migracoes/0001_base.sql   tabelas, numeração, regras de acesso, funções
  testes/_apoio.sql         simula as peças do Supabase (auth.uid, papéis) no banco de teste
  testes/_ferramentas.sql   ferramentas de teste e o cenário com duas agências
  testes/t01...t09          um arquivo por assunto
  testar.sh                 cria um Postgres temporário, aplica tudo e roda os testes
```

## Rodar os testes

```
./testar.sh              # todos
./testar.sh t05          # só orçamentos
VERBOSO=1 ./testar.sh    # mostra cada verificação
```

Precisa de Postgres 15 ou mais novo instalado. O banco é temporário e some no fim.

## Conferir o banco no Supabase (de fora)

```
./conferir-supabase.sh
```

Usa só a chave pública e confere que um visitante sem conta não lê nem grava nada.
Rodar depois de toda migração aplicada no Supabase.

## Como as proteções funcionam (resumo)

| Proteção | Onde |
| --- | --- |
| Cada perfil vê só o que pode | Regras por linha (RLS) usando `perfil_em`, `ve_valores`, `ve_margem`, `ve_job` |
| Colunas sensíveis (plano, número, datas, status, total) | O usuário logado não tem permissão de escrever nelas; gatilhos reforçam |
| Datas com motivo, culpa e etiqueta para o cliente | Só pela função `alterar_data_job` |
| Status do job | Só pela função `mudar_status_job` |
| Histórico imutável | Gatilho recusa alterar, apagar e esvaziar, até para o administrador |
| Orçamento congelado | Gatilhos: fora do rascunho, nada no orçamento, itens ou custos muda |
| Margem escondida | Custo interno em tabela separada, só Dono e Financeiro |
| Cobranças | Atendimento só vê; ajustes sensíveis em cobrança emitida só o Dono (gatilho `cobranca_guarda`) |
| Aprovação | Funções públicas por token; banco guarda só o hash; decisão gravada não muda |
| Links do cliente | Visitante sem conta não lê nenhuma tabela; só as funções públicas, presas ao job do token |
| Arquivos | Tipo, tamanho, nome e caminho conferidos; pasta de orçamentos só para quem vê valores |

## Cuidados para migrações futuras

- O Supabase dá acesso total a toda tabela e função nova para `anon` e `authenticated`.
  **Toda migração nova precisa tirar esse acesso e dar só o necessário**, como no fim da `0001`.
- Toda regra nova vem com teste em `testes/`.

## Ainda falta (próximas etapas)

- Regras do armazenamento de arquivos do Supabase (bucket), que só dá para testar num projeto Supabase de verdade.
- Conferência do conteúdo real do arquivo (assinatura dos bytes) no servidor de upload.
- Conexão com o Google Drive (tokens ficam no servidor, nunca nestas tabelas).
- Convite de membros por e-mail.
- Aprovação de contrato pelo cliente.
