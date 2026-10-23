// Espaço de trabalho de exemplo (clientes inventados). Some quando houver banco
// de dados e contas reais; serve para aprender o app e mostrar a clientes novos.

import { gerarExemplo, type AnuncioExemplo } from "@oz/analytics-core/exemplo";
import type { Cliente } from "@oz/analytics-core/analise";
import type { Linha } from "@oz/analytics-core/modelo";

export interface ClienteDemo extends Cliente {
  id: string;
  sigla: string;
  anuncios: AnuncioExemplo[];
  semente: number;
}

export const CLIENTES: ClienteDemo[] = [
  {
    id: "loja-verao", nome: "Loja Verão", sigla: "LV", objetivo: "vender", meta: 3, margem: 0.4, semente: 7,
    anuncios: [
      { campanha: "Vendas Verão", anuncio: "Promo verão", impressoesDia: 9000, ctr: 0.022, roas: 3.1, cpm: 35, cansaco: 3.6 },
      { campanha: "Vendas Verão", anuncio: "Depoimento cliente", impressoesDia: 7000, ctr: 0.015, roas: 4.2, cpm: 35 },
      { campanha: "Remarketing", anuncio: "Carrinho abandonado", impressoesDia: 3000, ctr: 0.03, roas: 6, cpm: 35 },
      { campanha: "Vendas Verão", anuncio: "Vídeo produto", impressoesDia: 4000, ctr: 0.006, roas: 1.2, cpm: 35 },
    ],
  },
  {
    id: "clinica-sorriso", nome: "Clínica Sorriso", sigla: "CS", objetivo: "contatos", meta: 15, semente: 11,
    anuncios: [
      { campanha: "Avaliação grátis", anuncio: "Antes e depois", impressoesDia: 6000, ctr: 0.012, roas: 0, cpm: 32, custoContato: 21, cansaco: 2.8 },
      { campanha: "Avaliação grátis", anuncio: "Dentista explica", impressoesDia: 4000, ctr: 0.009, roas: 0, cpm: 30, custoContato: 24 },
    ],
  },
  {
    id: "academia-forca", nome: "Academia Força", sigla: "AF", objetivo: "contatos", meta: 12, semente: 5,
    anuncios: [
      { campanha: "Matrícula", anuncio: "Aula experimental", impressoesDia: 7000, ctr: 0.02, roas: 0, cpm: 22, custoContato: 9.5 },
    ],
  },
  {
    id: "moda-rio", nome: "Moda Rio", sigla: "MR", objetivo: "alcance", meta: 10, semente: 3,
    anuncios: [
      { campanha: "Coleção", anuncio: "Lookbook", impressoesDia: 20000, ctr: 0.01, roas: 0, cpm: 8.2 },
    ],
  },
];

export function cliente(id: string): ClienteDemo | undefined {
  return CLIENTES.find((c) => c.id === id);
}

// Cerca de 3 meses até `hoje` (para haver meses fechados no relatório). `atual` são os
// últimos 7 dias e `anterior` os 7 antes deles.
export function dados(c: ClienteDemo, hoje: string): { atual: Linha[]; anterior: Linha[]; todas: Linha[] } {
  const d = new Date(`${hoje}T12:00:00Z`);
  d.setUTCDate(d.getUTCDate() - 89);
  const inicio = d.toISOString().slice(0, 10);
  const todas = gerarExemplo(c.anuncios, { inicio, dias: 90, semente: c.semente });
  const datas = [...new Set(todas.map((l) => l.data))].sort();
  const corteAtual = datas[datas.length - 7], corteAnterior = datas[datas.length - 14];
  return {
    todas,
    anterior: todas.filter((l) => l.data >= corteAnterior && l.data < corteAtual),
    atual: todas.filter((l) => l.data >= corteAtual),
  };
}

export function hojeIso(): string {
  return new Date().toISOString().slice(0, 10);
}

// Coloca os clientes de exemplo no banco (só na primeira vez que a agência abre o app)
// e mantém os dados deles terminando em `hoje`.
import type { Banco } from "./banco.ts";
import { criarCliente, gravarImportacao, listarClientes } from "./banco.ts";

export async function semearExemplo(b: Banco, agenciaId: string, hoje: string): Promise<void> {
  // Só uma vez por agência: se a agência apagar os exemplos, eles não voltam.
  const primeiraVez = await b.query("update agencias set exemplo_criado = true where id = $1 and not exemplo_criado returning id", [agenciaId]);
  if (primeiraVez.length) {
    for (const c of CLIENTES) {
      await criarCliente(b, agenciaId, { nome: c.nome, objetivo: c.objetivo, meta: c.meta, margem: c.margem, exemplo: true });
    }
  }
  const lista = await listarClientes(b, agenciaId);
  for (const c of lista.filter((x) => x.exemplo)) {
    const modelo = CLIENTES.find((m) => m.nome === c.nome);
    if (!modelo) continue;
    const ultimo = await b.query<{ ate: string | null }>("select max(data)::text as ate from linhas where cliente_id = $1", [c.id]);
    if (ultimo[0]?.ate === hoje) continue;
    await b.query("delete from linhas where cliente_id = $1", [c.id]);
    await b.query("delete from importacoes where cliente_id = $1", [c.id]);
    await gravarImportacao(b, agenciaId, c.id, "dados inventados", "meta", dados(modelo, hoje).todas);
  }
}
