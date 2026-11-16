import { describe, expect, it } from "vitest";
import { andamentoDoPacote, estrelas, filtrar, textoSelo } from "./catalogo";
import type { ItemLoja } from "./ponte";

const item = (id: string, nome: string, tipo: string, descricao = ""): ItemLoja => ({
  pacote: { id, nome, tipo, descricao, estrelas: 4, estrelas_medidas: false, licenca: "Apache-2.0", uso_comercial: true, arquivos: [] },
  tamanho_mb: 300,
  situacao: {
    selo: "verde",
    faltam: [
      { url: "", pasta: "vae", nome: "a.safetensors", tamanho_mb: 100 },
      { url: "", pasta: "vae", nome: "b.safetensors", tamanho_mb: 200 },
    ],
    faltam_mb: 300,
    instalado: false,
  },
});

describe("filtrar", () => {
  const itens = [item("z", "Z-Image Turbo", "imagem", "Imagens rápidas"), item("w", "Wan 2.2", "video", "Vídeo")];
  it("por tipo e por busca, sem acento", () => {
    expect(filtrar(itens, "", "video").map((i) => i.pacote.id)).toEqual(["w"]);
    expect(filtrar(itens, "VIDEO", "").map((i) => i.pacote.id)).toEqual(["w"]);
    expect(filtrar(itens, "rápid", "").map((i) => i.pacote.id)).toEqual(["z"]);
    expect(filtrar(itens, "", "").length).toBe(2);
  });
});

describe("textos", () => {
  it("estrelas e selo", () => {
    expect(estrelas(4)).toBe("★★★★☆");
    expect(estrelas(9)).toBe("★★★★★");
    expect(textoSelo("vermelho")).toBe("Pesado demais para o seu PC");
  });
});

describe("andamentoDoPacote", () => {
  it("soma o progresso dos arquivos pelo tamanho de cada um", () => {
    const i = item("z", "Z", "imagem");
    expect(andamentoDoPacote(i, [])).toBeNull();
    const a = andamentoDoPacote(i, [
      { id: "z:a.safetensors", nome: "a", porcento: 100, detalhe: "", estado: "concluido" },
      { id: "z:b.safetensors", nome: "b", porcento: 50, detalhe: "", estado: "baixando" },
      { id: "outro:x", nome: "x", porcento: 10, detalhe: "", estado: "baixando" },
    ]);
    expect(a).toEqual({ porcento: 67, falhou: null });
  });
  it("mostra a falha", () => {
    const i = item("z", "Z", "imagem");
    expect(andamentoDoPacote(i, [{ id: "z:a.safetensors", nome: "a", porcento: 3, detalhe: "erro de rede", estado: "falhou" }])).toEqual({
      porcento: 0,
      falhou: "erro de rede",
    });
  });
});

describe("pacote com instalador próprio", () => {
  it("usa o andamento que o motor mandou", () => {
    const i = { ...item("chatterbox", "Voz", "voz"), situacao: { selo: "verde" as const, faltam: [], faltam_mb: 7000, instalado: false } };
    expect(andamentoDoPacote(i, [{ id: "chatterbox:instalacao", nome: "Voz", porcento: 50, detalhe: "", estado: "baixando" }])).toEqual({ porcento: 50, falhou: null });
  });
});
