import { describe, expect, it } from "vitest";
import { agruparPorTipo, aplicarEvento, nomeDaUrl, tamanhoLegivel, tempoLegivel, textoAria2, textoSituacao } from "./motor";

describe("nomeDaUrl", () => {
  it("pega o nome do arquivo do link do Hugging Face", () => {
    expect(nomeDaUrl("https://huggingface.co/a/b/resolve/main/vae/wan_2.1_vae.safetensors?download=true")).toBe("wan_2.1_vae.safetensors");
  });
  it("link inválido vira vazio", () => {
    expect(nomeDaUrl("não é link")).toBe("");
  });
});

describe("textos", () => {
  it("explica o nome errado com a sugestão", () => {
    expect(textoSituacao({ tipo: "nome_errado", sugestao: "a.safetensors" })).toBe("Nome errado: renomeie para a.safetensors");
  });
  it("tamanhos e tempos legíveis", () => {
    expect(tamanhoLegivel(21504)).toBe("21,0 GB");
    expect(tamanhoLegivel(310)).toBe("310 MB");
    expect(tempoLegivel(45)).toBe("45 s");
    expect(tempoLegivel(3723)).toBe("1 h 2 min");
    expect(tempoLegivel(null)).toBe("");
  });
});

describe("agruparPorTipo", () => {
  it("separa por subpasta e junta os soltos em 'outros'", () => {
    const g = agruparPorTipo([
      { caminho: "vae/a", tipo: "vae", tamanho_mb: 1, situacao: { tipo: "ok" }, sugestao_tipo: null },
      { caminho: "b", tipo: null, tamanho_mb: 1, situacao: { tipo: "pasta_desconhecida" }, sugestao_tipo: "vae" },
      { caminho: "vae/c", tipo: "vae", tamanho_mb: 1, situacao: { tipo: "ok" }, sugestao_tipo: null },
    ]);
    expect(g.map(([t, l]) => [t, l.length])).toEqual([["vae", 2], ["outros", 1]]);
  });
});

describe("aplicarEvento", () => {
  it("acompanha o download do começo ao fim", () => {
    let fila = aplicarEvento([], {
      id: "d1", nome: "a.gguf", fim: null,
      progresso: { baixado_mb: 512, total_mb: 2048, porcento: 25, velocidade_mb_s: 40, restante_s: 38 },
    });
    expect(fila).toEqual([{ id: "d1", nome: "a.gguf", porcento: 25, estado: "baixando", detalhe: "512 MB de 2,0 GB · 40 MB/s · faltam 38 s" }]);
    fila = aplicarEvento(fila, { id: "d1", nome: "a.gguf", progresso: null, fim: { tipo: "concluido" } });
    expect(fila[0]).toMatchObject({ porcento: 100, estado: "concluido" });
  });
  it("mostra o motivo da falha", () => {
    const fila = aplicarEvento([], { id: "d2", nome: "b", progresso: null, fim: { tipo: "falhou", motivo: "erro de rede" } });
    expect(fila[0]).toMatchObject({ estado: "falhou", detalhe: "erro de rede" });
  });
});

describe("textoAria2", () => {
  it("diz de onde vem o aria2c, ou que vai instalar", () => {
    expect(textoAria2({ caminho: "x", origem: "oz_downloader" })).toBe("Usando o aria2c do OZ Downloader");
    expect(textoAria2({ caminho: null, origem: null })).toContain("instala sozinho");
  });
});

describe("instalação em etapas", () => {
  it("mostra a etapa no lugar do tamanho", () => {
    const fila = aplicarEvento([], {
      id: "chatterbox:instalacao", nome: "Voz", fim: null, etapa: "Passo 2 de 4: Python",
      progresso: { baixado_mb: 0, total_mb: 0, porcento: 25, velocidade_mb_s: 0, restante_s: null },
    });
    expect(fila[0]).toMatchObject({ porcento: 25, detalhe: "Passo 2 de 4: Python" });
  });
});
