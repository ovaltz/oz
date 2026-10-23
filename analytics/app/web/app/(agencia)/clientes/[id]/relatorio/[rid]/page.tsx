import Link from "next/link";
import { notFound } from "next/navigation";
import { contexto } from "@/lib/contexto.ts";
import { nomeAgencia, obterCliente, obterRelatorio } from "@/lib/banco.ts";
import { OnePage } from "@/componentes/OnePage.tsx";

export const dynamic = "force-dynamic";

// Um relatório já enviado, exatamente como foi (para reabrir ou baixar o PDF de um mês anterior).
export default async function RelatorioEnviado({ params }: { params: Promise<{ id: string; rid: string }> }) {
  const { id, rid } = await params;
  const { b, agenciaId } = await contexto();
  const r = await obterRelatorio(b, agenciaId, rid);
  const c = await obterCliente(b, agenciaId, id);
  if (!r || !c || r.cliente_id !== id) notFound();
  const agencia = await nomeAgencia(b, agenciaId);
  return (
    <div className="fundo-claro">
      <div className="nao-imprimir" style={{ padding: "16px 24px" }}>
        <Link href={`/clientes/${id}/relatorio`} className="pilula" style={{ background: "#141414" }}>← Relatórios de {c.nome}</Link>
      </div>
      <OnePage
        conteudo={r.conteudo}
        comentario={r.comentario}
        agencia={agencia.nome}
        logoAgencia={agencia.temLogo ? "/logos/agencia" : null}
        logoCliente={c.temLogo ? `/logos/cliente/${id}` : null}
      />
    </div>
  );
}
