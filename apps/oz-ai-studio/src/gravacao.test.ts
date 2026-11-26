import { describe, expect, it } from "vitest";
import { erroDoMicrofone, nomeDaAmostra, paraMono, wavDeAmostras } from "./gravacao";

describe("gravação de voz", () => {
  it("monta um WAV PCM 16 bits mono válido", () => {
    const w = wavDeAmostras(new Float32Array([0, 0.5, -1, 2]), 16000);
    const v = new DataView(w.buffer);
    expect(String.fromCharCode(...w.slice(0, 4))).toBe("RIFF");
    expect(String.fromCharCode(...w.slice(8, 16))).toBe("WAVEfmt ");
    expect(v.getUint16(20, true)).toBe(1);
    expect(v.getUint16(22, true)).toBe(1);
    expect(v.getUint32(24, true)).toBe(16000);
    expect(v.getUint32(40, true)).toBe(8);
    expect(w.length).toBe(52);
    expect(v.getInt16(46, true)).toBe(16383);
    expect(v.getInt16(48, true)).toBe(-32768);
    expect(v.getInt16(50, true)).toBe(32767); // acima de 1 é cortado
  });
  it("junta canais pela média", () => {
    expect(Array.from(paraMono([new Float32Array([1, 0]), new Float32Array([0, 0])]))).toEqual([0.5, 0]);
  });
  it("dá nome legível e sem barras à amostra", () => {
    expect(nomeDaAmostra(new Date(2026, 10, 26, 14, 5))).toBe("Minha voz 26-11 14h05.wav");
  });
  it("explica cada erro do microfone", () => {
    expect(erroDoMicrofone({ name: "NotAllowedError" })).toContain("bloqueado");
    expect(erroDoMicrofone({ name: "NotFoundError" })).toContain("Não achei");
  });
});
