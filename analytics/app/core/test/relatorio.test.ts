import { test } from "node:test";
import assert from "node:assert/strict";
import { gerarExemplo } from "../src/exemplo.ts";
import { montarRelatorio, mesAnterior, mesesComDados, nomeMes } from "../src/relatorio.ts";

const anuncios = [
  { campanha: "V", anuncio: "Campeão", impressoesDia: 3000, ctr: 0.03, roas: 6, cpm: 35 },
  { campanha: "V", anuncio: "Médio", impressoesDia: 7000, ctr: 0.015, roas: 4, cpm: 35 },
  { campanha: "V", anuncio: "Fraco", impressoesDia: 4000, ctr: 0.006, roas: 1.2, cpm: 35 },
  { campanha: "V", anuncio: "Teste de 1 dia", impressoesDia: 50, ctr: 0.02, roas: 9, cpm: 35 },
];
const setembro = gerarExemplo(anuncios.slice(0, 3), { inicio: "2026-09-01", dias: 30, semente: 1 });
const outubro = [
  ...gerarExemplo(anuncios.slice(0, 3), { inicio: "2026-10-01", dias: 31, semente: 2 }),
  ...gerarExemplo(anuncios.slice(3), { inicio: "2026-10-20", dias: 1, semente: 3 }),
];
const linhas = [...setembro, ...outubro];
const loja = { nome: "Loja", objetivo: "vender" as const, meta: 3, margem: 0.4 };

test("nome e mês anterior", () => {
  assert.equal(nomeMes("2026-10"), "outubro de 2026");
  assert.equal(mesAnterior("2026-01"), "2025-12");
  assert.deepEqual(mesesComDados(linhas), ["2026-10", "2026-09"]);
});

test("relatório do mês usa só o mês e compara com o anterior", () => {
  const r = montarRelatorio(loja, linhas, "2026-10");
  assert.equal(r.nomeMes, "outubro de 2026");
  assert.equal(r.diasComDados, 31);
  assert.equal(r.principal.nome, "ROAS");
  assert.ok(r.principal.valor! > 3);
  assert.equal(r.principal.situacao, "dentro");
  assert.notEqual(r.principal.variacao, null);
  assert.ok(r.lucro! > 0);
  assert.equal(r.apoio[0].nome, "Vendas");
});

test("destaques: os 3 melhores, com motivo; anúncio com pouco dado não é destaque", () => {
  const r = montarRelatorio(loja, linhas, "2026-10");
  assert.deepEqual(r.destaques.map((d) => d.anuncio), ["Campeão", "Médio", "Fraco"]);
  assert.match(r.destaques[0].motivo, /cada R\$ 1 investido voltou/);
  assert.ok(!r.destaques.some((d) => d.anuncio === "Teste de 1 dia"));
});

test("galeria: todos os criativos que rodaram no mês, inclusive o pequeno", () => {
  const r = montarRelatorio(loja, linhas, "2026-10");
  assert.equal(r.criativos.length, 4);
  assert.equal(r.criativos[0].anuncio, "Médio", "ordenados pelo investimento");
  assert.equal(r.criativos.find((c) => c.anuncio === "Teste de 1 dia")?.valor, null);
});

test("resumo para o cliente: sem alertas internos, fala de meta e lucro", () => {
  const r = montarRelatorio(loja, linhas, "2026-10");
  assert.match(r.resumo, /^Outubro teve R\$/);
  assert.match(r.resumo, /Dentro da meta combinada/);
  assert.match(r.resumo, /Lucro estimado/);
  assert.doesNotMatch(r.resumo, /cansou|troque|pausar/i);
});

test("primeiro mês (sem mês anterior) não inventa comparação", () => {
  const r = montarRelatorio(loja, linhas, "2026-09");
  assert.equal(r.principal.variacao, null);
  assert.ok(r.apoio.every((a) => a.variacao === null));
  assert.doesNotMatch(r.resumo, /mês anterior/);
});

test("mês sem dados suficientes avisa em vez de julgar", () => {
  const r = montarRelatorio(loja, linhas, "2026-08");
  assert.equal(r.principal.valor, null);
  assert.match(r.resumo, /poucos dados/);
  assert.equal(r.destaques.length, 0);
});

test("o relatório vira JSON e volta igual (é guardado assim depois de enviado)", () => {
  const r = montarRelatorio(loja, linhas, "2026-10");
  assert.deepEqual(JSON.parse(JSON.stringify(r)), r);
});
