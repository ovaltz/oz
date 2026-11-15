// Regras da tela infinita que não dependem da interface (testadas em projeto.test.ts).

/** Tipos de bloco que existem na tela. */
export type TipoBloco = "nota" | "texto" | "imagem" | "video" | "audio" | "arquivo";

export interface DadosBloco extends Record<string, unknown> {
  tipo: TipoBloco;
  titulo: string;
  /** Texto do bloco (notas, textos). */
  texto?: string;
  /** Endereço local do arquivo para mostrar (imagem, vídeo, áudio). */
  url?: string;
}

/** Decide o tipo de bloco de um arquivo que a pessoa soltou na tela. */
export function tipoDoArquivo(nome: string, mime: string): TipoBloco {
  if (mime.startsWith("image/")) return "imagem";
  if (mime.startsWith("video/")) return "video";
  if (mime.startsWith("audio/")) return "audio";
  const ext = nome.toLowerCase().split(".").pop() ?? "";
  if (["txt", "md"].includes(ext) || mime.startsWith("text/")) return "texto";
  return "arquivo";
}

/** Tamanho aproximado de um bloco, para não colocar um em cima do outro. */
export const TAMANHO_BLOCO = { largura: 240, altura: 160 };

/**
 * Primeira posição livre a partir de `alvo`: se já houver bloco ali, desce (e depois vai para o
 * lado) até achar um lugar vazio.
 */
export function posicaoLivre(
  ocupadas: { x: number; y: number }[],
  alvo: { x: number; y: number },
): { x: number; y: number } {
  const { largura, altura } = TAMANHO_BLOCO;
  const bate = (p: { x: number; y: number }) =>
    ocupadas.some((o) => Math.abs(o.x - p.x) < largura && Math.abs(o.y - p.y) < altura);
  for (let coluna = 0; coluna < 50; coluna++) {
    for (let linha = 0; linha < 6; linha++) {
      const p = { x: alvo.x + coluna * (largura + 24), y: alvo.y + linha * (altura + 24) };
      if (!bate(p)) return p;
    }
  }
  return alvo;
}

let contador = 0;
/** Identificador único de bloco. */
export function novoId(prefixo: string): string {
  contador += 1;
  return `${prefixo}-${Date.now().toString(36)}-${contador}`;
}
