import type { Metadata } from "next";
import { redirect } from "next/navigation";
import { abrirExemplo } from "@/app/acoes.ts";
import { Entrar } from "@/componentes/Formularios.tsx";
import { usuario } from "@/lib/sessao.ts";

export const dynamic = "force-dynamic";
export const metadata: Metadata = { title: "Entrar · oz agência" };

export default async function PaginaEntrar({ searchParams }: { searchParams: Promise<{ erro?: string }> }) {
  if (await usuario()) redirect("/");
  const { erro } = await searchParams;
  return (
    <main className="pagina" style={{ maxWidth: 460, minHeight: "100vh", justifyContent: "center" }}>
      <div className="marca">
        <span className="marca-icone">
          <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="#0a0a0a" strokeWidth="2.4" aria-hidden="true">
            <path d="M3 5h5v14H3zM10 5h5v9h-5zM17 5h4v6h-4z" />
          </svg>
        </span>
        oz agência
      </div>
      <h1>Entrar</h1>
      {erro && <p className="erro" role="alert">O link expirou ou já foi usado. Peça um novo.</p>}
      <div className="cartao"><Entrar /></div>
      <form action={abrirExemplo}>
        <button className="botao-linha">Ver a agência de exemplo, sem entrar</button>
      </form>
    </main>
  );
}
