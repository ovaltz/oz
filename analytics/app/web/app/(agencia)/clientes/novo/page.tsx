import Link from "next/link";
import { FormCliente } from "@/componentes/FormCliente.tsx";
import { acaoCriarCliente } from "@/app/acoes.ts";

export default function NovoCliente() {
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
