import Link from "next/link";
import { notFound } from "next/navigation";
import { FormCliente } from "@/componentes/FormCliente.tsx";
import { acaoApagarCliente, acaoEditarCliente, acaoLogoCliente } from "@/app/acoes.ts";
import { FormLogo } from "@/componentes/FormLogo.tsx";
import { contexto } from "@/lib/contexto.ts";
import { obterCliente } from "@/lib/banco.ts";

export const dynamic = "force-dynamic";

export default async function EditarCliente({ params }: { params: Promise<{ id: string }> }) {
  const { id } = await params;
  const { b, agenciaId } = await contexto("editar");
  const c = await obterCliente(b, agenciaId, id);
  if (!c) notFound();
  return (
    <main className="pagina">
      <div className="linha" style={{ alignItems: "center" }}>
        <Link href={`/clientes/${id}`} className="pilula">← {c.nome}</Link>
        <h1>Editar cliente</h1>
      </div>
      <FormCliente acao={acaoEditarCliente.bind(null, id)} valores={c} botao="Salvar" />
      <section className="cartao" style={{ maxWidth: 720 }}>
        <span className="rotulo">Logo do cliente</span>
        <FormLogo acao={acaoLogoCliente.bind(null, id)} atual={c.temLogo ? `/logos/cliente/${id}` : null} />
      </section>
      <form action={acaoApagarCliente.bind(null, id)} className="cartao" style={{ maxWidth: 720 }}>
        <span className="rotulo">Apagar cliente</span>
        <span className="suave">Apaga o cliente e todos os dados importados dele. Não dá para desfazer.</span>
        <div><button className="botao-perigo">Apagar {c.nome}</button></div>
      </form>
    </main>
  );
}
