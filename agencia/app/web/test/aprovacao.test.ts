import { test } from "node:test";
import assert from "node:assert/strict";
import { espacoExemplo } from "@oz/agencia-core/exemplo";
import { deBanco, deExemplo } from "../lib/aprovacao.ts";

// Mesmo formato que a função ver_aprovacao do banco devolve.
const resposta = {
  agencia: { nome: "Estúdio Real", logo_url: null, cor_primaria: "#0f7a5c", cor_secundaria: null, endereco: "Rua X, 1", email: "oi@real.com" },
  job: { codigo: "0001-0001", campanha: "Verão" },
  rodada: { objeto: "orcamento", versao: "Orçamento v1", status: "aberta" },
  minha_etapa: { ordem: 2, nome: "Paula Reis", status: "pendente", decidido_em: null },
  etapas: [
    { ordem: 1, nome: "Carla", status: "aprovada", decidido_em: "2026-10-20T18:42:00+00:00" },
    { ordem: 2, nome: "Paula Reis", status: "pendente", decidido_em: null },
  ],
  orcamento: {
    codigo: "ORC-0001-0001", versao: 1, total: 3900, validade: "2026-11-30", condicoes_pagamento: "50% na aprovação", observacoes: null,
    itens: [{ descricao: "Folder", quantidade: 1, unidade: "un", valor_unitario: 3900, subtotal: 3900 }],
  },
  linha_do_tempo: [
    { quando: "2026-10-06T17:00:00+00:00", tipo: "criacao", campo: null, valor: "0001-0001 Verão", etiqueta: null },
    { quando: "2026-10-15T12:30:00+00:00", tipo: "data", campo: "entrega_prevista", valor: "2026-10-24", etiqueta: "ajustes" },
    { quando: "2026-10-16T12:30:00+00:00", tipo: "status", campo: "status", valor: "producao", etiqueta: null },
    { quando: "2026-10-20T18:42:00+00:00", tipo: "aprovacao", campo: "orcamento", valor: "aprovada por Carla", etiqueta: null },
  ],
};

test("página do cliente a partir da resposta do banco", () => {
  const p = deBanco(resposta);
  assert.equal(p.agencia.cor, "#0f7a5c");
  assert.equal(p.minha?.nome, "Paula Reis");
  assert.equal(p.etapas[0].decididoEm, "2026-10-20T15:42", "horário de São Paulo");
  assert.equal(p.orcamento?.total, 3900);
  assert.equal(p.orcamento?.condicoes, "50% na aprovação");
  assert.deepEqual(p.linha.map((l) => l.texto), [
    "Orçamento: aprovada por Carla",
    "Etapa: Produção",
    "Entrega prevista mudou para 24/10",
    "Job aberto",
  ]);
  assert.equal(p.linha[2].etiqueta, "ajustes");
});

test("a página do cliente nunca carrega custo, margem, motivo ou culpa", () => {
  const texto = JSON.stringify(deBanco(resposta));
  for (const proibido of ["custo", "margem", "motivo", "culpa"]) assert.ok(!texto.includes(proibido), proibido);
});

test("links de exemplo continuam funcionando sem banco", () => {
  const e = espacoExemplo("2026-10-23");
  const p = deExemplo(e, "exemplo-kv-verao")!;
  assert.equal(p.minha?.nome, "Paula Reis");
  assert.equal(p.job.codigo, "0001-0007");
  assert.ok(p.linha.some((l) => l.etiqueta === "ajustes"));
  assert.equal(deExemplo(e, "exemplo-nao-existe"), null);
});
