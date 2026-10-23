"use client";

// Abre a janela de impressão do navegador, onde dá para "Salvar como PDF".
// A folha de estilo de impressão esconde este botão e ajusta as páginas.
export function BotaoPdf() {
  return (
    <button type="button" className="op-pdf" onClick={() => window.print()}>
      Baixar PDF
    </button>
  );
}
