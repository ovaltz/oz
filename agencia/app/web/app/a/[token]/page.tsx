import type { Metadata } from "next";
import { notFound } from "next/navigation";
import { NOME_CAMPO, NOME_ETIQUETA, dataCurta, reais } from "@oz/agencia-core/formato";
import { subtotal, total } from "@oz/agencia-core/preco";
import { Decisao } from "@/componentes/Decisao.tsx";
import { cliente, codigo } from "@/lib/ajudantes.ts";
import { hojeIso } from "@/lib/espaco.ts";
import { espacoExemplo } from "@oz/agencia-core/exemplo";

export const dynamic = "force-dynamic";
export const metadata: Metadata = { title: "Aprovação", robots: { index: false } };

// Página que o cliente abre pelo link, sem conta, com a marca da agência.
// Mostra só o que o banco libera em ver_aprovacao: nada de motivo, culpa, custo ou margem.
export default async function Aprovacao({ params }: { params: Promise<{ token: string }> }) {
  const { token } = await params;
  const hoje = hojeIso();
  const e = espacoExemplo(hoje);
  const r = e.rodadas.find((x) => x.token === token);
  if (!r) notFound();
  const j = e.jobs.find((x) => x.id === r.jobId)!;
  const c = cliente(e, j.clienteId);
  const etapa = r.etapas.filter((x) => x.status === "pendente").sort((a, b) => a.ordem - b.ordem)[0];
  const jaAprovaram = r.etapas.filter((x) => x.status === "aprovada");
  const orc = r.objeto === "orcamento" ? e.orcamentos.find((o) => o.jobId === j.id && o.status === "enviado") : undefined;
  const linha = e.eventos.filter((ev) => ev.jobId === j.id && ev.visivelCliente).sort((a, b) => b.quando.localeCompare(a.quando));
  const ag = e.agencia;

  return (
    <div className="cliente-pagina">
      <header className="cliente-topo">
        <div className="cliente-logo" style={{ background: ag.cor }} aria-hidden="true">{ag.nome.split(" ").map((p) => p[0]).join("").slice(0, 2)}</div>
        <div style={{ display: "flex", flexDirection: "column" }}>
          <strong style={{ fontSize: 18 }}>{ag.nome}</strong>
          <span className="suave" style={{ fontSize: 13 }}>Aprovação para {c.nome}</span>
        </div>
      </header>

      <main className="pagina" style={{ maxWidth: 920 }}>
        <div style={{ display: "flex", flexDirection: "column", gap: 6 }}>
          <span className="rotulo">Job {codigo(e, j)} · {j.campanha}</span>
          <h1 style={{ fontSize: 30 }}>
            {etapa ? `Olá, ${etapa.nome.split(" ")[0]}. ${jaAprovaram.length ? "Falta só você aprovar." : "Sua aprovação, por favor."}` : "Esta aprovação já foi concluída."}
          </h1>
          <span className="suave">
            {r.versao}, enviado em {dataCurta(r.enviadaEm)}.
            {jaAprovaram.length > 0 && ` ${jaAprovaram.map((x) => x.nome).join(" e ")} já ${jaAprovaram.length > 1 ? "aprovaram" : "aprovou"}.`}
          </span>
        </div>

        {orc ? (
          <section className="cartao">
            {orc.itens.map((i) => (
              <div key={i.descricao} className="entre">
                <span>{i.descricao} <span className="suave">· {i.quantidade} {i.unidade}</span></span>
                <span>{reais(subtotal(i))}</span>
              </div>
            ))}
            <div className="entre" style={{ borderTop: "1px solid #e4e2dc", paddingTop: 10, fontSize: 18 }}>
              <strong>Total</strong>
              <strong>{reais(total(orc.itens))}</strong>
            </div>
          </section>
        ) : (
          <section className="cartao" style={{ padding: 18 }}>
            <div className="previa">[prévia: {r.versao}]</div>
          </section>
        )}

        {etapa && <Decisao cor={ag.cor} versao={r.versao} nomeInicial={etapa.nome} />}

        <section className="colunas">
          <div className="cartao" style={{ flex: "1 1 300px" }}>
            <span className="rotulo">Quem aprova</span>
            {r.etapas.map((x) => (
              <div key={x.ordem + x.nome} className="entre">
                <span>{x.ordem} · {x === etapa ? <strong>{x.nome}</strong> : x.nome}</span>
                <span style={{ fontWeight: 600, color: x.status === "aprovada" ? "#1d7a45" : x === etapa ? "#8a5a00" : "#5c5a55" }}>
                  {x.status === "aprovada" ? `aprovou ${dataCurta(x.decididoEm!)}` : x === etapa ? "aguardando você" : "depois"}
                </span>
              </div>
            ))}
          </div>
          <div className="cartao" style={{ flex: "999 1 420px" }}>
            <span className="rotulo">Andamento do job</span>
            <div className="historico" style={{ gridTemplateColumns: "70px minmax(0, 1fr)" }}>
              {linha.map((ev) => (
                <div key={ev.quando + ev.texto} style={{ display: "contents" }}>
                  <span className="suave">{dataCurta(ev.quando)}</span>
                  <span>
                    {ev.data ? (
                      <>
                        {NOME_CAMPO[ev.data.campo][0].toUpperCase() + NOME_CAMPO[ev.data.campo].slice(1)} mudou para {dataCurta(ev.data.depois)}
                        {ev.data.etiqueta && <span className="etiqueta-clara">{NOME_ETIQUETA[ev.data.etiqueta]}</span>}
                      </>
                    ) : (
                      ev.texto
                    )}
                  </span>
                </div>
              ))}
            </div>
          </div>
        </section>

        <footer className="entre suave" style={{ flexWrap: "wrap", borderTop: "1px solid #e4e2dc", paddingTop: 18, fontSize: 13 }}>
          <span>{ag.nome} · {ag.endereco} · {ag.email}</span>
          <span>Link pessoal: não encaminhe.</span>
        </footer>
      </main>
    </div>
  );
}
