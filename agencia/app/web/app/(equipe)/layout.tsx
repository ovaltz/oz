import Link from "next/link";
import { NOME_PERFIL } from "@oz/agencia-core/formato";
import { criarJob, gerenciarEquipe, verValores } from "@oz/agencia-core/permissoes";
import { sair, sairDoExemplo } from "@/app/acoes.ts";
import { Abas } from "@/componentes/Abas.tsx";
import { VerComo } from "@/componentes/VerComo.tsx";
import { sessao } from "@/lib/sessao.ts";

export default async function LayoutEquipe({ children }: { children: React.ReactNode }) {
  const s = await sessao();
  const { e, eu } = s;
  return (
    <>
      <header className="topo">
        <Link href="/" className="marca">
          <span className="marca-icone">
            <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="#0a0a0a" strokeWidth="2.4" aria-hidden="true">
              <path d="M3 5h5v14H3zM10 5h5v9h-5zM17 5h4v6h-4z" />
            </svg>
          </span>
          oz agência
        </Link>
        <Abas financeiro={verValores(eu.perfil)} equipe={gerenciarEquipe(eu.perfil) || eu.perfil === "atendimento"} />
        <div className="espaco" />
        {s.modo === "exemplo" ? (
          <>
            <span className="aviso-exemplo">Exemplo · dados inventados</span>
            <VerComo atual={eu.id} opcoes={e.membros.map((m) => ({ id: m.id, nome: `${m.nome} · ${NOME_PERFIL[m.perfil]}` }))} />
            <form action={sairDoExemplo}><button className="pilula">Sair do exemplo</button></form>
          </>
        ) : (
          <>
            <span className="suave" style={{ fontSize: 14 }}>{e.agencia.nome} · {eu.nome} ({NOME_PERFIL[eu.perfil]})</span>
            <form action={sair}><button className="pilula">Sair</button></form>
            {criarJob(eu.perfil) && <Link className="botao" href="/jobs/novo">+ Job</Link>}
          </>
        )}
      </header>
      {children}
    </>
  );
}
