"use client";

import { useState } from "react";

// Aprovar ou pedir ajustes. Mesmas regras do banco (decidir_aprovacao):
// nome obrigatório; ao pedir ajustes, dizer o que mudar.
export function Decisao({ cor, versao, nomeInicial }: { cor: string; versao: string; nomeInicial: string }) {
  const [nome, setNome] = useState(nomeInicial);
  const [comentario, setComentario] = useState("");
  const [erro, setErro] = useState<string>();
  const [feito, setFeito] = useState<"aprovada" | "recusada">();

  function decidir(d: "aprovada" | "recusada") {
    if (nome.trim().length < 2) return setErro("Escreva seu nome.");
    if (d === "recusada" && comentario.trim().length < 3) return setErro("Conte o que precisa mudar.");
    setErro(undefined);
    setFeito(d);
  }

  if (feito) {
    return (
      <section className="cartao">
        <strong style={{ fontSize: 20 }}>{feito === "aprovada" ? `Obrigado, ${nome.trim()}. ${versao} aprovado.` : "Recebemos seus ajustes."}</strong>
        <span className="suave">
          Registramos seu nome, a data e a hora, a versão e o endereço de internet. (Exemplo: nesta versão de teste nada é gravado.)
        </span>
      </section>
    );
  }

  return (
    <section className="cartao">
      <label className="campo">
        Seu nome
        <input value={nome} onChange={(ev) => setNome(ev.target.value)} />
      </label>
      <label className="campo">
        Comentário (obrigatório se pedir ajustes)
        <textarea rows={3} placeholder="O que precisa mudar?" value={comentario} onChange={(ev) => setComentario(ev.target.value)} />
      </label>
      {erro && <p className="erro" role="alert">{erro}</p>}
      <div className="linha" style={{ gap: 10 }}>
        <button className="botao-cliente" style={{ background: cor }} onClick={() => decidir("aprovada")}>Aprovar {versao}</button>
        <button className="botao-cliente-linha" onClick={() => decidir("recusada")}>Pedir ajustes</button>
      </div>
      <span className="suave" style={{ fontSize: 13, lineHeight: 1.5 }}>
        Ao responder, registramos seu nome, a data e a hora, a versão e o endereço de internet (IP). Esse registro não pode ser alterado depois.
      </span>
    </section>
  );
}
