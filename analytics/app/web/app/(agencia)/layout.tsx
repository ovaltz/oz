import Link from "next/link";
import { contexto } from "@/lib/contexto.ts";
import { pode } from "@/lib/acesso.ts";
import { acaoSair } from "@/app/acoes-acesso.ts";

// Tudo o que é da agência fica com o menu do topo e exige login. A página do cliente (/r/...) não.
export default async function LayoutAgencia({ children }: { children: React.ReactNode }) {
  const { usuario } = await contexto();
  const dono = pode(usuario.papel, "dono");
  return (
    <>
      <header className="topo">
        <Link href="/" className="marca">
          <span className="marca-icone">
            <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="#0a0a0a" strokeWidth="2.4" aria-hidden="true">
              <path d="M4 20V12M10 20V6M16 20v-9M22 20H2" />
            </svg>
          </span>
          oz analytics
        </Link>
        <nav className="abas">
          <Link href="/">Clientes</Link>
          {dono && <Link href="/equipe">Equipe</Link>}
          {dono && <Link href="/agencia">Agência</Link>}
        </nav>
        <div className="espaco" />
        <form action={acaoSair} className="usuario">
          <span>{usuario.nome}</span>
          <button>Sair</button>
        </form>
      </header>
      {children}
    </>
  );
}
