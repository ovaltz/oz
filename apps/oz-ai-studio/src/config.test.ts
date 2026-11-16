// Testes da configuração da janela do app (Tauri).
import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

const conf = JSON.parse(readFileSync(new URL("../src-tauri/tauri.conf.json", import.meta.url), "utf8"));

describe("BUG-0017: arrastar arquivo do Explorador", () => {
  it("a janela deixa o arrastar do sistema chegar à página (dragDropEnabled desligado)", () => {
    expect(conf.app.windows[0].dragDropEnabled).toBe(false);
  });
});
