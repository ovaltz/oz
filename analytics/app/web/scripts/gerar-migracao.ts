// Gera os arquivos SQL para colar no Supabase a partir de lib/esquema.ts.
//   npm run migracao
import { writeFileSync } from "node:fs";
import { migracaoSql, testeVisitanteSql } from "../lib/esquema.ts";

const pasta = new URL("../supabase/migracoes/", import.meta.url);
writeFileSync(new URL("0001_oz_analytics.sql", pasta), migracaoSql());
writeFileSync(new URL("0001_teste_visitante.sql", pasta), testeVisitanteSql());
console.log("Gerados: supabase/migracoes/0001_oz_analytics.sql e 0001_teste_visitante.sql");
