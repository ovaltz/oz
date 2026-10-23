import Link from "next/link";
import { codigoContrato, dataCurta, nomeMes, porcento, reais } from "@oz/agencia-core/formato";
import { margem, total } from "@oz/agencia-core/preco";
import * as pode from "@oz/agencia-core/permissoes";
import type { StatusCobranca, StatusContrato, StatusOrcamento } from "@oz/agencia-core/modelo";
import { Calculadora } from "@/componentes/Calculadora.tsx";
import { NovaCobranca, SituacaoCobranca } from "@/componentes/Cobrancas.tsx";
import { codigo } from "@/lib/ajudantes.ts";
import { cliente, codigoOrc, nomeCliente } from "@/lib/ajudantes.ts";
import { sessao } from "@/lib/sessao.ts";

export const dynamic = "force-dynamic";

const ORC: Record<StatusOrcamento, [string, string]> = {
  rascunho: ["rascunho", "suave"], enviado: ["enviado", "azul-texto"], aprovado: ["aprovado", "bom"],
  recusado: ["recusado", "ruim"], substituido: ["substituído", "suave"],
};
const COB: Record<StatusCobranca, [string, string]> = {
  prevista: ["prevista", "suave"], emitida: ["emitida", ""], paga: ["paga", "bom"], atrasada: ["atrasada", "ruim"], cancelada: ["cancelada", "suave"],
};
const CTR: Record<StatusContrato, [string, string]> = {
  rascunho: ["rascunho", "suave"], enviado: ["enviado", "azul-texto"], assinado: ["assinado", "bom"], encerrado: ["encerrado", "suave"], cancelado: ["cancelado", "suave"],
};

export default async function Financeiro() {
  const s = await sessao();
  const { e, eu, hoje } = s;
  const real = s.modo === "real";
  if (!pode.verValores(eu.perfil)) {
    return (
      <main className="pagina">
        <h1>O Financeiro não aparece para o seu perfil.</h1>
        <p className="suave">Criação e freelancer não veem valores. <Link href="/">Voltar para Hoje</Link></p>
      </main>
    );
  }

  const mes = hoje.slice(0, 7);
  const aprovados = e.orcamentos.filter((o) => o.status === "aprovado" && o.aprovadoEm?.startsWith(mes));
  const totalAprovado = aprovados.reduce((s, o) => s + total(o.itens), 0);
  const margens = aprovados.map((o) => margem(o.itens)).filter((m) => m !== null);
  const aReceber = e.cobrancas.filter((c) => c.status === "emitida" || c.status === "atrasada");
  const atrasadas = e.cobrancas.filter((c) => c.status === "atrasada");
  const orcs = [...e.orcamentos].sort((a, b) => (b.enviadoEm ?? "9999").localeCompare(a.enviadoEm ?? "9999"));
  const historico = e.orcamentos.filter((o) => o.status === "aprovado").map((o) => total(o.itens));

  return (
    <main className="pagina">
      <div className="linha entre" style={{ alignItems: "baseline" }}>
        <h1>Financeiro de {nomeMes(hoje)}</h1>
        <span className="aviso-exemplo">Beta · o app organiza; o dinheiro entra fora dele</span>
      </div>

      <section className="grade" style={{ gridTemplateColumns: "repeat(auto-fit, minmax(240px, 1fr))", gap: 16 }}>
        <div className="destaque">
          <span className="rotulo" style={{ color: "#4a4a4a" }}>Aprovado no mês</span>
          <span className="numero">{reais(totalAprovado)}</span>
          <span style={{ color: "#3a3a3a" }}>
            {aprovados.length} {aprovados.length === 1 ? "orçamento aprovado" : "orçamentos aprovados"}
            {pode.verMargem(eu.perfil) && margens.length > 0 && ` · margem média ${porcento(margens.reduce((s, m) => s + m, 0) / margens.length)} (só Dono e Financeiro veem)`}
          </span>
        </div>
        {pode.verCobrancas(eu.perfil) && (
          <>
            <div className="cartao">
              <span className="rotulo">A receber</span>
              <span style={{ fontSize: 34, fontWeight: 700 }}>{reais(aReceber.reduce((s, c) => s + c.valor, 0))}</span>
              <span className="suave" style={{ fontSize: 14 }}>{aReceber.length} cobranças</span>
            </div>
            <div className="cartao laranja">
              <span className="rotulo ruim">Atrasado</span>
              <span style={{ fontSize: 34, fontWeight: 700 }}>{reais(atrasadas.reduce((s, c) => s + c.valor, 0))}</span>
              <span className="suave" style={{ fontSize: 14 }}>
                {atrasadas.length} {atrasadas.length === 1 ? "cobrança" : "cobranças"}
                {atrasadas.length > 0 && ` · ${[...new Set(atrasadas.map((c) => nomeCliente(e, c.clienteId)))].join(", ")}`}
              </span>
            </div>
          </>
        )}
      </section>

      <section className="colunas">
        <div className="principal">
          <section className="tabela" aria-label="Orçamentos">
            <div className="tabela-titulo rotulo">Orçamentos</div>
            <div className="tabela-linha tabela-cabeca t-orcamentos"><span>NÚMERO</span><span>JOB · CLIENTE</span><span>VALOR</span><span>SITUAÇÃO</span></div>
            {orcs.map((o) => {
              const j = e.jobs.find((x) => x.id === o.jobId)!;
              const [nome, classe] = ORC[o.status];
              return (
                <Link key={o.jobId + o.versao} href={`/jobs/${j.id}`} className="tabela-linha t-orcamentos" style={o.status === "substituido" ? { color: "var(--suave)" } : undefined}>
                  <span className="mono">{codigoOrc(e, o)}</span>
                  <span>{j.campanha} <span className="suave">· {cliente(e, j.clienteId).nome}</span></span>
                  <span>{reais(total(o.itens))}</span>
                  <span className={classe}>
                    {nome}{o.status === "aprovado" && o.aprovadoEm ? ` · ${dataCurta(o.aprovadoEm)}` : o.status === "enviado" && o.enviadoEm ? ` · ${dataCurta(o.enviadoEm)}` : ""}
                  </span>
                </Link>
              );
            })}
          </section>

          {pode.verCobrancas(eu.perfil) && (
            <section className="tabela" aria-label="Cobranças">
              <div className="tabela-titulo entre">
                <span className="rotulo">Cobranças</span>
                <span className="suave" style={{ fontSize: 13 }}>
                  {pode.ajusteSensivelEmCobranca(eu.perfil)
                    ? "Você é a conta mestre: pode cancelar e mudar valor de cobrança emitida."
                    : pode.mexerEmCobrancas(eu.perfil)
                      ? "Cancelar ou mudar valor de cobrança emitida: só o Dono."
                      : "Você vê as cobranças; quem mexe é o Dono ou o Financeiro."}
                </span>
              </div>
              <div className="tabela-linha tabela-cabeca t-cobrancas"><span>COBRANÇA · CLIENTE</span><span>VALOR</span><span>VENCE</span><span>SITUAÇÃO</span></div>
              {[...e.cobrancas].sort((a, b) => a.vencimento.localeCompare(b.vencimento)).map((c) => {
                const [nome, classe] = COB[c.status];
                return (
                  <div key={c.id} className="tabela-linha t-cobrancas">
                    <span>{c.descricao} <span className="suave">· {nomeCliente(e, c.clienteId)}</span></span>
                    <span>{reais(c.valor)}</span>
                    <span>{dataCurta(c.vencimento)}</span>
                    {real && pode.mexerEmCobrancas(eu.perfil) ? (
                      <span><SituacaoCobranca id={c.id} atual={c.status} />{c.pagoEm && <span className="suave" style={{ fontSize: 13 }}> {dataCurta(c.pagoEm)}</span>}</span>
                    ) : (
                      <span className={classe}>{nome}{c.pagoEm ? ` · ${dataCurta(c.pagoEm)}` : ""}</span>
                    )}
                  </div>
                );
              })}
            </section>
          )}
        </div>

        <div className="lateral">
          {real && pode.mexerEmCobrancas(eu.perfil) && (
            <NovaCobranca
              agenciaId={s.agenciaId}
              jobs={e.jobs.map((j) => ({
                id: j.id, nome: `${codigo(e, j)} · ${j.campanha}`,
                orcamentoId: e.orcamentos.find((o) => o.jobId === j.id && o.status === "aprovado")?.id,
              }))}
            />
          )}
          {e.valoresHora.length > 0 ? (
            <Calculadora valoresHora={e.valoresHora} historico={historico} />
          ) : (
            <div className="cartao"><span className="rotulo">Calcular preço</span><span className="suave" style={{ fontSize: 14 }}>A calculadora por horas fica dentro do orçamento de cada job.</span></div>
          )}
          <div className="cartao">
            <span className="rotulo">Contratos</span>
            {e.contratos.map((k) => {
              const c = cliente(e, k.clienteId);
              const [nome, classe] = CTR[k.status];
              return (
                <div key={k.clienteId + k.numero} className="entre" style={{ fontSize: 14 }}>
                  <span><span className="mono">{codigoContrato(c, k)}</span> · {c.nome}</span>
                  <span className={classe}>{nome}</span>
                </div>
              );
            })}
          </div>
        </div>
      </section>
    </main>
  );
}
