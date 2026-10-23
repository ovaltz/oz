import Link from "next/link";
import { visaoCliente, fmt } from "@oz/analytics-core/analise";
import { dividirPeriodo } from "@oz/analytics-core/modelo";
import { contexto } from "@/lib/contexto.ts";
import { pode } from "@/lib/acesso.ts";
import { linhasDoCliente, listarClientes } from "@/lib/banco.ts";
import { NOME_OBJETIVO, principal, reaisCurto, valorMetrica } from "@/lib/formato.ts";

export const dynamic = "force-dynamic";

export default async function VisaoGeral() {
  const { b, agenciaId, usuario } = await contexto();
  const editar = pode(usuario.papel, "editar");
  const clientes = await listarClientes(b, agenciaId);
  const linhas = (await Promise.all(clientes.map(async (c) => {
    const ls = await linhasDoCliente(b, agenciaId, c.id);
    const p = dividirPeriodo(ls);
    return { c, semDados: ls.length === 0, v: visaoCliente(c, p.atual, p.anterior) };
  }))).sort((a, b) => Number(a.semDados) - Number(b.semDados) || b.v.atencao - a.v.atencao);

  const comDados = linhas.filter((l) => !l.semDados);
  const precisam = comDados.filter((l) => l.v.situacao === "fora" || (l.v.alertaPrincipal && l.v.alertaPrincipal.tipo !== "oportunidade")).length;
  const naMeta = comDados.filter((l) => l.v.situacao === "dentro").length;
  const investido = comDados.reduce((s, l) => s + l.v.investimento, 0);

  return (
    <main className="pagina">
      <div className="linha" style={{ alignItems: "center" }}>
        <h1 style={{ flex: "1 1 auto" }}>{precisam === 0 ? "Tudo em ordem hoje." : precisam === 1 ? "1 cliente precisa de atenção." : `${precisam} clientes precisam de atenção.`}</h1>
        {editar && <Link href="/clientes/novo" className="botao">+ Cliente</Link>}
      </div>

      <section className="grade">
        <div className="cartao"><span className="suave">Clientes</span><strong style={{ fontSize: 28 }}>{clientes.length}</strong></div>
        <div className="cartao"><span className="suave">Dentro da meta</span><strong style={{ fontSize: 28 }}>{naMeta} de {comDados.length}</strong></div>
        <div className="cartao"><span className="suave">Investido nos últimos 7 dias</span><strong style={{ fontSize: 28 }}>{reaisCurto(investido)}</strong></div>
      </section>

      <section className="tabela" aria-label="Clientes">
        <div className="tabela-linha tabela-cabeca">
          <span>CLIENTE</span><span>OBJETIVO</span><span>NÚMERO PRINCIPAL</span><span>VS. SEMANA ANTERIOR</span><span>PRECISA DE ATENÇÃO</span>
        </div>
        {linhas.map(({ c, v, semDados }) => {
          const p = principal(c.objetivo);
          const estavel = v.variacao !== null && Math.abs(v.variacao) < 0.01;
          const melhorou = v.variacao === null ? null : (v.variacao >= 0) === p.maiorMelhor;
          return (
            <Link key={c.id} href={semDados && editar ? `/clientes/${c.id}/importar` : `/clientes/${c.id}`} className="tabela-linha">
              <span><strong>{c.nome}</strong>{c.exemplo && <span className="suave" style={{ fontSize: 12 }}> · exemplo</span>}</span>
              <span className="suave">{NOME_OBJETIVO[c.objetivo]}</span>
              {semDados ? (
                <><span className="suave">sem dados</span><span className="suave">—</span><span>Importar a primeira planilha →</span></>
              ) : (
                <>
                  <span>
                    <strong>{valorMetrica(p.metrica, v.valor)}</strong>{" "}
                    {v.situacao === "dentro" && <span className="bom">na meta</span>}
                    {v.situacao === "fora" && <span className="ruim">fora (meta {valorMetrica(p.metrica, c.meta ?? null)})</span>}
                    {v.situacao === "sem_meta" && <span className="suave">sem meta</span>}
                    {v.situacao === "poucos_dados" && <span className="suave">poucos dados</span>}
                  </span>
                  <span className={melhorou === null || estavel ? "suave" : melhorou ? "bom" : "ruim"}>
                    {v.variacao === null ? "—" : estavel ? "estável" : `${melhorou ? "melhor" : "pior"} ${fmt(Math.abs(v.variacao) * 100, 0)}%`}
                  </span>
                  <span className={!v.alertaPrincipal ? "suave" : v.alertaPrincipal.tipo === "oportunidade" ? "" : "ruim"} style={v.alertaPrincipal?.tipo === "oportunidade" ? { color: "var(--chance)" } : undefined}>
                    {v.alertaPrincipal ? v.alertaPrincipal.texto : "Tudo certo."}
                  </span>
                </>
              )}
            </Link>
          );
        })}
        {clientes.length === 0 && <div className="tabela-linha"><span className="suave">Nenhum cliente ainda.</span></div>}
      </section>
      <p className="suave" style={{ margin: 0, fontSize: 14 }}>Ordenado por quem precisa de atenção. Clique num cliente para abrir o painel dele.</p>
    </main>
  );
}
