# Roteiro — Banco de dados (fase 1)

Esta fase não tem tela; quem testa é o script automático. O que ele prova, em palavras simples:

| Teste | O que prova |
| --- | --- |
| t01 | Ninguém da agência consegue mudar o próprio plano nem a numeração. |
| t02 | Só o Dono mexe na equipe; a agência nunca fica sem Dono; freelancer vencido não vê nada. |
| t03 | Numeração certa (0001, 0001-0001, ORC, CTR) e número que nunca muda. |
| t04 | Data só muda com motivo e culpa; histórico ninguém edita nem apaga. |
| t05 | Orçamento enviado ou aprovado não muda; Atendimento e Criação não veem margem. |
| t06 | Aprovação respeita a ordem das etapas e registra nome, data, versão e IP, sem volta. |
| t07 | O link do cliente abre só o job dele e não mostra nada interno. |
| t08 | Arquivo perigoso ou grande demais é recusado; Criação não vê o PDF do orçamento. |
| t09 | Cada perfil vê só o que pode; uma agência nunca vê a outra. |
| t10 | Cobranças: Financeiro emite e marca paga; cancelar ou mudar valor emitido só o Dono. |

Para rodar (num computador com Postgres instalado): `agencia/banco/testar.sh`.
Resultado esperado: a última linha diz "Tudo certo: N verificações passaram."
