# Decisões — App de gestão para agências

Formato: data · decisão · motivo. A mais nova no topo.
Decisão de produto é do dono; a IA registra.

## 2026-10-23 — Projeto separado, com documentos próprios

- O app fica na pasta `agencia/` do repositório `ovaltz/oz` por enquanto; vai para um
  repositório próprio quando ganhar nome.
- Segue as mesmas regras de trabalho do OZ Studio, mas com documentos próprios
  (`agencia/AGENTS.md`, `agencia/docs/`), para não misturar.
- É um produto à parte do OZ Vídeo e do OZ Design, assim como o OZ Analytics.
  Os produtos vão conversar entre si no futuro, mas cada um é independente.

**Por quê:** evitar que decisões, bugs e histórico de produtos diferentes se confundam.

## Antes de 2026-10-23 — Requisitos fechados na conversa anterior (chat)

- **Um único objeto: o Job.** Telas: Hoje, Esteira, Job, Clientes, Financeiro.
- **Cliente sem conta**, acessa por links públicos com a marca da agência.
- **Perfis:** Dono, Atendimento, Financeiro, Criação/Produção, Freelancer (temporário).
  Bloqueio no banco, não na interface.
- **Numeração:** cliente `0001`; job `0001-0001`; orçamento `ORC-0003-0007`; contrato `CTR-0003`.
  Nome da campanha editável, número imutável.
- **Datas:** chegada, início previsto/real, entrega prevista/real. Mudança exige motivo e
  culpa (cliente/agência/externo). Histórico nunca editado.
- **Financeiro beta:** orçamentos, contratos, aprovação e registro de cobrança; não recebe dinheiro.
- **Arquivos:** leves no app; pesados no Google Drive da agência, com pastas criadas pelo app
  (`Cliente > Job > Briefing/Referências/Prévias/Entregas/Orçamentos`), upload só pelo app,
  acesso `drive.file`.
- **Plataforma:** web (Mac e Windows pelo navegador).

**Por quê:** simplicidade (um objeto só), segurança (bloqueio no banco) e organização
automática dos arquivos sem tirar a liberdade do designer no Drive.
