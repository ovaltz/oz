"use client";

import { useActionState } from "react";

// Envio de logo (PNG, JPG ou WEBP até 500 KB), com prévia do atual e opção de tirar.
export function FormLogo({ acao, atual, children }: {
  acao: (m: string | null, f: FormData) => Promise<string | null>;
  atual: string | null;
  children?: React.ReactNode;
}) {
  const [msg, enviar, enviando] = useActionState(acao, null);
  return (
    <form action={enviar} className="formulario">
      {children}
      <div className="campo">
        <span>Logo</span>
        {atual && <img src={`${atual}?v=${msg ?? ""}`} alt="Logo atual" style={{ maxHeight: 64, maxWidth: 220, objectFit: "contain", background: "#f4f3f0", borderRadius: 10, padding: 8, alignSelf: "flex-start" }} />}
        <input type="file" name="logo" accept="image/png,image/jpeg,image/webp" aria-label="Arquivo do logo" />
        <span className="suave dica">PNG, JPG ou WEBP, até 500 KB. Aparece no topo do relatório do cliente (fundo claro).</span>
        {atual && <label className="suave" style={{ fontSize: 14 }}><input type="checkbox" name="tirar" value="1" /> Tirar o logo</label>}
      </div>
      {msg && <p className={msg.endsWith(".") && !msg.startsWith("O logo") && !msg.startsWith("Escolha") && !msg.startsWith("Escreva") && !msg.startsWith("Nome") ? "aviso-ok" : "erro"} role="status" style={{ margin: 0 }}>{msg}</p>}
      <div><button className="botao" disabled={enviando}>{enviando ? "Salvando…" : "Salvar"}</button></div>
    </form>
  );
}
