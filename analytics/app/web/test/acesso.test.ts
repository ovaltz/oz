import { test } from "node:test";
import assert from "node:assert/strict";
import { criarBanco, criarCliente, listarClientes } from "../lib/banco.ts";
import {
  criarConta, entrar, criarSessao, usuarioDaSessao, encerrarSessao, criarConvite, lerConvite, usarConvite,
  criarLinkSenha, equipe, mudarPapel, removerPessoa, pode, guardarSenha, conferirSenha,
} from "../lib/acesso.ts";

async function novoBanco() {
  const url = process.env.OZ_TESTE_URL;
  const b = await criarBanco(url ? { url } : {});
  if (url) await b.query("truncate agencias, clientes, importacoes, linhas, relatorios, usuarios, sessoes, convites, tentativas cascade");
  return b;
}
const SENHA = "senha-boa-123";
const conta = (b: Awaited<ReturnType<typeof novoBanco>>, email = "dono@agencia.com") =>
  criarConta(b, { agencia: "Valtz", nome: "Valter", email, senha: SENHA });

test("senha é guardada só como impressão e conferida certo", async () => {
  const g = await guardarSenha(SENHA);
  assert.ok(!g.includes(SENHA));
  assert.ok(await conferirSenha(SENHA, g));
  assert.equal(await conferirSenha("outra-senha-1", g), false);
  assert.notEqual(await guardarSenha(SENHA), g, "sal diferente a cada vez");
});

test("criar conta: valida e não repete e-mail", async () => {
  const b = await novoBanco();
  try {
    assert.equal(await criarConta(b, { agencia: "A", nome: "B", email: "x@y.com", senha: "curta" }), "A senha precisa ter pelo menos 10 caracteres.");
    assert.equal(await criarConta(b, { agencia: "A", nome: "B", email: "não é email", senha: SENHA }), "E-mail inválido.");
    const u = await conta(b);
    assert.equal(typeof u, "object");
    assert.equal((u as { papel: string }).papel, "dono");
    assert.match(String(await conta(b, "DONO@Agencia.com ")), /Já existe uma conta/);
  } finally { await b.fechar(); }
});

test("entrar: senha certa abre sessão; errada não; sair encerra", async () => {
  const b = await novoBanco();
  try {
    await conta(b);
    assert.deepEqual(await entrar(b, "dono@agencia.com", "errada-errada"), { ok: false, erro: "E-mail ou senha errados." });
    assert.deepEqual(await entrar(b, "ninguem@x.com", SENHA), { ok: false, erro: "E-mail ou senha errados." }, "mesma mensagem: não revela quem tem conta");
    const r = await entrar(b, " Dono@Agencia.com", SENHA);
    assert.ok(r.ok);
    const cookie = await criarSessao(b, r.usuario.id);
    assert.equal((await usuarioDaSessao(b, cookie))?.nome, "Valter");
    assert.equal(await usuarioDaSessao(b, cookie + "x"), null);
    assert.equal(await usuarioDaSessao(b, undefined), null);
    const [s] = await b.query<{ id: string }>("select id from sessoes");
    assert.notEqual(s.id, cookie, "o banco guarda só a impressão do código");
    await encerrarSessao(b, cookie);
    assert.equal(await usuarioDaSessao(b, cookie), null);
  } finally { await b.fechar(); }
});

test("sessão vencida não vale", async () => {
  const b = await novoBanco();
  try {
    const u = await conta(b) as { id: string };
    const cookie = await criarSessao(b, u.id);
    await b.query("update sessoes set expira_em = now() - interval '1 minute'");
    assert.equal(await usuarioDaSessao(b, cookie), null);
  } finally { await b.fechar(); }
});

test("5 senhas erradas bloqueiam o e-mail por um tempo, mesmo com a senha certa", async () => {
  const b = await novoBanco();
  try {
    await conta(b);
    for (let i = 0; i < 5; i++) await entrar(b, "dono@agencia.com", "errada-" + i + "xxxx");
    const r = await entrar(b, "dono@agencia.com", SENHA);
    assert.equal(r.ok, false);
    assert.match((r as { erro: string }).erro, /Muitas tentativas/);
    await b.query("update tentativas set quando = now() - interval '20 minutes'");
    assert.ok((await entrar(b, "dono@agencia.com", SENHA)).ok);
  } finally { await b.fechar(); }
});

test("convite: entra na agência certa com o papel escolhido; uso único", async () => {
  const b = await novoBanco();
  try {
    const dono = await conta(b) as { agenciaId: string };
    const c = await criarConvite(b, dono.agenciaId, "ve");
    assert.deepEqual(await lerConvite(b, c), { tipo: "convite", agencia: "Valtz", papel: "ve", usuario: null });
    const u = await usarConvite(b, c, { nome: "Ana", email: "ana@agencia.com", senha: SENHA }) as { agenciaId: string; papel: string };
    assert.equal(u.agenciaId, dono.agenciaId);
    assert.equal(u.papel, "ve");
    assert.match(String(await usarConvite(b, c, { nome: "Bia", email: "bia@x.com", senha: SENHA })), /inválido ou vencido/);
    assert.equal(await lerConvite(b, c), null);
    assert.equal((await equipe(b, dono.agenciaId)).length, 2);
  } finally { await b.fechar(); }
});

test("convite vencido ou inventado não funciona", async () => {
  const b = await novoBanco();
  try {
    const dono = await conta(b) as { agenciaId: string };
    const c = await criarConvite(b, dono.agenciaId, "edita");
    await b.query("update convites set expira_em = now() - interval '1 minute'");
    assert.equal(await lerConvite(b, c), null);
    assert.match(String(await usarConvite(b, c, { nome: "A", email: "a@b.com", senha: SENHA })), /inválido/);
    assert.match(String(await usarConvite(b, "inventado-inventado-inventado", { nome: "A", email: "a@b.com", senha: SENHA })), /inválido/);
  } finally { await b.fechar(); }
});

test("nova senha: troca a senha e derruba as sessões abertas", async () => {
  const b = await novoBanco();
  try {
    const dono = await conta(b) as { id: string; agenciaId: string };
    const sessao = await criarSessao(b, dono.id);
    const c = (await criarLinkSenha(b, dono.agenciaId, dono.id))!;
    assert.equal((await lerConvite(b, c))?.usuario?.email, "dono@agencia.com");
    assert.match(String(await usarConvite(b, c, { senha: "curta" })), /pelo menos 10/);
    await usarConvite(b, c, { senha: "senha-nova-456" });
    assert.equal(await usuarioDaSessao(b, sessao), null);
    assert.equal((await entrar(b, "dono@agencia.com", SENHA)).ok, false);
    assert.ok((await entrar(b, "dono@agencia.com", "senha-nova-456")).ok);
  } finally { await b.fechar(); }
});

test("equipe: a agência nunca fica sem dono; outra agência não mexe", async () => {
  const b = await novoBanco();
  try {
    const dono = await conta(b) as { id: string; agenciaId: string };
    const outra = await conta(b, "outro@x.com") as { id: string; agenciaId: string };
    assert.match(String(await mudarPapel(b, dono.agenciaId, dono.id, "ve")), /pelo menos um dono/);
    assert.match(String(await removerPessoa(b, dono.agenciaId, dono.id)), /pelo menos um dono/);
    assert.equal(await mudarPapel(b, outra.agenciaId, dono.id, "ve"), "Pessoa não encontrada.");
    assert.equal(await removerPessoa(b, outra.agenciaId, dono.id), "Pessoa não encontrada.");
    assert.equal(await criarLinkSenha(b, outra.agenciaId, dono.id), null);
    const c = await criarConvite(b, dono.agenciaId, "edita");
    const ana = await usarConvite(b, c, { nome: "Ana", email: "ana@x.com", senha: SENHA }) as { id: string };
    const sessaoAna = await criarSessao(b, ana.id);
    assert.equal(await removerPessoa(b, dono.agenciaId, ana.id), null);
    assert.equal(await usuarioDaSessao(b, sessaoAna), null, "quem sai da equipe perde o acesso na hora");
  } finally { await b.fechar(); }
});

test("cada agência só vê os próprios clientes", async () => {
  const b = await novoBanco();
  try {
    const a = await conta(b) as { agenciaId: string };
    const z = await conta(b, "z@z.com") as { agenciaId: string };
    await criarCliente(b, a.agenciaId, { nome: "Cliente da A", objetivo: "vender" });
    assert.equal((await listarClientes(b, z.agenciaId)).length, 0);
  } finally { await b.fechar(); }
});

test("permissões por papel", () => {
  assert.ok(pode("ve", "ver"));
  assert.equal(pode("ve", "editar"), false);
  assert.equal(pode("ve", "dono"), false);
  assert.ok(pode("edita", "editar"));
  assert.equal(pode("edita", "dono"), false);
  assert.ok(pode("dono", "dono"));
});
