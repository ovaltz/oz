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

## O que conferir

| Passo | Resultado esperado |
| --- | --- |
| Abrir o app pela primeira vez | Lista com 4 clientes marcados "· exemplo". Frase "N clientes precisam de atenção". |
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
