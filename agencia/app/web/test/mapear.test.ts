import { test } from "node:test";
import assert from "node:assert/strict";
import { COLUNA_DATA, horaLocal, montarEspaco, type Linhas } from "../lib/mapear.ts";

const linhas = (p: Partial<Linhas> = {}): Linhas => ({
  agencia: { nome: "Estúdio Real", cor_primaria: null, endereco: null, email_contato: null, plano: "basico" },
  membros: [
    { user_id: "u1", perfil: "dono", nome: "Valter", ativo: true, acesso_ate: null },
    { user_id: "u2", perfil: "freelancer", nome: "Bia", ativo: true, acesso_ate: "2026-11-30T00:00:00+00:00" },
    { user_id: "u3", perfil: "criacao", nome: "Saiu", ativo: false, acesso_ate: null },
  ],
  clientes: [{ id: "c1", numero: 1, nome: "Loja" }],
  jobs: [{
    id: "j1", cliente_id: "c1", numero: 7, campanha: "Verão", descricao: null, status: "producao",
    chegada: "2026-10-06", inicio_previsto: null, inicio_real: "2026-10-09", entrega_prevista: "2026-10-24", entrega_real: null,
  }],
  equipe: [{ job_id: "j1", user_id: "u2" }],
  historico: [],
  drive: [{ cliente_id: "c1", tipo: "cliente" }],
  ...p,
});

test("horário do banco (UTC) vira horário de São Paulo", () => {
  assert.equal(horaLocal("2026-10-23T18:42:10.123+00:00"), "2026-10-23T15:42");
  assert.equal(horaLocal("2026-10-24T01:30:00+00:00"), "2026-10-23T22:30", "virada do dia");
});

test("linhas do banco viram o formato das telas", () => {
  const e = montarEspaco(linhas());
  assert.equal(e.agencia.cor, "#1a1a1a", "sem cor: usa uma neutra");
  assert.deepEqual(e.membros.map((m) => m.nome), ["Valter", "Bia"], "membro desativado some");
  assert.equal(e.membros[1].acessoAte, "2026-11-30");
  const j = e.jobs[0];
  assert.equal(j.entregaPrevista, "2026-10-24");
  assert.equal(j.inicioPrevisto, undefined);
  assert.deepEqual(j.equipe, ["u2"]);
  assert.equal(e.clientes[0].driveConectado, true);
});

test("histórico: mudança de data traz motivo, culpa e etiqueta; primeira marcação é só texto", () => {
  const h = (p: Partial<Linhas["historico"][number]>) => ({
    id: 1, job_id: "j1", autor: "u1", quando: "2026-10-15T12:30:00+00:00", tipo: "data", campo: "entrega_prevista",
    antes: null, depois: null, motivo: null, culpa: null, etiqueta: null, visivel_cliente: true, ...p,
  });
  const e = montarEspaco(linhas({
    historico: [
      h({ antes: "2026-10-17", depois: "2026-10-24", motivo: "Cliente pediu troca", culpa: "cliente", etiqueta: "ajustes" }),
      h({ id: 2, depois: "2026-10-17" }),
      h({ id: 3, tipo: "status", campo: "status", antes: "briefing", depois: "producao" }),
      h({ id: 4, tipo: "aprovacao", autor: null, campo: "previa", antes: "KV v2", depois: "aprovada por Carla" }),
    ],
  }));
  const [mudou, marcou, status, aprovacao] = e.eventos;
  assert.deepEqual(mudou.data, { campo: "entregaPrevista", antes: "2026-10-17", depois: "2026-10-24", motivo: "Cliente pediu troca", culpa: "cliente", etiqueta: "ajustes" });
  assert.equal(mudou.quando, "2026-10-15T09:30");
  assert.equal(marcou.data, undefined);
  assert.equal(marcou.texto, "Valter marcou a entrega prevista para 17/10");
  assert.equal(status.texto, "Valter moveu de Briefing para Produção");
  assert.equal(aprovacao.autor, "Cliente");
  assert.equal(aprovacao.texto, "KV v2: aprovada por Carla");
});

test("nomes das colunas de data batem com o banco", () => {
  assert.deepEqual(COLUNA_DATA, {
    chegada: "chegada", inicioPrevisto: "inicio_previsto", inicioReal: "inicio_real",
    entregaPrevista: "entrega_prevista", entregaReal: "entrega_real",
  });
});
