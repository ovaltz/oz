// Login da agência e da equipe (o cliente não tem login).
// - Senha guardada só como "impressão" (scrypt com sal): nem quem vê o banco sabe a senha.
// - Sessão: um código aleatório no cookie; no banco fica só a impressão dele (SHA-256).
// - Convite e nova senha: links de uso único, válidos por 7 dias.
// - Muitas tentativas erradas bloqueiam o e-mail por 15 minutos.

import { createHash, randomBytes, scrypt as scryptCb, timingSafeEqual } from "node:crypto";
import { promisify } from "node:util";
import type { Banco } from "./banco.ts";

const scrypt = promisify(scryptCb) as (senha: string, sal: Buffer, tamanho: number) => Promise<Buffer>;

export type Papel = "dono" | "edita" | "ve";
export type Nivel = "ver" | "editar" | "dono";

export const NOME_PAPEL: Record<Papel, string> = { dono: "Dono", edita: "Pode editar", ve: "Só vê" };

export function pode(papel: Papel, nivel: Nivel): boolean {
  if (nivel === "ver") return true;
  if (nivel === "editar") return papel === "dono" || papel === "edita";
  return papel === "dono";
}

export const SENHA_MIN = 10;
export const SESSAO_DIAS = 30;
const CONVITE_DIAS = 7;
const MAX_TENTATIVAS = 5;
const BLOQUEIO_MIN = 15;

export const ESQUEMA_ACESSO = `
create table if not exists usuarios (
  id uuid primary key default gen_random_uuid(),
  agencia_id uuid not null references agencias(id) on delete cascade,
  nome text not null,
  email text not null unique,
  senha text not null,
  papel text not null check (papel in ('dono','edita','ve')),
  criado_em timestamptz not null default now()
);
create table if not exists sessoes (
  id text primary key,
  usuario_id uuid not null references usuarios(id) on delete cascade,
  expira_em timestamptz not null
);
create table if not exists convites (
  id text primary key,
  agencia_id uuid not null references agencias(id) on delete cascade,
  tipo text not null check (tipo in ('convite','senha')),
  papel text check (papel in ('dono','edita','ve')),
  usuario_id uuid references usuarios(id) on delete cascade,
  expira_em timestamptz not null,
  usado_em timestamptz
);
create table if not exists tentativas (
  email text not null,
  quando timestamptz not null default now()
);
create index if not exists tentativas_email on tentativas(email, quando)
`;

const impressao = (codigo: string) => createHash("sha256").update(codigo).digest("hex");
const codigo = () => randomBytes(24).toString("base64url");
export const normalizarEmail = (e: string) => e.trim().toLowerCase();
const emailValido = (e: string) => /^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(e) && e.length <= 200;

export async function guardarSenha(senha: string): Promise<string> {
  const sal = randomBytes(16);
  const h = await scrypt(senha, sal, 64);
  return `scrypt$${sal.toString("base64")}$${h.toString("base64")}`;
}

export async function conferirSenha(senha: string, guardada: string): Promise<boolean> {
  const [alg, sal, h] = guardada.split("$");
  if (alg !== "scrypt" || !sal || !h) return false;
  const esperado = Buffer.from(h, "base64");
  const calculado = await scrypt(senha, Buffer.from(sal, "base64"), esperado.length);
  return timingSafeEqual(esperado, calculado);
}

export interface Usuario { id: string; agenciaId: string; nome: string; email: string; papel: Papel }
interface LinhaUsuario { id: string; agencia_id: string; nome: string; email: string; papel: Papel }
const paraUsuario = (r: LinhaUsuario): Usuario => ({ id: r.id, agenciaId: r.agencia_id, nome: r.nome, email: r.email, papel: r.papel });

function validarPessoa(nome: string, email: string, senha: string): string | null {
  if (!nome.trim()) return "Escreva seu nome.";
  if (nome.trim().length > 80) return "Nome muito longo (até 80 letras).";
  if (!emailValido(normalizarEmail(email))) return "E-mail inválido.";
  if (senha.length < SENHA_MIN) return `A senha precisa ter pelo menos ${SENHA_MIN} caracteres.`;
  if (senha.length > 200) return "Senha muito longa.";
  return null;
}

async function emailEmUso(b: Banco, email: string): Promise<boolean> {
  return (await b.query("select 1 from usuarios where email = $1", [normalizarEmail(email)])).length > 0;
}

// Cria a agência e o dono dela. Devolve o usuário ou a mensagem de erro.
export async function criarConta(
  b: Banco, d: { agencia: string; nome: string; email: string; senha: string },
): Promise<Usuario | string> {
  if (!d.agencia.trim()) return "Escreva o nome da agência.";
  if (d.agencia.trim().length > 80) return "Nome da agência muito longo (até 80 letras).";
  const erro = validarPessoa(d.nome, d.email, d.senha);
  if (erro) return erro;
  if (await emailEmUso(b, d.email)) return "Já existe uma conta com este e-mail. Use “Entrar”.";
  const senha = await guardarSenha(d.senha);
  return b.transacao(async (t) => {
    const [a] = await t.query<{ id: string }>("insert into agencias (nome) values ($1) returning id", [d.agencia.trim()]);
    const [u] = await t.query<LinhaUsuario>(
      `insert into usuarios (agencia_id, nome, email, senha, papel) values ($1, $2, $3, $4, 'dono')
       returning id, agencia_id, nome, email, papel`,
      [a.id, d.nome.trim(), normalizarEmail(d.email), senha]);
    return paraUsuario(u);
  });
}

export type ResultadoEntrar = { ok: true; usuario: Usuario } | { ok: false; erro: string };

export async function entrar(b: Banco, email: string, senha: string): Promise<ResultadoEntrar> {
  const e = normalizarEmail(email);
  const [{ n }] = await b.query<{ n: number }>(
    `select count(*)::int as n from tentativas where email = $1 and quando > now() - interval '${BLOQUEIO_MIN} minutes'`, [e]);
  if (n >= MAX_TENTATIVAS) return { ok: false, erro: `Muitas tentativas. Espere ${BLOQUEIO_MIN} minutos e tente de novo.` };
  const [u] = await b.query<LinhaUsuario & { senha: string }>(
    "select id, agencia_id, nome, email, papel, senha from usuarios where email = $1", [e]);
  // Mesmo sem usuário, confere uma senha qualquer: a resposta demora igual (não revela quem tem conta).
  const certa = await conferirSenha(senha, u?.senha ?? "scrypt$AAAAAAAAAAAAAAAAAAAAAA==$" + "A".repeat(86) + "==");
  if (!u || !certa) {
    await b.query("insert into tentativas (email) values ($1)", [e]);
    return { ok: false, erro: "E-mail ou senha errados." };
  }
  await b.query("delete from tentativas where email = $1", [e]);
  return { ok: true, usuario: paraUsuario(u) };
}

export async function criarSessao(b: Banco, usuarioId: string): Promise<string> {
  const c = codigo();
  await b.query(
    `insert into sessoes (id, usuario_id, expira_em) values ($1, $2, now() + interval '${SESSAO_DIAS} days')`,
    [impressao(c), usuarioId]);
  await b.query("delete from sessoes where expira_em < now()");
  return c;
}

export async function usuarioDaSessao(b: Banco, cookie: string | undefined): Promise<Usuario | null> {
  if (!cookie || cookie.length > 100) return null;
  const [u] = await b.query<LinhaUsuario>(
    `select u.id, u.agencia_id, u.nome, u.email, u.papel from sessoes s join usuarios u on u.id = s.usuario_id
     where s.id = $1 and s.expira_em > now()`, [impressao(cookie)]);
  return u ? paraUsuario(u) : null;
}

export async function encerrarSessao(b: Banco, cookie: string | undefined): Promise<void> {
  if (cookie) await b.query("delete from sessoes where id = $1", [impressao(cookie)]);
}

// ---------- Equipe ----------

export async function equipe(b: Banco, agenciaId: string): Promise<Usuario[]> {
  const rs = await b.query<LinhaUsuario>(
    "select id, agencia_id, nome, email, papel from usuarios where agencia_id = $1 order by criado_em", [agenciaId]);
  return rs.map(paraUsuario);
}

async function quantosDonos(b: Banco, agenciaId: string): Promise<number> {
  const [{ n }] = await b.query<{ n: number }>("select count(*)::int as n from usuarios where agencia_id = $1 and papel = 'dono'", [agenciaId]);
  return n;
}

// Só o dono chama (conferido na tela). Devolve o código do link.
export async function criarConvite(b: Banco, agenciaId: string, papel: Papel): Promise<string> {
  const c = codigo();
  await b.query(
    `insert into convites (id, agencia_id, tipo, papel, expira_em) values ($1, $2, 'convite', $3, now() + interval '${CONVITE_DIAS} days')`,
    [impressao(c), agenciaId, papel]);
  return c;
}

export async function criarLinkSenha(b: Banco, agenciaId: string, usuarioId: string): Promise<string | null> {
  const [u] = await b.query("select id from usuarios where id = $1 and agencia_id = $2", [usuarioId, agenciaId]);
  if (!u) return null;
  const c = codigo();
  await b.query(
    `insert into convites (id, agencia_id, tipo, usuario_id, expira_em) values ($1, $2, 'senha', $3, now() + interval '${CONVITE_DIAS} days')`,
    [impressao(c), agenciaId, usuarioId]);
  return c;
}

export interface Convite { tipo: "convite" | "senha"; agencia: string; papel: Papel | null; usuario: { nome: string; email: string } | null }

export async function lerConvite(b: Banco, c: string): Promise<Convite | null> {
  if (!/^[A-Za-z0-9_-]{20,60}$/.test(c)) return null;
  const [r] = await b.query<{ tipo: "convite" | "senha"; agencia: string; papel: Papel | null; nome: string | null; email: string | null }>(
    `select v.tipo, a.nome as agencia, v.papel, u.nome, u.email from convites v
     join agencias a on a.id = v.agencia_id left join usuarios u on u.id = v.usuario_id
     where v.id = $1 and v.usado_em is null and v.expira_em > now()`, [impressao(c)]);
  if (!r) return null;
  return { tipo: r.tipo, agencia: r.agencia, papel: r.papel, usuario: r.nome && r.email ? { nome: r.nome, email: r.email } : null };
}

// Aceita o convite (cria a pessoa) ou define a nova senha. Uso único.
export async function usarConvite(
  b: Banco, c: string, d: { nome?: string; email?: string; senha: string },
): Promise<Usuario | string> {
  if (!/^[A-Za-z0-9_-]{20,60}$/.test(c)) return "Link inválido ou vencido. Peça um novo.";
  return b.transacao(async (t) => {
    const [v] = await t.query<{ id: string; agencia_id: string; tipo: "convite" | "senha"; papel: Papel | null; usuario_id: string | null }>(
      `select id, agencia_id, tipo, papel, usuario_id from convites
       where id = $1 and usado_em is null and expira_em > now() for update`, [impressao(c)]);
    if (!v) return "Link inválido ou vencido. Peça um novo.";
    if (v.tipo === "senha") {
      if (d.senha.length < SENHA_MIN) return `A senha precisa ter pelo menos ${SENHA_MIN} caracteres.`;
      if (d.senha.length > 200) return "Senha muito longa.";
      const [u] = await t.query<LinhaUsuario>(
        "update usuarios set senha = $2 where id = $1 returning id, agencia_id, nome, email, papel",
        [v.usuario_id, await guardarSenha(d.senha)]);
      if (!u) return "Esta pessoa não está mais na equipe.";
      await t.query("delete from sessoes where usuario_id = $1", [u.id]); // sai de todos os aparelhos
      await t.query("update convites set usado_em = now() where id = $1", [v.id]);
      return paraUsuario(u);
    }
    const erro = validarPessoa(d.nome ?? "", d.email ?? "", d.senha);
    if (erro) return erro;
    if ((await t.query("select 1 from usuarios where email = $1", [normalizarEmail(d.email!)])).length) {
      return "Já existe uma conta com este e-mail.";
    }
    const [u] = await t.query<LinhaUsuario>(
      `insert into usuarios (agencia_id, nome, email, senha, papel) values ($1, $2, $3, $4, $5)
       returning id, agencia_id, nome, email, papel`,
      [v.agencia_id, d.nome!.trim(), normalizarEmail(d.email!), await guardarSenha(d.senha), v.papel ?? "ve"]);
    await t.query("update convites set usado_em = now() where id = $1", [v.id]);
    return paraUsuario(u);
  });
}

export async function mudarPapel(b: Banco, agenciaId: string, usuarioId: string, papel: Papel): Promise<string | null> {
  const [u] = await b.query<{ papel: Papel }>("select papel from usuarios where id = $1 and agencia_id = $2", [usuarioId, agenciaId]);
  if (!u) return "Pessoa não encontrada.";
  if (u.papel === "dono" && papel !== "dono" && (await quantosDonos(b, agenciaId)) <= 1) return "A agência precisa de pelo menos um dono.";
  await b.query("update usuarios set papel = $3 where id = $1 and agencia_id = $2", [usuarioId, agenciaId, papel]);
  return null;
}

export async function removerPessoa(b: Banco, agenciaId: string, usuarioId: string): Promise<string | null> {
  const [u] = await b.query<{ papel: Papel }>("select papel from usuarios where id = $1 and agencia_id = $2", [usuarioId, agenciaId]);
  if (!u) return "Pessoa não encontrada.";
  if (u.papel === "dono" && (await quantosDonos(b, agenciaId)) <= 1) return "A agência precisa de pelo menos um dono.";
  await b.query("delete from usuarios where id = $1 and agencia_id = $2", [usuarioId, agenciaId]); // sessões vão junto
  return null;
}
