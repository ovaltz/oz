import type { Metadata } from "next";
import { notFound } from "next/navigation";
import { banco, relatorioPeloLink } from "@/lib/banco.ts";
import { OnePage } from "@/componentes/OnePage.tsx";

export const dynamic = "force-dynamic";

// Página secreta: não aparece em buscador nem manda o endereço para outros sites.
export const metadata: Metadata = {
  title: "Relatório de resultados",
  robots: { index: false, follow: false },
  referrer: "no-referrer",
};

export default async function PaginaCliente({ params }: { params: Promise<{ link: string }> }) {
  const { link } = await params;
  const r = await relatorioPeloLink(await banco(), link);
  if (r === undefined) notFound();
  if (r === null) {
    return (
      <main className="fundo-claro">
        <div className="op-vazio">
          <h1 style={{ fontSize: 32, letterSpacing: "-0.02em" }}>Seu relatório ainda não está pronto</h1>
          <p>Assim que a agência enviar o relatório do mês, ele aparece aqui, neste mesmo endereço.</p>
        </div>
      </main>
    );
  }
  return (
    <main className="fundo-claro">
      <OnePage
        conteudo={r.conteudo}
        comentario={r.comentario}
        agencia={r.agencia}
        logoAgencia={r.tem_logo_agencia ? `/r/${link}/logo/agencia` : null}
        logoCliente={r.tem_logo_cliente ? `/r/${link}/logo/cliente` : null}
      />
    </main>
  );
}
