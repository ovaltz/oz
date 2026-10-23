import { test } from "node:test";
import assert from "node:assert/strict";
import { visaoCliente } from "@oz/analytics-core/analise";
import { CLIENTES, dados, cliente } from "../lib/demo.ts";

const HOJE = "2026-10-23";

test("cada cliente de exemplo tem 7 dias atuais e 7 anteriores", () => {
  for (const c of CLIENTES) {
    const { atual, anterior } = dados(c, HOJE);
    assert.equal(new Set(atual.map((l) => l.data)).size, 7, c.nome);
    assert.equal(new Set(anterior.map((l) => l.data)).size, 7, c.nome);
    assert.equal([...atual.map((l) => l.data)].sort().at(-1), HOJE);
  }
});

test("visão geral: Clínica Sorriso (fora da meta) é a primeira da lista", () => {
  const ordem = CLIENTES.map((c) => ({ c, v: visaoCliente(c, dados(c, HOJE).atual, dados(c, HOJE).anterior) }))
    .sort((a, b) => b.v.atencao - a.v.atencao);
  assert.equal(ordem[0].c.id, "clinica-sorriso");
  assert.equal(ordem[0].v.situacao, "fora");
});

test("cliente inexistente não quebra", () => {
  assert.equal(cliente("nao-existe"), undefined);
});
