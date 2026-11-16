// Testes da configuração da janela do app (Tauri).
import { readdirSync, readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

const conf = JSON.parse(readFileSync(new URL("../src-tauri/tauri.conf.json", import.meta.url), "utf8"));

describe("BUG-0017: arrastar arquivo do Explorador", () => {
  it("a janela deixa o arrastar do sistema chegar à página (dragDropEnabled desligado)", () => {
    expect(conf.app.windows[0].dragDropEnabled).toBe(false);
  });
});

describe("BUG-0018: arquivos com o mesmo nome, só mudando maiúscula", () => {
  it("nenhum par em src/ (o Windows trata Chat.tsx e chat.ts como o mesmo arquivo)", () => {
    // Um arquivo e o teste dele (x.ts e x.test.ts) são nomes diferentes; só comparamos os de código.
    const nomes = readdirSync(new URL(".", import.meta.url))
      .filter((n) => !n.includes(".test."))
      .map((n) => n.replace(/\.tsx?$/, "").toLowerCase());
    expect(nomes.filter((n, i) => nomes.indexOf(n) !== i)).toEqual([]);
  });
});
