import { useCallback, useEffect, useState, type DragEvent } from "react";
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
import { BlocoOZ } from "./blocos";
import { Chat } from "./Chat";
import { aplicarEvento, type ItemFila } from "./motor";
import { PainelMotor, type FaseComfy } from "./PainelMotor";
import { dentroDoApp, lerConfig, lerMaquina, ligarComfy, ouvirComfy, ouvirDownload } from "./ponte";
import { novoId, posicaoLivre, resumoDaTela, tipoDoArquivo, type DadosBloco } from "./projeto";

type Bloco = Node<DadosBloco>;
const tiposDeNo = { bloco: BlocoOZ };

function Tela() {
  const [blocos, setBlocos, aoMudarBlocos] = useNodesState<Bloco>([]);
  const [ligacoes, setLigacoes, aoMudarLigacoes] = useEdgesState<Edge>([]);
  const [maquina, setMaquina] = useState("Lendo a máquina…");
  const [fase, setFase] = useState<FaseComfy>("desligado");
  const [detalheFase, setDetalheFase] = useState("");
  const [fila, setFila] = useState<ItemFila[]>([]);
  const [painelAberto, setPainelAberto] = useState(false);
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
    const origem = screenToFlowPosition({ x: e.clientX, y: e.clientY });
    const arquivos = Array.from(e.dataTransfer.files);
    const novos = await Promise.all(
      arquivos.map(async (f): Promise<Bloco> => {
        const tipo = tipoDoArquivo(f.name, f.type);
        const data: DadosBloco = { tipo, titulo: f.name };
        if (tipo === "imagem" || tipo === "video" || tipo === "audio") data.url = URL.createObjectURL(f);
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
  };

  return (
    <div className="tela" onDragOver={(e) => e.preventDefault()} onDrop={aoSoltar}>
      <ReactFlow
        nodes={blocos}
        edges={ligacoes}
        nodeTypes={tiposDeNo}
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
        <strong>OZ</strong> <span className="fraco">AI Studio</span>
        <span className="sep">/</span>
        <span>Novo projeto</span>
      </div>

      <div className="flutuante ferramentas" role="toolbar" aria-label="Ferramentas">
        <button onClick={adicionarNota}>Nota</button>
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

      <Chat resumoDaTela={() => resumoDaTela(blocos, ligacoes)} />
    </div>
  );
}

export function App() {
  return (
    <ReactFlowProvider>
      <Tela />
    </ReactFlowProvider>
  );
}
