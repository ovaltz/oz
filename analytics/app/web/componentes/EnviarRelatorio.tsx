"use client";

import { useState } from "react";
import type { ConteudoRelatorio } from "@oz/analytics-core/relatorio";
import { OnePage } from "./OnePage.tsx";

// Comentário à esquerda, prévia ao vivo do que o cliente vai ver.
export function EnviarRelatorio({ acao, conteudo, agencia, logoAgencia, logoCliente, comentarioInicial }: {
  acao: (f: FormData) => Promise<void>;
  conteudo: ConteudoRelatorio;
  agencia: string;
  logoAgencia: string | null;
  logoCliente: string | null;
  comentarioInicial: string;
}) {
  const [comentario, setComentario] = useState(comentarioInicial);
  const [enviando, setEnviando] = useState(false);
  return (
    <div className="enviar">
      <form action={acao} onSubmit={() => setEnviando(true)} className="cartao enviar-form">
        <label className="campo">
          <span>Comentário da agência <span className="suave">(opcional)</span></span>
          <textarea
            name="comentario" rows={6} maxLength={1500} value={comentario}
            onChange={(e) => setComentario(e.target.value)}
            placeholder="Ex.: Mês muito bom! O anúncio de depoimento foi o campeão. Para o próximo mês vamos aumentar a verba dele e testar dois criativos novos."
          />
          <span className="suave dica">Aparece logo no começo do relatório, com o nome da agência.</span>
        </label>
        <button className="botao" disabled={enviando}>{enviando ? "Enviando…" : "Enviar para o cliente"}</button>
        <span className="suave dica">O cliente passa a ver este relatório no link dele (substitui o anterior). Depois de enviado, os números não mudam.</span>
      </form>
      <div className="enviar-previa">
        <p className="rotulo" style={{ margin: "0 0 10px" }}>Prévia · como o cliente vai ver</p>
        <div className="previa-moldura">
          <OnePage conteudo={conteudo} comentario={comentario.trim()} agencia={agencia} logoAgencia={logoAgencia} logoCliente={logoCliente} pdf={false} />
        </div>
      </div>
    </div>
  );
}
