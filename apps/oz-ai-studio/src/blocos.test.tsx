// @vitest-environment jsdom
import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { ReactFlow, ReactFlowProvider, type Node } from "@xyflow/react";
import { afterEach, beforeAll, describe, expect, it } from "vitest";
import { BlocoOZ, EVENTO_ACAO, type AcaoBloco } from "./blocos";
import type { DadosBloco } from "./projeto";

beforeAll(() => {
  globalThis.ResizeObserver ??= class {
    observe() {}
    unobserve() {}
    disconnect() {}
  } as unknown as typeof ResizeObserver;
  globalThis.DOMMatrixReadOnly ??= class {
    m22 = 1;
  } as unknown as typeof DOMMatrixReadOnly;
});
afterEach(cleanup);

function tela(data: DadosBloco) {
  const nos: Node<DadosBloco>[] = [{ id: "b1", type: "bloco", position: { x: 0, y: 0 }, data }];
  render(
    <ReactFlowProvider>
      <div style={{ width: 800, height: 600 }}>
        <ReactFlow nodes={nos} nodeTypes={{ bloco: BlocoOZ }} />
      </div>
    </ReactFlowProvider>,
  );
}

describe("ações do bloco de imagem", () => {
  it("Animar pede o que acontece e avisa a tela", async () => {
    const recebidos: AcaoBloco[] = [];
    const ouvir = (e: Event) => recebidos.push((e as CustomEvent<AcaoBloco>).detail);
    window.addEventListener(EVENTO_ACAO, ouvir);
    tela({ tipo: "imagem", titulo: "Kael", url: "x.png", arquivo: "arquivos/Kael.png", descricao: "a knight" });
    await act(async () => fireEvent.click(screen.getByText("Animar")));
    fireEvent.change(screen.getByLabelText("O que acontece no vídeo"), { target: { value: "ele saca a espada" } });
    await act(async () => fireEvent.click(screen.getByText("Gerar")));
    window.removeEventListener(EVENTO_ACAO, ouvir);
    expect(recebidos).toEqual([{ origem: "b1", acao: "animar", extra: "ele saca a espada", proporcao: "paisagem" }]);
  });

  it("Variar só aparece quando o bloco sabe a descrição usada", () => {
    tela({ tipo: "imagem", titulo: "solta", url: "x.png", arquivo: "arquivos/x.png" });
    expect(screen.getByText("Animar")).toBeTruthy();
    expect(screen.queryByText("Variar")).toBeNull();
  });

  it("sem ações enquanto gera", () => {
    tela({ tipo: "imagem", titulo: "g", gerando: true });
    expect(screen.queryByText("Animar")).toBeNull();
  });
});
