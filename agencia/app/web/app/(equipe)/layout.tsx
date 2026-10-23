import Link from "next/link";
import { NOME_PERFIL } from "@oz/agencia-core/formato";
import { criarJob, verValores } from "@oz/agencia-core/permissoes";
import { Abas } from "@/componentes/Abas.tsx";
import { VerComo } from "@/componentes/VerComo.tsx";
import { sessao } from "@/lib/sessao.ts";

export default async function LayoutEquipe({ children }: { children: React.ReactNode }) {
  const { e, eu } = await sessao();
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
        <Abas financeiro={verValores(eu.perfil)} />
        <div className="espaco" />
        <span className="aviso-exemplo">Exemplo · dados inventados</span>
        <VerComo atual={eu.id} opcoes={e.membros.map((m) => ({ id: m.id, nome: `${m.nome} · ${NOME_PERFIL[m.perfil]}` }))} />
        {criarJob(eu.perfil) && (
          <button className="botao" disabled title="Chega junto com o banco de dados">
            + Job
          </button>
        )}
      </header>
      {children}
    </>
  );
}
