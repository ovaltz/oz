# Roteiro de teste manual — Fase 1 · clientes, importação e painel

## Como abrir (no PC, uma vez)

1. Instale o Node.js 22 (nodejs.org, botão "LTS").
2. Abra o terminal na pasta `analytics/app` do repositório e rode `npm install` (só na primeira vez).
3. Rode `npm run dev` e abra http://localhost:3000 no navegador.

Os dados ficam na pasta `analytics/app/web/.dados/` do seu PC (não vão para o repositório).
Para começar do zero, apague essa pasta com o app fechado.

## Planilha para testar

Use `analytics/app/core/exemplos/meta-exemplo.csv` (inventada). Se quiser testar com uma sua:
no Gerenciador de Anúncios, escolha o período, **Detalhamento → Por tempo → Dia** e exporte como CSV.
Não coloque planilhas reais no repositório.

## Primeiro acesso

| Passo | Resultado esperado |
| --- | --- |
| Abrir o app | Vai para "Entrar". |
| "Criar conta": agência, seu nome, e-mail, senha (10+ caracteres) duas vezes | Entra direto, com 4 clientes de exemplo. Seu nome e "Sair" no canto. |
| Repetir a senha diferente | "As duas senhas não são iguais." e o resto continua preenchido. |

## O que conferir

| Passo | Resultado esperado |
| --- | --- |
| Depois de criar a conta | Lista com 4 clientes marcados "· exemplo". Frase "N clientes precisam de atenção". |
| Olhar a ordem | Quem está fora da meta (laranja) primeiro; "Tudo certo" no fim. |
| "+ Cliente" | Formulário: nome, objetivo (4 cartões), meta e, para Vender, margem. A legenda da meta muda conforme o objetivo. |
| Pôr margem 150 e criar | Aviso "A margem fica entre 1% e 100%." e **o que você digitou continua lá**. |
| Margem 35, meta 3,5, criar | Vai para "Importar planilha" com "Cliente criado". |
| Escolher a planilha de exemplo e "Importar" | "56 linhas importadas, de 01/10/2026 a 14/10/2026" e as colunas reconhecidas em português. |
| Importar a mesma planilha de novo | "…56 linhas de dias que já existiam foram atualizadas" (não soma em dobro). |
| "Ver o painel" | Período "08/10 a 14/10" no topo, resumo com lucro, ROAS 3,57 "Dentro da meta", alertas e ranking. |
| "Editar" | Muda objetivo/meta/margem e o painel acompanha. "Apagar" remove o cliente. |
| Lista de clientes | O novo cliente aparece; cliente sem planilha mostra "Importar a primeira planilha →". |
| No celular (mesma rede) ou estreitando a janela | Tudo em uma coluna, sem rolar para o lado. |
| Instalar | No Chrome do PC: ícone de instalar na barra de endereço. No celular: "Adicionar à tela inicial". Abre com ícone próprio, sem a barra do navegador. |

## Relatório do mês (o que o cliente recebe)

| Passo | Resultado esperado |
| --- | --- |
| Menu "Agência": nome e logo (PNG/JPG/WEBP até 500 KB) | "Salvo." e o logo aparece. |
| Num cliente, "Editar" → Logo do cliente | "Logo salvo." |
| No painel do cliente, "Relatório do mês" | Escolhe sozinho o último mês fechado; o mês em andamento aparece marcado "(em andamento)". |
| Escrever o comentário | A prévia à direita mostra o comentário na hora, com o nome da agência. |
| Mês com poucos dias de dados | Aviso laranja "Este mês tem dados de só N dias". |
| "Enviar para o cliente" | Caixa verde com o link, "Copiar link", "Enviar no WhatsApp", "Enviar por e-mail", "Abrir como o cliente vê". |
| Abrir o link numa janela anônima | OnePage com os dois logos, mês, resumo, comentário, criativos em destaque, resultados e criativos do mês. Sem o menu da agência. |
| Abrir o link no celular | Tudo em uma coluna, sem rolar para o lado. |
| "Baixar PDF" na página do cliente | Abre a impressão do navegador; escolher "Salvar como PDF". O botão não aparece no PDF. |
| Enviar o relatório de outro mês | O link passa a mostrar o novo (só o último). |
| "Relatórios enviados" → "Abrir / Baixar PDF" | Abre o relatório antigo exatamente como foi enviado. |
| Reimportar a planilha com outros números | O relatório já enviado não muda. |
| "Trocar link" | O link antigo mostra "página não encontrada"; o novo funciona. |

## Equipe e acesso

| Passo | Resultado esperado |
| --- | --- |
| Menu "Equipe" → Acesso "Só vê" → "Gerar link de convite" | Aparece o link com "Copiar". |
| Abrir o link numa janela anônima e criar o acesso | Entra na sua agência. Não aparecem "+ Cliente", "Editar", "Importar", "Equipe" nem "Agência". |
| Nessa janela, digitar o endereço `/clientes/novo` | Tela "Sem permissão". |
| Abrir o mesmo link de convite de novo | "Link inválido ou vencido" (vale uma vez só). |
| "Sair" e tentar abrir a lista de clientes | Volta para "Entrar". |
| Errar a senha 5 vezes | "Muitas tentativas. Espere 15 minutos…" (mesmo acertando na sexta). |
| Equipe → "Link de nova senha" de alguém → abrir e trocar | A pessoa entra com a senha nova; a antiga não funciona mais. |
| Mudar seu próprio papel de Dono para outro (sendo o único dono) | "A agência precisa de pelo menos um dono." |
| A página do cliente (link do relatório) | Continua abrindo sem login. |
