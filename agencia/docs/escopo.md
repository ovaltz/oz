# Escopo — App de gestão para agências

> Refeito em 2026-10-23 a partir do resumo da conversa anterior com o Valter.
> O documento original não estava no repositório; se algo divergir, vale o que o Valter disser.

## 1. Visão geral

Pequenas agências usam Asana, Runrun, planilhas, WhatsApp e e-mail ao mesmo tempo, e
perdem informação no caminho. Este app centraliza tudo de um job num só lugar, com foco em
**simplicidade e usabilidade**.

- **Um único objeto: o Job.** Não existe projeto/tarefa/subtarefa.
- **Telas:** Hoje, Esteira, Job, Clientes, Financeiro.
- **O cliente não tem conta.** Acessa por links públicos (briefing, aprovação, orçamento,
  contrato, linha do tempo), sempre com a marca da agência.
- **Plataforma:** web, funciona em Mac e Windows pelo navegador.

## 2. Perfis e permissões

O bloqueio fica **no banco de dados** (regras de acesso por linha), não só na interface.
Esconder um botão não é proteção.

| Perfil | Pode | Não pode |
| --- | --- | --- |
| Dono | Tudo, inclusive plano da assinatura e margens. | — |
| Atendimento | Clientes, jobs, orçamentos, prazos; vê cobranças. | Ver margem e custo interno; criar ou mexer em cobranças. |
| Financeiro | Orçamentos, contratos, cobranças, relatórios. | Alterar plano; cancelar ou mudar valor de cobrança emitida (só Dono). |
| Criação / Produção | Só os jobs em que está escalado. | Ver qualquer valor. |
| Freelancer | Como Criação, com acesso que expira numa data. | Ver valores; acessar depois do fim. |

## 3. Job, numeração, datas e histórico

**Numeração**
- Cliente: sequencial único na agência (`0001`, `0002`...).
- Job: sequencial por cliente (`0001-0001`, `0001-0002`...).
- Orçamento: `ORC-<cliente>-<job>` (ex.: `ORC-0003-0007`). Contrato: `CTR-<cliente>` (ex.: `CTR-0003`).
- O nome da campanha pode ser editado; o número nunca muda.
- A numeração é gerada pelo banco, sem buracos nem repetição mesmo com duas pessoas criando ao mesmo tempo.

**Datas rastreadas:** chegada, início previsto, início real, entrega prevista, entrega real.

**Mudança de data** exige:
- motivo (texto obrigatório);
- culpa: **cliente**, **agência** ou **externo** (interno);
- etiqueta que o cliente vê: briefing, ajustes, aprovação, material, produção ou terceiros.

**Histórico:** toda mudança fica registrada (quem, quando, antes, depois, motivo).
Ninguém edita nem apaga o histórico, nem o Dono.

## 4. Briefing e aprovação

- Briefing preenchido pela agência ou pelo cliente via link público.
- **Aprovação em etapas:** um job pode ter vários aprovadores, em sequência ou em paralelo.
- Cada aprovação registra **autor, data/hora, versão aprovada e IP**. O registro não muda depois.
- **Linha do tempo visível ao cliente:** o que já foi feito, o que está esperando ele e o que vem depois.
- Páginas do cliente com logo, cores e endereço da agência. E-mails saem com o nome da agência.

## 5. Orçamentos e calculadora

- Três formas de chegar no preço: **por horas** (horas × valor/hora por função),
  **tabela de serviços** da agência, ou **histórico** (jobs parecidos anteriores).
- Orçamento gera PDF bem diagramado com a marca da agência e vai ao cliente por link.
- **Orçamento aprovado é congelado.** Para mudar, cria-se uma nova versão (que precisa de nova aprovação).
  A versão aprovada continua guardada.
- Margem e custo interno só para Dono (e Financeiro).

## 6. Financeiro (beta)

Nesta versão o app **não recebe dinheiro**. Ele organiza:
- enviar orçamentos e contratos;
- registrar aprovação;
- registrar cobranças (emitida, paga, atrasada) feitas fora do app.

## 7. Arquivos e Google Drive

- **No app:** só o que é leve: referências, prévias (imagens), links.
- **No Drive da agência:** arquivos pesados e entregas.
- O app cria e mantém a estrutura de pastas sozinho:
  `Cliente > Job > Briefing / Referências / Prévias / Entregas / Orçamentos`.
- Upload para essas pastas **só pelo app**, para manter permissões e organização.
- O designer trabalha livre no Drive e sobe pelo app só a versão final.
- Integração com acesso restrito (`drive.file`): o app só enxerga os arquivos que ele mesmo criou.
- Validação de arquivo no servidor: tipo real (não só a extensão), tamanho máximo, nome limpo.

## 8. Decisões em aberto

| Assunto | Situação |
| --- | --- |
| Nome do produto | A definir. |
| Tipo de agência para o teste | Por projeto ou com clientes recorrentes? |
| Capacidade da equipe (horas disponíveis, carga) | Fica para depois. |
| Ferramentas técnicas (banco, hospedagem) | A propor junto com o schema. |

## Anexo: problemas de segurança do schema antigo (a corrigir)

Do diagnóstico inicial das anotações de debate com outra IA:
1. Plano da assinatura podia ser alterado por quem não é Dono (ganhar plano pago de graça).
2. Orçamento aprovado podia ser editado depois da aprovação.
3. Arquivos sem validação de tipo e tamanho no servidor.
4. Regras de acesso frouxas: perfis enxergando valores que não deviam.
5. Histórico e registros de aprovação passíveis de edição.
6. Links públicos sem escopo limitado (um link podia abrir mais do que o job dele).

> Os itens 5 e 6 foram deduzidos do resumo ("policies frouxas"); confirmar com o Valter.

Todos os 6 estão corrigidos e testados no banco (`banco/testes/`, ver `banco/README.md`).
