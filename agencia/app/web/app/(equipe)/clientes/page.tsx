import Link from "next/link";
import { codigoCliente, porcento } from "@oz/agencia-core/formato";
import { ativo, prazo } from "@oz/agencia-core/prazos";
import { criarJob, verJob, verValores } from "@oz/agencia-core/permissoes";
import { NovoCliente } from "@/componentes/Formularios.tsx";
import type { Culpa } from "@oz/agencia-core/modelo";
import { sessao } from "@/lib/sessao.ts";

export const dynamic = "force-dynamic";

export default async function Clientes() {
  const s = await sessao();
  const { e, eu, hoje } = s;
  const visiveis = e.jobs.filter((j) => verJob(eu, j, hoje));

  const linhas = e.clientes
    .map((c) => {
      const jobs = visiveis.filter((j) => j.clienteId === c.id);
      const ativos = jobs.filter(ativo);
      const entregues = jobs.filter((j) => j.status === "entregue" && j.entregaReal);
      const noPrazo = entregues.filter((j) => !j.entregaPrevista || j.entregaReal! <= j.entregaPrevista).length;
      const culpa: Record<Culpa, number> = { cliente: 0, agencia: 0, externo: 0 };
      for (const ev of e.eventos) {
        if (ev.data && jobs.some((j) => j.id === ev.jobId) && ev.data.depois > ev.data.antes) culpa[ev.data.culpa]++;
      }
      const atrasado = ativos.find((j) => prazo(j, hoje).tipo === "atrasado");
      const rodada = e.rodadas.find((r) => r.status === "aberta" && jobs.some((j) => j.id === r.jobId));
      const agora = atrasado
        ? { texto: `${atrasado.campanha}: atrasado`, classe: "ruim", peso: 3 }
        : rodada
          ? { texto: `${rodada.versao} esperando aprovação`, classe: "azul-texto", peso: 2 }
          : ativos.some((j) => j.esperandoCliente)
            ? { texto: "Esperando o cliente", classe: "azul-texto", peso: 2 }
            : { texto: "Tudo certo.", classe: "suave", peso: 0 };
      return { c, jobs, ativos, entregues, noPrazo, culpa, agora };
    })
    // Criação e Freelancer só veem os clientes dos jobs em que estão.
    .filter((l) => l.jobs.length > 0 || verValores(eu.perfil))
    .sort((a, b) => b.agora.peso - a.agora.peso || a.c.numero - b.c.numero);

  return (
    <main className="pagina">
      <h1>
        {linhas.length} {linhas.length === 1 ? "cliente" : "clientes"} · {linhas.reduce((s, l) => s + l.ativos.length, 0)} jobs em andamento
      </h1>

      <section className="tabela" aria-label="Clientes">
        <div className="tabela-linha tabela-cabeca t-clientes">
          <span>Nº</span><span>CLIENTE</span><span>JOBS</span><span>NO PRAZO</span><span>ATRASOS (CULPA)</span><span>AGORA</span>
        </div>
        {linhas.map((l) => {
          const primeiro = l.ativos[0] ?? l.jobs[0];
          const conteudo = (
            <>
              <span className="mono">{codigoCliente(l.c)}</span>
              <span style={{ display: "flex", flexDirection: "column", gap: 2 }}>
                <strong>{l.c.nome}</strong>
                <span className={l.c.driveConectado ? "suave" : "ruim"} style={{ fontSize: 13 }}>
                  {l.c.driveConectado ? "Drive conectado" : "Drive não conectado"}
                  {l.c.analytics ? " · OZ Analytics" : ""}
                </span>
              </span>
              <span>{l.ativos.length} {l.ativos.length === 1 ? "ativo" : "ativos"}</span>
              <span>{l.entregues.length ? porcento(l.noPrazo / l.entregues.length) : <span className="suave">—</span>}</span>
              <span style={{ color: "#c8c8c8" }}>
                {l.culpa.cliente} cliente · <span className={l.culpa.agencia ? "ruim" : ""}>{l.culpa.agencia} agência</span>
                {l.culpa.externo ? ` · ${l.culpa.externo} externo` : ""}
              </span>
              <span className={l.agora.classe}>{l.agora.texto}</span>
            </>
          );
          return primeiro ? (
            <Link key={l.c.id} href={`/jobs/${primeiro.id}`} className="tabela-linha t-clientes">{conteudo}</Link>
          ) : (
            <div key={l.c.id} className="tabela-linha t-clientes">{conteudo}</div>
          );
        })}
      </section>

      {s.modo === "real" && criarJob(eu.perfil) && (
        <NovoCliente agenciaId={s.agenciaId} proximo={codigoCliente({ numero: Math.max(0, ...e.clientes.map((c) => c.numero)) + 1 })} />
      )}

      <section className="grade" style={{ gridTemplateColumns: "repeat(auto-fit, minmax(280px, 1fr))" }}>
        <div className="cartao">
          <span className="rotulo">Novo cliente</span>
          <span style={{ color: "#d8d8d8", fontSize: 14, lineHeight: 1.5 }}>
            Recebe o próximo número ({codigoCliente({ numero: Math.max(0, ...e.clientes.map((c) => c.numero)) + 1 })}) e o app cria a pasta dele no Drive da
            agência, com as subpastas de cada job.
          </span>
        </div>
        <div className="cartao">
          <span className="rotulo">O cliente não precisa de conta</span>
          <span style={{ color: "#d8d8d8", fontSize: 14, lineHeight: 1.5 }}>
            Ele recebe links para responder o briefing, aprovar e acompanhar o job, sempre com a marca da agência.
          </span>
        </div>
      </section>
    </main>
  );
}
