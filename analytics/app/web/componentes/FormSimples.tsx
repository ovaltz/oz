"use client";

import { startTransition, useActionState } from "react";

// Formulário com mensagem de erro e botão que mostra "Aguarde…" enquanto envia.
// Envia pelo onSubmit (e não pelo action do form) para o React não limpar os campos
// quando volta um erro: a pessoa só corrige o que estava errado.
export function FormSimples({ acao, botao, children }: {
  acao: (e: string | null, f: FormData) => Promise<string | null>;
  botao: string;
  children: React.ReactNode;
}) {
  const [erro, enviar, enviando] = useActionState(acao, null);
  return (
    <form
      className="formulario"
      onSubmit={(e) => {
        e.preventDefault();
        const dados = new FormData(e.currentTarget);
        startTransition(() => enviar(dados));
      }}
    >
      {children}
      {erro && <p className="erro" role="alert">{erro}</p>}
      <div><button className="botao" disabled={enviando}>{enviando ? "Aguarde…" : botao}</button></div>
    </form>
  );
}
