import { useRef, useState } from "react";
import { Handle, Position, useEdges, useNodes, useReactFlow, type NodeProps, type Node } from "@xyflow/react";
import { proporcaoDe, type DadosBloco, type Proporcao } from "./projeto";

/** Pedido de ação num bloco; a tela (App) escuta e cria o bloco novo ligado a este. */
export interface AcaoBloco {
  origem: string;
  acao: "animar" | "variar";
  extra: string;
  proporcao: Proporcao;
}

export const EVENTO_ACAO = "oz-acao-bloco";

type Bloco = Node<DadosBloco>;

const ROTULO: Record<DadosBloco["tipo"], string> = {
  nota: "Nota",
  texto: "Texto",
  imagem: "Imagem",
  video: "Vídeo",
  audio: "Áudio",
  arquivo: "Arquivo",
};

/** Evento que pede ao chat para enviar uma mensagem (o Chat escuta). */
export const EVENTO_CHAT = "oz-chat-enviar";
/** O chat pede para pôr um arquivo na tela (ex.: amostra de voz gravada). `detail` é um File. */
export const EVENTO_ARQUIVO = "oz-tela-arquivo";

/** Mensagem que o botão "Gerar cena" manda ao chat. */
export function pedidoDeCena(numero: number, titulo: string, elementos: { numero: number; titulo: string }[]): string {
  const lista = elementos.map((e) => `[${e.numero}] "${e.titulo}"`).join(", ");
  return `Gera a imagem da cena [${numero}] "${titulo}", seguindo o texto dela, com os elementos ligados a ela como referência: ${lista}. Mantenha a aparência de cada um.`;
}

/** "Gerar cena": aparece na nota que recebe fios de imagens (pessoas, lugar, produto). */
function GerarCena({ id, titulo }: { id: string; titulo: string }) {
  const nos = useNodes<Bloco>();
  const fios = useEdges();
  const origens = new Set(fios.filter((f) => f.target === id).map((f) => f.source));
  const elementos = nos
    .map((n, i) => ({ n, numero: i + 1 }))
    .filter(({ n }) => origens.has(n.id) && n.data.tipo === "imagem" && !!n.data.arquivo)
    .map(({ n, numero }) => ({ numero, titulo: n.data.titulo }));
  if (elementos.length === 0) return null;
  const numero = nos.findIndex((n) => n.id === id) + 1;
  return (
    <button
      className="bloco-acao nodrag"
      title={`Gera a cena com ${elementos.length} elemento(s) ligado(s)`}
      onClick={() => window.dispatchEvent(new CustomEvent(EVENTO_CHAT, { detail: pedidoDeCena(numero, titulo, elementos) }))}
    >
      Gerar cena · {elementos.length}
    </button>
  );
}

/** Copia o texto da nota (para colar no YouTube, Instagram…); mostra "Copiado" por um instante. */
function Copiar({ texto }: { texto: string }) {
  const [ok, setOk] = useState(false);
  if (!texto.trim()) return null;
  return (
    <button
      className="bloco-copiar nodrag"
      aria-label="Copiar texto"
      title="Copiar texto"
      onClick={() => {
        void navigator.clipboard?.writeText(texto).then(() => {
          setOk(true);
          setTimeout(() => setOk(false), 1200);
        });
      }}
    >
      {ok ? "Copiado" : "Copiar"}
    </button>
  );
}

/** Botão de excluir do bloco. Excluir também tira as ligações dele. */
function Excluir({ id }: { id: string }) {
  const { deleteElements } = useReactFlow();
  return (
    <button className="bloco-excluir nodrag" aria-label="Excluir bloco" title="Excluir" onClick={() => void deleteElements({ nodes: [{ id }] })}>
      ×
    </button>
  );
}

/** Um bloco da tela. As alças dos lados ligam um bloco ao próximo (contexto). */
export function BlocoOZ({ id, data, selected }: NodeProps<Bloco>) {
  const { updateNodeData } = useReactFlow();
  if (data.tipo === "nota") {
    // A faixa de cima serve para pegar, mover e excluir a nota (o texto ocupa o resto).
    return (
      <div className={`bloco nota${selected ? " selecionado" : ""}`}>
        {/* Fios: elementos (imagens) chegam pela esquerda; a cena segue pela direita. */}
        <Handle type="target" position={Position.Left} />
        <Handle type="source" position={Position.Right} />
        <div className="bloco-topo nota-topo">
          <span title={data.titulo}>{data.titulo || "Nota"}</span>
          <Copiar texto={data.texto ?? ""} />
          <Excluir id={id} />
        </div>
        <textarea
          className="nodrag"
          defaultValue={data.texto}
          aria-label="Nota"
          placeholder="Escreva uma nota…"
          onChange={(e) => updateNodeData(id, { texto: e.target.value })}
        />
        <GerarCena id={id} titulo={data.titulo || "Cena"} />
      </div>
    );
  }
  return <BlocoMidia id={id} data={data} selected={!!selected} />;
}

function BlocoMidia({ id, data, selected }: { id: string; data: DadosBloco; selected: boolean }) {
  const img = useRef<HTMLImageElement>(null);
  const [animando, setAnimando] = useState(false);
  const [extra, setExtra] = useState("");
  const pronta = data.tipo === "imagem" && !!data.url && !data.gerando;

  function pedir(acao: AcaoBloco["acao"]) {
    const proporcao = proporcaoDe(img.current?.naturalWidth ?? 0, img.current?.naturalHeight ?? 0);
    window.dispatchEvent(new CustomEvent<AcaoBloco>(EVENTO_ACAO, { detail: { origem: id, acao, extra, proporcao } }));
    setAnimando(false);
    setExtra("");
  }

  return (
    <div className={`bloco${selected ? " selecionado" : ""}`}>
      <Handle type="target" position={Position.Left} />
      <div className="bloco-topo">
        <span>{ROTULO[data.tipo]}</span>
        <Excluir id={id} />
      </div>
      <div className="bloco-corpo">
        {data.gerando && (
          <div className="gerando" role="status">
            Gerando…
          </div>
        )}
        {data.erro && <div className="erro pequeno">{data.erro}</div>}
        {data.tipo === "imagem" && data.url && <img ref={img} src={data.url} alt={data.titulo} draggable={false} />}
        {data.tipo === "video" && data.url && <video src={data.url} controls className="nodrag" />}
        {data.tipo === "audio" && data.url && <audio src={data.url} controls className="nodrag" />}
        {(data.tipo === "texto" || data.tipo === "arquivo") && (
          <div className="bloco-texto">{data.texto ?? data.titulo}</div>
        )}
      </div>
      <div className="bloco-rodape" title={data.titulo}>
        {data.titulo}
      </div>
      {pronta && !animando && (
        <div className="bloco-acoes nodrag">
          <button onClick={() => setAnimando(true)}>Animar</button>
          {data.descricao && <button onClick={() => pedir("variar")}>Variar</button>}
        </div>
      )}
      {animando && (
        <form
          className="bloco-acoes nodrag"
          onSubmit={(e) => {
            e.preventDefault();
            pedir("animar");
          }}
        >
          <input autoFocus value={extra} onChange={(e) => setExtra(e.target.value)} placeholder="O que acontece? (opcional)" aria-label="O que acontece no vídeo" />
          <button type="submit">Gerar</button>
        </form>
      )}
      <Handle type="source" position={Position.Right} />
    </div>
  );
}
