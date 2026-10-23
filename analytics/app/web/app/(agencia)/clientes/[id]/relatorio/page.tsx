import Link from "next/link";
import { notFound } from "next/navigation";
import { mesesComDados, montarRelatorio, nomeMes } from "@oz/analytics-core/relatorio";
import { contexto } from "@/lib/contexto.ts";
import { pode } from "@/lib/acesso.ts";
import { OnePage } from "@/componentes/OnePage.tsx";
import { linhasDoCliente, linkDoCliente, nomeAgencia, obterCliente, relatoriosDoCliente } from "@/lib/banco.ts";
import { enderecoBase } from "@/lib/endereco.ts";
import { acaoEnviarRelatorio, acaoTrocarLink } from "@/app/acoes.ts";
import { EnviarRelatorio } from "@/componentes/EnviarRelatorio.tsx";
import { CompartilharLink } from "@/componentes/CompartilharLink.tsx";

export const dynamic = "force-dynamic";

const quando = (iso: string) => {
  const d = new Date(iso.replace(" ", "T"));
  return Number.isNaN(d.getTime()) ? iso.slice(0, 10) : d.toLocaleDateString("pt-BR", { day: "2-digit", month: "2-digit", year: "numeric" });
};

export default async function PaginaRelatorio({ params, searchParams }: {
  params: Promise<{ id: string }>;
  searchParams: Promise<{ mes?: string; enviado?: string; trocado?: string }>;
}) {
  const { id } = await params;
  const q = await searchParams;
  const { b, agenciaId, usuario } = await contexto();
  const editar = pode(usuario.papel, "editar");
  const c = await obterCliente(b, agenciaId, id);
  if (!c) notFound();
  const linhas = await linhasDoCliente(b, agenciaId, id);
  const meses = mesesComDados(linhas);
  const agencia = await nomeAgencia(b, agenciaId);
  const historico = await relatoriosDoCliente(b, agenciaId, id);
  const url = `${await enderecoBase()}/r/${await linkDoCliente(b, agenciaId, id)}`;

  // Padrão: o último mês fechado (o mês corrente ainda está em andamento).
  const mesAtual = new Date().toISOString().slice(0, 7);
  const padrao = meses[0] === mesAtual && meses[1] ? meses[1] : meses[0];
  const mes = q.mes && meses.includes(q.mes) ? q.mes : padrao;

  const cabecalho = (
    <div className="linha" style={{ alignItems: "center" }}>
      <Link href={`/clientes/${id}`} className="pilula">← {c.nome}</Link>
      <h1 style={{ flex: "1 1 auto" }}>Relatório do mês</h1>
    </div>
  );
  if (!mes) {
    return (
      <main className="pagina">
        {cabecalho}
        <section className="cartao vazio">
          <span className="suave">Sem dados ainda. Importe uma planilha para montar o relatório.</span>
          <Link href={`/clientes/${id}/importar`} className="botao">Importar planilha</Link>
        </section>
      </main>
    );
  }
  const conteudo = montarRelatorio(c, linhas, mes);
  const jaEnviado = historico.find((h) => h.mes === mes);

  return (
    <main className="pagina" style={{ maxWidth: 1440 }}>
      {cabecalho}

      {q.enviado && (
        <section className="aviso-ok" style={{ display: "flex", flexDirection: "column", gap: 12 }}>
          <strong>Relatório de {nomeMes(mes)} enviado. Agora mande o link para o cliente:</strong>
          <CompartilharLink url={url} cliente={c.nome} />
        </section>
      )}
      {q.trocado && <p className="aviso-ok" style={{ margin: 0 }}>Link trocado. O link antigo não abre mais.</p>}

      <section className="cartao">
        <span className="rotulo">Mês do relatório</span>
        <nav className="meses" aria-label="Mês do relatório">
          {meses.map((m) => (
            <Link key={m} href={`/clientes/${id}/relatorio?mes=${m}`} aria-current={m === mes}>
              {nomeMes(m)}{m === mesAtual ? " (em andamento)" : ""}
            </Link>
          ))}
        </nav>
        {conteudo.diasComDados < 20 && <span className="ruim" style={{ fontSize: 14 }}>Este mês tem dados de só {conteudo.diasComDados} dias. Confira se a planilha cobre o mês inteiro.</span>}
        {jaEnviado && <span className="suave" style={{ fontSize: 14 }}>O relatório de {nomeMes(mes)} já foi enviado em {quando(jaEnviado.enviado_em)}. Enviar de novo substitui o que o cliente vê.</span>}
      </section>

      {editar ? <EnviarRelatorio
        key={mes}
        acao={acaoEnviarRelatorio.bind(null, id, mes)}
        conteudo={conteudo}
        agencia={agencia.nome}
        logoAgencia={agencia.temLogo ? "/logos/agencia" : null}
        logoCliente={c.temLogo ? `/logos/cliente/${id}` : null}
        comentarioInicial={jaEnviado?.comentario ?? ""}
      /> : (
        <div className="previa-moldura">
          <OnePage conteudo={conteudo} comentario={jaEnviado?.comentario ?? ""} agencia={agencia.nome}
            logoAgencia={agencia.temLogo ? "/logos/agencia" : null} logoCliente={c.temLogo ? `/logos/cliente/${id}` : null} pdf={false} />
        </div>
      )}

      <section className="cartao">
        <span className="rotulo">Link do cliente</span>
        <span className="suave" style={{ fontSize: 14 }}>Sempre o mesmo endereço; mostra o último relatório enviado. Se o link vazar, troque: o antigo para de abrir.</span>
        <CompartilharLink url={url} cliente={c.nome} />
        {editar && <form action={acaoTrocarLink.bind(null, id)}><button className="botao-perigo">Trocar link</button></form>}
      </section>

      {historico.length > 0 && (
        <section className="cartao">
          <span className="rotulo">Relatórios enviados</span>
          <span className="suave" style={{ fontSize: 14 }}>O cliente só vê o último. Para mandar um anterior, abra e use “Baixar PDF”.</span>
          <div className="ranking">
            {historico.map((h, n) => (
              <div key={h.id}>
                <span style={{ textTransform: "capitalize" }}>{nomeMes(h.mes)} <span className="suave" style={{ textTransform: "none" }}>· enviado em {quando(h.enviado_em)}{n === 0 ? " · é o que o cliente vê" : ""}</span></span>
                <Link href={`/clientes/${id}/relatorio/${h.id}`}>Abrir / Baixar PDF</Link>
              </div>
            ))}
          </div>
        </section>
      )}
    </main>
  );
}
