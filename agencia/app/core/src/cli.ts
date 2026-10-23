// Resumo do dia pela linha de comando, sem abrir a tela.
//   node src/cli.ts                 hoje, como Dono
//   node src/cli.ts 2026-10-23 ana  outra data, como outra pessoa da agência de exemplo

import { espacoExemplo } from "./exemplo.ts";
import { NOME_PERFIL, NOME_STATUS, dataPorExtenso, porcento } from "./formato.ts";
import { esteira, oQueFazer, prazosDoMes } from "./prazos.ts";
import { verJob } from "./permissoes.ts";

const hoje = process.argv[2] ?? new Date().toISOString().slice(0, 10);
const e = espacoExemplo(hoje);
const quem = e.membros.find((m) => m.id === (process.argv[3] ?? "valter"));
if (!quem) {
  console.error(`Pessoa não encontrada. Use: ${e.membros.map((m) => m.id).join(", ")}`);
  process.exit(1);
}

console.log(`${dataPorExtenso(hoje)} · ${quem.nome} (${NOME_PERFIL[quem.perfil]})\n`);
console.log("O QUE FAZER AGORA");
const alertas = oQueFazer(e, quem, hoje);
if (alertas.length === 0) console.log("  Nada urgente.");
for (const a of alertas) console.log(`  ${a.titulo}: ${a.texto}`);

console.log("\nESTEIRA");
for (const col of esteira(e.jobs.filter((j) => verJob(quem, j, hoje)), hoje)) {
  console.log(`  ${NOME_STATUS[col.status].padEnd(10)} ${col.jobs.length}`);
}

const p = prazosDoMes(e, hoje);
console.log(`\nPRAZOS DO MÊS: ${p.taxa === null ? "nenhuma entrega ainda" : porcento(p.taxa) + " no prazo"}`);
console.log(`  atrasos: cliente ${p.culpa.cliente} · agência ${p.culpa.agencia} · externo ${p.culpa.externo}`);
