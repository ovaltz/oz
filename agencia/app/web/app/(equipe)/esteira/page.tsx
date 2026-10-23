import Link from "next/link";
import { NOME_STATUS, diasEntre } from "@oz/agencia-core/formato";
import { esteira, prazo } from "@oz/agencia-core/prazos";
import { verJob } from "@oz/agencia-core/permissoes";
import { cliente, codigo, nomesEquipe, textoPrazo } from "@/lib/ajudantes.ts";
import { sessao } from "@/lib/sessao.ts";

export const dynamic = "force-dynamic";

const COR_COLUNA: Record<string, string> = { aprovacao: "azul-texto", entregue: "bom" };

export default async function Esteira() {
  const { e, eu, hoje } = await sessao();
  const visiveis = e.jobs.filter((j) => verJob(eu, j, hoje));
  const colunas = esteira(visiveis, hoje);
  const ativos = visiveis.filter((j) => j.status !== "entregue" && j.status !== "cancelado").length;

  return (
    <main className="pagina-larga">
      <div className="linha entre" style={{ alignItems: "baseline" }}>
        <h1>Esteira · {ativos} {ativos === 1 ? "job" : "jobs"}</h1>
        <span className="suave" style={{ fontSize: 14 }}>
          Mudar de etapa fica no histórico do job. (Arrastar o card chega junto com o banco de dados.)
        </span>
      </div>

      <div className="esteira-caixa">
        <div className="esteira">
          {colunas.map((col) => (
            <section key={col.status} className="coluna" aria-label={NOME_STATUS[col.status]}>
              <div className="entre" style={{ padding: "2px 4px" }}>
                <span className={`rotulo ${COR_COLUNA[col.status] ?? ""}`}>{NOME_STATUS[col.status]}</span>
                <span className="suave" style={{ fontSize: 13 }}>{col.status === "entregue" ? `${col.jobs.length} na semana` : col.jobs.length}</span>
              </div>
              {col.jobs.map((j) => {
                const p = prazo(j, hoje);
                const tp = textoPrazo(j, hoje);
                const rodada = e.rodadas.find((r) => r.jobId === j.id && r.status === "aberta");
                const parado = rodada ? diasEntre(rodada.enviadaEm, hoje) : 0;
                const classe = p.tipo === "atrasado" ? "card atrasado" : parado >= 2 ? "card esperando" : "card";
                const pendente = rodada?.etapas.find((x) => x.status === "pendente");
                return (
                  <Link key={j.id} href={`/jobs/${j.id}`} className={classe}>
                    <span className="mono suave" style={{ fontSize: 12 }}>{codigo(e, j)}</span>
                    <strong>{j.campanha}</strong>
                    <span className="suave" style={{ fontSize: 14 }}>{cliente(e, j.clienteId).nome}</span>
                    {rodada && (
                      <span className={parado >= 2 ? "azul-texto" : "suave"} style={{ fontSize: 13 }}>
                        {rodada.versao} · {parado === 0 ? "enviado hoje" : `há ${parado} ${parado === 1 ? "dia" : "dias"}`}
                        {pendente && rodada.etapas.length > 1 ? ` · falta ${pendente.nome}` : ""}
                      </span>
                    )}
                    {!rodada && j.esperandoCliente && (
                      <span className="azul-texto" style={{ fontSize: 13 }}>Esperando: {j.esperandoCliente.oque.toLowerCase()}</span>
                    )}
                    <div className="entre" style={{ fontSize: 13 }}>
                      <span style={{ color: "#c8c8c8" }}>{nomesEquipe(e, j) || "sem responsável"}</span>
                      <span className={tp.classe}>{tp.texto}</span>
                    </div>
                  </Link>
                );
              })}
            </section>
          ))}
        </div>
      </div>
    </main>
  );
}
