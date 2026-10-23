import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { importarCsv, numero, dataIso } from "../src/importar.ts";
import { indicadores, ranking, alertas, resumo, roasMinimoParaLucrar, contraMeta, temDadosSuficientes } from "../src/analise.ts";
import { somar, type Linha } from "../src/modelo.ts";

const exemplo = () => importarCsv(readFileSync(new URL("../exemplos/meta-exemplo.csv", import.meta.url), "utf8"), "meta");

const linha = (p: Partial<Linha>): Linha => ({
  data: "2026-10-01", plataforma: "meta", campanha: "C", conjunto: "", anuncio: "A",
  investimento: 0, impressoes: 0, alcance: 0, cliques: 0, resultados: 0, valorVendas: 0, engajamento: 0, seguidores: 0, ...p,
});

test("números em formato brasileiro e americano", () => {
  assert.equal(numero("1.234,56"), 1234.56);
  assert.equal(numero("1,234.56"), 1234.56);
  assert.equal(numero("R$ 12"), 12);
  assert.equal(numero(""), 0);
  assert.equal(numero("-"), 0);
});

test("datas viram AAAA-MM-DD", () => {
  assert.equal(dataIso("23/10/2026"), "2026-10-23");
  assert.equal(dataIso("2026-10-23"), "2026-10-23");
  assert.equal(dataIso("10/23/2026"), "2026-10-23");
});

test("importa a planilha da Meta em português, com ; e aspas", () => {
  const r = exemplo();
  assert.equal(r.linhas.length, 56);
  assert.deepEqual(r.avisos, []);
  assert.ok(r.colunasReconhecidas.includes("valorVendas"));
  assert.ok(r.linhas[0].investimento > 0);
});

test("ignora a linha de totais e prefere 'cliques no link' a 'cliques'", () => {
  const csv = "Ad name,Clicks,Link clicks,Amount spent (USD)\nX,100,40,10\nTotal,100,40,10\n";
  const r = importarCsv(csv, "meta");
  assert.equal(r.linhas.length, 1);
  assert.equal(r.linhas[0].cliques, 40);
  assert.equal(r.linhas[0].anuncio, "X");
});

test("planilha que não é de anúncios avisa", () => {
  assert.equal(importarCsv("nome,idade\nAna,3\n", "meta").avisos.length, 2);
});

test("indicadores", () => {
  const i = indicadores(somar([linha({ investimento: 100, impressoes: 10000, alcance: 5000, cliques: 200, resultados: 4, valorVendas: 400 })]));
  assert.equal(i.roas, 4);
  assert.equal(i.custoPorResultado, 25);
  assert.equal(i.cpm, 10);
  assert.equal(i.ctr, 0.02);
  assert.equal(i.frequencia, 2);
  assert.equal(indicadores(somar([])).roas, null);
});

test("lucro: margem 30% precisa de ROAS 3,33", () => {
  assert.equal(roasMinimoParaLucrar(0.3)!.toFixed(2), "3.33");
});

test("meta: custo menor é melhor, ROAS maior é melhor", () => {
  assert.equal(contraMeta(20, 15, false), "fora");
  assert.equal(contraMeta(4, 3, true), "dentro");
  assert.equal(contraMeta(4, undefined, true), "sem_meta");
});

test("mínimo de dados: anúncio de 1 dia não entra no ranking", () => {
  const ls = [
    linha({ anuncio: "Grande", investimento: 100, impressoes: 5000, valorVendas: 300 }),
    linha({ anuncio: "Minúsculo", investimento: 5, impressoes: 100, valorVendas: 500 }),
  ];
  assert.equal(temDadosSuficientes(somar([ls[1]])), false);
  assert.deepEqual(ranking(ls, "roas").map((r) => r.anuncio), ["Grande"]);
});

test("ranking do exemplo: remarketing primeiro, vídeo do produto por último", () => {
  const r = ranking(exemplo().linhas, "roas");
  assert.equal(r[0].anuncio, "Carrinho abandonado");
  assert.equal(r.at(-1)!.anuncio, "Vídeo produto");
});

test("alertas: criativo cansado e poucos cliques", () => {
  const ls = exemplo().linhas;
  const a = alertas(ls.filter((l) => l.data >= "2026-10-08"), ls.filter((l) => l.data < "2026-10-08"), "vender");
  assert.ok(a.some((x) => x.tipo === "criativo_cansou" && x.anuncio === "Promo verão"));
  assert.ok(a.some((x) => x.tipo === "poucos_cliques" && x.anuncio === "Vídeo produto"));
});

test("resumo fala de lucro, meta e o alerta mais importante", () => {
  const ls = exemplo().linhas;
  const s = resumo({ nome: "Loja", objetivo: "vender", meta: 3, margem: 0.4 }, ls.filter((l) => l.data >= "2026-10-08"), ls.filter((l) => l.data < "2026-10-08"));
  assert.match(s, /^Período (bom|mais fraco)/);
  assert.match(s, /Dando lucro/);
  assert.match(s, /Dentro da meta/);
  assert.match(s, /Promo verão" cansou/);
});

test("resumo com poucos dados não tira conclusão", () => {
  assert.match(resumo({ nome: "X", objetivo: "contatos" }, [linha({ investimento: 3 })], []), /poucos dados/);
});
