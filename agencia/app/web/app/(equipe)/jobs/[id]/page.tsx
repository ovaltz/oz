import Link from "next/link";
import { notFound } from "next/navigation";
import { NOME_CULPA, NOME_ETIQUETA, NOME_STATUS, dataCurta, diasEntre, hora, porcento, reais } from "@oz/agencia-core/formato";
import { margem, total } from "@oz/agencia-core/preco";
import * as pode from "@oz/agencia-core/permissoes";
import type { Pasta } from "@oz/agencia-core/modelo";
import { MudarData } from "@/componentes/MudarData.tsx";
import { MudarStatus } from "@/componentes/Formularios.tsx";
import { EquipeDoJob } from "@/componentes/Equipe.tsx";
import { CancelarAprovacao, PedirAprovacao } from "@/componentes/Aprovar.tsx";
import { cliente, codigo, codigoOrc, textoPrazo } from "@/lib/ajudantes.ts";
import { sessao } from "@/lib/sessao.ts";

export const dynamic = "force-dynamic";

const PASTAS: { id: Pasta; nome: string }[] = [
  { id: "briefing", nome: "Briefing" },
  { id: "referencias", nome: "Referências" },
  { id: "previas", nome: "Prévias" },
  { id: "entregas", nome: "Entregas" },
  { id: "orcamentos", nome: "Orçamentos" },
];

export default async function JobPage({ params }: { params: Promise<{ id: string }> }) {
  const { id } = await params;
  const s = await sessao();
  const { e, eu, hoje } = s;
  const j = e.jobs.find((x) => x.id === id);
  if (!j) notFound();
  if (!pode.verJob(eu, j, hoje)) {
    return (
      <main className="pagina">
        <h1>Você não está neste job.</h1>
        <p className="suave">Criação e freelancer veem só os jobs em que estão escalados. <Link href="/esteira">Voltar para a esteira</Link></p>
      </main>
    );
  }

  const c = cliente(e, j.clienteId);
  const equipe = j.equipe.map((m) => e.membros.find((x) => x.id === m)!).filter(Boolean);
  const rodada = e.rodadas.find((r) => r.jobId === j.id && r.status === "aberta");
  const eventos = e.eventos.filter((ev) => ev.jobId === j.id).sort((a, b) => b.quando.localeCompare(a.quando));
  const orcs = e.orcamentos.filter((o) => o.jobId === j.id).sort((a, b) => b.versao - a.versao);
  const orc = orcs.find((o) => o.status !== "substituido") ?? orcs[0];
  const pastas = PASTAS.filter((p) => p.id !== "orcamentos" || pode.verValores(eu.perfil));
  const arquivos = e.arquivos.filter((a) => a.jobId === j.id);
  const mudancaEntrega = [...eventos].reverse().find((ev) => ev.data?.campo === "entregaPrevista");
  const tp = textoPrazo(j, hoje);

  return (
    <main className="pagina">
      <section className="linha entre" style={{ alignItems: "flex-end" }}>
        <div className="linha" style={{ flexDirection: "column", alignItems: "flex-start", gap: 8, minWidth: 0 }}>
          <span className="rotulo">Job {codigo(e, j)} · {c.nome}</span>
          <h1 style={{ fontSize: 34 }}>{j.campanha}</h1>
          <span className="suave" style={{ fontSize: 14 }}>O nome pode mudar; o número {codigo(e, j)} é para sempre.</span>
        </div>
        <div className="linha">
          {s.modo === "real" && pode.moverJob(eu, j, hoje) ? (
            <MudarStatus jobId={j.id} atual={j.status} />
          ) : (
            <span className={j.status === "aprovacao" ? "pilula azul-texto" : "pilula"}>{NOME_STATUS[j.status]}</span>
          )}
          <span className={`pilula ${tp.classe}`}>{tp.texto}</span>
          {pode.criarLinkCliente(eu.perfil) && <button className="pilula" disabled title="Chega junto com o banco de dados">Link para o cliente</button>}
          {rodada?.token && <Link className="botao" href={`/a/${rodada.token}`}>Ver como o cliente vê</Link>}
        </div>
      </section>

      <section className="cartao">
        <span className="rotulo">Datas</span>
        <div className="grade" style={{ gridTemplateColumns: "repeat(auto-fit, minmax(150px, 1fr))" }}>
          {([
            ["Chegou", j.chegada],
            ["Início previsto", j.inicioPrevisto],
            ["Início real", j.inicioReal],
            ["Entrega prevista", j.entregaPrevista],
            ["Entrega real", j.entregaReal],
          ] as const).map(([nome, valor]) => (
            <div key={nome}>
              <div className="suave" style={{ fontSize: 13 }}>{nome}</div>
              <div style={{ fontSize: 20, fontWeight: 600 }}>
                {valor ? dataCurta(valor) : <span className="suave">—</span>}
                {nome === "Entrega prevista" && mudancaEntrega && (
                  <span className="ruim" style={{ fontSize: 13, fontWeight: 500 }}> era {dataCurta(mudancaEntrega.data!.antes)}</span>
                )}
              </div>
            </div>
          ))}
        </div>
      </section>

      <section className="colunas">
        <div className="principal">
          {rodada && (
            <div className="cartao">
              <div className="entre" style={{ flexWrap: "wrap" }}>
                <span className="rotulo">Aprovação · {rodada.versao}</span>
                <span className="azul-texto" style={{ fontSize: 14 }}>
                  enviada {diasEntre(rodada.enviadaEm, hoje) === 0 ? "hoje" : `há ${diasEntre(rodada.enviadaEm, hoje)} dias`}
                </span>
              </div>
              {rodada.etapas.map((x) => (
                <div key={x.ordem + x.nome} className={x.status === "pendente" ? "alerta chance" : "alerta ok"}>
                  <span>
                    <strong style={{ color: "inherit" }}>{x.ordem} · {x.nome}</strong>{x.cargo && <span className="suave"> · {x.cargo}</span>}
                  </span>
                  {x.status === "pendente" ? (
                    <span className="azul-texto" style={{ fontSize: 14 }}>Esperando a resposta.</span>
                  ) : (
                    <>
                      <span style={{ fontSize: 14 }} className={x.status === "aprovada" ? "bom" : "ruim"}>
                        {x.status === "aprovada" ? "Aprovou" : "Pediu ajustes"} em {dataCurta(x.decididoEm!)} às {hora(x.decididoEm!)}
                      </span>
                      {x.comentario && <span style={{ fontSize: 14 }}>“{x.comentario}”</span>}
                      <span className="mono suave" style={{ fontSize: 12 }}>
                        {[x.ip && `IP ${x.ip}`, x.navegador, "registro fixo"].filter(Boolean).join(" · ")}
                      </span>
                    </>
                  )}
                </div>
              ))}
              {s.modo === "real" && pode.criarLinkCliente(eu.perfil) && <div><CancelarAprovacao rodadaId={rodada.id} jobId={j.id} /></div>}
            </div>
          )}
          {!rodada && s.modo === "real" && pode.pedirAprovacao(eu, j, "previa", hoje) && (
            <PedirAprovacao jobId={j.id} agencia={e.agencia.nome} />
          )}

          <div className="cartao">
            <div className="entre" style={{ flexWrap: "wrap" }}>
              <span className="rotulo">Arquivos</span>
              <span className="suave" style={{ fontSize: 13 }}>
                {c.driveConectado ? `Pesados ficam no Drive da agência · ${c.nome} / ${codigo(e, j)}` : "Drive deste cliente não conectado"}
              </span>
            </div>
            <div className="grade" style={{ gridTemplateColumns: "repeat(auto-fit, minmax(150px, 1fr))", gap: 10 }}>
              {pastas.map((p) => {
                const n = arquivos.filter((a) => a.pasta === p.id);
                return (
                  <div key={p.id} className="cartao" style={{ padding: "12px 14px", gap: 4, borderRadius: 14 }}>
                    <strong>{p.nome}</strong>
                    <span className="suave" style={{ fontSize: 13 }}>{n.length === 0 ? "vazio" : n.map((a) => a.nome).join(", ")}</span>
                  </div>
                );
              })}
            </div>
            <span className="suave" style={{ fontSize: 13 }}>No app: JPG, PNG, WebP, GIF até 10 MB e PDF até 20 MB. O resto vai para o Drive.</span>
          </div>

          <div className="cartao">
            <span className="rotulo">Histórico · ninguém edita nem apaga</span>
            <div className="historico">
              {eventos.map((ev) => (
                <div key={ev.quando + ev.texto} style={{ display: "contents" }}>
                  <span className="mono suave" style={{ fontSize: 12 }}>{dataCurta(ev.quando)} {ev.quando.slice(11, 16)}</span>
                  <span>
                    {ev.data ? (
                      <>
                        {ev.autor} mudou a <strong>entrega prevista</strong> de {dataCurta(ev.data.antes)} para {dataCurta(ev.data.depois)} ·{" "}
                        <span className="ruim">culpa: {NOME_CULPA[ev.data.culpa]}</span> {ev.data.etiqueta && <> · cliente vê: <strong>{NOME_ETIQUETA[ev.data.etiqueta]}</strong></>} · “{ev.data.motivo}”
                      </>
                    ) : (
                      ev.texto
                    )}
                  </span>
                </div>
              ))}
              {eventos.length === 0 && <span className="suave">Sem registros ainda.</span>}
            </div>
          </div>
        </div>

        <div className="lateral">
          {pode.mudarDatas(eu.perfil) && (
            <MudarData jobId={s.modo === "real" ? j.id : undefined} datas={{ chegada: j.chegada, inicioPrevisto: j.inicioPrevisto, inicioReal: j.inicioReal, entregaPrevista: j.entregaPrevista, entregaReal: j.entregaReal }} />
          )}

          {pode.verValores(eu.perfil) && orc && (
            <div className="cartao">
              <div className="entre">
                <span className="rotulo">Orçamento</span>
                <span className={orc.status === "aprovado" ? "bom" : orc.status === "enviado" ? "azul-texto" : "suave"} style={{ fontSize: 13 }}>
                  {orc.status === "aprovado" ? "aprovado · travado" : orc.status === "enviado" ? "enviado · travado" : orc.status}
                </span>
              </div>
              <span className="mono">{codigoOrc(e, orc)}</span>
              <span style={{ fontSize: 30, fontWeight: 700, letterSpacing: "-0.02em" }}>{reais(total(orc.itens))}</span>
              {pode.verMargem(eu.perfil) && margem(orc.itens) !== null && (
                <div className="entre" style={{ borderTop: "1px solid var(--borda)", paddingTop: 10, fontSize: 14 }}>
                  <span className="suave">Margem (só Dono e Financeiro veem)</span>
                  <span>{porcento(margem(orc.itens)!)}</span>
                </div>
              )}
              {orc.status !== "rascunho" && <span className="suave" style={{ fontSize: 13 }}>Para mudar, crie a versão {orc.versao + 1}.</span>}
              <Link className="botao-linha pequeno" href={`/jobs/${j.id}/orcamento`} style={{ alignSelf: "flex-start" }}>Abrir orçamento</Link>
            </div>
          )}
          {pode.verValores(eu.perfil) && !orc && s.modo === "real" && (
            <Link className="botao-linha" href={`/jobs/${j.id}/orcamento`}>+ Orçamento</Link>
          )}

          <div className="cartao">
            <span className="rotulo">Briefing</span>
            <span style={{ fontSize: 14, lineHeight: 1.5, color: "#d8d8d8" }}>{j.descricao}</span>
          </div>

          <div className="cartao">
            <span className="rotulo">Equipe</span>
            {equipe.length === 0 && <span className="suave">Ninguém escalado ainda.</span>}
            {s.modo === "real" && pode.criarJob(eu.perfil) ? (
              <EquipeDoJob
                jobId={j.id}
                naEquipe={equipe.map((m) => ({ id: m.id, nome: m.nome, papel: m.papel }))}
                disponiveis={e.membros.filter((m) => !j.equipe.includes(m.id) && pode.acessoValido(m, hoje)).map((m) => ({ id: m.id, nome: m.nome }))}
              />
            ) : equipe.map((m) => (
              <div key={m.id} className="entre" style={{ fontSize: 14 }}>
                <span>{m.nome}</span>
                <span className="suave">{m.papel}{m.acessoAte ? ` · acesso até ${dataCurta(m.acessoAte)}` : ""}</span>
              </div>
            ))}
          </div>
        </div>
      </section>
    </main>
  );
}
