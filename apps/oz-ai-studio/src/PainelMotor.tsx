import { useEffect, useState, type FormEvent } from "react";
import { agruparPorTipo, nomeDaUrl, tamanhoLegivel, textoAria2, textoSituacao, type ItemFila } from "./motor";
import {
  corrigirNomeModelo,
  iniciarDownload,
  lerAria2,
  lerConfig,
  listarModelos,
  organizarModelo,
  salvarConfig,
  type ArquivoModelo,
  type ConfigMotor,
  type EstadoAria2,
} from "./ponte";
import { novoId } from "./projeto";

const TIPOS = ["checkpoints", "diffusion_models", "text_encoders", "vae", "loras", "upscale_models", "audio", "llm"];

export type FaseComfy = "desligado" | "ligando" | "pronto" | "erro";

interface Props {
  fase: FaseComfy;
  detalheFase: string;
  fila: ItemFila[];
  aoLigar: () => void;
  aoFechar: () => void;
}

/** Painel lateral do motor: ComfyUI, pasta de modelos, modelos encontrados e downloads. */
export function PainelMotor({ fase, detalheFase, fila, aoLigar, aoFechar }: Props) {
  const [config, setConfig] = useState<ConfigMotor | null>(null);
  const [pastaComfy, setPastaComfy] = useState("");
  const [pastaModelos, setPastaModelos] = useState("");
  const [aria2c, setAria2c] = useState("");
  const [erro, setErro] = useState("");
  const [modelos, setModelos] = useState<ArquivoModelo[]>([]);
  const [estadoAria2, setEstadoAria2] = useState<EstadoAria2 | null>(null);
  const [url, setUrl] = useState("");
  const [tipo, setTipo] = useState("diffusion_models");

  const recarregarModelos = () => listarModelos().then(setModelos).catch(() => setModelos([]));

  useEffect(() => {
    lerConfig().then((c) => {
      setConfig(c);
      setPastaComfy(c.pasta_comfy ?? "");
      setPastaModelos(c.pasta_modelos ?? "");
      setAria2c(c.aria2c ?? "");
    });
    void recarregarModelos();
    void lerAria2().then(setEstadoAria2);
    // Modelo movido ou baixado por fora (Explorador, OZ Downloader): ao voltar para o app, a lista
    // se atualiza sozinha. O ComfyUI também enxerga arquivos novos sem reiniciar.
    const aoVoltar = () => void recarregarModelos();
    window.addEventListener("focus", aoVoltar);
    return () => window.removeEventListener("focus", aoVoltar);
  }, []);

  // Download que terminou: a lista de modelos muda.
  const concluidos = fila.filter((i) => i.estado === "concluido").length;
  useEffect(() => {
    if (concluidos > 0) void recarregarModelos();
  }, [concluidos]);

  async function salvar(e: FormEvent) {
    e.preventDefault();
    setErro("");
    try {
      const c = await salvarConfig({ pastaComfy, pastaModelos, aria2c });
      setConfig(c);
      void recarregarModelos();
      void lerAria2().then(setEstadoAria2);
      if (c.comfy_achado) aoLigar();
    } catch (err) {
      setErro(String(err));
    }
  }

  async function consertar(acao: Promise<string>) {
    setErro("");
    try {
      await acao;
    } catch (err) {
      setErro(String(err));
    }
    void recarregarModelos();
  }

  async function baixar(e: FormEvent) {
    e.preventDefault();
    const nome = nomeDaUrl(url);
    if (!nome) {
      setErro("Cole o link direto do arquivo (ex.: do Hugging Face).");
      return;
    }
    setErro("");
    try {
      await iniciarDownload({ id: novoId("dl"), url, tipo, nome });
      setUrl("");
    } catch (err) {
      setErro(String(err));
    }
  }

  return (
    <aside className="painel" aria-label="Motor">
      <header>
        <span>Motor</span>
        <button className="icone" aria-label="Fechar painel" onClick={aoFechar}>
          ×
        </button>
      </header>
      <div className="painel-corpo">
        <section>
          <h3>ComfyUI</h3>
          <div className={`status ${fase}`}>
            <span className="ponto" />
            {fase === "desligado" ? "Desligado" : detalheFase}
          </div>
          <form onSubmit={salvar} className="campos">
            <label>
              Pasta do ComfyUI que você já tem
              <input value={pastaComfy} onChange={(e) => setPastaComfy(e.target.value)} placeholder="C:\ComfyUI_windows_portable" />
            </label>
            <label>
              Pasta de modelos <span className="fraco">(vazio = a do ComfyUI)</span>
              <input value={pastaModelos} onChange={(e) => setPastaModelos(e.target.value)} placeholder={config?.pasta_modelos_efetiva ?? ""} />
            </label>
            <label>
              aria2c <span className="fraco">(vazio = achar sozinho)</span>
              <input value={aria2c} onChange={(e) => setAria2c(e.target.value)} placeholder={estadoAria2?.caminho ?? "achar sozinho"} />
            </label>
            {estadoAria2 && <div className="fraco pequeno">{textoAria2(estadoAria2)}</div>}
            <div className="linha">
              <button type="submit" className="primario">
                Salvar e ligar
              </button>
              {config?.comfy_achado && fase !== "pronto" && fase !== "ligando" && (
                <button type="button" onClick={aoLigar}>
                  Ligar
                </button>
              )}
            </div>
          </form>
          {erro && <div className="erro">{erro}</div>}
        </section>

        <section>
          <h3>Baixar modelo</h3>
          <form onSubmit={baixar} className="campos">
            <input value={url} onChange={(e) => setUrl(e.target.value)} placeholder="Link do arquivo (Hugging Face…)" aria-label="Link do arquivo" />
            <div className="linha">
              <select value={tipo} onChange={(e) => setTipo(e.target.value)} aria-label="Tipo do modelo">
                {TIPOS.map((t) => (
                  <option key={t}>{t}</option>
                ))}
              </select>
              <button type="submit" className="primario" disabled={!url.trim()}>
                Baixar
              </button>
            </div>
          </form>
          {fila.map((i) => (
            <div key={i.id} className={`download ${i.estado}`}>
              <div className="linha-texto">
                <span title={i.nome}>{i.nome}</span>
                <span>{i.porcento}%</span>
              </div>
              <div className="barra">
                <div style={{ width: `${i.porcento}%` }} />
              </div>
              <div className="fraco pequeno">{i.detalhe}</div>
            </div>
          ))}
        </section>

        <section>
          <div className="linha-texto">
            <h3>
              Modelos na pasta <span className="fraco">({modelos.length})</span>
            </h3>
            <button className="acao" onClick={() => void recarregarModelos()}>
              Atualizar
            </button>
          </div>
          {modelos.length === 0 && <div className="fraco pequeno">Nenhum modelo encontrado ainda.</div>}
          {agruparPorTipo(modelos).map(([grupo, lista]) => (
            <div key={grupo} className="grupo">
              <div className="grupo-nome">{grupo}</div>
              {lista.map((m) => (
                <div key={m.caminho} className="modelo">
                  <div className="linha-texto">
                    <span title={m.caminho}>{m.caminho.split("/").pop()}</span>
                    <span className="fraco">{tamanhoLegivel(m.tamanho_mb)}</span>
                  </div>
                  {m.situacao.tipo !== "ok" && <div className="aviso pequeno">{textoSituacao(m.situacao)}</div>}
                  {m.situacao.tipo === "nome_errado" && (
                    <button className="acao" onClick={() => void consertar(corrigirNomeModelo(m.caminho))}>
                      Corrigir nome
                    </button>
                  )}
                  {m.tipo === null && m.sugestao_tipo && (
                    <button className="acao" onClick={() => void consertar(organizarModelo(m.caminho, m.sugestao_tipo!))}>
                      Mover para {m.sugestao_tipo}/
                    </button>
                  )}
                </div>
              ))}
            </div>
          ))}
        </section>
      </div>
    </aside>
  );
}
