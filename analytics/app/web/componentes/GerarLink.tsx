"use client";

import { useActionState, useState } from "react";

// Botão que gera um link (convite ou nova senha) e mostra para copiar.
export function GerarLink({ acao, botao, aviso, children }: {
  acao: (l: string | null, f: FormData) => Promise<string | null>;
  botao: string;
  aviso: string;
  children?: React.ReactNode;
}) {
  const [link, gerar, gerando] = useActionState(acao, null);
  const [copiado, setCopiado] = useState(false);
  return (
    <form action={gerar} className="linha" style={{ alignItems: "center", gap: 8 }}>
      {children}
      <button className="pilula" disabled={gerando}>{gerando ? "Gerando…" : botao}</button>
      {link && (
        <>
          <input readOnly value={link} className="link-campo" aria-label="Link gerado" onFocus={(e) => e.target.select()} />
          <button type="button" className="pilula" onClick={async () => {
            try { await navigator.clipboard.writeText(link); setCopiado(true); } catch { /* copia do campo */ }
          }}>{copiado ? "Copiado ✓" : "Copiar"}</button>
          <span className="suave" style={{ fontSize: 13, flexBasis: "100%" }}>{aviso}</span>
        </>
      )}
    </form>
  );
}
