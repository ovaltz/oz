import { useState, type FormEvent } from "react";

interface Mensagem {
  de: "pessoa" | "ia";
  texto: string;
}

const BOAS_VINDAS: Mensagem = {
  de: "ia",
  texto:
    "Oi! Solte na tela suas referências, briefing e anotações. Quando o cérebro estiver ligado, eu converso, escrevo os pedidos e gero as imagens, vídeos e áudios aqui.",
};

/** Caixa de chat flutuante. O cérebro (Claude ou IA local) entra nos próximos marcos. */
export function Chat() {
  const [mensagens, setMensagens] = useState<Mensagem[]>([BOAS_VINDAS]);
  const [texto, setTexto] = useState("");
  const [aberto, setAberto] = useState(true);

  function enviar(e: FormEvent) {
    e.preventDefault();
    const t = texto.trim();
    if (!t) return;
    setMensagens((m) => [
      ...m,
      { de: "pessoa", texto: t },
      { de: "ia", texto: "Ainda não estou ligado a um cérebro. Isso chega no próximo marco." },
    ]);
    setTexto("");
  }

  if (!aberto) {
    return (
      <button className="chat-fechado" onClick={() => setAberto(true)}>
        Chat
      </button>
    );
  }

  return (
    <section className="chat" aria-label="Chat">
      <header>
        <span>Chat do projeto</span>
        <button className="icone" aria-label="Minimizar chat" onClick={() => setAberto(false)}>
          –
        </button>
      </header>
      <div className="chat-mensagens">
        {mensagens.map((m, i) => (
          <div key={i} className={`msg ${m.de}`}>
            {m.texto}
          </div>
        ))}
      </div>
      <form onSubmit={enviar}>
        <label htmlFor="pedido" className="so-leitor">
          Mensagem
        </label>
        <input id="pedido" value={texto} onChange={(e) => setTexto(e.target.value)} placeholder="Fale do seu jeito…" />
        <button type="submit" aria-label="Enviar">
          ↑
        </button>
      </form>
    </section>
  );
}
