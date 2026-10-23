import type { Metadata } from "next";
import { NOME_ETIQUETA, dataCurta, primeiroNome, reais } from "@oz/agencia-core/formato";
import { espacoExemplo } from "@oz/agencia-core/exemplo";
import { Decisao } from "@/componentes/Decisao.tsx";
import { deBanco, deExemplo, type PaginaAprovacao } from "@/lib/aprovacao.ts";
import { hojeIso } from "@/lib/espaco.ts";
import { supabaseConfigurado, supabaseServidor } from "@/lib/supabase.ts";

export const dynamic = "force-dynamic";
export const metadata: Metadata = { title: "Aprovação", robots: { index: false } };

async function carregar(token: string): Promise<{ p: PaginaAprovacao; real: boolean } | null> {
  if (token.startsWith("exemplo-")) {
    const p = deExemplo(espacoExemplo(hojeIso()), token);
    return p ? { p, real: false } : null;
  }
  if (!supabaseConfigurado() || !/^[0-9a-f]{48}$/.test(token)) return null;
  const sb = await supabaseServidor();
  const { data, error } = await sb.rpc("ver_aprovacao", { p_token: token });
  if (error || !data) return null;
  return { p: deBanco(data), real: true };
}

// Página que o cliente abre pelo link, sem conta, com a marca da agência.
// Mostra só o que o banco libera em ver_aprovacao: nada de motivo, culpa, custo ou margem.
export default async function Aprovacao({ params }: { params: Promise<{ token: string }> }) {
  const { token } = await params;
  const r = await carregar(token);

  if (!r) {
    return (
      <div className="cliente-pagina">
        <main className="pagina" style={{ maxWidth: 560, minHeight: "100vh", justifyContent: "center" }}>
          <h1>Link inválido ou vencido.</h1>
          <p className="suave">Peça um link novo para a agência que te enviou.</p>
        </main>
      </div>
    );
  }

  const { p, real } = r;
  const minha = p.minha?.status === "pendente" ? p.minha : undefined;
  const aberta = p.rodada.status === "aberta";
  const jaAprovaram = p.etapas.filter((x) => x.status === "aprovada");
  const titulo = !aberta
    ? p.rodada.status === "aprovada" ? "Esta aprovação já foi concluída." : p.rodada.status === "recusada" ? "Pedido de ajustes registrado." : "Esta aprovação foi cancelada pela agência."
    : minha
      ? `Olá, ${primeiroNome(minha.nome)}. ${jaAprovaram.length ? "Falta só você aprovar." : "Sua aprovação, por favor."}`
      : "Você já respondeu. Obrigado!";

  return (
    <div className="cliente-pagina">
      <header className="cliente-topo">
        <div className="cliente-logo" style={{ background: p.agencia.cor }} aria-hidden="true">
          {p.agencia.nome.split(" ").map((x) => x[0]).join("").slice(0, 2).toUpperCase()}
        </div>
        <div style={{ display: "flex", flexDirection: "column" }}>
          <strong style={{ fontSize: 18 }}>{p.agencia.nome}</strong>
          <span className="suave" style={{ fontSize: 13 }}>Aprovação{p.cliente ? ` para ${p.cliente}` : ""}</span>
        </div>
      </header>

      <main className="pagina" style={{ maxWidth: 920 }}>
        <div style={{ display: "flex", flexDirection: "column", gap: 6 }}>
          <span className="rotulo">Job {p.job.codigo} · {p.job.campanha}</span>
          <h1 style={{ fontSize: 30 }}>{titulo}</h1>
          <span className="suave">
            {p.rodada.versao}{p.rodada.enviadaEm ? `, enviado em ${dataCurta(p.rodada.enviadaEm)}` : ""}.
            {jaAprovaram.length > 0 && ` ${jaAprovaram.map((x) => x.nome).join(" e ")} já ${jaAprovaram.length > 1 ? "aprovaram" : "aprovou"}.`}
          </span>
        </div>

        {p.orcamento ? (
          <section className="cartao">
            {p.orcamento.itens.map((i, n) => (
              <div key={n} className="entre">
                <span>{i.descricao} <span className="suave">· {i.quantidade.toLocaleString("pt-BR")} {i.unidade}</span></span>
                <span>{reais(i.subtotal)}</span>
              </div>
            ))}
            <div className="entre" style={{ borderTop: "1px solid #e4e2dc", paddingTop: 10, fontSize: 18 }}>
              <strong>Total</strong>
              <strong>{reais(p.orcamento.total)}</strong>
            </div>
            {p.orcamento.validade && <span className="suave">Válido até {dataCurta(p.orcamento.validade)}.</span>}
            {p.orcamento.condicoes && <span className="suave">Pagamento: {p.orcamento.condicoes}</span>}
          </section>
        ) : (
          <section className="cartao" style={{ padding: 18 }}>
            <div className="previa">[prévia: {p.rodada.versao}]</div>
          </section>
        )}

        {aberta && minha && <Decisao cor={p.agencia.cor} versao={p.rodada.versao} nomeInicial={minha.nome} token={real ? token : undefined} />}

        <section className="colunas">
          <div className="cartao" style={{ flex: "1 1 300px" }}>
            <span className="rotulo">Quem aprova</span>
            {p.etapas.map((x) => {
              const eu = minha && x.ordem === minha.ordem && x.nome === minha.nome;
              return (
                <div key={x.ordem + x.nome} className="entre">
                  <span>{x.ordem} · {eu ? <strong>{x.nome}</strong> : x.nome}</span>
                  <span style={{ fontWeight: 600, color: x.status === "aprovada" ? "#1d7a45" : x.status === "recusada" ? "#9a3b00" : eu ? "#8a5a00" : "#5c5a55" }}>
                    {x.status === "aprovada" ? `aprovou ${x.decididoEm ? dataCurta(x.decididoEm) : ""}` : x.status === "recusada" ? "pediu ajustes" : eu ? "aguardando você" : "aguardando"}
                  </span>
                </div>
              );
            })}
          </div>
          <div className="cartao" style={{ flex: "999 1 420px" }}>
            <span className="rotulo">Andamento do job</span>
            <div className="historico" style={{ gridTemplateColumns: "70px minmax(0, 1fr)" }}>
              {p.linha.map((ev, n) => (
                <div key={n} style={{ display: "contents" }}>
                  <span className="suave">{dataCurta(ev.quando)}</span>
                  <span>
                    {ev.texto}
                    {ev.etiqueta && <span className="etiqueta-clara">{NOME_ETIQUETA[ev.etiqueta]}</span>}
                  </span>
                </div>
              ))}
            </div>
          </div>
        </section>

        <footer className="entre suave" style={{ flexWrap: "wrap", borderTop: "1px solid #e4e2dc", paddingTop: 18, fontSize: 13 }}>
          <span>{[p.agencia.nome, p.agencia.endereco, p.agencia.email].filter(Boolean).join(" · ")}</span>
          <span>Link pessoal: não encaminhe.</span>
        </footer>
      </main>
    </div>
  );
}
