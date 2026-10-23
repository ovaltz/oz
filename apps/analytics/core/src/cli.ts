// Teste pela linha de comando, sem interface:
//   node src/cli.ts <planilha.csv> [--objetivo vender|contatos|alcance|organico] [--meta N] [--margem 0.3] [--plataforma meta]
// Divide o período em duas metades (anterior × atual) para comparar.

import { readFileSync } from "node:fs";
import { importarCsv } from "./importar.ts";
import { indicadores, PRINCIPAL, ranking, alertas, resumo, fmt, type Cliente } from "./analise.ts";
import { somar, type Objetivo, type Plataforma } from "./modelo.ts";

const args = process.argv.slice(2);
const opc = (nome: string) => { const i = args.indexOf(`--${nome}`); return i >= 0 ? args[i + 1] : undefined; };
const arquivo = args.find((a, i) => !a.startsWith("--") && !args[i - 1]?.startsWith("--"));
if (!arquivo) { console.error("Uso: node src/cli.ts <planilha.csv> [--objetivo vender] [--meta 4] [--margem 0.3]"); process.exit(1); }

const { linhas, avisos, colunasReconhecidas } = importarCsv(readFileSync(arquivo, "utf8"), (opc("plataforma") ?? "meta") as Plataforma);
const objetivo = (opc("objetivo") ?? "vender") as Objetivo;
const cliente: Cliente = {
  nome: "Cliente",
  objetivo,
  meta: opc("meta") ? Number(opc("meta")) : undefined,
  margem: opc("margem") ? Number(opc("margem")) : undefined,
};

const datas = [...new Set(linhas.map((l) => l.data))].sort();
const corte = datas[Math.floor(datas.length / 2)] ?? "";
const anterior = linhas.filter((l) => l.data < corte);
const atual = linhas.filter((l) => l.data >= corte);

console.log(`${linhas.length} linhas · colunas: ${colunasReconhecidas.join(", ")}`);
for (const a of avisos) console.log(`aviso: ${a}`);
console.log(`\nRESUMO\n${resumo(cliente, atual, anterior)}`);
const i = indicadores(somar(atual));
console.log(`\nNÚMEROS (período atual)`);
for (const [k, v] of Object.entries(i)) console.log(`  ${k}: ${v === null ? "—" : fmt(v)}`);
console.log(`\nRANKING por ${PRINCIPAL[objetivo].nome}`);
ranking(linhas, PRINCIPAL[objetivo].metrica).forEach((r, n) => console.log(`  ${n + 1}. ${r.anuncio} (${r.campanha}): ${fmt(r.valor)}`));
console.log(`\nALERTAS`);
for (const a of alertas(atual, anterior, objetivo)) console.log(`  [${a.tipo}] ${a.texto}`);
