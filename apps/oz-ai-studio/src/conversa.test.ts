import { describe, expect, it } from "vitest";
import { agoraLegivel, aplicarEventoChat, deveEnviar, historicoParaEnviar, opcoesValidas, melhorLocal, pedidoComplexo, resolverAuto, separarEscolha, type Bolha } from "./conversa";

const base: Bolha[] = [
  { id: "boas-vindas", papel: "ia", texto: "Oi!" },
  { id: "p1", papel: "pessoa", texto: "faz um curta" },
  { id: "r1", papel: "ia", texto: "", escrevendo: true },
];

describe("aplicarEventoChat", () => {
  it("junta os pedaços e marca quem respondeu no fim", () => {
    let b = aplicarEventoChat(base, { id: "r1", texto: "Vamos ", modelo: null, fim: false, erro: null });
    b = aplicarEventoChat(b, { id: "r1", texto: "lá!", modelo: null, fim: false, erro: null });
    b = aplicarEventoChat(b, { id: "r1", texto: null, modelo: "Claude Opus 5.5", fim: true, erro: null });
    expect(b[2]).toEqual({ id: "r1", papel: "ia", texto: "Vamos lá!", escrevendo: false, modelo: "Claude Opus 5.5" });
    expect(b[1]).toBe(base[1]);
  });
  it("guarda o erro", () => {
    const b = aplicarEventoChat(base, { id: "r1", texto: null, modelo: null, fim: true, erro: "chave recusada" });
    expect(b[2]).toMatchObject({ erro: "chave recusada", escrevendo: false });
  });
});

describe("historicoParaEnviar", () => {
  it("tira a boas-vindas, as vazias e as que falharam", () => {
    const b: Bolha[] = [...base, { id: "r0", papel: "ia", texto: "x", erro: "falhou" }];
    expect(historicoParaEnviar(b)).toEqual([{ papel: "pessoa", texto: "faz um curta" }]);
  });
});

describe("agoraLegivel", () => {
  it("formata dia/mês/ano hora:minuto", () => {
    expect(agoraLegivel(new Date(2026, 10, 16, 1, 5))).toBe("16/11/2026 01:05");
  });
});

describe("separarEscolha", () => {
  it("Claude ou IA local", () => {
    expect(separarEscolha("sonnet")).toEqual({ modelo: "sonnet", modeloLocal: null });
    expect(separarEscolha("local:qwen3.5:9b")).toEqual({ modelo: "opus", modeloLocal: "qwen3.5:9b" });
  });
});

describe("modo Automático", () => {
  const locais = ["qwen3.5:9b", "llama3.2:3b"];
  it("pedido simples vai para a IA local (a maior instalada)", () => {
    expect(resolverAuto("me dá 5 títulos para o vídeo do urso", true, locais)).toBe("local:qwen3.5:9b");
  });
  it("site, código e roteiro vão para o Claude Opus", () => {
    expect(resolverAuto("cria uma landing page para o curso", true, locais)).toBe("opus");
    expect(resolverAuto("Escreve um roteiro de 5 cenas", true, locais)).toBe("opus");
    expect(resolverAuto("x".repeat(600), true, locais)).toBe("opus");
  });
  it("sem chave do Claude, tudo vai para a IA local", () => {
    expect(resolverAuto("cria um site", false, locais)).toBe("local:qwen3.5:9b");
  });
  it("sem IA local, o simples vai para o Haiku", () => {
    expect(resolverAuto("oi", true, [])).toBe("haiku");
  });
  it("sem nada ligado, não há cérebro", () => {
    expect(resolverAuto("oi", false, [])).toBeNull();
  });
  it("acha a maior IA local", () => {
    expect(melhorLocal(["qwen3.5:9b", "qwen3.5:27b", "gemma3:4b"])).toBe("qwen3.5:27b");
    expect(melhorLocal([])).toBeNull();
    expect(pedidoComplexo("faz um post")).toBe(false);
  });
});

describe("deveEnviar", () => {
  it("Ctrl+Enter envia; Enter sozinho não", () => {
    expect(deveEnviar({ key: "Enter", ctrlKey: true, metaKey: false })).toBe(true);
    expect(deveEnviar({ key: "Enter", ctrlKey: false, metaKey: true })).toBe(true);
    expect(deveEnviar({ key: "Enter", ctrlKey: false, metaKey: false })).toBe(false);
    expect(deveEnviar({ key: "a", ctrlKey: true, metaKey: false })).toBe(false);
  });
});

describe("opcoesValidas", () => {
  it("limita quantidade e aceita só esforços conhecidos", () => {
    expect(opcoesValidas({ quantidade: 3, esforco: "caprichado" })).toEqual({ quantidade: 3, esforco: "caprichado" });
    expect(opcoesValidas({ quantidade: 9, esforco: "turbo" })).toEqual({ quantidade: 4, esforco: "normal" });
    expect(opcoesValidas(null)).toEqual({ quantidade: 1, esforco: "normal" });
    expect(opcoesValidas({ quantidade: 0 }).quantidade).toBe(1);
  });
});

describe("contexto escondido da bolha", () => {
  it("vai para a IA junto do texto, sem aparecer na bolha", () => {
    const h = historicoParaEnviar([{ id: "p", papel: "pessoa", texto: "anima", contexto: "(ELEMENTOS [2])" }]);
    expect(h).toEqual([{ papel: "pessoa", texto: "anima\n\n(ELEMENTOS [2])" }]);
  });
});
