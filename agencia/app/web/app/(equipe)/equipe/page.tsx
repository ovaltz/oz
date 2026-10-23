import { NOME_PERFIL, dataCurta } from "@oz/agencia-core/formato";
import { acessoValido, gerenciarEquipe } from "@oz/agencia-core/permissoes";
import type { Perfil } from "@oz/agencia-core/modelo";
import { CancelarConvite, Convidar, Desativar } from "@/componentes/Equipe.tsx";
import { sessao, usuario } from "@/lib/sessao.ts";

export const dynamic = "force-dynamic";

export default async function Equipe() {
  const s = await sessao();
  const { e, eu, hoje } = s;
  const dono = gerenciarEquipe(eu.perfil);

  let convites: { id: string; email: string; nome: string; perfil: Perfil; acesso_ate: string | null }[] = [];
  if (s.modo === "real" && dono) {
    const u = await usuario();
    const { data } = await u!.sb.from("convites").select("id, email, nome, perfil, acesso_ate")
      .eq("agencia_id", s.agenciaId).is("aceito_em", null).order("criado_em");
    convites = data ?? [];
  }

  return (
    <main className="pagina">
      <h1>Equipe · {e.membros.length} {e.membros.length === 1 ? "pessoa" : "pessoas"}</h1>

      <section className="tabela" aria-label="Pessoas">
        <div className="tabela-linha tabela-cabeca" style={{ gridTemplateColumns: "minmax(160px, 2fr) 150px 170px 160px" }}>
          <span>NOME</span><span>PERFIL</span><span>ACESSO</span><span></span>
        </div>
        {e.membros.map((m) => (
          <div key={m.id} className="tabela-linha" style={{ gridTemplateColumns: "minmax(160px, 2fr) 150px 170px 160px" }}>
            <strong>{m.nome}{m.id === eu.id && <span className="suave" style={{ fontWeight: 400 }}> (você)</span>}</strong>
            <span>{NOME_PERFIL[m.perfil]}</span>
            <span className={m.acessoAte && !acessoValido(m, hoje) ? "ruim" : "suave"}>
              {m.acessoAte ? `${acessoValido(m, hoje) ? "até" : "venceu em"} ${dataCurta(m.acessoAte)}` : "sem prazo"}
            </span>
            <span>{s.modo === "real" && dono && m.id !== eu.id && <Desativar agenciaId={s.agenciaId} userId={m.id} nome={m.nome} />}</span>
          </div>
        ))}
      </section>

      {s.modo === "real" && dono && (
        <>
          {convites.length > 0 && (
            <section className="cartao">
              <span className="rotulo">Convites esperando a pessoa entrar</span>
              {convites.map((c) => (
                <div key={c.id} className="entre" style={{ alignItems: "center", flexWrap: "wrap" }}>
                  <span>{c.nome} <span className="suave">· {c.email} · {NOME_PERFIL[c.perfil]}{c.acesso_ate ? ` até ${dataCurta(c.acesso_ate)}` : ""}</span></span>
                  <CancelarConvite id={c.id} />
                </div>
              ))}
            </section>
          )}
          <Convidar agenciaId={s.agenciaId} />
        </>
      )}

      {!dono && <p className="suave" style={{ margin: 0 }}>Só o Dono convida e tira pessoas da agência.</p>}
      {s.modo === "exemplo" && dono && <p className="suave" style={{ margin: 0 }}>Na agência de exemplo não dá para convidar ninguém.</p>}
    </main>
  );
}
