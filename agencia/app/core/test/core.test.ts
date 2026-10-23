import { test } from "node:test";
import assert from "node:assert/strict";
import { codigoContrato, codigoJob, codigoOrcamento, dataCurta, diasEntre, primeiroNome, quando, reais, somarDias } from "../src/formato.ts";
import { esteira, oQueFazer, prazo, prazosDoMes, validarMudancaData } from "../src/prazos.ts";
import { faixaHistorico, margem, porHoras, total } from "../src/preco.ts";
import * as pode from "../src/permissoes.ts";
import { espacoExemplo } from "../src/exemplo.ts";
import type { Job, Membro } from "../src/modelo.ts";

const HOJE = "2026-10-23";
const e = espacoExemplo(HOJE);
const membro = (id: string) => e.membros.find((m) => m.id === id)!;
const job = (p: Partial<Job>): Job => ({
  id: "j", clienteId: "c", numero: 1, campanha: "X", descricao: "", status: "producao", equipe: [], chegada: "2026-10-01", ...p,
});

test("códigos: cliente, job, orçamento e contrato", () => {
  assert.equal(codigoJob({ numero: 3 }, { numero: 7 }), "0003-0007");
  assert.equal(codigoOrcamento({ numero: 3 }, { numero: 7 }, { versao: 2 }), "ORC-0003-0007 v2");
  assert.equal(codigoContrato({ numero: 3 }, { numero: 1 }), "CTR-0003");
  assert.equal(codigoContrato({ numero: 1 }, { numero: 2 }), "CTR-0001-02");
  assert.equal(codigoJob({ numero: 12345 }, { numero: 1 }), "12345-0001");
});

test("datas e dinheiro no formato brasileiro", () => {
  assert.equal(dataCurta("2026-10-23"), "23/10");
  assert.equal(diasEntre("2026-10-20", "2026-10-23"), 3);
  assert.equal(somarDias("2026-10-30", 3), "2026-11-02");
  assert.equal(quando("2026-10-22", HOJE), "ontem");
  assert.equal(quando("2026-10-24", HOJE), "amanhã");
  assert.equal(quando("2026-10-28", HOJE), "qua 28/10");
  assert.equal(reais(12600), "R$ 12.600");
  assert.equal(primeiroNome("Paula Reis"), "Paula");
  assert.equal(primeiroNome("Dra. Renata Lima"), "Dra. Renata");
});

test("prazo: atrasado, hoje, no prazo, entregue com atraso", () => {
  assert.deepEqual(prazo(job({ entregaPrevista: "2026-10-22" }), HOJE), { tipo: "atrasado", dias: 1 });
  assert.deepEqual(prazo(job({ entregaPrevista: HOJE }), HOJE), { tipo: "hoje" });
  assert.deepEqual(prazo(job({ entregaPrevista: "2026-10-30" }), HOJE), { tipo: "no_prazo", dias: 7 });
  assert.deepEqual(prazo(job({ status: "entregue", entregaPrevista: "2026-10-18", entregaReal: "2026-10-20" }), HOJE),
    { tipo: "entregue", diasDepois: 2 });
  assert.deepEqual(prazo(job({}), HOJE), { tipo: "sem_data" });
});

test("mudança de data: mesmas regras do banco (motivo, culpa, etiqueta)", () => {
  assert.deepEqual(validarMudancaData({ campo: "entregaPrevista", depois: "2026-11-01" }), [], "primeira vez não precisa de motivo");
  const erros = validarMudancaData({ campo: "entregaPrevista", antes: "2026-10-30", depois: "2026-11-01" });
  assert.equal(erros.length, 3);
  assert.deepEqual(validarMudancaData({ campo: "entregaPrevista", antes: "2026-10-30", depois: "2026-11-01",
    motivo: "Cliente atrasou", culpa: "cliente", etiqueta: "material" }), []);
  assert.deepEqual(validarMudancaData({ campo: "chegada", antes: "2026-10-01", depois: "2026-10-02",
    motivo: "Digitei errado", culpa: "agencia" }), [], "chegada não aparece para o cliente: sem etiqueta");
  assert.deepEqual(validarMudancaData({ campo: "entregaPrevista", antes: "2026-10-30", depois: "" }), ["Escolha a nova data."]);
});

test("permissões espelham o banco", () => {
  assert.equal(pode.verValores("criacao"), false);
  assert.equal(pode.verMargem("atendimento"), false);
  assert.equal(pode.verCobrancas("atendimento"), true);
  assert.equal(pode.mexerEmCobrancas("atendimento"), false);
  assert.equal(pode.ajusteSensivelEmCobranca("financeiro"), false);
  assert.equal(pode.ajusteSensivelEmCobranca("dono"), true);
  const j = e.jobs.find((x) => x.id === "lv-7")!;
  assert.equal(pode.verJob(membro("marina"), j, HOJE), true);
  assert.equal(pode.verJob(membro("diego"), j, HOJE), false, "Criação fora do job não vê");
  assert.equal(pode.moverJob(membro("bia"), j, HOJE), true);
  assert.equal(pode.verJob(membro("bia"), j, "2027-06-01"), false, "freelancer vencido não vê nada");
  assert.equal(pode.pedirAprovacao(membro("marina"), j, "orcamento", HOJE), false);
  assert.equal(pode.pedirAprovacao(membro("marina"), j, "previa", HOJE), true);
});

test("o que fazer agora (Dono): atraso primeiro, depois aprovação parada, orçamento aprovado, cliente parado", () => {
  const a = oQueFazer(e, membro("valter"), HOJE);
  assert.deepEqual(a.map((x) => x.tipo), ["atraso", "aprovacao_parada", "orcamento_aprovado", "esperando_cliente"]);
  assert.equal(a[0].jobId, "cs-4");
  assert.match(a[1].texto, /Paula Reis \(etapa 2 de 2\)/);
  assert.equal(a[2].jobId, "af-2");
});

test("o que fazer agora (Criação): só os jobs dela, sem orçamento", () => {
  const a = oQueFazer(e, membro("marina"), HOJE);
  assert.ok(a.length > 0);
  for (const x of a) assert.ok(e.jobs.find((j) => j.id === x.jobId)!.equipe.includes("marina"), x.jobId);
  assert.ok(!a.some((x) => x.tipo === "orcamento_aprovado"));
});

test("esteira: colunas na ordem, entregues só da última semana", () => {
  const cols = esteira(e.jobs, HOJE);
  assert.deepEqual(cols.map((c) => c.status), ["entrada", "briefing", "producao", "aprovacao", "ajustes", "entregue"]);
  assert.equal(cols.find((c) => c.status === "entregue")!.jobs.length, 2);
  assert.equal(cols.reduce((s, c) => s + c.jobs.length, 0), 14);
});

test("prazos do mês: entregas no prazo e atrasos por culpa", () => {
  const p = prazosDoMes(e, HOJE);
  assert.equal(p.entregues, 2);
  assert.equal(p.noPrazo, 1, "Plano anual foi entregue 2 dias depois");
  assert.deepEqual(p.culpa, { cliente: 2, agencia: 1, externo: 0 });
});

test("preço: por horas, total, margem e faixa de jobs parecidos", () => {
  const itens = porHoras([
    { funcao: "Direção de arte", horas: 24, valorHora: 180 },
    { funcao: "Redação", horas: 0, valorHora: 150 },
    { funcao: "Design", horas: 40, valorHora: 140 },
  ]);
  assert.equal(itens.length, 2, "função sem horas não entra");
  assert.equal(total(itens), 9920);
  assert.equal(margem(itens), null, "sem custo não calcula margem");
  const verao = e.orcamentos.find((o) => o.jobId === "lv-7" && o.versao === 2)!;
  assert.equal(total(verao.itens), 12600);
  assert.equal(Math.round(margem(verao.itens)! * 100), 39);
  assert.deepEqual(faixaHistorico([15800, 11000, 12600]), { min: 11000, max: 15800, mediana: 12600 });
  assert.equal(faixaHistorico([]), null);
});

test("exemplo: todo job aponta para cliente e equipe que existem", () => {
  const ids = new Set(e.membros.map((m: Membro) => m.id));
  for (const j of e.jobs) {
    assert.ok(e.clientes.some((c) => c.id === j.clienteId), j.id);
    for (const p of j.equipe) assert.ok(ids.has(p), `${j.id}: ${p}`);
  }
  const numeros = e.jobs.map((j) => `${j.clienteId}-${j.numero}`);
  assert.equal(new Set(numeros).size, numeros.length, "número de job repetido");
});
