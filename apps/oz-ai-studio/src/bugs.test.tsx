// @vitest-environment jsdom
// Testes de regressão dos bugs do OZ AI Studio encontrados no teste do dono.
import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { ReactFlow, ReactFlowProvider, useNodesState, type Node } from "@xyflow/react";
import { afterEach, beforeAll, describe, expect, it } from "vitest";
import { BlocoOZ } from "./blocos";
import type { DadosBloco } from "./projeto";

beforeAll(() => {
  // O jsdom não tem estas APIs do navegador; o React Flow precisa delas.
  globalThis.ResizeObserver ??= class {
    observe() {}
    unobserve() {}
    disconnect() {}
  } as unknown as typeof ResizeObserver;
  globalThis.DOMMatrixReadOnly ??= class {
    m22 = 1;
    constructor() {}
  } as unknown as typeof DOMMatrixReadOnly;
});
afterEach(cleanup);

function TelaDeTeste({ iniciais }: { iniciais: Node<DadosBloco>[] }) {
  const [blocos, , aoMudar] = useNodesState(iniciais);
  return (
    <div style={{ width: 800, height: 600 }}>
      <ReactFlow nodes={blocos} nodeTypes={{ bloco: BlocoOZ }} onNodesChange={aoMudar} />
    </div>
  );
}

describe("nota com texto pronto", () => {
  it("mostra o título e copia o texto", async () => {
    let copiado = "";
    Object.assign(navigator, { clipboard: { writeText: async (t: string) => void (copiado = t) } });
    render(
      <ReactFlowProvider>
        <TelaDeTeste
          iniciais={[{ id: "n1", type: "bloco", position: { x: 0, y: 0 }, data: { tipo: "nota", titulo: "Títulos · Vídeo do urso", texto: "1. O urso que divide" } }]}
        />
      </ReactFlowProvider>,
    );
    expect(screen.getByText("Títulos · Vídeo do urso")).toBeTruthy();
    await act(async () => {
      fireEvent.click(screen.getByLabelText("Copiar texto"));
    });
    expect(copiado).toBe("1. O urso que divide");
    expect(screen.getByText("Copiado")).toBeTruthy();
  });

  it("nota vazia não mostra o botão de copiar", () => {
    render(
      <ReactFlowProvider>
        <TelaDeTeste iniciais={[{ id: "n2", type: "bloco", position: { x: 0, y: 0 }, data: { tipo: "nota", titulo: "Nota", texto: "" } }]} />
      </ReactFlowProvider>,
    );
    expect(screen.queryByLabelText("Copiar texto")).toBeNull();
  });
});

describe("BUG-0016: excluir nota", () => {
  it("a nota tem um botão de excluir que tira ela da tela", async () => {
    render(
      <ReactFlowProvider>
        <TelaDeTeste
          iniciais={[{ id: "n1", type: "bloco", position: { x: 0, y: 0 }, data: { tipo: "nota", titulo: "Nota", texto: "oi" } }]}
        />
      </ReactFlowProvider>,
    );
    expect(screen.getByLabelText("Nota")).toBeTruthy();
    await act(async () => {
      fireEvent.click(screen.getByLabelText("Excluir bloco"));
    });
    expect(screen.queryByLabelText("Nota")).toBeNull();
  });

  it("outros blocos também têm o botão de excluir", () => {
    render(
      <ReactFlowProvider>
        <TelaDeTeste
          iniciais={[{ id: "t1", type: "bloco", position: { x: 0, y: 0 }, data: { tipo: "texto", titulo: "a.txt", texto: "x" } }]}
        />
      </ReactFlowProvider>,
    );
    expect(screen.getByLabelText("Excluir bloco")).toBeTruthy();
  });
});
