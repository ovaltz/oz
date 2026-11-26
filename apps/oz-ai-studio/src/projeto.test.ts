import { describe, expect, it } from "vitest";
import { aoAbrir, arquivosDaTela, blocosDoRoteiro, elementosLigados, haQuanto, pastaMae, proporcaoDe, lerTelaSalva, novoId, posicaoLivre, resumoDaTela, serializarTela, tipoDoArquivo } from "./projeto";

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

describe("salvar e ler a tela", () => {
  it("guarda posição, dados e ligações, sem o endereço temporário", () => {
    const json = serializarTela(
      [{ id: "a", position: { x: 10.4, y: 20.6 }, data: { tipo: "imagem", titulo: "kael.png", url: "blob:x", arquivo: "arquivos/kael.png" } }],
      [{ id: "l1", source: "a", target: "b", sourceHandle: null, targetHandle: null }],
    );
    const t = lerTelaSalva(json);
    expect(t.blocos[0]).toEqual({ id: "a", position: { x: 10, y: 21 }, data: { tipo: "imagem", titulo: "kael.png", arquivo: "arquivos/kael.png" } });
    expect(t.ligacoes).toEqual([{ id: "l1", source: "a", target: "b", sourceHandle: null, targetHandle: null }]);
  });
  it("arquivo estragado vira tela vazia", () => {
    expect(lerTelaSalva("{ ruim").blocos).toEqual([]);
    expect(lerTelaSalva(null).ligacoes).toEqual([]);
    expect(lerTelaSalva('{"versao":9,"blocos":[],"ligacoes":[]}').blocos).toEqual([]);
  });
});

describe("aoAbrir", () => {
  it("geração interrompida vira erro; o resto fica igual", () => {
    expect(aoAbrir({ tipo: "imagem", titulo: "x", gerando: true })).toMatchObject({ gerando: false, erro: expect.stringContaining("interrompida") });
    const ok = { tipo: "nota" as const, titulo: "n", texto: "oi" };
    expect(aoAbrir(ok)).toBe(ok);
  });
});

describe("arquivosDaTela", () => {
  it("segue a mesma numeração do resumo", () => {
    expect(
      arquivosDaTela([
        { id: "a", data: { tipo: "nota", titulo: "n" } },
        { id: "b", data: { tipo: "imagem", titulo: "k", arquivo: "arquivos/k.png" } },
      ]),
    ).toEqual([null, "arquivos/k.png"]);
  });
});

describe("proporcaoDe", () => {
  it("acha o formato pela medida", () => {
    expect(proporcaoDe(1344, 768)).toBe("paisagem");
    expect(proporcaoDe(768, 1344)).toBe("retrato");
    expect(proporcaoDe(1024, 1000)).toBe("quadrado");
    expect(proporcaoDe(0, 0)).toBe("paisagem");
  });
});

describe("haQuanto e pastaMae", () => {
  it("tempo em português", () => {
    const agora = 1_000_000;
    expect(haQuanto(agora - 10, agora)).toBe("agora");
    expect(haQuanto(agora - 300, agora)).toBe("há 5 min");
    expect(haQuanto(agora - 7200, agora)).toBe("há 2 h");
    expect(haQuanto(agora - 90000, agora)).toBe("ontem");
    expect(haQuanto(agora - 3 * 86400, agora)).toBe("há 3 dias");
  });
  it("pasta-mãe", () => {
    expect(pastaMae("C:\\Users\\V\\Documents\\OZ AI Studio\\Projetos\\Curta")).toBe("C:\\Users\\V\\Documents\\OZ AI Studio\\Projetos");
    expect(pastaMae("/a/b")).toBe("/a");
  });
});

describe("elementos ligados a uma cena", () => {
  const blocos = [
    { id: "h", data: { tipo: "imagem" as const, titulo: "Homem", arquivo: "arquivos/h.jpg" } },
    { id: "m", data: { tipo: "imagem" as const, titulo: "Mulher", arquivo: "arquivos/m.jpg" } },
    { id: "t", data: { tipo: "texto" as const, titulo: "roteiro.txt", texto: "x" } },
    { id: "c", data: { tipo: "nota" as const, titulo: "Cena 1", texto: "os dois conversam" } },
  ];
  const ligacoes = [
    { source: "h", target: "c" },
    { source: "m", target: "c" },
    { source: "t", target: "c" },
  ];
  it("só imagens com arquivo, na ordem da tela", () => {
    expect(elementosLigados("c", blocos, ligacoes).map((b) => b.id)).toEqual(["h", "m"]);
  });
  it("o resumo da tela diz ao chat quais elementos usar", () => {
    const r = resumoDaTela(blocos, ligacoes);
    expect(r).toContain('[4] nota "Cena 1": os dois conversam (ELEMENTOS LIGADOS, use como referencias: [1] "Homem", [2] "Mulher")');
  });
});

describe("blocosDoRoteiro", () => {
  it("cria o roteiro e uma nota por cena, ligadas e sem sobrepor", () => {
    let n = 0;
    const { blocos, ligacoes } = blocosDoRoteiro(
      {
        titulo: "O urso",
        ideia: "Um urso aprende a dividir.",
        cenas: [
          { titulo: "Biscoito", texto: "Acha um biscoito.", visual: "Quarto" },
          { titulo: "Chuva", texto: "Divide o guarda-chuva.", visual: "" },
        ],
      },
      { x: 0, y: 0 },
      (p) => `${p}${++n}`,
    );
    expect(blocos).toHaveLength(3);
    expect(blocos[0].data.titulo).toBe("O urso");
    expect(blocos[0].data.texto).toContain("Cena 2 · Chuva");
    expect(blocos[1].data.titulo).toBe("Cena 1 · Biscoito");
    expect(blocos[1].data.texto).toContain("Visual: Quarto");
    expect(blocos[2].data.texto).toBe("Divide o guarda-chuva.");
    expect(ligacoes.map((l) => [l.source, l.target])).toEqual([["roteiro1", "cena2"], ["roteiro1", "cena3"]]);
    const xs = blocos.slice(1).map((b) => b.position.x);
    expect(xs[1] - xs[0]).toBeGreaterThanOrEqual(240);
    expect(blocos[1].position.y).toBeGreaterThan(blocos[0].position.y);
  });
});

import { contextoEscolhidos, escolhidosDaTela } from "./projeto";

describe("seletor de elementos para o chat", () => {
  const blocos = [
    { id: "a", data: { tipo: "nota", titulo: "Ideia" } },
    { id: "b", data: { tipo: "imagem", titulo: "Urso", arquivo: "arquivos/urso.png" }, selected: true },
    { id: "c", data: { tipo: "nota", titulo: "Cena 1" }, selected: true },
  ] as never;
  it("pega só os selecionados, com o número do resumo", () => {
    expect(escolhidosDaTela(blocos)).toEqual([
      { id: "b", numero: 2, titulo: "Urso", tipo: "imagem" },
      { id: "c", numero: 3, titulo: "Cena 1", tipo: "nota" },
    ]);
  });
  it("monta o aviso para a IA, com as imagens como referência", () => {
    const t = contextoEscolhidos(escolhidosDaTela(blocos));
    expect(t).toContain('[2] imagem "Urso", [3] nota "Cena 1"');
    expect(t).toContain("referencias: [2]");
    expect(contextoEscolhidos([])).toBe("");
  });
});
