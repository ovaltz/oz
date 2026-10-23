import Link from "next/link";

// Tudo o que é da agência fica com o menu do topo. A página do cliente (/r/...) não.
export default function LayoutAgencia({ children }: { children: React.ReactNode }) {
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
          <Link href="/agencia">Agência</Link>
        </nav>
        <div className="espaco" />
      </header>
      {children}
    </>
  );
}
