// Regras da tela infinita que não dependem da interface (testadas em projeto.test.ts).

/** Tipos de bloco que existem na tela. */
export type TipoBloco = "nota" | "texto" | "imagem" | "video" | "audio" | "arquivo";

export interface DadosBloco extends Record<string, unknown> {
  tipo: TipoBloco;
  titulo: string;
  /** Texto do bloco (notas, textos). */
  texto?: string;
  /** Endereço local do arquivo para mostrar (imagem, vídeo, áudio). Não vai para o arquivo salvo. */
  url?: string;
  /** Cópia do arquivo dentro da pasta do projeto (`arquivos/…`). */
  arquivo?: string;
  /** Geração em andamento (bloco criado pelo chat, esperando o ComfyUI). */
  gerando?: boolean;
  /** Identificador da geração que preenche este bloco. */
  geracao?: string;
  /** Motivo, se a geração falhou. */
  erro?: string;
  /** Descrição (inglês) usada para gerar; permite "Variar". */
  descricao?: string;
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

interface BlocoResumo {
  id: string;
  data: DadosBloco;
}

/**
 * Resumo em texto do que está na tela, para o cérebro do chat saber o contexto: cada bloco com o
 * tipo, o nome e o texto (notas e textos), e as ligações entre eles.
 */
/**
 * Imagens ligadas a um bloco (fios que chegam nele), na ordem em que estão na tela. É o jeito de
 * montar uma cena: puxar um fio de cada elemento (pessoa, lugar, produto) até a nota da cena.
 */
export function elementosLigados(id: string, blocos: BlocoResumo[], ligacoes: { source: string; target: string }[]): BlocoResumo[] {
  const origens = new Set(ligacoes.filter((l) => l.target === id).map((l) => l.source));
  return blocos.filter((b) => origens.has(b.id) && b.data.tipo === "imagem" && !!b.data.arquivo);
}

/** Bloco escolhido na tela para o próximo pedido do chat. */
export interface Escolhido {
  id: string;
  /** Número do bloco no resumo da tela ([1] é o primeiro). */
  numero: number;
  titulo: string;
  tipo: string;
}

/** Blocos selecionados na tela (clique; Ctrl+clique ou arrastar com Shift para vários), com o número do resumo. */
export function escolhidosDaTela(blocos: (BlocoResumo & { selected?: boolean })[]): Escolhido[] {
  return blocos.flatMap((b, i) => (b.selected ? [{ id: b.id, numero: i + 1, titulo: b.data.titulo, tipo: b.data.tipo }] : []));
}

/** Aviso que vai junto do pedido (a pessoa não vê): quais blocos ela escolheu e como usar. */
export function contextoEscolhidos(escolhidos: Escolhido[]): string {
  if (escolhidos.length === 0) return "";
  const lista = escolhidos.map((e) => `[${e.numero}] ${e.tipo} "${e.titulo}"`).join(", ");
  const imagens = escolhidos.filter((e) => e.tipo === "imagem").map((e) => e.numero);
  const dica = imagens.length ? ` Imagens escolhidas servem de referencia (referencias: [${imagens.slice(0, 4).join(", ")}]) ou de bloco_inicial de video.` : "";
  return `(ELEMENTOS ESCOLHIDOS NA TELA para este pedido: ${lista}. Use-os como contexto principal.${dica})`;
}

export function resumoDaTela(blocos: BlocoResumo[], ligacoes: { source: string; target: string }[]): string {
  if (blocos.length === 0) return "";
  const nomes = new Map(blocos.map((b, i) => [b.id, `[${i + 1}]`]));
  const linhas = blocos.map((b, i) => {
    const texto = (b.data.texto ?? "").trim().slice(0, 1500);
    const corpo = texto ? `: ${texto.replace(/\n+/g, " / ")}` : "";
    // Elementos ligados a este bloco (fios que chegam nele): viram as referências da cena.
    const elementos = elementosLigados(b.id, blocos, ligacoes).map((e) => `${nomes.get(e.id)} "${e.data.titulo}"`);
    const refs = elementos.length ? ` (ELEMENTOS LIGADOS, use como referencias: ${elementos.join(", ")})` : "";
    return `[${i + 1}] ${b.data.tipo} "${b.data.titulo}"${corpo}${refs}`;
  });
  const fios = ligacoes
    .filter((l) => nomes.has(l.source) && nomes.has(l.target))
    .map((l) => `${nomes.get(l.source)} → ${nomes.get(l.target)}`);
  return [...linhas, ...(fios.length ? [`Ligações (contexto): ${fios.join(", ")}`] : [])].join("\n");
}

interface BlocoSalvo {
  id: string;
  position: { x: number; y: number };
  data: DadosBloco;
}

interface LigacaoSalva {
  id: string;
  source: string;
  target: string;
  sourceHandle?: string | null;
  targetHandle?: string | null;
}

export interface TelaSalva {
  versao: 1;
  blocos: BlocoSalvo[];
  ligacoes: LigacaoSalva[];
}

/** Tela em JSON para gravar no projeto. O endereço temporário (url) não vai: refaz ao abrir. */
export function serializarTela(blocos: BlocoSalvo[], ligacoes: LigacaoSalva[]): string {
  const t: TelaSalva = {
    versao: 1,
    blocos: blocos.map(({ id, position, data }) => {
      const { url: _url, ...resto } = data;
      return { id, position: { x: Math.round(position.x), y: Math.round(position.y) }, data: resto };
    }),
    ligacoes: ligacoes.map(({ id, source, target, sourceHandle, targetHandle }) => ({ id, source, target, sourceHandle, targetHandle })),
  };
  return JSON.stringify(t);
}

/** Lê a tela salva. JSON estragado ou de outra versão vira tela vazia (não trava o app). */
export function lerTelaSalva(json: string | null): TelaSalva {
  const vazia: TelaSalva = { versao: 1, blocos: [], ligacoes: [] };
  if (!json) return vazia;
  try {
    const t = JSON.parse(json) as TelaSalva;
    if (t.versao !== 1 || !Array.isArray(t.blocos) || !Array.isArray(t.ligacoes)) return vazia;
    return t;
  } catch {
    return vazia;
  }
}

/** Ao abrir o projeto: geração que estava em andamento quando o app fechou vira erro. */
export function aoAbrir(d: DadosBloco): DadosBloco {
  return d.gerando ? { ...d, gerando: false, erro: "A geração foi interrompida (o app fechou)." } : d;
}

/** Arquivo guardado de cada bloco, na ordem dos números do resumo da tela ([1] é o primeiro). */
export function arquivosDaTela(blocos: BlocoResumo[]): (string | null)[] {
  return blocos.map((b) => b.data.arquivo ?? null);
}

export type Proporcao = "quadrado" | "paisagem" | "retrato";

/** Formato mais próximo de uma imagem, pelas medidas dela. */
export function proporcaoDe(largura: number, altura: number): Proporcao {
  if (!largura || !altura) return "paisagem";
  const r = largura / altura;
  return r > 1.15 ? "paisagem" : r < 0.87 ? "retrato" : "quadrado";
}

/** "agora", "há 5 min", "há 2 h", "ontem", "há 3 dias", ou a data. */
export function haQuanto(segundos: number, agora = Date.now() / 1000): string {
  const d = Math.max(0, agora - segundos);
  if (d < 60) return "agora";
  if (d < 3600) return `há ${Math.floor(d / 60)} min`;
  if (d < 86400) return `há ${Math.floor(d / 3600)} h`;
  if (d < 172800) return "ontem";
  if (d < 30 * 86400) return `há ${Math.floor(d / 86400)} dias`;
  return new Date(segundos * 1000).toLocaleDateString("pt-BR");
}

/** Pasta-mãe de um caminho do Windows ou não. */
export function pastaMae(caminho: string): string {
  const i = Math.max(caminho.lastIndexOf("\\"), caminho.lastIndexOf("/"));
  return i > 0 ? caminho.slice(0, i) : caminho;
}

/** Roteiro escrito pelo chat (ferramenta `escrever_roteiro`). */
export interface Roteiro {
  titulo: string;
  ideia: string;
  cenas: { titulo: string; texto: string; visual: string }[];
}

/**
 * Blocos de um roteiro: uma nota com o roteiro inteiro em `alvo` e, embaixo, uma nota por cena,
 * em fila da esquerda para a direita, cada uma ligada ao roteiro. As notas podem ser editadas.
 */
export function blocosDoRoteiro(
  r: Roteiro,
  alvo: { x: number; y: number },
  gerarId: (prefixo: string) => string = novoId,
): { blocos: { id: string; position: { x: number; y: number }; data: DadosBloco }[]; ligacoes: { id: string; source: string; target: string }[] } {
  const { largura, altura } = TAMANHO_BLOCO;
  const idRoteiro = gerarId("roteiro");
  const resumo = [r.ideia, ...r.cenas.map((c, i) => `Cena ${i + 1} · ${c.titulo}`)].filter(Boolean).join("\n");
  const blocos = [{ id: idRoteiro, position: alvo, data: { tipo: "nota" as TipoBloco, titulo: r.titulo, texto: resumo } }];
  const ligacoes: { id: string; source: string; target: string }[] = [];
  r.cenas.forEach((c, i) => {
    const id = gerarId("cena");
    const texto = c.visual ? `${c.texto}\n\nVisual: ${c.visual}` : c.texto;
    blocos.push({
      id,
      position: { x: alvo.x + i * (largura + 24), y: alvo.y + altura + 80 },
      data: { tipo: "nota", titulo: `Cena ${i + 1} · ${c.titulo}`, texto },
    });
    ligacoes.push({ id: `l-${idRoteiro}-${id}`, source: idRoteiro, target: id });
  });
  return { blocos, ligacoes };
}
