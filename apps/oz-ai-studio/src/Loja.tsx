import { useEffect, useState } from "react";
import { andamentoDoPacote, estrelas, filtrar, textoSelo, TIPOS_LOJA } from "./catalogo";
import { tamanhoLegivel, type ItemFila } from "./motor";
import { instalarDaLoja, listarLoja, type ItemLoja } from "./ponte";

interface Props {
  fila: ItemFila[];
  aoFechar: () => void;
}

/** Loja de modelos: ver, buscar e baixar com um clique, já na pasta certa (pedido do dono). */
export function Loja({ fila, aoFechar }: Props) {
  const [itens, setItens] = useState<ItemLoja[] | null>(null);
  const [erro, setErro] = useState("");
  const [busca, setBusca] = useState("");
  const [tipo, setTipo] = useState("");
  const [aviso, setAviso] = useState<ItemLoja | null>(null);

  const recarregar = () =>
    listarLoja()
      .then(setItens)
      .catch((e) => setErro(String(e)));

  useEffect(() => {
    void recarregar();
  }, []);

  // Terminou um download da Loja: atualiza o que está instalado.
  const concluidos = fila.filter((f) => f.estado === "concluido").length;
  useEffect(() => {
    if (concluidos > 0) void recarregar();
  }, [concluidos]);

  async function baixar(i: ItemLoja, confirmado = false) {
    if (i.situacao.selo === "vermelho" && !confirmado) {
      setAviso(i);
      return;
    }
    setAviso(null);
    setErro("");
    try {
      await instalarDaLoja(i.pacote.id);
    } catch (e) {
      setErro(String(e));
    }
  }

  const alternativa = aviso && itens?.find((x) => x.pacote.id === aviso.pacote.alternativa);

  return (
    <div className="loja-fundo" onClick={aoFechar}>
      <section className="loja" aria-label="Loja de modelos" onClick={(e) => e.stopPropagation()}>
        <header>
          <div>
            <h2>Modelos</h2>
            <div className="fraco pequeno">Só modelos bons, testados para o OZ. Clique em Baixar e pronto: vai direto para a pasta certa.</div>
          </div>
          <button className="icone" aria-label="Fechar loja" onClick={aoFechar}>
            ×
          </button>
        </header>
        <div className="loja-filtros">
          <label className="so-leitor" htmlFor="busca-loja">
            Buscar modelo
          </label>
          <input id="busca-loja" value={busca} onChange={(e) => setBusca(e.target.value)} placeholder="Buscar…" />
          <div className="chips" role="group" aria-label="Tipo">
            {TIPOS_LOJA.map((t) => (
              <button key={t.id} className={tipo === t.id ? "ativo" : ""} aria-pressed={tipo === t.id} onClick={() => setTipo(t.id)}>
                {t.nome}
              </button>
            ))}
          </div>
        </div>
        {erro && <div className="erro">{erro}</div>}
        {itens === null && !erro && <div className="fraco">Carregando…</div>}
        <div className="loja-grade">
          {itens &&
            filtrar(itens, busca, tipo).map((i) => {
              const and = andamentoDoPacote(i, fila);
              const baixando = and !== null && !and.falhou && and.porcento < 100 && !i.situacao.instalado;
              return (
                <article key={i.pacote.id} className="cartao-modelo">
                  <div className="linha-texto">
                    <strong>{i.pacote.nome}</strong>
                    <span title={i.pacote.estrelas_medidas ? "Medida na bancada de testes" : "Estimada pelos rankings; falta medir"}>
                      {estrelas(i.pacote.estrelas)}
                      {!i.pacote.estrelas_medidas && <span className="fraco"> *</span>}
                    </span>
                  </div>
                  <div className="fraco pequeno">{i.pacote.descricao}</div>
                  <div className={`status ${i.situacao.selo === "verde" ? "pronto" : i.situacao.selo === "amarelo" ? "ligando" : "erro"}`}>
                    <span className="ponto" />
                    {textoSelo(i.situacao.selo)}
                  </div>
                  <div className="fraco pequeno">
                    {tamanhoLegivel(i.tamanho_mb)} · {i.pacote.licenca}
                    {i.pacote.uso_comercial === true && " · uso comercial"}
                  </div>
                  {and?.falhou && <div className="erro pequeno">{and.falhou}</div>}
                  {baixando && (
                    <div className="barra">
                      <div style={{ width: `${and!.porcento}%` }} />
                    </div>
                  )}
                  {i.situacao.instalado ? (
                    <button disabled>Instalado</button>
                  ) : baixando ? (
                    <button disabled>Baixando {and!.porcento}%</button>
                  ) : (
                    <button className="primario" onClick={() => void baixar(i)}>
                      {i.situacao.faltam_mb < i.tamanho_mb ? "Completar" : "Baixar"} ({tamanhoLegivel(i.situacao.faltam_mb)})
                    </button>
                  )}
                </article>
              );
            })}
        </div>
        <div className="fraco pequeno">* Estrelas estimadas pelos rankings. Viram medidas depois da bancada de testes.</div>

        {aviso && (
          <div className="aviso-pesado" role="dialog" aria-label="Modelo pesado">
            <strong>{aviso.pacote.nome} é pesado demais para o seu PC</strong>
            <div className="fraco">Pode ficar muito lento ou travar o computador.</div>
            {alternativa && (
              <div className="sugestao">
                <div className="fraco pequeno">Sugestão para o seu PC</div>
                <div className="linha-texto">
                  <strong>{alternativa.pacote.nome}</strong>
                  <span>{estrelas(alternativa.pacote.estrelas)}</span>
                </div>
                <div className="fraco pequeno">
                  {textoSelo(alternativa.situacao.selo)} · {tamanhoLegivel(alternativa.tamanho_mb)}
                </div>
              </div>
            )}
            <div className="linha">
              <button onClick={() => setAviso(null)}>Cancelar</button>
              <button onClick={() => void baixar(aviso, true)}>Baixar mesmo assim</button>
              {alternativa && !alternativa.situacao.instalado && (
                <button className="primario" onClick={() => void baixar(alternativa, true)}>
                  Baixar a sugestão
                </button>
              )}
            </div>
          </div>
        )}
      </section>
    </div>
  );
}
