"use client";

import { useActionState } from "react";
import Link from "next/link";
import type { ResultadoImportar } from "@/app/acoes.ts";

const NOMES: Record<string, string> = {
  data: "dia", campanha: "campanha", conjunto: "conjunto", anuncio: "anúncio", investimento: "investimento",
  impressoes: "impressões", alcance: "alcance", cliques: "cliques", resultados: "resultados",
  valorVendas: "valor das vendas", engajamento: "engajamento", seguidores: "seguidores",
};

export function FormImportar({ acao, clienteId }: {
  acao: (r: ResultadoImportar | null, f: FormData) => Promise<ResultadoImportar>;
  clienteId: string;
}) {
  const [r, enviar, enviando] = useActionState(acao, null);
  return (
    <form action={enviar} className="formulario">
      <label className="campo">
        <span>De qual plataforma é a planilha?</span>
        <select name="plataforma" defaultValue="meta">
          <option value="meta">Meta (Instagram / Facebook)</option>
          <option value="tiktok">TikTok</option>
          <option value="google_ads">Google Ads</option>
          <option value="youtube">YouTube</option>
          <option value="ga4">Google Analytics</option>
        </select>
      </label>
      <label className="campo">
        <span>Planilha (.csv)</span>
        <input type="file" name="arquivo" accept=".csv,text/csv" required />
        <span className="suave dica">
          No gerenciador de anúncios: escolha o período, divida por <strong>dia</strong> e exporte como CSV.
          Pode importar de novo o mesmo período: os dias repetidos são atualizados, não somados.
        </span>
      </label>
      <div><button className="botao" disabled={enviando}>{enviando ? "Importando…" : "Importar"}</button></div>

      {r && (
        <div className={r.ok ? "aviso-ok" : "erro"} role="status">
          <p style={{ margin: 0 }}>{r.mensagem}</p>
          {r.avisos.map((a) => <p key={a} style={{ margin: "6px 0 0" }}>{a}</p>)}
          {r.colunas.length > 0 && <p className="suave" style={{ margin: "6px 0 0", fontSize: 13 }}>Colunas reconhecidas: {r.colunas.map((c) => NOMES[c] ?? c).join(", ")}</p>}
          {r.ok && <p style={{ margin: "14px 0 0" }}><Link style={{ display: "inline-block" }} href={`/clientes/${clienteId}`} className="botao">Ver o painel</Link></p>}
        </div>
      )}
    </form>
  );
}
