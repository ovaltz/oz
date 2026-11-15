import { Handle, Position, type NodeProps, type Node } from "@xyflow/react";
import type { DadosBloco } from "./projeto";

type Bloco = Node<DadosBloco>;

const ROTULO: Record<DadosBloco["tipo"], string> = {
  nota: "Nota",
  texto: "Texto",
  imagem: "Imagem",
  video: "Vídeo",
  audio: "Áudio",
  arquivo: "Arquivo",
};

/** Um bloco da tela. As alças dos lados ligam um bloco ao próximo (contexto). */
export function BlocoOZ({ data, selected }: NodeProps<Bloco>) {
  if (data.tipo === "nota") {
    return (
      <div className={`bloco nota${selected ? " selecionado" : ""}`}>
        <textarea className="nodrag" defaultValue={data.texto} aria-label="Nota" placeholder="Escreva uma nota…" />
      </div>
    );
  }
  return (
    <div className={`bloco${selected ? " selecionado" : ""}`}>
      <Handle type="target" position={Position.Left} />
      <div className="bloco-topo">
        <span>{ROTULO[data.tipo]}</span>
      </div>
      <div className="bloco-corpo">
        {data.tipo === "imagem" && data.url && <img src={data.url} alt={data.titulo} draggable={false} />}
        {data.tipo === "video" && data.url && <video src={data.url} controls className="nodrag" />}
        {data.tipo === "audio" && data.url && <audio src={data.url} controls className="nodrag" />}
        {(data.tipo === "texto" || data.tipo === "arquivo") && (
          <div className="bloco-texto">{data.texto ?? data.titulo}</div>
        )}
      </div>
      <div className="bloco-rodape" title={data.titulo}>
        {data.titulo}
      </div>
      <Handle type="source" position={Position.Right} />
    </div>
  );
}
