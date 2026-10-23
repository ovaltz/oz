import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { execFileSync } from "node:child_process";
import { PGlite } from "@electric-sql/pglite";
import { COMANDOS, TABELAS, migracaoSql, testeVisitanteSql } from "../lib/esquema.ts";

const arquivo = (nome: string) => readFileSync(new URL(`../banco/migracoes/${nome}`, import.meta.url), "utf8");

test("os arquivos de migração estão em dia com lib/esquema.ts (rode `npm run migracao`)", () => {
  assert.equal(arquivo("0001_oz_analytics.sql"), migracaoSql());
  assert.equal(arquivo("0001_teste_visitante.sql"), testeVisitanteSql());
});

test("a migração não contém senha, chave nem endereço de banco", () => {
  const sql = arquivo("0001_oz_analytics.sql") + arquivo("0001_teste_visitante.sql");
  assert.doesNotMatch(sql, /sb_secret_|sb_publishable_|postgres(ql)?:\/\/|password\s*=|service_role/i);
});

// Imita o pior caso do Supabase: o visitante (anon) ganha permissão em toda tabela nova.
const SUPABASE_FALSO = [
  `do $$ begin
     if not exists (select 1 from pg_roles where rolname = 'anon') then create role anon nologin; end if;
     if not exists (select 1 from pg_roles where rolname = 'authenticated') then create role authenticated nologin; end if;
   end $$`,
  "grant usage on schema public to anon, authenticated",
  "alter default privileges in schema public grant all on tables to anon, authenticated",
  "alter default privileges in schema public grant all on sequences to anon, authenticated",
];

async function comoVisitanteLe(db: PGlite, tabela: string): Promise<"barrado" | number> {
  await db.exec("set role anon");
  try {
    const r = await db.query(`select * from ${tabela}`);
    return r.rows.length;
  } catch (e) {
    if (/permission denied/i.test(String(e))) return "barrado";
    throw e;
  } finally {
    await db.exec("reset role");
  }
}

test("PGlite: depois da migração, o visitante sem conta é barrado em todas as tabelas", async () => {
  const db = new PGlite();
  try {
    for (const c of SUPABASE_FALSO) await db.exec(c);
    for (const c of COMANDOS) await db.exec(c);
    await db.exec("insert into agencias (nome) values ('Segredo')");
    for (const t of TABELAS) assert.equal(await comoVisitanteLe(db, t), "barrado", t);
    const semRls = await db.query<{ relname: string }>(
      `select relname from pg_class where relname = any($1) and not relrowsecurity`, [[...TABELAS]]);
    assert.deepEqual(semRls.rows, [], "todas com RLS");
    const policies = await db.query("select * from pg_policies where schemaname = 'public'");
    assert.equal(policies.rows.length, 0, "nenhuma regra que libere linhas");
  } finally { await db.close(); }
});

test("PGlite: sem a parte de segurança, o visitante leria (prova de que o teste pega o vazamento)", async () => {
  const db = new PGlite();
  try {
    for (const c of SUPABASE_FALSO) await db.exec(c);
    for (const c of COMANDOS.filter((c) => !/row level security|revoke/.test(c))) await db.exec(c);
    await db.exec("insert into agencias (nome) values ('Segredo')");
    assert.equal(await comoVisitanteLe(db, "agencias"), 1);
  } finally { await db.close(); }
});

// Com OZ_TESTE_URL: roda os DOIS ARQUIVOS de verdade pelo psql, como no SQL Editor.
const url = process.env.OZ_TESTE_URL;
const psql = (sql: string) => execFileSync("psql", [url!, "-v", "ON_ERROR_STOP=1", "-X", "-q"], { input: sql, encoding: "utf8", stdio: ["pipe", "pipe", "pipe"] });
const psqlTudo = (sql: string) => {
  try { return { ok: true, saida: psql(sql) }; } catch (e) { const x = e as { stderr?: string }; return { ok: false, saida: String(x.stderr ?? e) }; }
};

// Imita o Neon: não existe o papel do visitante (anon) da Data API do Supabase.
test("Neon (sem papel anon): a conferência passa e acusa permissão dada a outro papel ou a todos", async () => {
  const db = new PGlite();
  try {
    for (const c of COMANDOS) await db.exec(c);
    const conferir = async () => {
      try { await db.exec(testeVisitanteSql()); return "ok"; } catch (e) { return String((e as Error).message); }
    };
    assert.equal(await conferir(), "ok");
    await db.exec("create role curioso nologin; grant select on linhas to curioso");
    assert.match(await conferir(), /FALHOU: curioso tem permissão na tabela linhas/);
    await db.exec("revoke select on linhas from curioso; grant select on usuarios to public");
    assert.match(await conferir(), /FALHOU: public tem permissão na tabela usuarios/);
    await db.exec("revoke select on usuarios from public; alter table sessoes disable row level security");
    assert.match(await conferir(), /FALHOU: a tabela sessoes está sem RLS/);
  } finally { await db.close(); }
});

test("PostgreSQL de verdade: arquivo da migração + arquivo de conferência", { skip: !url && "sem OZ_TESTE_URL" }, () => {
  psql("drop schema public cascade; create schema public;");
  psql(SUPABASE_FALSO.join(";\n") + ";");
  psql(arquivo("0001_oz_analytics.sql"));
  psql(arquivo("0001_oz_analytics.sql")); // rodar duas vezes não quebra
  psql("insert into agencias (nome) values ('Segredo');");
  const conferencia = psqlTudo(arquivo("0001_teste_visitante.sql"));
  assert.ok(conferencia.ok, conferencia.saida);
  // A conferência acusa quando há vazamento:
  psql("grant select on clientes to anon;");
  const vazando = psqlTudo(arquivo("0001_teste_visitante.sql"));
  assert.equal(vazando.ok, false);
  assert.match(vazando.saida, /FALHOU: anon tem permissão na tabela clientes/);
  // Depois de rodar a migração de novo, volta a ficar trancado.
  psql(arquivo("0001_oz_analytics.sql"));
  assert.ok(psqlTudo(arquivo("0001_teste_visitante.sql")).ok);
});
