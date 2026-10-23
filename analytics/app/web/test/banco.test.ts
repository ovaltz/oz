import { test } from "node:test";
import assert from "node:assert/strict";
import { gerarExemplo } from "@oz/analytics-core/exemplo";
import { importarCsv } from "@oz/analytics-core/importar";
import {
  criarBanco, agenciaPadrao, criarCliente, listarClientes, obterCliente, atualizarCliente, apagarCliente,
  gravarImportacao, linhasDoCliente, importacoesDoCliente, siglaDe,
} from "../lib/banco.ts";

// Sem OZ_TESTE_URL: PGlite na memória (rápido). Com OZ_TESTE_URL: um PostgreSQL de verdade,
// limpo antes de cada teste (o mesmo driver usado em produção).
async function novoBanco() {
  const url = process.env.OZ_TESTE_URL;
  const b = await criarBanco(url ? { url } : {});
  if (url) await b.query("truncate agencias, clientes, importacoes, linhas, relatorios, usuarios, sessoes, convites, tentativas cascade");
  return b;
}

const anuncio = [{ campanha: "C", anuncio: "A", impressoesDia: 5000, ctr: 0.02, roas: 3, cpm: 30 }];

test("cria, lista, edita e apaga cliente", async () => {
  const b = await novoBanco();
  const ag = await agenciaPadrao(b);
  assert.equal(await agenciaPadrao(b), ag, "agência padrão é sempre a mesma");
  const c = await criarCliente(b, ag, { nome: "Loja Azul", objetivo: "vender", meta: 3, margem: 0.4 });
  assert.equal(c.sigla, "LA");
  assert.deepEqual((await listarClientes(b, ag)).map((x) => x.nome), ["Loja Azul"]);
  assert.ok(await atualizarCliente(b, ag, c.id, { nome: "Loja Azul", objetivo: "contatos", meta: 12 }));
  const e = await obterCliente(b, ag, c.id);
  assert.equal(e?.objetivo, "contatos");
  assert.equal(e?.margem, undefined);
  assert.ok(await apagarCliente(b, ag, c.id));
  assert.equal((await listarClientes(b, ag)).length, 0);
  await b.fechar();
});

test("margem fora de 0–100% é recusada pelo banco", async () => {
  const b = await novoBanco();
  const ag = await agenciaPadrao(b);
  await assert.rejects(criarCliente(b, ag, { nome: "X", objetivo: "vender", margem: 1.5 }));
  await b.fechar();
});

test("uma agência nunca vê, edita ou importa nos clientes de outra", async () => {
  const b = await novoBanco();
  const a = await agenciaPadrao(b);
  const [{ id: outra }] = await b.query<{ id: string }>("insert into agencias (nome) values ('Outra') returning id");
  const c = await criarCliente(b, a, { nome: "Segredo", objetivo: "vender" });
  await gravarImportacao(b, a, c.id, "x.csv", "meta", gerarExemplo(anuncio, { inicio: "2026-10-01", dias: 3, semente: 1 }));
  assert.equal((await listarClientes(b, outra)).length, 0);
  assert.equal(await obterCliente(b, outra, c.id), undefined);
  assert.equal((await linhasDoCliente(b, outra, c.id)).length, 0);
  assert.equal((await importacoesDoCliente(b, outra, c.id)).length, 0);
  assert.equal(await atualizarCliente(b, outra, c.id, { nome: "Hack", objetivo: "vender" }), false);
  assert.equal(await gravarImportacao(b, outra, c.id, "y.csv", "meta", []), null);
  assert.equal(await apagarCliente(b, outra, c.id), false);
  assert.equal((await obterCliente(b, a, c.id))?.nome, "Segredo");
  await b.fechar();
});

test("importar grava as linhas e devolve os mesmos números", async () => {
  const b = await novoBanco();
  const ag = await agenciaPadrao(b);
  const c = await criarCliente(b, ag, { nome: "Loja", objetivo: "vender" });
  const ls = gerarExemplo(anuncio, { inicio: "2026-10-01", dias: 5, semente: 2 });
  const r = await gravarImportacao(b, ag, c.id, "planilha.csv", "meta", ls);
  assert.deepEqual([r?.gravadas, r?.de, r?.ate], [5, "2026-10-01", "2026-10-05"]);
  const lidas = await linhasDoCliente(b, ag, c.id);
  assert.deepEqual(lidas, ls);
  assert.equal((await importacoesDoCliente(b, ag, c.id))[0].arquivo, "planilha.csv");
  await b.fechar();
});

test("reimportar período que se sobrepõe substitui os dias repetidos (não conta duas vezes)", async () => {
  const b = await novoBanco();
  const ag = await agenciaPadrao(b);
  const c = await criarCliente(b, ag, { nome: "Loja", objetivo: "vender" });
  await gravarImportacao(b, ag, c.id, "1.csv", "meta", gerarExemplo(anuncio, { inicio: "2026-10-01", dias: 5, semente: 2 }));
  const r = await gravarImportacao(b, ag, c.id, "2.csv", "meta", gerarExemplo(anuncio, { inicio: "2026-10-04", dias: 5, semente: 3 }));
  assert.equal(r?.substituidas, 2);
  const datas = (await linhasDoCliente(b, ag, c.id)).map((l) => l.data);
  assert.equal(datas.length, 8);
  assert.equal(new Set(datas).size, 8);
  // Outra plataforma no mesmo dia não apaga a Meta.
  await gravarImportacao(b, ag, c.id, "g.csv", "google_ads", gerarExemplo(anuncio, { inicio: "2026-10-04", dias: 1, semente: 4 }));
  assert.equal((await linhasDoCliente(b, ag, c.id)).length, 9);
  await b.fechar();
});

test("planilha de exemplo do núcleo entra inteira no banco", async () => {
  const { readFileSync } = await import("node:fs");
  const csv = readFileSync(new URL("../../core/exemplos/meta-exemplo.csv", import.meta.url), "utf8");
  const b = await novoBanco();
  const ag = await agenciaPadrao(b);
  const c = await criarCliente(b, ag, { nome: "Loja", objetivo: "vender" });
  const r = await gravarImportacao(b, ag, c.id, "meta-exemplo.csv", "meta", importarCsv(csv, "meta").linhas);
  assert.equal(r?.gravadas, 56);
  await b.fechar();
});

test("sigla", () => {
  assert.equal(siglaDe("Clínica Sorriso"), "CS");
  assert.equal(siglaDe("Moda"), "MO");
});

test("BUG-0001: importação que falha no meio não deixa nada pela metade", async () => {
  const b = await novoBanco();
  const ag = await agenciaPadrao(b);
  const c = await criarCliente(b, ag, { nome: "Loja", objetivo: "vender" });
  const ls = gerarExemplo(anuncio, { inicio: "2026-10-01", dias: 3, semente: 2 });
  ls[2] = { ...ls[2], investimento: "abc" as unknown as number }; // o banco recusa no meio da gravação
  try {
    await assert.rejects(gravarImportacao(b, ag, c.id, "ruim.csv", "meta", ls));
    assert.equal((await linhasDoCliente(b, ag, c.id)).length, 0);
    assert.equal((await importacoesDoCliente(b, ag, c.id)).length, 0);
  } finally {
    await b.fechar();
  }
});

import { montarRelatorio } from "@oz/analytics-core/relatorio";
import { linkDoCliente, trocarLink, enviarRelatorio, relatoriosDoCliente, relatorioPeloLink, obterRelatorio, salvarLogo, obterLogo } from "../lib/banco.ts";

async function clienteComDados(b: Awaited<ReturnType<typeof novoBanco>>, nome = "Loja") {
  const ag = await agenciaPadrao(b);
  const c = await criarCliente(b, ag, { nome, objetivo: "vender", meta: 3 });
  await gravarImportacao(b, ag, c.id, "x.csv", "meta", gerarExemplo(anuncio, { inicio: "2026-10-01", dias: 31, semente: 5 }));
  return { ag, c };
}

test("link do cliente: criado uma vez, secreto, e trocar invalida o antigo", async () => {
  const b = await novoBanco();
  const { ag, c } = await clienteComDados(b);
  const l1 = await linkDoCliente(b, ag, c.id);
  assert.ok(l1 && l1.length >= 24);
  assert.equal(await linkDoCliente(b, ag, c.id), l1, "o mesmo link sempre");
  assert.equal(await relatorioPeloLink(b, l1!), null, "link existe mas ainda sem relatório");
  const l2 = await trocarLink(b, ag, c.id);
  assert.notEqual(l2, l1);
  assert.equal(await relatorioPeloLink(b, l1!), undefined, "link antigo não abre mais");
  assert.equal(await relatorioPeloLink(b, "x"), undefined);
  await b.fechar();
});

test("enviar relatório: o link mostra só o último, e o relatório enviado não muda depois", async () => {
  const b = await novoBanco();
  try {
    const { ag, c } = await clienteComDados(b);
    const ls = await linhasDoCliente(b, ag, c.id);
    const r1 = await enviarRelatorio(b, ag, c.id, montarRelatorio(c, ls, "2026-09"), "setembro");
    const r2 = await enviarRelatorio(b, ag, c.id, montarRelatorio(c, ls, "2026-10"), "  Mês ótimo!  ");
    assert.ok(r1 && r2);
    assert.equal(r2.comentario, "Mês ótimo!");
    const link = (await linkDoCliente(b, ag, c.id))!;
    const pub = await relatorioPeloLink(b, link);
    assert.equal(pub?.mes, "2026-10");
    assert.equal(pub?.conteudo.cliente, "Loja");
    assert.equal((await relatoriosDoCliente(b, ag, c.id)).length, 2);
    // Reimportar com outros números não altera o relatório já enviado.
    const antes = pub!.conteudo.principal.valor;
    await gravarImportacao(b, ag, c.id, "y.csv", "meta", gerarExemplo([{ ...anuncio[0], roas: 9 }], { inicio: "2026-10-01", dias: 31, semente: 6 }));
    assert.equal((await relatorioPeloLink(b, link))?.conteudo.principal.valor, antes);
  } finally { await b.fechar(); }
});

test("relatórios e logos de uma agência não aparecem para outra", async () => {
  const b = await novoBanco();
  try {
    const { ag, c } = await clienteComDados(b);
    const [{ id: outra }] = await b.query<{ id: string }>("insert into agencias (nome) values ('Outra') returning id");
    const r = await enviarRelatorio(b, ag, c.id, montarRelatorio(c, await linhasDoCliente(b, ag, c.id), "2026-10"), "");
    assert.equal(await enviarRelatorio(b, outra, c.id, r!.conteudo, "hack"), null);
    assert.equal((await relatoriosDoCliente(b, outra, c.id)).length, 0);
    assert.equal(await obterRelatorio(b, outra, r!.id), undefined);
    assert.equal(await linkDoCliente(b, outra, c.id), null);
    assert.equal(await trocarLink(b, outra, c.id), null);
    const png = new Uint8Array([137, 80, 78, 71, 1, 2, 3]);
    assert.ok(await salvarLogo(b, ag, { cliente: c.id }, png, "image/png"));
    assert.equal(await salvarLogo(b, outra, { cliente: c.id }, png, "image/png"), false);
    assert.equal(await obterLogo(b, outra, { cliente: c.id }), null);
    assert.deepEqual([...(await obterLogo(b, ag, { cliente: c.id }))!.dados], [...png]);
  } finally { await b.fechar(); }
});

test("logo: recusa arquivo grande ou que não é imagem", async () => {
  const b = await novoBanco();
  try {
    const ag = await agenciaPadrao(b);
    assert.equal(await salvarLogo(b, ag, "agencia", new Uint8Array(600 * 1024), "image/png"), false);
    assert.equal(await salvarLogo(b, ag, "agencia", new Uint8Array(10), "image/svg+xml"), false);
    assert.ok(await salvarLogo(b, ag, "agencia", new Uint8Array(10), "image/webp"));
    assert.ok(await salvarLogo(b, ag, "agencia", null, null), "tirar o logo");
    assert.equal(await obterLogo(b, ag, "agencia"), null);
  } finally { await b.fechar(); }
});

test("banco no PC abre numa pasta que ainda não existe (primeiro uso)", async () => {
  const { mkdtempSync, rmSync, existsSync } = await import("node:fs");
  const { tmpdir } = await import("node:os");
  const { join } = await import("node:path");
  const raiz = mkdtempSync(join(tmpdir(), "oz-"));
  const pasta = join(raiz, ".dados", "banco");
  try {
    const b = await criarBanco({ pasta });
    assert.ok(existsSync(pasta));
    await b.fechar();
  } finally { rmSync(raiz, { recursive: true, force: true }); }
});
