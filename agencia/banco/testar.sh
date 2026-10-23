#!/usr/bin/env bash
# Testa o banco do app de agências num Postgres temporário.
#
#   ./testar.sh              roda todos os testes
#   ./testar.sh t05          roda só os testes cujo nome contém "t05"
#   VERBOSO=1 ./testar.sh    mostra cada verificação
#
# Precisa do Postgres 15+ instalado (initdb, pg_ctl, psql). O banco é criado
# numa pasta temporária e apagado no fim; nada do seu computador é alterado.
set -euo pipefail

AQUI="$(cd "$(dirname "$0")" && pwd)"
FILTRO="${1:-}"

PG_BIN="${PG_BIN:-}"
if [ -z "$PG_BIN" ]; then
  if command -v pg_ctl >/dev/null 2>&1; then
    PG_BIN="$(dirname "$(command -v pg_ctl)")"
  else
    PG_BIN="$(ls -d /usr/lib/postgresql/*/bin 2>/dev/null | sort -V | tail -1)"
  fi
fi

# O Postgres não roda como root; nesse caso usamos o usuário "postgres".
COMO=()
if [ "$(id -u)" = "0" ]; then
  COMO=(runuser -u postgres --)
fi

PASTA="$(mktemp -d)"
chmod 777 "$PASTA"
PORTA="${PORTA:-54329}"
SOCKET="$PASTA"

parar() {
  "${COMO[@]}" "$PG_BIN/pg_ctl" -D "$PASTA/dados" stop -m immediate >/dev/null 2>&1 || true
  rm -rf "$PASTA"
}
trap parar EXIT

"${COMO[@]}" "$PG_BIN/initdb" -D "$PASTA/dados" -U postgres --auth=trust -E UTF8 --locale=C.UTF-8 >/dev/null
"${COMO[@]}" "$PG_BIN/pg_ctl" -D "$PASTA/dados" -o "-p $PORTA -k $SOCKET -c listen_addresses=''" -l "$PASTA/log" -w start >/dev/null

PSQL=("${COMO[@]}" "$PG_BIN/psql" -h "$SOCKET" -p "$PORTA" -U postgres -X -q -v ON_ERROR_STOP=1)

"${PSQL[@]}" -d postgres -c "create database agencia" >/dev/null
"${PSQL[@]}" -d agencia -f "$AQUI/testes/_apoio.sql" >/dev/null
for m in "$AQUI"/migracoes/*.sql; do
  echo "migração: $(basename "$m")"
  PGOPTIONS="-c client_min_messages=warning" "${PSQL[@]}" -d agencia -f "$m" >/dev/null
done
"${PSQL[@]}" -d agencia -f "$AQUI/testes/_ferramentas.sql" >/dev/null

total=0
falhas=0
for t in "$AQUI"/testes/t*.sql; do
  nome="$(basename "$t" .sql)"
  if [ -n "$FILTRO" ] && [[ "$nome" != *"$FILTRO"* ]]; then
    continue
  fi
  if saida="$("${PSQL[@]}" -d agencia -f "$t" 2>&1)"; then
    n="$(grep -c 'ok - ' <<<"$saida" || true)"
    total=$((total + n))
    echo "PASSOU  $nome ($n verificações)"
    if [ -n "${VERBOSO:-}" ]; then grep -E 'ok - |NOTICE' <<<"$saida" | sed 's/^/        /'; fi
  else
    falhas=$((falhas + 1))
    echo "FALHOU  $nome"
    grep -E 'ok - |FALHOU|ERROR|ERRO' <<<"$saida" | sed 's/^/        /'
  fi
done

echo
if [ "$falhas" -gt 0 ]; then
  echo "$falhas arquivo(s) de teste falharam."
  exit 1
fi
echo "Tudo certo: $total verificações passaram."
