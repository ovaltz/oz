import type { NextConfig } from "next";

const config: NextConfig = {
  transpilePackages: ["@oz/analytics-core"],
  // O PGlite carrega arquivos próprios (WebAssembly) e não deve ser empacotado.
  serverExternalPackages: ["@electric-sql/pglite"],
};

export default config;
