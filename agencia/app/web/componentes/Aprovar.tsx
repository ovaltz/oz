"use client";

// Pedir aprovação (prévia, entrega, briefing ou orçamento) e mostrar os links gerados.

import { useState, useTransition } from "react";
import { useRouter } from "next/navigation";
import { primeiroNome } from "@oz/agencia-core/formato";
import { cancelarAprovacao, pedirAprovacao, type Aprovador, type LinkAprovador } from "@/app/acoes.ts";

const OBJETOS = { previa: "Prévia", entrega: "Entrega final", briefing: "Briefing" } as const;

export function LinksGerados({ links, agencia, oque }: { links: LinkAprovador[]; agencia: string; oque: string }) {
  const [copiado, setCopiado] = useState<string>();
  return (
    <div className="alerta ok">
      <strong>Links prontos. Copie agora: eles não aparecem de novo.</strong>
      {links.map((l) => {
        const texto = `Olá, ${primeiroNome(l.nome)}! A ${agencia} enviou ${oque} para a sua aprovação: ${l.link}`;
        return (
          <div key={l.link} style={{ display: "flex", flexDirection: "column", gap: 6, borderTop: "1px solid var(--borda)", paddingTop: 8 }}>
            <span>{l.ordem} · {l.nome}{l.email ? ` · ${l.email}` : ""}</span>
            <code className="mono" style={{ wordBreak: "break-all", fontSize: 12 }}>{l.link}</code>
            <div className="linha">
              <button type="button" className="botao pequeno" onClick={() => navigator.clipboard.writeText(l.link).then(() => setCopiado(l.link))}>
                {copiado === l.link ? "Copiado" : "Copiar link"}
              </button>
              {l.email && (
                <a className="botao-linha pequeno" href={`mailto:${l.email}?subject=${encodeURIComponent(`Aprovação: ${oque}`)}&body=${encodeURIComponent(texto)}`}>
                  Mandar por e-mail
                </a>
              )}
              <a className="botao-linha pequeno" href={`https://wa.me/?text=${encodeURIComponent(texto)}`} target="_blank" rel="noreferrer">
                Mandar no WhatsApp
              </a>
            </div>
          </div>
        );
      })}
      <span style={{ fontSize: 13 }}>Cada link é pessoal: quem abre aprova em nome daquela pessoa.</span>
    </div>
  );
}

export function Aprovadores({ lista, mudar }: { lista: Aprovador[]; mudar: (l: Aprovador[]) => void }) {
  const set = (i: number, p: Partial<Aprovador>) => mudar(lista.map((a, n) => (n === i ? { ...a, ...p } : a)));
  return (
    <div className="campo" role="group" aria-label="Quem aprova">
      Quem aprova (mesma etapa = ao mesmo tempo; etapa 2 só depois da 1)
      {lista.map((a, i) => (
        <div key={i} className="linha" style={{ flexWrap: "wrap" }}>
          <input aria-label="Nome" placeholder="Nome" value={a.nome} onChange={(ev) => set(i, { nome: ev.target.value })} style={{ flex: "2 1 140px" }} />
          <input aria-label="E-mail" placeholder="E-mail (opcional)" type="email" value={a.email} onChange={(ev) => set(i, { email: ev.target.value })} style={{ flex: "2 1 160px" }} />
          <select aria-label="Etapa" value={a.ordem} onChange={(ev) => set(i, { ordem: Number(ev.target.value) })}>
            {[1, 2, 3, 4].map((n) => <option key={n} value={n}>Etapa {n}</option>)}
          </select>
          {lista.length > 1 && <button type="button" className="botao-linha pequeno" onClick={() => mudar(lista.filter((_, n) => n !== i))}>Tirar</button>}
        </div>
      ))}
      <div>
        <button type="button" className="botao-linha pequeno" onClick={() => mudar([...lista, { nome: "", email: "", ordem: lista.at(-1)?.ordem ?? 1 }])}>
          + Pessoa
        </button>
      </div>
    </div>
  );
}

export function PedirAprovacao({ jobId, agencia, orcamentoId, versaoOrcamento }: {
  jobId: string; agencia: string; orcamentoId?: string; versaoOrcamento?: string;
}) {
  const router = useRouter();
  const ehOrcamento = !!orcamentoId;
  const [objeto, setObjeto] = useState<keyof typeof OBJETOS>("previa");
  const [versao, setVersao] = useState(versaoOrcamento ?? "");
  const [lista, setLista] = useState<Aprovador[]>([{ nome: "", email: "", ordem: 1 }]);
  const [erro, setErro] = useState<string>();
  const [links, setLinks] = useState<LinkAprovador[]>();
  const [pendente, iniciar] = useTransition();

  if (links) return <LinksGerados links={links} agencia={agencia} oque={ehOrcamento ? `o orçamento ${versao}` : versao} />;

  return (
    <form
      className="cartao azul"
      onSubmit={(ev) => {
        ev.preventDefault();
        iniciar(async () => {
          const r = await pedirAprovacao({ jobId, objeto: ehOrcamento ? "orcamento" : objeto, versao, aprovadores: lista, orcamentoId });
          setErro(r.erro);
          if (r.links) { setLinks(r.links); router.refresh(); }
        });
      }}
    >
      <span className="rotulo azul-texto">{ehOrcamento ? "Enviar orçamento para aprovação" : "Pedir aprovação"}</span>
      {!ehOrcamento && (
        <div className="grade">
          <label className="campo">
            O quê
            <select value={objeto} onChange={(ev) => setObjeto(ev.target.value as keyof typeof OBJETOS)}>
              {Object.entries(OBJETOS).map(([k, v]) => <option key={k} value={k}>{v}</option>)}
            </select>
          </label>
          <label className="campo">Versão<input value={versao} onChange={(ev) => setVersao(ev.target.value)} placeholder="ex.: Key visual v2" maxLength={120} /></label>
        </div>
      )}
      <Aprovadores lista={lista} mudar={setLista} />
      {ehOrcamento && <span className="suave" style={{ fontSize: 13 }}>Depois de enviado, o orçamento fica travado. Para mudar, crie uma nova versão.</span>}
      {erro && <p className="erro" role="alert">{erro}</p>}
      <div><button className="botao" disabled={pendente}>{pendente ? "Gerando links…" : "Gerar links de aprovação"}</button></div>
    </form>
  );
}

export function CancelarAprovacao({ rodadaId, jobId }: { rodadaId: string; jobId: string }) {
  const router = useRouter();
  const [pendente, iniciar] = useTransition();
  const [erro, setErro] = useState<string>();
  return (
    <span className="linha">
      <button
        className="botao-linha pequeno"
        disabled={pendente}
        onClick={() => confirm("Cancelar esta aprovação? Os links enviados param de funcionar.") &&
          iniciar(async () => { const r = await cancelarAprovacao(rodadaId, jobId); setErro(r.erro); router.refresh(); })}
      >
        Cancelar aprovação
      </button>
      {erro && <span className="ruim">{erro}</span>}
    </span>
  );
}
