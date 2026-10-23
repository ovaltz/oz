import Link from "next/link";
import { codigoCliente } from "@oz/agencia-core/formato";
import { criarJob } from "@oz/agencia-core/permissoes";
import { NovoJob } from "@/componentes/Formularios.tsx";
import { sessao } from "@/lib/sessao.ts";

export const dynamic = "force-dynamic";

export default async function PaginaNovoJob() {
  const s = await sessao();
  if (s.modo === "exemplo" || !criarJob(s.eu.perfil)) {
    return (
      <main className="pagina">
        <h1>{s.modo === "exemplo" ? "Na agência de exemplo não dá para criar jobs." : "Seu perfil não cria jobs."}</h1>
        <Link href="/esteira">Voltar para a esteira</Link>
      </main>
    );
  }
  const clientes = s.e.clientes.map((c) => ({ id: c.id, nome: c.nome, codigo: codigoCliente(c) }));
  return (
    <main className="pagina">
      <h1>Novo job</h1>
      {clientes.length === 0 ? (
        <p className="suave">Primeiro cadastre um cliente em <Link href="/clientes">Clientes</Link>.</p>
      ) : (
        <NovoJob clientes={clientes} />
      )}
    </main>
  );
}
