# Roteiro — Site com dados de exemplo (fase 1)

Para abrir: dentro de `agencia/app`, rode `npm install` (uma vez) e `npm run dev`, e abra
http://localhost:3000 no navegador. Ou peça para a IA publicar uma versão de teste.

| # | Faça | Resultado esperado |
| --- | --- | --- |
| 1 | Abra a tela **Hoje** | "Bom dia, Valter. 4 coisas precisam de você hoje." O primeiro aviso é laranja: Posts de novembro atrasado. |
| 2 | Clique em **Abrir job** no aviso azul (aprovação parada) | Abre o job 0001-0007, Campanha de verão, com Carla (aprovou, com IP) e Paula (esperando). |
| 3 | No job, em **Mudar uma data**, escolha uma nova data de entrega e clique em **Salvar no histórico** | Aparecem três avisos: falta motivo, de quem foi e a etiqueta. |
| 4 | Preencha o motivo, escolha **Cliente** e a etiqueta **Aprovação**, e salve | Mensagem verde "Pronto". (Ainda não grava.) |
| 5 | Clique em **Ver como o cliente vê** | Página clara com a marca "Estúdio Exemplo". Na linha do tempo, a mudança de data aparece com a etiqueta "ajustes", sem motivo nem culpa. |
| 6 | Na página do cliente, clique em **Pedir ajustes** sem escrever nada | Pede para contar o que precisa mudar. |
| 7 | Clique em **Aprovar Key visual v2** | Agradece e explica o que foi registrado. |
| 8 | Volte, abra a **Esteira** | 6 colunas; o card atrasado é laranja, o da aprovação parada é azul. |
| 9 | No topo, **Ver como → Marina · Criação** | Some a aba Financeiro; Hoje e Esteira mostram só os jobs da Marina. |
| 10 | Como Marina, abra o job **Folder de tratamentos** pela barra do navegador: `/jobs/cs-3` | "Você não está neste job." |
| 11 | **Ver como → Ana · Atendimento**, abra **Financeiro** | Vê orçamentos e cobranças, sem margem; aviso "quem mexe é o Dono ou o Financeiro". |
| 12 | **Ver como → Carlos · Financeiro** | Vê a margem; aviso "cancelar ou mudar valor de cobrança emitida: só o Dono". |
| 13 | Abra o site no celular (ou estreite a janela) | Tudo empilha; tabelas largas rolam dentro da caixa. |
