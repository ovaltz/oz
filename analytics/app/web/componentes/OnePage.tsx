import type { ConteudoRelatorio, NumeroRelatorio } from "@oz/analytics-core/relatorio";
import { fmt } from "@oz/analytics-core/analise";
import { reaisCurto, valorMetrica } from "@/lib/formato.ts";
import { BotaoPdf } from "./BotaoPdf.tsx";

// O relatório que o cliente recebe, em formato de apresentação (rola de cima para baixo).
// Fundo claro e linguagem do cliente; nada de alertas internos da agência.

function Logo({ url, nome }: { url: string | null; nome: string }) {
  return url
    ? <img src={url} alt={nome} className="op-logo" />
    : <span className="op-logo op-logo-texto">{nome}</span>;
}

function Variacao({ n }: { n: NumeroRelatorio }) {
  if (n.variacao === null) return null;
  if (Math.abs(n.variacao) < 0.01) return <span className="op-var">estável vs. mês anterior</span>;
  const melhor = (n.variacao >= 0) === n.maiorMelhor;
  return <span className={melhor ? "op-var op-bom" : "op-var"}>{n.variacao >= 0 ? "▲" : "▼"} {fmt(Math.abs(n.variacao) * 100, 0)}% vs. mês anterior</span>;
}

function valor(n: NumeroRelatorio): string {
  if (n.valor === null) return "—";
  if (n.metrica) return valorMetrica(n.metrica, n.valor);
  return n.reais ? reaisCurto(n.valor) : fmt(n.valor, 0);
}

function Miniatura({ nome, grande }: { nome: string; grande?: boolean }) {
  // Sem imagem do anúncio ainda (planilha não traz). Com as APIs, entra a miniatura real.
  const iniciais = nome.split(/\s+/).slice(0, 2).map((p) => p[0]?.toUpperCase() ?? "").join("");
  return <div className={grande ? "op-mini op-mini-grande" : "op-mini"} aria-hidden="true"><span>{iniciais}</span></div>;
}

export function OnePage({ conteudo: r, comentario, agencia, logoAgencia, logoCliente, pdf = true }: {
  conteudo: ConteudoRelatorio;
  comentario: string;
  agencia: string;
  logoAgencia: string | null;
  logoCliente: string | null;
  pdf?: boolean;
}) {
  const titulo = r.nomeMes[0].toUpperCase() + r.nomeMes.slice(1);
  return (
    <article className="onepage">
      <header className="op-intro">
        <div className="op-logos">
          <Logo url={logoAgencia} nome={agencia || "Agência"} />
          <Logo url={logoCliente} nome={r.cliente} />
        </div>
        <p className="op-rotulo">Relatório de resultados</p>
        <h1 className="op-titulo">{titulo}</h1>
        <p className="op-resumo">{r.resumo}</p>
        {comentario && (
          <blockquote className="op-comentario">
            <p>{comentario}</p>
            <footer>— {agencia || "Sua agência"}</footer>
          </blockquote>
        )}
        {pdf && <BotaoPdf />}
      </header>

      {r.destaques.length > 0 && (
        <section className="op-secao">
          <p className="op-rotulo">Criativos em destaque</p>
          <div className="op-destaques">
            {r.destaques.map((d, n) => (
              <div key={d.campanha + d.anuncio} className={n === 0 ? "op-destaque op-campeao" : "op-destaque"}>
                <Miniatura nome={d.anuncio} grande={n === 0} />
                <div className="op-destaque-texto">
                  {n === 0 && <span className="op-selo">Campeão do mês</span>}
                  <strong>{d.anuncio}</strong>
                  <span>{d.motivo}</span>
                  <span className="op-suave">{d.campanha} · {d.dias} {d.dias === 1 ? "dia" : "dias"} no ar</span>
                </div>
              </div>
            ))}
          </div>
        </section>
      )}

      <section className="op-secao">
        <p className="op-rotulo">Resultados do mês</p>
        <div className="op-numeros">
          <div className="op-principal">
            <span className="op-suave">{r.principal.nome}</span>
            <strong>{valor(r.principal)}</strong>
            <Variacao n={r.principal} />
            {r.principal.situacao === "dentro" && <span className="op-meta op-bom">Dentro da meta{r.principal.meta !== undefined && ` (${valor({ ...r.principal, valor: r.principal.meta })})`}</span>}
            {r.principal.situacao === "fora" && <span className="op-meta">Meta: {valor({ ...r.principal, valor: r.principal.meta ?? null })}</span>}
          </div>
          {r.apoio.map((a) => (
            <div key={a.nome} className="op-apoio">
              <span className="op-suave">{a.nome}</span>
              <strong>{valor(a)}</strong>
              <Variacao n={a} />
            </div>
          ))}
          {r.lucro !== null && r.lucro > 0 && (
            <div className="op-apoio">
              <span className="op-suave">Lucro estimado com os anúncios</span>
              <strong>{reaisCurto(r.lucro)}</strong>
            </div>
          )}
        </div>
        {r.objetivo === "vender" && <p className="op-nota">Vendas segundo as plataformas de anúncio.</p>}
      </section>

      {r.criativos.length > 0 && (
        <section className="op-secao">
          <p className="op-rotulo">Criativos rodados no mês · {r.criativos.length}</p>
          <div className="op-galeria">
            {r.criativos.map((c) => (
              <div key={c.campanha + c.anuncio} className="op-criativo">
                <Miniatura nome={c.anuncio} />
                <strong>{c.anuncio}</strong>
                <span className="op-suave">{c.dias} {c.dias === 1 ? "dia" : "dias"} no ar</span>
              </div>
            ))}
          </div>
        </section>
      )}

      <footer className="op-rodape">
        <span>{agencia}</span>
        <span>Feito com OZ Analytics</span>
      </footer>
    </article>
  );
}
