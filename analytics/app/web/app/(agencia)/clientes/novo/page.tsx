import Link from "next/link";
import { FormCliente } from "@/componentes/FormCliente.tsx";
import { acaoCriarCliente } from "@/app/acoes.ts";
import { contexto } from "@/lib/contexto.ts";

export const dynamic = "force-dynamic";

export default async function NovoCliente() {
  await contexto("editar");
  return (
    <main className="pagina">
      <div className="linha" style={{ alignItems: "center" }}>
        <Link href="/" className="pilula">← Clientes</Link>
        <h1>Novo cliente</h1>
      </div>
      <FormCliente acao={acaoCriarCliente} botao="Criar e importar a primeira planilha" />
    </main>
  );
}
