# Roteiro — Site no ar com Supabase (fase 2)

Antes: seguir `docs/publicar.md` (migração 0002, Vercel, endereço no Supabase).

| # | Faça | Resultado esperado |
| --- | --- | --- |
| 1 | Abra o endereço da Vercel | Tela "Entrar". |
| 2 | Digite o seu e-mail e clique em **Mandar link para entrar** | "Pronto. Abra o seu e-mail." |
| 3 | Abra o e-mail **no mesmo navegador** e clique no link | Cai em "Vamos criar a sua agência." |
| 4 | Preencha o nome da agência e o seu nome | Abre a tela Hoje: "Nada urgente hoje." |
| 5 | **Clientes** → crie um cliente | Recebe o número 0001. |
| 6 | **+ Job** → escolha o cliente, dê nome e entrega | Abre o job 0001-0001. |
| 7 | No job, mude a etapa para **Produção** | Aparece no histórico e na Esteira. |
| 8 | Mude a entrega prevista (motivo, culpa, etiqueta) | Fica no histórico com tudo. |
| 9 | **+ Orçamento** → adicione 2 itens (um com custo) | Total e margem aparecem. |
| 10 | **Gerar links de aprovação** com o seu próprio nome | Aparece o link, com Copiar / e-mail / WhatsApp. |
| 11 | Abra o link numa **janela anônima** | Página clara com o nome da agência e o orçamento, sem custo nem margem. |
| 12 | Clique em **Aprovar** | Agradece. No job: aprovado, com data, IP e navegador. |
| 13 | Tente adicionar item no orçamento aprovado | Não aparece a opção; "Criar versão 2" aparece. |
| 14 | **Financeiro** → registre uma cobrança e marque como paga | Aparece paga, com a data. |
| 15 | **Equipe** → convide alguém (perfil Criação) | Aparece em "Convites esperando". |
