import { useCallback, useEffect, useRef, useState, type DragEvent } from "react";
import {
  Background,
  BackgroundVariant,
  Controls,
  MiniMap,
  ReactFlow,
  ReactFlowProvider,
  addEdge,
  useEdgesState,
  useNodesState,
  useReactFlow,
  type Connection,
  type Edge,
  type Node,
} from "@xyflow/react";
import { BlocoOZ, EVENTO_ACAO, EVENTO_ARQUIVO, type AcaoBloco } from "./blocos";
import { Chat } from "./Chat";
import { aplicarEvento, type ItemFila } from "./motor";
import { Inicio } from "./Inicio";
import { Loja } from "./Loja";
import { PainelMotor, type FaseComfy } from "./PainelMotor";
import {
  dentroDoApp,
  gerarAPartir,
  guardarArquivo,
  lerConfig,
  lerMaquina,
  lerProjeto,
  lerTela,
  ligarComfy,
  ouvirComfy,
  ouvirDownload,
  ouvirGeracao,
  ouvirRoteiro,
  ouvirTextos,
  salvarTela,
  urlDoArquivo,
} from "./ponte";
import { aoAbrir, arquivosDaTela, blocosDoRoteiro, escolhidosDaTela, lerTelaSalva, novoId, posicaoLivre, resumoDaTela, serializarTela, tipoDoArquivo, type DadosBloco } from "./projeto";

type Bloco = Node<DadosBloco>;
const tiposDeNo = { bloco: BlocoOZ };

function Tela({ nomeProjeto, aoVoltar }: { nomeProjeto: string; aoVoltar: () => void }) {
  const [blocos, setBlocos, aoMudarBlocos] = useNodesState<Bloco>([]);
  const [ligacoes, setLigacoes, aoMudarLigacoes] = useEdgesState<Edge>([]);
  const [maquina, setMaquina] = useState("Lendo a máquina…");
  const [fase, setFase] = useState<FaseComfy>("desligado");
  const [detalheFase, setDetalheFase] = useState("");
  const [fila, setFila] = useState<ItemFila[]>([]);
  const [painelAberto, setPainelAberto] = useState(false);
  const [lojaAberta, setLojaAberta] = useState(false);
  const { screenToFlowPosition } = useReactFlow();

  const ligar = useCallback(() => {
    setFase("ligando");
    setDetalheFase("Ligando o ComfyUI…");
    ligarComfy().catch((e) => {
      setFase("erro");
      setDetalheFase(String(e));
    });
  }, []);

  useEffect(() => {
    lerMaquina()
      .then((m) => setMaquina(m.resumo))
      .catch(() => setMaquina("Não consegui ler a máquina"));
    const paraComfy = ouvirComfy((e) => {
      setFase(e.fase);
      setDetalheFase(e.detalhe);
    });
    const paraDownload = ouvirDownload((e) => setFila((f) => aplicarEvento(f, e)));
    // Já tem ComfyUI escolhido: liga sozinho ao abrir. Sem ComfyUI: abre o painel para escolher.
    lerConfig().then((c) => {
      if (!dentroDoApp()) return;
      if (c.comfy_achado) ligar();
      else setPainelAberto(true);
    });
    return () => {
      void paraComfy.then((f) => f());
      void paraDownload.then((f) => f());
    };
  }, [ligar]);

  const baixando = fila.filter((i) => i.estado === "baixando").length;

  // Projeto: abre a tela salva e grava sozinho pouco depois de cada mudança.
  const pastaProjeto = useRef<string | null>(null);
  const [carregado, setCarregado] = useState(false);
  useEffect(() => {
    if (!dentroDoApp()) {
      setCarregado(true);
      return;
    }
    (async () => {
      try {
        const projeto = await lerProjeto();
        pastaProjeto.current = projeto.pasta;
        const t = lerTelaSalva(await lerTela());
        const comUrl = await Promise.all(
          t.blocos.map(async (b) => {
            const data = aoAbrir(b.data);
            return data.arquivo ? { ...b, data: { ...data, url: await urlDoArquivo(projeto.pasta, data.arquivo) } } : { ...b, data };
          }),
        );
        setBlocos(comUrl.map((b) => ({ ...b, type: "bloco" })));
        setLigacoes(t.ligacoes.map((l) => ({ ...l, sourceHandle: l.sourceHandle ?? null, targetHandle: l.targetHandle ?? null })));
      } finally {
        setCarregado(true);
      }
    })();
  }, [setBlocos, setLigacoes]);

  // Roteiro escrito pelo chat: uma nota com o roteiro e uma nota por cena, ligadas a ela.
  useEffect(() => {
    const parar = ouvirRoteiro((r) => {
      const centro = screenToFlowPosition({ x: window.innerWidth / 2 - 200, y: window.innerHeight / 2 - 160 });
      const novo = blocosDoRoteiro(r, centro);
      setBlocos((b) => {
        // Se já houver bloco onde o roteiro cairia, o roteiro inteiro anda junto para o lado livre.
        const alvo = posicaoLivre(b.map((x) => x.position), centro);
        const dx = alvo.x - centro.x, dy = alvo.y - centro.y;
        return [...b, ...novo.blocos.map((x) => ({ ...x, type: "bloco", position: { x: x.position.x + dx, y: x.position.y + dy } }))];
      });
      setLigacoes((l) => [...l, ...novo.ligacoes]);
    });
    return () => void parar.then((f) => f());
  }, [screenToFlowPosition, setBlocos, setLigacoes]);

  // Textos prontos escritos pelo chat (descrição, post, títulos…): uma nota com as versões.
  useEffect(() => {
    const parar = ouvirTextos((t) => {
      const centro = screenToFlowPosition({ x: window.innerWidth / 2 + 120, y: window.innerHeight / 2 - 120 });
      setBlocos((b) => [
        ...b,
        { id: novoId("texto"), type: "bloco", position: posicaoLivre(b.map((x) => x.position), centro), data: { tipo: "nota", titulo: t.titulo, texto: t.texto } },
      ]);
    });
    return () => void parar.then((f) => f());
  }, [screenToFlowPosition, setBlocos]);

  // Imagem pedida pelo chat: nasce um bloco "gerando…" e ele se completa quando o ComfyUI termina.
  useEffect(() => {
    const parar = ouvirGeracao(async (e) => {
      if (e.estado === "gerando") {
        const centro = screenToFlowPosition({ x: window.innerWidth / 2 + 120, y: window.innerHeight / 2 });
        setBlocos((b) =>
          b.some((x) => x.data.geracao === e.id)
            ? b.map((x) => (x.data.geracao === e.id ? { ...x, data: { ...x.data, descricao: e.descricao } } : x))
            : [
                ...b,
                {
                  id: novoId(e.tipo),
                  type: "bloco",
                  position: posicaoLivre(b.map((x) => x.position), centro),
                  data: { tipo: e.tipo, titulo: e.titulo, gerando: true, geracao: e.id, descricao: e.descricao },
                },
              ],
        );
        return;
      }
      const url = e.arquivo && pastaProjeto.current ? await urlDoArquivo(pastaProjeto.current, e.arquivo) : undefined;
      setBlocos((b) =>
        b.map((x) =>
          x.data.geracao === e.id
            ? {
                ...x,
                data: {
                  ...x.data,
                  gerando: false,
                  arquivo: e.arquivo ?? undefined,
                  url,
                  erro: e.estado === "erro" ? (e.detalhe ?? "Erro na geração") : undefined,
                },
              }
            : x,
        ),
      );
    });
    return () => void parar.then((f) => f());
  }, [setBlocos, screenToFlowPosition]);

  // Animar / Variar num bloco: o resultado nasce ao lado, ligado ao bloco de origem.
  const blocosRef = useRef(blocos);
  blocosRef.current = blocos;
  useEffect(() => {
    const aoPedir = async (ev: Event) => {
      const { origem, acao, extra, proporcao } = (ev as CustomEvent<AcaoBloco>).detail;
      const o = blocosRef.current.find((b) => b.id === origem);
      if (!o) return;
      let id: string;
      try {
        id = await gerarAPartir({
          acao,
          arquivo: o.data.arquivo ?? null,
          descricao: acao === "animar" ? extra : (o.data.descricao ?? null),
          titulo: o.data.titulo,
          proporcao,
        });
      } catch (err) {
        setBlocos((b) => b.map((x) => (x.id === origem ? { ...x, data: { ...x.data, erro: String(err) } } : x)));
        return;
      }
      // O evento "gerando" pode chegar antes desta resposta e já ter criado o bloco: reaproveita.
      const existente = blocosRef.current.find((x) => x.data.geracao === id);
      const destino = existente?.id ?? novoId(acao === "animar" ? "video" : "imagem");
      if (!existente) {
        setBlocos((b) => {
          const outro = b.find((x) => x.data.geracao === id);
          if (outro) return b.map((x) => (x.id === outro.id ? { ...x, id: destino } : x));
          const alvo = { x: o.position.x + 290, y: o.position.y };
          return [
            ...b,
            {
              id: destino,
              type: "bloco",
              position: posicaoLivre(b.map((x) => x.position), alvo),
              data: { tipo: acao === "animar" ? "video" : "imagem", titulo: o.data.titulo, gerando: true, geracao: id },
            },
          ];
        });
      }
      setLigacoes((l) => addEdge({ source: origem, target: destino, sourceHandle: null, targetHandle: null }, l));
    };
    window.addEventListener(EVENTO_ACAO, aoPedir);
    return () => window.removeEventListener(EVENTO_ACAO, aoPedir);
  }, [setBlocos, setLigacoes]);

  useEffect(() => {
    if (!carregado || !dentroDoApp()) return;
    const espera = setTimeout(() => void salvarTela(serializarTela(blocos, ligacoes)), 800);
    return () => clearTimeout(espera);
  }, [blocos, ligacoes, carregado]);

  // Salvar na hora (botão ou Ctrl+S). A tela também se salva sozinha a cada mudança.
  const [salvo, setSalvo] = useState(false);
  const salvarAgora = useCallback(async () => {
    if (dentroDoApp()) await salvarTela(serializarTela(blocos, ligacoes));
    setSalvo(true);
    setTimeout(() => setSalvo(false), 1500);
  }, [blocos, ligacoes]);
  useEffect(() => {
    const aoTeclar = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "s") {
        e.preventDefault();
        void salvarAgora();
      }
    };
    window.addEventListener("keydown", aoTeclar);
    return () => window.removeEventListener("keydown", aoTeclar);
  }, [salvarAgora]);

  const aoLigar = useCallback((c: Connection) => setLigacoes((l) => addEdge({ ...c, animated: false }, l)), [setLigacoes]);

  const adicionarNota = () => {
    const centro = screenToFlowPosition({ x: window.innerWidth / 2, y: window.innerHeight / 2 });
    setBlocos((b) => [
      ...b,
      {
        id: novoId("nota"),
        type: "bloco",
        position: posicaoLivre(b.map((x) => x.position), centro),
        data: { tipo: "nota", titulo: "Nota", texto: "" },
      },
    ]);
  };

  const aoSoltar = async (e: DragEvent) => {
    e.preventDefault();
    await adicionarArquivos(Array.from(e.dataTransfer.files), screenToFlowPosition({ x: e.clientX, y: e.clientY }));
  };

  // Arquivos vindos do chat (amostra de voz gravada): entram no meio da tela.
  const adicionarRef = useRef(adicionarArquivos);
  adicionarRef.current = adicionarArquivos;
  useEffect(() => {
    const ouvir = (e: Event) => {
      const f = (e as CustomEvent<File>).detail;
      if (f instanceof File) void adicionarRef.current([f], screenToFlowPosition({ x: window.innerWidth / 2, y: window.innerHeight / 2 }));
    };
    window.addEventListener(EVENTO_ARQUIVO, ouvir);
    return () => window.removeEventListener(EVENTO_ARQUIVO, ouvir);
  }, [screenToFlowPosition]);

  async function adicionarArquivos(arquivos: File[], origem: { x: number; y: number }) {
    const novos = await Promise.all(
      arquivos.map(async (f): Promise<Bloco> => {
        const tipo = tipoDoArquivo(f.name, f.type);
        const data: DadosBloco = { tipo, titulo: f.name };
        if (dentroDoApp() && pastaProjeto.current) {
          // No app: guarda uma cópia na pasta do projeto, para a tela abrir igual da próxima vez.
          data.arquivo = await guardarArquivo(f);
          if (tipo === "imagem" || tipo === "video" || tipo === "audio") data.url = await urlDoArquivo(pastaProjeto.current, data.arquivo);
        } else if (tipo === "imagem" || tipo === "video" || tipo === "audio") {
          data.url = URL.createObjectURL(f);
        }
        if (tipo === "texto") data.texto = (await f.text()).slice(0, 2000);
        return { id: novoId(tipo), type: "bloco", position: origem, data };
      }),
    );
    setBlocos((b) => {
      const ocupadas = b.map((x) => x.position);
      const posicionados = novos.map((n) => {
        const position = posicaoLivre(ocupadas, n.position);
        ocupadas.push(position);
        return { ...n, position };
      });
      return [...b, ...posicionados];
    });
  }

  return (
    <div className="tela" onDragOver={(e) => e.preventDefault()} onDrop={aoSoltar}>
      <ReactFlow
        nodes={blocos}
        edges={ligacoes}
        nodeTypes={tiposDeNo}
        multiSelectionKeyCode={["Control", "Meta"]}
        onNodesChange={aoMudarBlocos}
        onEdgesChange={aoMudarLigacoes}
        onConnect={aoLigar}
        colorMode="dark"
        minZoom={0.1}
        maxZoom={4}
        deleteKeyCode={["Delete", "Backspace"]}
      >
        <Background variant={BackgroundVariant.Dots} gap={24} size={1.2} color="#34343c" />
        <Controls position="bottom-right" showInteractive={false} />
        <MiniMap position="bottom-right" style={{ marginBottom: 112 }} pannable zoomable />
      </ReactFlow>

      <div className="flutuante topo-esq">
        <button className="link" onClick={aoVoltar} title="Voltar para o início">
          <strong>OZ</strong> <span className="fraco">AI Studio</span>
        </button>
        <span className="sep">/</span>
        <span>{nomeProjeto}</span>
        <button className="salvar" onClick={() => void salvarAgora()} title="Salvar (Ctrl+S)">
          {salvo ? "Salvo" : "Salvar"}
        </button>
      </div>

      <div className="flutuante ferramentas" role="toolbar" aria-label="Ferramentas">
        <button onClick={adicionarNota}>Nota</button>
        <button onClick={() => setLojaAberta(true)}>Modelos</button>
        <label className="botao">
          Subir arquivo
          <input
            type="file"
            multiple
            hidden
            onChange={(e) => {
              const lista = e.target.files;
              if (!lista) return;
              const dt = new DataTransfer();
              Array.from(lista).forEach((f) => dt.items.add(f));
              void aoSoltar({
                preventDefault() {},
                clientX: window.innerWidth / 2,
                clientY: window.innerHeight / 2,
                dataTransfer: dt,
              } as unknown as DragEvent);
              e.target.value = "";
            }}
          />
        </label>
      </div>

      <button className="flutuante topo-dir" onClick={() => setPainelAberto((a) => !a)} aria-label="Abrir painel do motor">
        <span className={`ponto ${fase}`} />
        <span>{maquina}</span>
        {baixando > 0 && <span className="fraco">· {baixando} baixando</span>}
      </button>

      {painelAberto && (
        <PainelMotor fase={fase} detalheFase={detalheFase} fila={fila} aoLigar={ligar} aoFechar={() => setPainelAberto(false)} />
      )}

      {blocos.length === 0 && (
        <div className="vazio">
          <div>Arraste para cá referências, briefing, roteiro, imagens, vídeos e áudios</div>
          <div className="fraco">ou use “Subir arquivo”. Ligue um bloco ao outro para dar contexto.</div>
        </div>
      )}

      {lojaAberta && <Loja fila={fila} aoFechar={() => setLojaAberta(false)} />}

      <Chat
        resumoDaTela={() => resumoDaTela(blocos, ligacoes)}
        arquivosDaTela={() => arquivosDaTela(blocos)}
        escolhidos={escolhidosDaTela(blocos)}
        aoTirar={(id) => setBlocos((bs) => bs.map((b) => (b.id === id ? { ...b, selected: false } : b)))}
        aoLimpar={() => setBlocos((bs) => bs.map((b) => (b.selected ? { ...b, selected: false } : b)))}
      />
    </div>
  );
}

export function App() {
  const [projeto, setProjeto] = useState<string | null>(null);
  const [lojaNoInicio, setLojaNoInicio] = useState(false);
  const [maquina, setMaquina] = useState("");
  useEffect(() => {
    lerMaquina()
      .then((m) => setMaquina(m.resumo))
      .catch(() => {});
  }, []);

  if (projeto === null) {
    return (
      <>
        <Inicio aoAbrir={setProjeto} aoVerModelos={() => setLojaNoInicio(true)} maquina={maquina} />
        {lojaNoInicio && <Loja fila={[]} aoFechar={() => setLojaNoInicio(false)} />}
      </>
    );
  }
  // A chave faz a tela recomeçar do zero (tela, chat e memória) ao trocar de projeto.
  return (
    <ReactFlowProvider key={projeto}>
      <Tela nomeProjeto={projeto} aoVoltar={() => setProjeto(null)} />
    </ReactFlowProvider>
  );
}
