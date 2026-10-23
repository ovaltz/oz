#!/usr/bin/env bash
# Confere, de fora e sem conta (só com a chave pública), que o banco no Supabase
# não deixa um visitante ler nada nem chamar funções internas.
#   ./conferir-supabase.sh
set -uo pipefail
U="${SUPABASE_URL:-https://amynbltsbbuzyferhjne.supabase.co}"
K="${SUPABASE_PUBLISHABLE_KEY:-sb_publishable_kYjEkGhi2mjLq4UnWgyb-g_9CRNbY-P}"
Z=00000000-0000-0000-0000-000000000000
falhas=0

espera() { # descrição, trecho esperado, método, caminho, corpo
  local r
  r="$(curl -sS -m 20 -X "$3" "$U/rest/v1/$4" -H "apikey: $K" -H "Content-Type: application/json" ${5:+-d "$5"})"
  if [[ "$r" == *"$2"* ]]; then echo "ok     $1"; else echo "FALHOU $1 → $r"; falhas=$((falhas + 1)); fi
}

for t in agencias membros clientes jobs job_equipe job_historico tabela_servicos valores_hora orcamentos \
         orcamento_itens orcamento_itens_custo contratos cobrancas aprovacao_rodadas aprovacao_etapas links_job arquivos drive_pastas convites; do
  espera "visitante não lê $t" "permission denied" GET "$t?select=*&limit=1"
done
espera "visitante não cria agência" "permission denied" POST agencias '{"nome":"Invasora","plano":"pro"}'
espera "link inventado não abre o acompanhamento" "Link inválido" POST rpc/ver_job_publico '{"p_token":"inventado"}'
espera "link inventado não abre a aprovação" "Link inválido" POST rpc/ver_aprovacao '{"p_token":"inventado"}'
espera "link inventado não aprova nada" "Link inválido" POST rpc/decidir_aprovacao '{"p_token":"inventado","p_decisao":"aprovada","p_nome":"Hacker"}'
espera "visitante não escreve no histórico" "permission denied" POST rpc/registrar_historico "{\"p_job\":\"$Z\",\"p_tipo\":\"data\",\"p_campo\":\"x\",\"p_antes\":\"a\",\"p_depois\":\"b\"}"
espera "visitante não cria agência pela função" "permission denied" POST rpc/criar_agencia '{"p_nome":"X","p_nome_dono":"X"}'
espera "visitante não muda datas" "permission denied" POST rpc/alterar_data_job "{\"p_job\":\"$Z\",\"p_campo\":\"entrega_prevista\",\"p_data\":\"2026-11-01\"}"
espera "visitante não muda status" "permission denied" POST rpc/mudar_status_job "{\"p_job\":\"$Z\",\"p_status\":\"entregue\"}"
espera "visitante não cria link" "permission denied" POST rpc/criar_link_job "{\"p_job\":\"$Z\"}"
espera "visitante não aceita convites" "permission denied" POST rpc/aceitar_convites '{}'

echo
[ "$falhas" -eq 0 ] && echo "Tudo fechado para quem é de fora." || { echo "$falhas problema(s)."; exit 1; }
