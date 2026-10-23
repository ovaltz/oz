import Link from "next/link";
import { notFound } from "next/navigation";
import {
  alertas, contraMeta, indicadores, lucroDosAnuncios, ranking, resumo, roasMinimoParaLucrar,
  temDadosSuficientes, variacao, fmt, reais, type Metrica,
} from "@oz/analytics-core/analise";
import { dividirPeriodo, somar, type Linha } from "@oz/analytics-core/modelo";
import { contexto } from "@/lib/contexto.ts";
import { pode } from "@/lib/acesso.ts";
import { linhasDoCliente, obterCliente } from "@/lib/banco.ts";
import { EXPLICA, NOME_OBJETIVO, principal, reaisCurto, valorMetrica } from "@/lib/formato.ts";

export const dynamic = "force-dynamic";

function Ajuda({ m }: { m: Metrica }) {
  const t = EXPLICA[m];
  return t ? <span className="ajuda" title={t} aria-label={t}>?</span> : null;
}

// Linha do número principal por dia, com a meta tracejada.
function Grafico({ linhas, metrica, meta }: { linhas: Linha[]; metrica: Metrica; meta?: number }) {
  const porDia = new Map<string, Linha[]>();
  for (const l of linhas) (porDia.get(l.data) ?? porDia.set(l.data, []).get(l.data)!).push(l);
  const dias = [...porDia.keys()].sort();
  const valores = dias.map((d) => indicadores(somar(porDia.get(d)!))[metrica] ?? 0);
  const todos = meta !== undefined ? [...valores, meta] : valores;
  const max = Math.max(...todos) * 1.1 || 1;
  const min = Math.min(...todos) * 0.9;
  const y = (v: number) => 200 - ((v - min) / (max - min || 1)) * 180;
  const x = (i: number) => (dias.length > 1 ? (i / (dias.length - 1)) * 700 : 350);
  const rotulo = (d: string) => `${d.slice(8, 10)}/${d.slice(5, 7)}`;
  return (
    <>
      <svg viewBox="0 0 700 210" style={{ width: "100%", height: 220 }} role="img" aria-label={`Evolução por dia de ${valores.length} dias`}>
        {meta !== undefined && <line x1="0" y1={y(meta)} x2="700" y2={y(meta)} stroke="#555" strokeDasharray="4 6" />}
        <polyline fill="none" stroke="#f2f2f2" strokeWidth="3" points={valores.map((v, i) => `${x(i)},${y(v)}`).join(" ")} />
        {valores.map((v, i) => <circle key={i} cx={x(i)} cy={y(v)} r="3.5" fill="#f2f2f2" />)}
      </svg>
      <div style={{ display: "flex", justifyContent: "space-between", fontFamily: "var(--mono)", fontSize: 12 }} className="suave">
        <span>{rotulo(dias[0])}</span><span>{rotulo(dias[Math.floor(dias.length / 2)])}</span><span>{rotulo(dias.at(-1)!)}</span>
      </div>
    </>
  );
}

export default async function Painel({ params }: { params: Promise<{ id: string }> }) {
  const { id } = await params;
  const { b, agenciaId, usuario } = await contexto();
  const editar = pode(usuario.papel, "editar");
  const c = await obterCliente(b, agenciaId, id);
  if (!c) notFound();
  const linhasTodas = await linhasDoCliente(b, agenciaId, id);
  const cabecalho = (periodo?: string) => (
    <div className="linha" style={{ alignItems: "center" }}>
      <Link href="/" className="pilula">← Clientes</Link>
      <h1 style={{ flex: "1 1 auto" }}>{c.nome}{c.exemplo && <span className="suave" style={{ fontSize: 16, fontWeight: 400 }}> · exemplo, dados inventados</span>}</h1>
      {periodo && <span className="pilula">{periodo}</span>}
      <Link href={`/clientes/${id}/relatorio`} className="botao">Relatório do mês</Link>
      {editar && <Link href={`/clientes/${id}/importar`} className="pilula">Importar planilha</Link>}
      {editar && <Link href={`/clientes/${id}/editar`} className="pilula">Editar</Link>}
    </div>
  );
  if (linhasTodas.length === 0) {
    return (
      <main className="pagina">
        {cabecalho()}
        <section className="cartao vazio">
          <span className="rotulo">Sem dados ainda</span>
          <p className="resumo" style={{ fontSize: 18 }}>Importe a planilha exportada do gerenciador de anúncios para ver o painel de {c.nome}.</p>
          {editar && <Link href={`/clientes/${id}/importar`} className="botao">Importar planilha</Link>}
        </section>
      </main>
    );
  }
  const periodo = dividirPeriodo(linhasTodas);
  const { atual, anterior } = periodo;
  // Gráfico e ranking: os 14 dias que terminam no último dia com dados.
  const todas = [...anterior, ...atual];
  const br = (d: string) => `${d.slice(8, 10)}/${d.slice(5, 7)}`;
  const p = principal(c.objetivo);
  const t = somar(atual);
  const i = indicadores(t);
  const ia = indicadores(somar(anterior));
  const valor = temDadosSuficientes(t) ? i[p.metrica] : null;
  const d = variacao(valor, ia[p.metrica]);
  const situacao = contraMeta(valor, c.meta, p.maiorMelhor);
  const lista = alertas(atual, anterior, c.objetivo);
  const top = ranking(todas, p.metrica);
  const ta = somar(anterior);
  const apoio: { nome: string; valor: string; delta: number | null; m?: Metrica }[] =
    c.objetivo === "vender"
      ? [
          { nome: "Investimento", valor: reaisCurto(t.investimento), delta: variacao(t.investimento, ta.investimento) },
          { nome: "Vendas", valor: reaisCurto(t.valorVendas), delta: variacao(t.valorVendas, ta.valorVendas) },
          { nome: "Custo por venda", valor: valorMetrica("custoPorResultado", i.custoPorResultado), delta: variacao(i.custoPorResultado, ia.custoPorResultado) },
        ]
      : c.objetivo === "contatos"
        ? [
            { nome: "Investimento", valor: reaisCurto(t.investimento), delta: variacao(t.investimento, ta.investimento) },
            { nome: "Contatos", valor: fmt(t.resultados, 0), delta: variacao(t.resultados, ta.resultados) },
            { nome: "Cliques", valor: valorMetrica("ctr", i.ctr), delta: variacao(i.ctr, ia.ctr), m: "ctr" },
          ]
        : [
            { nome: "Investimento", valor: reaisCurto(t.investimento), delta: variacao(t.investimento, ta.investimento) },
            { nome: "Alcance", valor: fmt(t.alcance, 0), delta: variacao(t.alcance, ta.alcance) },
            { nome: "Cliques", valor: valorMetrica("ctr", i.ctr), delta: variacao(i.ctr, ia.ctr), m: "ctr" },
          ];
  const minimo = c.margem ? roasMinimoParaLucrar(c.margem) : null;
  const lucro = c.objetivo === "vender" && c.margem ? lucroDosAnuncios(t, c.margem) : null;

  return (
    <main className="pagina">
      {cabecalho(`${br(periodo.de)} a ${br(periodo.ate)}`)}

      <section className="cartao">
        <span className="rotulo">Resumo dos últimos 7 dias com dados</span>
        <p className="resumo">{resumo(c, atual, anterior)}</p>
      </section>

      <section className="grade">
        <div className="destaque">
          <div style={{ display: "flex", justifyContent: "space-between", gap: 12, alignItems: "center" }}>
            <span className="rotulo" style={{ color: "#4a4a4a" }}>Número principal · {NOME_OBJETIVO[c.objetivo]}</span>
            {situacao === "dentro" && <span className="selo">Dentro da meta</span>}
            {situacao === "fora" && <span className="selo" style={{ background: "#7a3a00" }}>Fora da meta</span>}
          </div>
          <div style={{ display: "flex", alignItems: "baseline", gap: 14, flexWrap: "wrap" }}>
            <span className="numero">{valorMetrica(p.metrica, valor)}</span>
            <span style={{ fontSize: 18, fontWeight: 600 }}>{p.nome} <Ajuda m={p.metrica} /></span>
            {d !== null && Math.abs(d) < 0.01 && <span style={{ fontSize: 16, color: "#4a4a4a" }}>estável</span>}
            {d !== null && Math.abs(d) >= 0.01 && (
              <span style={{ fontSize: 16, fontWeight: 600, color: (d >= 0) === p.maiorMelhor ? "#1d7a45" : "#9a4a00" }}>
                {d >= 0 ? "▲" : "▼"} {fmt(Math.abs(d) * 100, 0)}%
              </span>
            )}
          </div>
          <div style={{ color: "#3a3a3a" }}>
            {c.meta !== undefined && <>Meta: {valorMetrica(p.metrica, c.meta)}. </>}
            {minimo !== null && <>Para lucrar precisa de {fmt(minimo)} (margem {fmt(c.margem! * 100, 0)}%). </>}
            {lucro !== null && (lucro >= 0 ? <>Dando lucro: {reais(lucro)}.</> : <>Dando prejuízo: {reais(-lucro)}.</>)}
          </div>
        </div>
        {apoio.map((a) => (
          <div key={a.nome} className="cartao">
            <span className="rotulo">{a.nome} {a.m && <Ajuda m={a.m} />}</span>
            <strong style={{ fontSize: 32, letterSpacing: "-0.02em" }}>{a.valor}</strong>
            <span className="suave" style={{ fontSize: 14 }}>{a.delta === null ? "—" : Math.abs(a.delta) < 0.01 ? "estável vs. semana anterior" : `${a.delta >= 0 ? "▲" : "▼"} ${fmt(Math.abs(a.delta) * 100, 0)}% vs. semana anterior`}</span>
          </div>
        ))}
      </section>

      <section className="linha">
        <div className="cartao" style={{ flex: "999 1 560px" }}>
          <span className="rotulo">{p.nome} por dia · 14 dias</span>
          <Grafico linhas={todas} metrica={p.metrica} meta={c.meta} />
        </div>
        <div className="cartao" style={{ flex: "1 1 320px" }}>
          <span className="rotulo">O que fazer agora</span>
          {lista.length === 0 && <span className="suave">Nada urgente. Bom trabalho.</span>}
          {lista.map((a) => (
            <div key={a.tipo + a.anuncio} className={a.tipo === "oportunidade" ? "alerta chance" : "alerta"}>
              <strong>{{ criativo_cansou: "Criativo cansou", poucos_cliques: "Poucos cliques", ficando_caro: "Ficando caro", oportunidade: "Oportunidade" }[a.tipo]}</strong>
              <span style={{ fontSize: 14, color: "#d8d8d8", lineHeight: 1.45 }}>{a.texto}</span>
            </div>
          ))}
        </div>
      </section>

      <section className="cartao">
        <span className="rotulo">Ranking dos anúncios por {p.nome} · 14 dias</span>
        <div className="ranking">
          {top.map((r, n) => (
            <div key={r.campanha + r.anuncio}>
              <span>{n + 1}. {r.anuncio} <span className="suave">· {r.campanha}</span></span>
              <strong>{valorMetrica(p.metrica, r.valor)}</strong>
            </div>
          ))}
        </div>
      </section>
    </main>
  );
}
