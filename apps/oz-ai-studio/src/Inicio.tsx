import { useEffect, useState, type FormEvent } from "react";
import { abrirProjeto, criarProjeto, dentroDoApp, lerProjeto, listarProjetos, urlDoArquivo, type ResumoProjeto } from "./ponte";
import { haQuanto, pastaMae } from "./projeto";

interface Props {
  aoAbrir: (nome: string) => void;
  aoVerModelos: () => void;
  maquina: string;
}

/** Tela inicial: projetos, novo projeto e a galeria de modelos (pedido do dono). */
export function Inicio({ aoAbrir, aoVerModelos, maquina }: Props) {
  const [projetos, setProjetos] = useState<ResumoProjeto[] | null>(null);
  const [capas, setCapas] = useState<Record<string, string>>({});
  const [nome, setNome] = useState("");
  const [erro, setErro] = useState("");

  useEffect(() => {
    (async () => {
      const lista = await listarProjetos();
      setProjetos(lista);
      if (!dentroDoApp()) return;
      const raiz = pastaMae((await lerProjeto()).pasta);
      const pares = await Promise.all(
        lista.filter((p) => p.capa).map(async (p) => [p.nome, await urlDoArquivo(`${raiz}\\${p.nome}`, p.capa!)] as const),
      );
      setCapas(Object.fromEntries(pares));
    })().catch((e) => setErro(String(e)));
  }, []);

  async function abrir(n: string) {
    try {
      await abrirProjeto(n);
      aoAbrir(n);
    } catch (e) {
      setErro(String(e));
    }
  }

  async function criar(e: FormEvent) {
    e.preventDefault();
    try {
      aoAbrir(await criarProjeto(nome.trim() || "Novo projeto"));
    } catch (err) {
      setErro(String(err));
    }
  }

  return (
    <main className="inicio">
      <header className="inicio-topo">
        <div>
          <strong>OZ</strong> <span className="fraco">AI Studio</span>
        </div>
        <div className="linha">
          <button onClick={aoVerModelos}>Modelos de IA</button>
          <span className="fraco pequeno">{maquina}</span>
        </div>
      </header>

      <h1>O que vamos criar hoje?</h1>

      <form className="novo-projeto" onSubmit={criar}>
        <label htmlFor="nome-projeto" className="so-leitor">
          Nome do projeto
        </label>
        <input id="nome-projeto" value={nome} onChange={(e) => setNome(e.target.value)} placeholder="Nome do novo projeto (ex.: Curta O Guardião)" />
        <button type="submit" className="primario">
          Novo projeto
        </button>
      </form>
      {erro && <div className="erro">{erro}</div>}

      <section className="inicio-projetos" aria-label="Seus projetos">
        <h2>Seus projetos</h2>
        {projetos === null && <div className="fraco">Carregando…</div>}
        {projetos?.length === 0 && <div className="fraco">Nenhum projeto ainda. Crie o primeiro acima.</div>}
        <div className="grade-projetos">
          {projetos?.map((p) => (
            <button key={p.nome} className="cartao-projeto" onClick={() => void abrir(p.nome)}>
              <div className="capa" style={capas[p.nome] ? { backgroundImage: `url("${capas[p.nome]}")` } : undefined} />
              <div className="cartao-texto">
                <strong>{p.nome}</strong>
                <span className="fraco pequeno">
                  {p.blocos} {p.blocos === 1 ? "bloco" : "blocos"} · {haQuanto(p.modificado)}
                </span>
              </div>
            </button>
          ))}
        </div>
      </section>
    </main>
  );
}
