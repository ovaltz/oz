import Link from "next/link";
import { visaoCliente, fmt } from "@oz/analytics-core/analise";
import { CLIENTES, dados, hojeIso } from "@/lib/demo.ts";
import { NOME_OBJETIVO, principal, reaisCurto, valorMetrica } from "@/lib/formato.ts";

export const dynamic = "force-dynamic";

export default function VisaoGeral() {
  const hoje = hojeIso();
  const linhas = CLIENTES.map((c) => {
    const { atual, anterior } = dados(c, hoje);
    return { c, v: visaoCliente(c, atual, anterior) };
  }).sort((a, b) => b.v.atencao - a.v.atencao);

  const precisam = linhas.filter((l) => l.v.situacao === "fora" || (l.v.alertaPrincipal && l.v.alertaPrincipal.tipo !== "oportunidade")).length;
  const naMeta = linhas.filter((l) => l.v.situacao === "dentro").length;
  const investido = linhas.reduce((s, l) => s + l.v.investimento, 0);

  return (
    <main className="pagina">
      <h1>{precisam === 0 ? "Tudo em ordem hoje." : precisam === 1 ? "1 cliente precisa de atenção." : `${precisam} clientes precisam de atenção.`}</h1>

      <section className="grade">
        <div className="cartao"><span className="suave">Clientes</span><strong style={{ fontSize: 28 }}>{linhas.length}</strong></div>
        <div className="cartao"><span className="suave">Dentro da meta</span><strong style={{ fontSize: 28 }}>{naMeta} de {linhas.length}</strong></div>
        <div className="cartao"><span className="suave">Investido nos últimos 7 dias</span><strong style={{ fontSize: 28 }}>{reaisCurto(investido)}</strong></div>
      </section>

      <section className="tabela" aria-label="Clientes">
        <div className="tabela-linha tabela-cabeca">
          <span>CLIENTE</span><span>OBJETIVO</span><span>NÚMERO PRINCIPAL</span><span>VS. SEMANA ANTERIOR</span><span>PRECISA DE ATENÇÃO</span>
        </div>
        {linhas.map(({ c, v }) => {
          const p = principal(c.objetivo);
          const melhorou = v.variacao === null ? null : (v.variacao >= 0) === p.maiorMelhor;
          return (
            <Link key={c.id} href={`/clientes/${c.id}`} className="tabela-linha">
              <strong>{c.nome}</strong>
              <span className="suave">{NOME_OBJETIVO[c.objetivo]}</span>
              <span>
                <strong>{valorMetrica(p.metrica, v.valor)}</strong>{" "}
                {v.situacao === "dentro" && <span className="bom">na meta</span>}
                {v.situacao === "fora" && <span className="ruim">fora (meta {valorMetrica(p.metrica, c.meta ?? null)})</span>}
                {v.situacao === "sem_meta" && <span className="suave">sem meta</span>}
                {v.situacao === "poucos_dados" && <span className="suave">poucos dados</span>}
              </span>
              <span className={melhorou === null || (v.variacao !== null && Math.abs(v.variacao) < 0.01) ? "suave" : melhorou ? "bom" : "ruim"}>
                {v.variacao === null ? "—" : Math.abs(v.variacao) < 0.01 ? "estável" : `${melhorou ? "melhor" : "pior"} ${fmt(Math.abs(v.variacao) * 100, 0)}%`}
              </span>
              <span className={!v.alertaPrincipal ? "suave" : v.alertaPrincipal.tipo === "oportunidade" ? "" : "ruim"} style={v.alertaPrincipal?.tipo === "oportunidade" ? { color: "var(--chance)" } : undefined}>
                {v.alertaPrincipal ? v.alertaPrincipal.texto : "Tudo certo."}
              </span>
            </Link>
          );
        })}
      </section>
      <p className="suave" style={{ margin: 0, fontSize: 14 }}>Ordenado por quem precisa de atenção. Clique num cliente para abrir o painel dele.</p>
    </main>
  );
}
