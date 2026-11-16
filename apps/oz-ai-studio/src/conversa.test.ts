import { describe, expect, it } from "vitest";
import { agoraLegivel, aplicarEventoChat, deveEnviar, historicoParaEnviar, separarEscolha, type Bolha } from "./conversa";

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

describe("deveEnviar", () => {
  it("Ctrl+Enter envia; Enter sozinho não", () => {
    expect(deveEnviar({ key: "Enter", ctrlKey: true, metaKey: false })).toBe(true);
    expect(deveEnviar({ key: "Enter", ctrlKey: false, metaKey: true })).toBe(true);
    expect(deveEnviar({ key: "Enter", ctrlKey: false, metaKey: false })).toBe(false);
    expect(deveEnviar({ key: "a", ctrlKey: true, metaKey: false })).toBe(false);
  });
});
