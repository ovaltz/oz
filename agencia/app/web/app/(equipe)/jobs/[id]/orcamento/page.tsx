import Link from "next/link";
import { notFound } from "next/navigation";
import { dataCurta, porcento, reais } from "@oz/agencia-core/formato";
import { margem, subtotal, total } from "@oz/agencia-core/preco";
import * as pode from "@oz/agencia-core/permissoes";
import { PedirAprovacao } from "@/componentes/Aprovar.tsx";
import { Condicoes, CriarOrcamento, NovoItem, PorHoras, RemoverItem } from "@/componentes/Orcamento.tsx";
import { cliente, codigo, codigoOrc } from "@/lib/ajudantes.ts";
import { sessao } from "@/lib/sessao.ts";

export const dynamic = "force-dynamic";

const SITUACAO = { rascunho: "rascunho · dá para editar", enviado: "enviado · travado", aprovado: "aprovado · travado", recusado: "recusado", substituido: "substituído" };

export default async function OrcamentoPage({ params }: { params: Promise<{ id: string }> }) {
  const { id } = await params;
  const s = await sessao();
  const { e, eu, hoje } = s;
  const j = e.jobs.find((x) => x.id === id);
  if (!j) notFound();
  if (!pode.verValores(eu.perfil) || !pode.verJob(eu, j, hoje)) {
    return <main className="pagina"><h1>Orçamentos não aparecem para o seu perfil.</h1><Link href={`/jobs/${id}`}>Voltar ao job</Link></main>;
  }
  const versoes = e.orcamentos.filter((o) => o.jobId === j.id).sort((a, b) => b.versao - a.versao);
  const orc = versoes[0];
  const real = s.modo === "real";
  const editavel = real && orc?.status === "rascunho" && !!orc.id;
  const verMargem = pode.verMargem(eu.perfil);
  const m = orc ? margem(orc.itens) : null;

  return (
    <main className="pagina">
      <div className="linha" style={{ flexDirection: "column", alignItems: "flex-start", gap: 6 }}>
        <Link href={`/jobs/${j.id}`} className="suave" style={{ fontSize: 14 }}>← Job {codigo(e, j)} · {j.campanha}</Link>
        <h1>Orçamento {orc ? codigoOrc(e, orc) : `de ${cliente(e, j.clienteId).nome}`}</h1>
        {orc && <span className={orc.status === "aprovado" ? "bom" : orc.status === "enviado" ? "azul-texto" : "suave"}>{SITUACAO[orc.status]}</span>}
      </div>

      {!orc && (real ? <CriarOrcamento jobId={j.id} texto="Criar orçamento" /> : <p className="suave">Este job de exemplo não tem orçamento.</p>)}

      {orc && (
        <section className="colunas">
          <div className="principal">
            <section className="tabela" aria-label="Itens">
              <div className="tabela-linha tabela-cabeca" style={{ gridTemplateColumns: "minmax(180px, 3fr) 90px 120px 120px 80px" }}>
                <span>ITEM</span><span>QTD</span><span>UNITÁRIO</span><span>SUBTOTAL</span><span></span>
              </div>
              {orc.itens.length === 0 && <div className="tabela-linha suave">Nenhum item ainda.</div>}
              {orc.itens.map((i, n) => (
                <div key={i.id ?? n} className="tabela-linha" style={{ gridTemplateColumns: "minmax(180px, 3fr) 90px 120px 120px 80px" }}>
                  <span>{i.descricao}{verMargem && i.custoUnitario !== undefined && <span className="suave" style={{ fontSize: 13 }}> · custo {reais(i.custoUnitario)}</span>}</span>
                  <span>{i.quantidade.toLocaleString("pt-BR")} {i.unidade}</span>
                  <span>{reais(i.valorUnitario)}</span>
                  <span>{reais(subtotal(i))}</span>
                  <span>{editavel && i.id && <RemoverItem itemId={i.id} jobId={j.id} />}</span>
                </div>
              ))}
              <div className="tabela-linha" style={{ gridTemplateColumns: "1fr auto" }}>
                <strong>Total</strong><strong style={{ fontSize: 20 }}>{reais(total(orc.itens))}</strong>
              </div>
              {verMargem && m !== null && (
                <div className="tabela-linha suave" style={{ gridTemplateColumns: "1fr auto" }}>
                  <span>Margem (só Dono e Financeiro veem)</span><span>{porcento(m)}</span>
                </div>
              )}
            </section>
            {editavel && <NovoItem orcamentoId={orc.id!} jobId={j.id} comCusto={verMargem} />}
          </div>
          <div className="lateral">
            {editavel && <Condicoes orcamentoId={orc.id!} jobId={j.id} validade={orc.validade} condicoes={orc.condicoesPagamento} />}
            {!editavel && (orc.validade || orc.condicoesPagamento) && (
              <div className="cartao">
                <span className="rotulo">Condições</span>
                {orc.validade && <span>Válido até {dataCurta(orc.validade)}</span>}
                {orc.condicoesPagamento && <span>{orc.condicoesPagamento}</span>}
              </div>
            )}
            {editavel && <PorHoras orcamentoId={orc.id!} jobId={j.id} valoresHora={e.valoresHora} />}
            {editavel && orc.itens.length > 0 && <PedirAprovacao jobId={j.id} agencia={e.agencia.nome} orcamentoId={orc.id} versaoOrcamento={`Orçamento v${orc.versao}`} />}
            {real && orc.status !== "rascunho" && <CriarOrcamento jobId={j.id} texto={`Criar versão ${orc.versao + 1}`} />}
            {versoes.length > 1 && (
              <div className="cartao">
                <span className="rotulo">Versões</span>
                {versoes.map((o) => (
                  <div key={o.versao} className="entre" style={{ fontSize: 14 }}>
                    <span>v{o.versao} · {reais(total(o.itens))}</span><span className="suave">{SITUACAO[o.status]}</span>
                  </div>
                ))}
              </div>
            )}
          </div>
        </section>
      )}
    </main>
  );
}
