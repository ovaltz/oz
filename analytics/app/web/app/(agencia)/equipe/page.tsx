import { contexto } from "@/lib/contexto.ts";
import { equipe, NOME_PAPEL, type Papel } from "@/lib/acesso.ts";
import { acaoConvidar, acaoLinkSenha, acaoMudarPapel, acaoRemover } from "@/app/acoes-acesso.ts";
import { GerarLink } from "@/componentes/GerarLink.tsx";

export const dynamic = "force-dynamic";

const EXPLICA: Record<Papel, string> = {
  dono: "Tudo, inclusive equipe e dados da agência.",
  edita: "Clientes, planilhas e envio de relatórios.",
  ve: "Só olha painéis e relatórios.",
};

export default async function Equipe({ searchParams }: { searchParams: Promise<{ erro?: string }> }) {
  const { erro } = await searchParams;
  const { b, agenciaId, usuario } = await contexto("dono");
  const pessoas = await equipe(b, agenciaId);
  return (
    <main className="pagina">
      <h1>Equipe</h1>
      {erro && <p className="erro" role="alert">{erro}</p>}

      <section className="cartao">
        <span className="rotulo">Convidar alguém</span>
        <span className="suave" style={{ fontSize: 14 }}>Gere o link e mande para a pessoa (WhatsApp, e-mail). Vale 7 dias e uma vez só.</span>
        <GerarLink acao={acaoConvidar} botao="Gerar link de convite" aviso="Quem abrir este link entra na equipe com o acesso escolhido.">
          <label className="campo" style={{ flexDirection: "row", alignItems: "center" }}>
            <span className="suave" style={{ fontWeight: 400 }}>Acesso:</span>
            <select name="papel" defaultValue="edita">
              <option value="edita">{NOME_PAPEL.edita}</option>
              <option value="ve">{NOME_PAPEL.ve}</option>
              <option value="dono">{NOME_PAPEL.dono}</option>
            </select>
          </label>
        </GerarLink>
        <ul className="suave" style={{ margin: 0, paddingLeft: 18, fontSize: 14 }}>
          {(["dono", "edita", "ve"] as Papel[]).map((p) => <li key={p}><strong style={{ color: "var(--texto)" }}>{NOME_PAPEL[p]}:</strong> {EXPLICA[p]}</li>)}
        </ul>
      </section>

      <section className="cartao">
        <span className="rotulo">Pessoas · {pessoas.length}</span>
        {pessoas.map((p) => (
          <div key={p.id} className="pessoa">
            <div style={{ flex: "1 1 220px", minWidth: 0 }}>
              <strong>{p.nome}{p.id === usuario.id && <span className="suave"> (você)</span>}</strong>
              <div className="suave" style={{ fontSize: 14 }}>{p.email}</div>
            </div>
            <form action={acaoMudarPapel.bind(null, p.id)} className="linha" style={{ gap: 8, alignItems: "center" }}>
              <select name="papel" defaultValue={p.papel} aria-label={`Acesso de ${p.nome}`} className="pilula">
                <option value="dono">{NOME_PAPEL.dono}</option>
                <option value="edita">{NOME_PAPEL.edita}</option>
                <option value="ve">{NOME_PAPEL.ve}</option>
              </select>
              <button className="pilula">Mudar</button>
            </form>
            <GerarLink acao={acaoLinkSenha.bind(null, p.id)} botao="Link de nova senha" aviso="Mande só para esta pessoa. Ao usar, ela sai de todos os aparelhos." />
            <form action={acaoRemover.bind(null, p.id)}><button className="botao-perigo">Tirar da equipe</button></form>
          </div>
        ))}
      </section>
    </main>
  );
}
