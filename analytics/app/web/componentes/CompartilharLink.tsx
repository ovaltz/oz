"use client";

import { useState } from "react";

export function CompartilharLink({ url, cliente }: { url: string; cliente: string }) {
  const [copiado, setCopiado] = useState(false);
  const texto = `Olá! O relatório de resultados de ${cliente} já está disponível: ${url}`;
  return (
    <div className="linha" style={{ alignItems: "center", gap: 8 }}>
      <input readOnly value={url} aria-label="Link do cliente" className="link-campo" onFocus={(e) => e.target.select()} />
      <button type="button" className="pilula" onClick={async () => {
        try { await navigator.clipboard.writeText(url); setCopiado(true); setTimeout(() => setCopiado(false), 2000); } catch { /* sem permissão: a pessoa copia do campo */ }
      }}>{copiado ? "Copiado ✓" : "Copiar link"}</button>
      <a className="pilula" href={`https://wa.me/?text=${encodeURIComponent(texto)}`} target="_blank" rel="noopener noreferrer">Enviar no WhatsApp</a>
      <a className="pilula" href={`mailto:?subject=${encodeURIComponent(`Relatório de resultados · ${cliente}`)}&body=${encodeURIComponent(texto)}`}>Enviar por e-mail</a>
      <a className="pilula" href={url} target="_blank" rel="noopener noreferrer">Abrir como o cliente vê</a>
    </div>
  );
}
