import Link from "next/link";
import { NOME_STATUS, dataPorExtenso, diasEntre, porcento, somarDias } from "@oz/agencia-core/formato";
import { ativo, esperandoCliente, oQueFazer, prazo, prazosDoMes } from "@oz/agencia-core/prazos";
import { verJob } from "@oz/agencia-core/permissoes";
import { cliente, codigo, nomesEquipe, quandoEntrega } from "@/lib/ajudantes.ts";
import { sessao } from "@/lib/sessao.ts";

export const dynamic = "force-dynamic";

const CLASSE_ALERTA = { atraso: "alerta", aprovacao_parada: "alerta chance", orcamento_aprovado: "alerta ok", esperando_cliente: "alerta chance" };

export default async function Hoje() {
  const { e, eu, hoje } = await sessao();
  const meus = e.jobs.filter((j) => verJob(eu, j, hoje));
  const alertas = oQueFazer(e, eu, hoje);
  const ativos = meus.filter(ativo);
  const atrasados = ativos.filter((j) => prazo(j, hoje).tipo === "atrasado").length;
  const entregasHoje = ativos.filter((j) => prazo(j, hoje).tipo === "hoje").length;
  const esperando = esperandoCliente(e, eu, hoje);
  const semana = ativos
    .filter((j) => j.entregaPrevista && j.entregaPrevista <= somarDias(hoje, 7))
    .sort((a, b) => a.entregaPrevista!.localeCompare(b.entregaPrevista!));
  const mes = prazosDoMes(e, hoje);

  return (
    <main className="pagina">
      <div className="linha" style={{ flexDirection: "column", alignItems: "flex-start", gap: 6 }}>
        <span className="rotulo">{dataPorExtenso(hoje)}</span>
        <h1>
          {alertas.length === 0
            ? `Bom dia, ${eu.nome}. Nada urgente hoje.`
            : `Bom dia, ${eu.nome}. ${alertas.length === 1 ? "1 coisa precisa" : `${alertas.length} coisas precisam`} de você hoje.`}
        </h1>
      </div>

      <section className="grade">
        <div className="cartao"><span className="suave">Jobs em andamento</span><span className="numero-grande">{ativos.length}</span></div>
        <div className="cartao"><span className="suave">Entregas hoje</span><span className="numero-grande">{entregasHoje}</span></div>
        <div className="cartao laranja"><span className="ruim">Atrasados</span><span className="numero-grande">{atrasados}</span></div>
        <div className="cartao azul"><span className="azul-texto">Esperando o cliente</span><span className="numero-grande">{esperando.length}</span></div>
      </section>

      <section className="colunas">
        <div className="principal">
          <div className="cartao">
            <span className="rotulo">O que fazer agora</span>
            {alertas.length === 0 && <span className="suave">Tudo em dia.</span>}
            {alertas.map((a) => {
              const j = e.jobs.find((x) => x.id === a.jobId)!;
              return (
                <div key={a.tipo + a.jobId} className={CLASSE_ALERTA[a.tipo]}>
                  <div className="entre" style={{ flexWrap: "wrap" }}>
                    <strong>{a.titulo}</strong>
                    <span className="mono suave">{codigo(e, j)}</span>
                  </div>
                  <span style={{ color: "#d8d8d8", fontSize: 14, lineHeight: 1.45 }}>{a.texto}</span>
                  <div className="linha">
                    <Link className="botao pequeno" href={a.tipo === "orcamento_aprovado" ? "/financeiro" : `/jobs/${j.id}`}>
                      {a.tipo === "orcamento_aprovado" ? "Registrar cobrança" : "Abrir job"}
                    </Link>
                  </div>
                </div>
              );
            })}
          </div>

          <section className="tabela" aria-label="Entregas da semana">
            <div className="tabela-titulo rotulo">Entregas da semana</div>
            <div className="tabela-linha tabela-cabeca t-entregas">
              <span>JOB</span><span>CAMPANHA · CLIENTE</span><span>COM QUEM</span><span>ENTREGA</span><span>ETAPA</span>
            </div>
            {semana.length === 0 && <div className="tabela-linha suave">Nenhuma entrega nos próximos 7 dias.</div>}
            {semana.map((j) => (
              <Link key={j.id} href={`/jobs/${j.id}`} className="tabela-linha t-entregas">
                <span className="mono">{codigo(e, j)}</span>
                <span><strong>{j.campanha}</strong> <span className="suave">· {cliente(e, j.clienteId).nome}</span></span>
                <span className="suave">{nomesEquipe(e, j) || "—"}</span>
                <span className={prazo(j, hoje).tipo === "atrasado" ? "ruim" : ""}>{quandoEntrega(j, hoje)}</span>
                <span className={j.status === "aprovacao" ? "azul-texto" : "suave"}>{NOME_STATUS[j.status]}</span>
              </Link>
            ))}
          </section>
        </div>

        <div className="lateral">
          <div className="cartao">
            <span className="rotulo">Esperando o cliente</span>
            {esperando.length === 0 && <span className="suave">Nada.</span>}
            {esperando.map((x) => {
              const d = diasEntre(x.desde, hoje);
              return (
                <Link key={x.jobId + x.texto} href={`/jobs/${x.jobId}`} className="entre" style={{ textDecoration: "none" }}>
                  <span>{x.texto} · {cliente(e, e.jobs.find((j) => j.id === x.jobId)!.clienteId).nome}</span>
                  <span className={d >= 2 ? "azul-texto" : "suave"}>{d === 0 ? "hoje" : `${d} ${d === 1 ? "dia" : "dias"}`}</span>
                </Link>
              );
            })}
          </div>

          <div className="cartao">
            <span className="rotulo">Prazos do mês</span>
            <div className="linha" style={{ alignItems: "baseline" }}>
              <span style={{ fontSize: 34, fontWeight: 700 }}>{mes.taxa === null ? "—" : porcento(mes.taxa)}</span>
              <span className="suave">entregues no prazo ({mes.noPrazo} de {mes.entregues})</span>
            </div>
            <div className="entre"><span className="suave">Atrasos por causa do cliente</span><span>{mes.culpa.cliente}</span></div>
            <div className="entre"><span className="suave">Atrasos da agência</span><span className={mes.culpa.agencia ? "ruim" : ""}>{mes.culpa.agencia}</span></div>
            <div className="entre"><span className="suave">Externos (gráfica, fornecedor)</span><span>{mes.culpa.externo}</span></div>
          </div>
        </div>
      </section>
    </main>
  );
}
