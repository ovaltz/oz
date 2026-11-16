import { describe, expect, it } from "vitest";
import { novoId, posicaoLivre, resumoDaTela, tipoDoArquivo } from "./projeto";

describe("tipoDoArquivo", () => {
  it("reconhece mídia pelo tipo", () => {
    expect(tipoDoArquivo("ref.png", "image/png")).toBe("imagem");
    expect(tipoDoArquivo("ref.mp4", "video/mp4")).toBe("video");
    expect(tipoDoArquivo("voz.wav", "audio/wav")).toBe("audio");
  });
  it("trata briefing em texto como bloco de texto", () => {
    expect(tipoDoArquivo("briefing.md", "")).toBe("texto");
    expect(tipoDoArquivo("roteiro.txt", "text/plain")).toBe("texto");
  });
  it("o resto vira arquivo", () => {
    expect(tipoDoArquivo("roteiro.pdf", "application/pdf")).toBe("arquivo");
  });
});

describe("novoId", () => {
  it("nunca repete", () => {
    const ids = new Set(Array.from({ length: 100 }, () => novoId("b")));
    expect(ids.size).toBe(100);
  });
});

describe("posicaoLivre", () => {
  it("usa o lugar pedido quando está vazio", () => {
    expect(posicaoLivre([], { x: 0, y: 0 })).toEqual({ x: 0, y: 0 });
  });
  it("não coloca um bloco em cima do outro", () => {
    const p = posicaoLivre([{ x: 0, y: 0 }], { x: 10, y: 10 });
    expect(p).toEqual({ x: 10, y: 194 });
  });
});

describe("resumoDaTela", () => {
  it("descreve blocos e ligações para o chat", () => {
    const r = resumoDaTela(
      [
        { id: "a", data: { tipo: "texto", titulo: "briefing.md", texto: "Curta de 60 s\ntom sombrio" } },
        { id: "b", data: { tipo: "imagem", titulo: "kael.png" } },
      ],
      [{ source: "a", target: "b" }, { source: "a", target: "sumiu" }],
    );
    expect(r).toBe('[1] texto "briefing.md": Curta de 60 s / tom sombrio\n[2] imagem "kael.png"\nLigações (contexto): [1] → [2]');
  });
  it("tela vazia vira texto vazio", () => {
    expect(resumoDaTela([], [])).toBe("");
  });
});
