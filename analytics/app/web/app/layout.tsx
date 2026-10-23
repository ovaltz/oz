import type { Metadata, Viewport } from "next";
import Link from "next/link";
import "./globals.css";

export const metadata: Metadata = {
  title: "OZ Analytics",
  description: "Análise de tráfego e redes sociais para agências.",
  appleWebApp: { capable: true, title: "OZ Analytics", statusBarStyle: "black-translucent" },
};

export const viewport: Viewport = { themeColor: "#0a0a0a" };

export default function Layout({ children }: { children: React.ReactNode }) {
  return (
    <html lang="pt-BR">
      <head>
        <link rel="preconnect" href="https://fonts.googleapis.com" />
        <link
          rel="stylesheet"
          href="https://fonts.googleapis.com/css2?family=Inter:wght@400;500;600;700&family=JetBrains+Mono:wght@400;500&display=swap"
        />
      </head>
      <body>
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
            <Link href="/" aria-current="page">Clientes</Link>
          </nav>
          <div className="espaco" />
        </header>
        {children}
      </body>
    </html>
  );
}
