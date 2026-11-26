import {
  useEffect,
  useRef,
  useState,
  type FormEvent,
  type KeyboardEvent,
} from "react";
import {
  agoraLegivel,
  aplicarEventoChat,
  deveEnviar,
  guardarModelo,
  guardarOpcoes,
  opcoesSalvas,
  historicoParaEnviar,
  modeloSalvo,
  resolverAuto,
  separarEscolha,
  type Bolha,
  type Escolha,
  type Esforco,
} from "./conversa";
import {
  apagarChave,
  enviarChat,
  lerChave,
  lerProjeto,
  listarModelosChat,
  listarModelosLocais,
  ouvirChat,
  ouvirMemoria,
  ouvirEscuta,
  salvarChave,
  transcreverVoz,
  type ModeloChat,
  type Provedor,
} from "./ponte";
import { contextoEscolhidos, novoId, type Escolhido } from "./projeto";
import { EVENTO_ARQUIVO, EVENTO_CHAT } from "./blocos";
import { gravar, nomeDaAmostra, type Gravacao } from "./gravacao";

const BOAS_VINDAS: Bolha = {
  id: "boas-vindas",
  papel: "ia",
  texto:
    "Oi! Me conte o que você quer criar, do seu jeito. Solte na tela referências, briefing e anotações: eu leio tudo que estiver lá. Já gero imagens, vídeos curtos, músicas e narrações.",
};

interface Props {
  /** Resumo do que está na tela, enviado junto com cada mensagem. */
  resumoDaTela: () => string;
  /** Arquivo de cada bloco, na ordem do resumo (para "anima a imagem [2]"). */
  arquivosDaTela: () => (string | null)[];
  /** Blocos selecionados na tela: vão como contexto do próximo pedido. */
  escolhidos?: Escolhido[];
  /** Tira um bloco da escolha (desseleciona na tela). */
  aoTirar?: (id: string) => void;
  /** Depois de enviar, limpa a escolha. */
  aoLimpar?: () => void;
}

/** Caixa de chat flutuante, ligada ao Claude. O modelo troca na hora, no seletor de cima. */
export function Chat({ resumoDaTela, arquivosDaTela, escolhidos = [], aoTirar, aoLimpar }: Props) {
  const [bolhas, setBolhas] = useState<Bolha[]>([BOAS_VINDAS]);
  const [texto, setTexto] = useState("");
  const [aberto, setAberto] = useState(true);
  const [modelos, setModelos] = useState<ModeloChat[]>([]);
  const [modelo, setModelo] = useState<Escolha>(modeloSalvo());
  const [locais, setLocais] = useState<string[]>([]);
  const [chave, setChave] = useState<string | null | undefined>(undefined);
  const [chaveDs, setChaveDs] = useState<string | null | undefined>(undefined);
  const [novaChave, setNovaChave] = useState("");
  const [erroChave, setErroChave] = useState("");
  const [memoria, setMemoria] = useState<string | null>(null);
  const [verMemoria, setVerMemoria] = useState(false);
  const [opcoes, setOpcoes] = useState(opcoesSalvas());
  const mudarOpcoes = (o: Partial<typeof opcoes>) =>
    setOpcoes((atual) => {
      const nova = { ...atual, ...o };
      guardarOpcoes(nova);
      return nova;
    });
  const fim = useRef<HTMLDivElement>(null);
  // Mensagem de voz: "falar" vira texto no campo; "amostra" vira bloco de áudio para imitar a voz.
  const [gravando, setGravando] = useState<null | "falar" | "amostra">(null);
  const [segundos, setSegundos] = useState(0);
  const [avisoVoz, setAvisoVoz] = useState("");
  const [ouvindo, setOuvindo] = useState(false);
  const gravacao = useRef<Gravacao | null>(null);

  useEffect(() => {
    if (!gravando) return;
    setSegundos(0);
    const t = setInterval(() => setSegundos((s) => s + 1), 1000);
    return () => clearInterval(t);
  }, [gravando]);

  useEffect(() => {
    const para = ouvirEscuta(({ feito, total }) =>
      setAvisoVoz(total ? `Baixando o modelo de fala (só na primeira vez)… ${Math.floor((feito / total) * 100)}%` : ""),
    );
    return () => {
      void para.then((f) => f());
      gravacao.current?.cancelar();
    };
  }, []);

  async function comecarGravacao(modo: "falar" | "amostra") {
    if (gravando || ouvindo) return;
    setAvisoVoz("");
    try {
      gravacao.current = await gravar();
      setGravando(modo);
    } catch (e) {
      setAvisoVoz(e instanceof Error ? e.message : String(e));
    }
  }

  async function pararGravacao() {
    const g = gravacao.current;
    const modo = gravando;
    gravacao.current = null;
    setGravando(null);
    if (!g || !modo) return;
    try {
      const wav = await g.parar();
      if (modo === "amostra") {
        const nome = nomeDaAmostra();
        window.dispatchEvent(new CustomEvent(EVENTO_ARQUIVO, { detail: new File([wav], nome, { type: "audio/wav" }) }));
        setAvisoVoz(`Amostra "${nome}" na tela. Peça uma narração "com a minha voz" para usar.`);
        return;
      }
      setOuvindo(true);
      setAvisoVoz("Entendendo o que você falou…");
      const t = await transcreverVoz(wav);
      setTexto((atual) => (atual.trim() ? `${atual.trim()} ${t}` : t));
      setAvisoVoz("");
    } catch (e) {
      setAvisoVoz(e instanceof Error ? e.message : String(e));
    } finally {
      setOuvindo(false);
    }
  }

  useEffect(() => {
    void listarModelosChat().then(setModelos);
    void listarModelosLocais().then(setLocais);
    void lerChave().then(setChave);
    void lerChave("deepseek").then(setChaveDs);
    void lerProjeto()
      .then((p) => setMemoria(p.memoria))
      .catch(() => {});
    const paraChat = ouvirChat((e) =>
      setBolhas((b) => aplicarEventoChat(b, e)),
    );
    const paraMemoria = ouvirMemoria(setMemoria);
    return () => {
      void paraChat.then((f) => f());
      void paraMemoria.then((f) => f());
    };
  }, []);

  useEffect(() => {
    fim.current?.scrollIntoView({ block: "end" });
  }, [bolhas]);

  const escrevendo = bolhas.some((b) => b.escrevendo);
  // Conta do modelo escolhido (nuvem); "auto" e IA local não pedem chave.
  const provedor: Provedor | null =
    modelos.find((m) => m.id === modelo)?.provedor ?? null;
  const chaveAtual =
    provedor === "deepseek"
      ? chaveDs
      : provedor === "anthropic"
        ? chave
        : "nao-precisa";

  function trocarModelo(m: Escolha) {
    setModelo(m);
    guardarModelo(m);
  }

  // Pedidos vindos da tela (ex.: botão "Gerar cena" numa nota com elementos ligados).
  const enviarRef = useRef<(t: string) => void>(() => {});
  useEffect(() => {
    const ouvir = (e: Event) => {
      const t = (e as CustomEvent<string>).detail;
      if (typeof t === "string" && t.trim()) {
        setAberto(true);
        enviarRef.current(t);
      }
    };
    window.addEventListener(EVENTO_CHAT, ouvir);
    return () => window.removeEventListener(EVENTO_CHAT, ouvir);
  }, []);

  async function enviar(e: FormEvent | KeyboardEvent<HTMLTextAreaElement>) {
    e.preventDefault();
    await enviarTexto(texto.trim());
  }
  enviarRef.current = (t) => void enviarTexto(t);

  async function enviarTexto(t: string) {
    if (!t || escrevendo) return;
    const contexto = contextoEscolhidos(escolhidos);
    const pergunta: Bolha = {
      id: novoId("p"),
      papel: "pessoa",
      texto: escolhidos.length ? `${t}\n↳ com ${escolhidos.map((e) => `[${e.numero}] ${e.titulo}`).join(", ")}` : t,
      ...(contexto ? { contexto } : {}),
    };
    if (escolhidos.length) aoLimpar?.();
    const resposta: Bolha = {
      id: novoId("r"),
      papel: "ia",
      texto: "",
      escrevendo: true,
    };
    const historico = historicoParaEnviar([...bolhas, pergunta]);
    setBolhas((b) => [...b, pergunta, resposta]);
    setTexto("");
    const escolha =
      modelo === "auto" ? resolverAuto(t, !!chave, locais) : modelo;
    if (!escolha) {
      setBolhas((b) =>
        aplicarEventoChat(b, {
          id: resposta.id,
          texto: null,
          modelo: null,
          fim: true,
          erro: "Nenhuma IA ligada: abra o Ollama (IA local, grátis) ou cadastre a chave do Claude escolhendo um modelo do Claude.",
        }),
      );
      return;
    }
    try {
      await enviarChat(
        {
          id: resposta.id,
          ...separarEscolha(escolha),
          mensagens: historico,
          tela: resumoDaTela(),
          arquivosTela: arquivosDaTela(),
          quando: agoraLegivel(),
          opcoes,
        },
        (ev) => setBolhas((b) => aplicarEventoChat(b, ev)),
      );
    } catch (err) {
      setBolhas((b) =>
        aplicarEventoChat(b, {
          id: resposta.id,
          texto: null,
          modelo: null,
          fim: true,
          erro: String(err),
        }),
      );
    }
  }

  async function guardarChave(e: FormEvent) {
    e.preventDefault();
    setErroChave("");
    try {
      if (provedor === "deepseek")
        setChaveDs(await salvarChave(novaChave, "deepseek"));
      else setChave(await salvarChave(novaChave));
      setNovaChave("");
    } catch (err) {
      setErroChave(String(err));
    }
  }

  if (!aberto) {
    return (
      <button className="chat-fechado" onClick={() => setAberto(true)}>
        Chat
      </button>
    );
  }

  return (
    <section className="chat" aria-label="Chat">
      <header>
        <label className="seletor-modelo">
          <span className="so-leitor">Modelo do chat</span>
          <select
            value={modelo}
            onChange={(e) => trocarModelo(e.target.value as Escolha)}
            title={
              modelo === "auto"
                ? "Pedidos rápidos vão para a IA local (grátis); site, código, roteiro e textos importantes vão para o Claude."
                : (modelos.find((m) => m.id === modelo)?.descricao ??
                  "Roda no seu PC, sem custo")
            }
          >
            <option value="auto">Automático</option>
            <optgroup label="Claude (sua chave de API)">
              {modelos
                .filter((m) => m.provedor === "anthropic")
                .map((m) => (
                  <option key={m.id} value={m.id}>
                    {m.nome}
                  </option>
                ))}
            </optgroup>
            <optgroup label="DeepSeek (sua chave de API)">
              {modelos
                .filter((m) => m.provedor === "deepseek")
                .map((m) => (
                  <option key={m.id} value={m.id}>
                    {m.nome}
                  </option>
                ))}
            </optgroup>
            <optgroup label="IA local (Ollama, grátis)">
              {locais.map((l) => (
                <option key={l} value={`local:${l}`}>
                  {l}
                </option>
              ))}
              {locais.length === 0 && (
                <option disabled>Abra o Ollama para usar</option>
              )}
            </optgroup>
          </select>
        </label>
        <div className="linha-icones">
          <button
            className="icone texto"
            onClick={() => setVerMemoria((v) => !v)}
            aria-pressed={verMemoria}
            title="Memória do projeto (projeto.md)"
          >
            Memória
          </button>
          <button
            className="icone"
            aria-label="Minimizar chat"
            onClick={() => setAberto(false)}
          >
            –
          </button>
        </div>
      </header>

      {verMemoria ? (
        <div className="chat-memoria">
          <div className="fraco pequeno">
            O que a IA lembra deste projeto (atualiza sozinha a cada resposta).
            Qualquer modelo que você escolher lê isto.
          </div>
          <pre>{memoria ?? "Carregando…"}</pre>
          {chave && (
            <button
              className="icone texto perigo"
              onClick={() => {
                void apagarChave().then(() => setChave(null));
              }}
            >
              Remover chave do Claude ({chave})
            </button>
          )}
          {chaveDs && (
            <button
              className="icone texto perigo"
              onClick={() => {
                void apagarChave("deepseek").then(() => setChaveDs(null));
              }}
            >
              Remover chave da DeepSeek ({chaveDs})
            </button>
          )}
        </div>
      ) : (
        <div className="chat-mensagens" aria-live="polite">
          {bolhas.map((b) => (
            <div key={b.id} className={`msg ${b.papel}`}>
              {b.texto}
              {b.escrevendo && !b.texto && (
                <span className="fraco">escrevendo…</span>
              )}
              {b.erro && <div className="erro">{b.erro}</div>}
              {b.modelo && <div className="msg-modelo">{b.modelo}</div>}
            </div>
          ))}
          <div ref={fim} />
        </div>
      )}

      {chaveAtual === null ? (
        <form onSubmit={guardarChave} className="chat-chave">
          {provedor === "deepseek" ? (
            <div>
              <strong>Ligue a DeepSeek</strong>
              <div className="fraco pequeno">
                Cole sua chave de API da DeepSeek (crie em platform.deepseek.com
                → API Keys). Ela fica no cofre do Windows, só neste computador.
                Atenção: os servidores da DeepSeek ficam na China; evite usar
                com material de cliente.
              </div>
            </div>
          ) : (
            <div>
              <strong>Ligue o Claude</strong>
              <div className="fraco pequeno">
                Cole sua chave de API da Anthropic (crie em
                console.anthropic.com → API Keys). Ela fica guardada no cofre do
                Windows, só neste computador. O uso é cobrado pela Anthropic, à
                parte da assinatura do Claude.
              </div>
            </div>
          )}
          <label htmlFor="chave" className="so-leitor">
            Chave de API
          </label>
          <input
            id="chave"
            type="password"
            value={novaChave}
            onChange={(e) => setNovaChave(e.target.value)}
            placeholder={provedor === "deepseek" ? "sk-…" : "sk-ant-…"}
            autoComplete="off"
          />
          {erroChave && <div className="erro">{erroChave}</div>}
          <button type="submit" disabled={!novaChave.trim()}>
            Salvar chave
          </button>
        </form>
      ) : (
        <>
          {(gravando || avisoVoz) && (
            <div className="chat-aviso-voz" role="status">
              {gravando ? `● Gravando ${Math.floor(segundos / 60)}:${String(segundos % 60).padStart(2, "0")} — clique em ■ para parar` : avisoVoz}
            </div>
          )}
          {escolhidos.length > 0 && (
            <div className="chat-escolhidos" aria-label="Elementos escolhidos na tela">
              <span className="fraco">Usar neste pedido:</span>
              {escolhidos.map((e) => (
                <span key={e.id} className="chip-escolhido">
                  [{e.numero}] {e.titulo || e.tipo}
                  <button type="button" aria-label={`Tirar ${e.titulo || e.tipo}`} onClick={() => aoTirar?.(e.id)}>
                    ×
                  </button>
                </span>
              ))}
            </div>
          )}
          <div
            className="chat-opcoes"
            role="group"
            aria-label="Opções de imagem e vídeo"
          >
            <button
              type="button"
              className={`botao-amostra${gravando === "amostra" ? " gravando" : ""}`}
              title="Grave uns 10 segundos falando: vira um bloco de áudio que a narração pode imitar"
              disabled={ouvindo || gravando === "falar"}
              onClick={() => void (gravando === "amostra" ? pararGravacao() : comecarGravacao("amostra"))}
            >
              {gravando === "amostra" ? "■ Parar amostra" : "Gravar amostra de voz"}
            </button>
            <label title="Quantas versões de cada imagem ou vídeo">
              <span className="fraco">Versões</span>
              <select
                value={opcoes.quantidade}
                onChange={(e) =>
                  mudarOpcoes({ quantidade: Number(e.target.value) })
                }
              >
                {[1, 2, 3, 4].map((n) => (
                  <option key={n} value={n}>
                    {n}
                  </option>
                ))}
              </select>
            </label>
            <label title="Rápido sai menor e mais veloz; caprichado, maior e mais lento">
              <span className="fraco">Esforço</span>
              <select
                value={opcoes.esforco}
                onChange={(e) =>
                  mudarOpcoes({ esforco: e.target.value as Esforco })
                }
              >
                <option value="rapido">Rápido</option>
                <option value="normal">Normal</option>
                <option value="caprichado">Caprichado</option>
              </select>
            </label>
          </div>
          <form onSubmit={enviar}>
            <label htmlFor="pedido" className="so-leitor">
              Mensagem
            </label>
            <textarea
              id="pedido"
              rows={Math.min(8, Math.max(1, texto.split("\n").length))}
              value={texto}
              onChange={(e) => setTexto(e.target.value)}
              onKeyDown={(e) => {
                if (deveEnviar(e.nativeEvent)) void enviar(e);
              }}
              placeholder="Fale do seu jeito… (Ctrl+Enter envia)"
              disabled={chaveAtual === undefined}
            />
            <button
              type="button"
              className={`botao-mic${gravando === "falar" ? " gravando" : ""}`}
              aria-label={gravando === "falar" ? "Parar e transcrever" : "Falar (mensagem de voz)"}
              title={gravando === "falar" ? "Parar e transcrever" : "Falar: grave e vira texto"}
              disabled={ouvindo || gravando === "amostra" || chaveAtual === undefined}
              onClick={() => void (gravando === "falar" ? pararGravacao() : comecarGravacao("falar"))}
            >
              {gravando === "falar" ? "■" : "🎙"}
            </button>
            <button
              type="submit"
              aria-label="Enviar"
              disabled={escrevendo || !texto.trim()}
            >
              ↑
            </button>
          </form>
        </>
      )}
    </section>
  );
}
