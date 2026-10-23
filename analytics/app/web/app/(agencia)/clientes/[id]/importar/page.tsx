import Link from "next/link";
import { notFound } from "next/navigation";
import { FormImportar } from "@/componentes/FormImportar.tsx";
import { acaoImportar } from "@/app/acoes.ts";
import { contexto } from "@/lib/contexto.ts";
import { importacoesDoCliente, obterCliente } from "@/lib/banco.ts";

export const dynamic = "force-dynamic";

const NOME_PLATAFORMA: Record<string, string> = {
  meta: "Meta", tiktok: "TikTok", google_ads: "Google Ads", youtube: "YouTube", ga4: "Google Analytics",
};
const br = (d: string | null) => (d ? `${d.slice(8, 10)}/${d.slice(5, 7)}/${d.slice(0, 4)}` : "—");

export default async function Importar({ params, searchParams }: {
  params: Promise<{ id: string }>;
  searchParams: Promise<{ novo?: string }>;
}) {
  const { id } = await params;
  const { novo } = await searchParams;
  const { b, agenciaId } = await contexto("editar");
  const c = await obterCliente(b, agenciaId, id);
  if (!c) notFound();
  const historico = await importacoesDoCliente(b, agenciaId, id);
  return (
    <main className="pagina">
      <div className="linha" style={{ alignItems: "center" }}>
        <Link href={`/clientes/${id}`} className="pilula">← {c.nome}</Link>
        <h1>Importar planilha</h1>
      </div>
      {novo && <p className="aviso-ok" style={{ margin: 0, maxWidth: 720 }}>Cliente criado. Agora importe a primeira planilha de anúncios dele.</p>}
      <FormImportar acao={acaoImportar.bind(null, id)} clienteId={id} />
      {historico.length > 0 && (
        <section className="cartao" style={{ maxWidth: 720 }}>
          <span className="rotulo">Importações anteriores</span>
          <div className="ranking">
            {historico.map((h) => (
              <div key={h.id}>
                <span>{h.arquivo} <span className="suave">· {NOME_PLATAFORMA[h.plataforma] ?? h.plataforma}</span></span>
                <span className="suave">{h.linhas} linhas · {br(h.de)} a {br(h.ate)}</span>
              </div>
            ))}
          </div>
        </section>
      )}
    </main>
  );
}
