// Regras da Loja que não dependem da interface (testadas em loja.test.ts).
import type { ItemFila } from "./motor";
import type { ItemLoja, Selo } from "./ponte";

export const TIPOS_LOJA: { id: string; nome: string }[] = [
  { id: "", nome: "Todos" },
  { id: "imagem", nome: "Imagem" },
  { id: "video", nome: "Vídeo" },
  { id: "musica", nome: "Música" },
  { id: "voz", nome: "Voz" },
  { id: "texto", nome: "IA local" },
  { id: "vetor", nome: "Vetor" },
];

const semAcento = (s: string) => s.normalize("NFD").replace(/[\u0300-\u036f]/g, "").toLowerCase();

/** Filtra por tipo e por busca (nome ou descrição, sem ligar para acentos). */
export function filtrar(itens: ItemLoja[], busca: string, tipo: string): ItemLoja[] {
  const b = semAcento(busca.trim());
  return itens.filter(
    (i) => (!tipo || i.pacote.tipo === tipo) && (!b || semAcento(`${i.pacote.nome} ${i.pacote.descricao}`).includes(b)),
  );
}

export function textoSelo(s: Selo): string {
  return { verde: "Roda bem no seu PC", amarelo: "Roda devagar no seu PC", vermelho: "Pesado demais para o seu PC" }[s];
}

export function estrelas(n: number): string {
  const k = Math.max(0, Math.min(5, Math.round(n)));
  return "★".repeat(k) + "☆".repeat(5 - k);
}

/** Andamento do pacote somando os downloads dos arquivos dele na fila. Null = nada baixando. */
export function andamentoDoPacote(item: ItemLoja, fila: ItemFila[]): { porcento: number; falhou: string | null } | null {
  const doPacote = fila.filter((f) => f.id.startsWith(`${item.pacote.id}:`));
  if (doPacote.length === 0) return null;
  const falha = doPacote.find((f) => f.estado === "falhou");
  if (falha) return { porcento: 0, falhou: falha.detalhe };
  // Pacote com instalador próprio (sem lista de arquivos): o andamento vem pronto do motor.
  if (item.situacao.faltam.length === 0) {
    return { porcento: Math.max(...doPacote.map((f) => f.porcento)), falhou: null };
  }
  const total = item.situacao.faltam_mb || 1;
  const feito = item.situacao.faltam.reduce((soma, a) => {
    const f = doPacote.find((x) => x.id === `${item.pacote.id}:${a.nome}`);
    return soma + (f ? (a.tamanho_mb * f.porcento) / 100 : 0);
  }, 0);
  return { porcento: Math.min(100, Math.round((feito / total) * 100)), falhou: null };
}
