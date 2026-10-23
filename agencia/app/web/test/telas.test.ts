import { test } from "node:test";
import assert from "node:assert/strict";
import { espacoExemplo } from "@oz/agencia-core/exemplo";
import { codigo, codigoOrc, nomesEquipe, textoPrazo } from "../lib/ajudantes.ts";
import { escolherMembro } from "../lib/espaco.ts";

const HOJE = "2026-10-23";
const e = espacoExemplo(HOJE);
const job = (id: string) => e.jobs.find((j) => j.id === id)!;

test("códigos que aparecem nas telas", () => {
  assert.equal(codigo(e, job("lv-7")), "0001-0007");
  assert.equal(codigoOrc(e, e.orcamentos.find((o) => o.jobId === "lv-7" && o.versao === 2)!), "ORC-0001-0007 v2");
});

test("equipe: freelancer aparece marcado", () => {
  assert.equal(nomesEquipe(e, job("lv-7")), "Marina, Bia (freela)");
  assert.equal(nomesEquipe(e, job("lv-8")), "");
});

test("prazo em texto e cor", () => {
  assert.deepEqual(textoPrazo(job("cs-4"), HOJE), { texto: "atrasado 1 dia", classe: "ruim" });
  assert.deepEqual(textoPrazo(job("ca-11"), HOJE), { texto: "entrega hoje", classe: "" });
  assert.deepEqual(textoPrazo(job("af-2"), HOJE), { texto: "2 dias depois", classe: "ruim" });
  assert.deepEqual(textoPrazo(job("lv-6"), HOJE), { texto: "no prazo · 20/10", classe: "bom" });
});

test("Ver como: pessoa desconhecida ou sem escolha cai no Dono", () => {
  assert.equal(escolherMembro(e, undefined).perfil, "dono");
  assert.equal(escolherMembro(e, "nao-existe").perfil, "dono");
  assert.equal(escolherMembro(e, "marina").nome, "Marina");
});
