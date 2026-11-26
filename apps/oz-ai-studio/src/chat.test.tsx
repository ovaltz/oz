// @vitest-environment jsdom
import { describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen } from "@testing-library/react";
import { Chat } from "./Chat";

Element.prototype.scrollIntoView ??= function () {};

describe("Chat com elementos escolhidos na tela", () => {
  it("mostra os blocos escolhidos e tira um pelo ×", async () => {
    const aoTirar = vi.fn();
    render(
      <Chat
        resumoDaTela={() => ""}
        arquivosDaTela={() => []}
        escolhidos={[{ id: "b", numero: 2, titulo: "Urso", tipo: "imagem" }]}
        aoTirar={aoTirar}
      />,
    );
    expect(await screen.findByText(/Usar neste pedido/)).toBeTruthy();
    expect(screen.getByText(/\[2\] Urso/)).toBeTruthy();
    fireEvent.click(screen.getByLabelText("Tirar Urso"));
    expect(aoTirar).toHaveBeenCalledWith("b");
  });
});
