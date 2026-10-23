// Agência de exemplo, com dados inventados. As datas são contadas a partir de "hoje",
// para o exemplo sempre ter um job atrasado, uma aprovação parada etc.
// Serve para aprender o app, para os testes e para mostrar a agências novas.

import { somarDias } from "./formato.ts";
import type { Espaco, ItemOrcamento } from "./modelo.ts";

export function espacoExemplo(hoje: string): Espaco {
  const d = (n: number) => somarDias(hoje, n);
  const t = (n: number, h: string) => `${d(n)}T${h}`;

  const itensVerao: ItemOrcamento[] = [
    { descricao: "Key visual", quantidade: 1, unidade: "un", valorUnitario: 4800, custoUnitario: 2900 },
    { descricao: "Posts para redes", quantidade: 6, unidade: "un", valorUnitario: 650, custoUnitario: 400 },
    { descricao: "Stories", quantidade: 3, unidade: "un", valorUnitario: 300, custoUnitario: 190 },
    { descricao: "Banner do site", quantidade: 1, unidade: "un", valorUnitario: 1000, custoUnitario: 620 },
    { descricao: "Atendimento e gestão", quantidade: 1, unidade: "un", valorUnitario: 2000, custoUnitario: 1250 },
  ];

  return {
    agencia: {
      nome: "Estúdio Exemplo",
      cor: "#1f4fd1",
      endereco: "Rua Exemplo, 100 · São Paulo",
      email: "contato@estudioexemplo.com.br",
      plano: "essencial",
    },
    membros: [
      { id: "valter", nome: "Valter", perfil: "dono", papel: "Dono" },
      { id: "ana", nome: "Ana", perfil: "atendimento", papel: "Atendimento" },
      { id: "carlos", nome: "Carlos", perfil: "financeiro", papel: "Financeiro" },
      { id: "marina", nome: "Marina", perfil: "criacao", papel: "Direção de arte" },
      { id: "diego", nome: "Diego", perfil: "criacao", papel: "Design" },
      { id: "bia", nome: "Bia", perfil: "freelancer", papel: "Freela de design", acessoAte: d(38) },
    ],
    clientes: [
      { id: "loja-verao", numero: 1, nome: "Loja Verão", driveConectado: true, analytics: true },
      { id: "clinica-sorriso", numero: 2, nome: "Clínica Sorriso", driveConectado: true, analytics: true },
      { id: "academia-forca", numero: 3, nome: "Academia Força", driveConectado: true, analytics: false },
      { id: "cafe-aurora", numero: 4, nome: "Café Aurora", driveConectado: true, analytics: true },
      { id: "moda-rio", numero: 5, nome: "Moda Rio", driveConectado: false, analytics: false },
    ],
    jobs: [
      { id: "lv-6", clienteId: "loja-verao", numero: 6, campanha: "Dia das crianças", descricao: "Posts e vitrine.", status: "entregue", equipe: ["marina"], chegada: d(-30), inicioReal: d(-27), entregaPrevista: d(-3), entregaReal: d(-3) },
      { id: "lv-7", clienteId: "loja-verao", numero: 7, campanha: "Campanha de verão", status: "aprovacao", equipe: ["marina", "bia"],
        descricao: "Lançar a coleção de verão nas redes e na loja. Público: mulheres de 25 a 40. Peças: key visual, 6 posts, 3 stories, banner do site. Tom: leve e ensolarado.",
        chegada: d(-17), inicioPrevisto: d(-15), inicioReal: d(-14), entregaPrevista: d(1) },
      { id: "lv-8", clienteId: "loja-verao", numero: 8, campanha: "Black Friday", descricao: "Campanha de descontos.", status: "entrada", equipe: [], chegada: d(-1), entregaPrevista: d(15) },
      { id: "cs-3", clienteId: "clinica-sorriso", numero: 3, campanha: "Folder de tratamentos", descricao: "Folder impresso A4 dobrado.", status: "aprovacao", equipe: ["ana"], chegada: d(-4), entregaPrevista: d(20) },
      { id: "cs-4", clienteId: "clinica-sorriso", numero: 4, campanha: "Posts de novembro", descricao: "6 posts para o mês.", status: "producao", equipe: ["marina"], chegada: d(-12), inicioReal: d(-9), entregaPrevista: d(-1) },
      { id: "cs-5", clienteId: "clinica-sorriso", numero: 5, campanha: "Campanha de clareamento", descricao: "Anúncios e posts.", status: "briefing", equipe: ["ana"], chegada: d(-2), entregaPrevista: d(13) },
      { id: "af-2", clienteId: "academia-forca", numero: 2, campanha: "Plano anual", descricao: "Peças da campanha de matrícula anual.", status: "entregue", equipe: ["diego"], chegada: d(-25), inicioReal: d(-20), entregaPrevista: d(-5), entregaReal: d(-3) },
      { id: "af-3", clienteId: "academia-forca", numero: 3, campanha: "Fachada nova", descricao: "Adesivos e placa.", status: "producao", equipe: ["marina"], chegada: d(-6), inicioReal: d(-3), entregaPrevista: d(11) },
      { id: "af-4", clienteId: "academia-forca", numero: 4, campanha: "Aniversário 10 anos", descricao: "Campanha de aniversário.", status: "entrada", equipe: [], chegada: d(0), entregaPrevista: d(22) },
      { id: "ca-10", clienteId: "cafe-aurora", numero: 10, campanha: "Roteiro de reels", descricao: "4 roteiros curtos.", status: "aprovacao", equipe: ["diego"], chegada: d(-8), inicioReal: d(-6), entregaPrevista: d(7) },
      { id: "ca-11", clienteId: "cafe-aurora", numero: 11, campanha: "Cardápio de verão", descricao: "Cardápio de mesa e digital.", status: "ajustes", equipe: ["diego"], chegada: d(-14), inicioReal: d(-12), entregaPrevista: d(0) },
      { id: "ca-12", clienteId: "cafe-aurora", numero: 12, campanha: "Embalagem do café gelado", descricao: "Rótulo da lata.", status: "producao", equipe: ["diego", "bia"], chegada: d(-10), inicioReal: d(-7), entregaPrevista: d(8) },
      { id: "mr-2", clienteId: "moda-rio", numero: 2, campanha: "Vídeo institucional", descricao: "Vídeo de 1 minuto.", status: "briefing", equipe: ["diego"], chegada: d(-5), entregaPrevista: d(5),
        esperandoCliente: { oque: "Briefing do vídeo", desde: d(-3) } },
      { id: "mr-3", clienteId: "moda-rio", numero: 3, campanha: "Lookbook inverno", descricao: "Lookbook digital.", status: "producao", equipe: ["diego"], chegada: d(-9), inicioReal: d(-4), entregaPrevista: d(18) },
    ],
    eventos: [
      { jobId: "lv-7", quando: t(-17, "14:12"), autor: "Ana", texto: "Ana criou o job", visivelCliente: true },
      { jobId: "lv-7", quando: t(-16, "16:48"), autor: "Carla Mendes", texto: "Orçamento v2 aprovado por Carla Mendes", visivelCliente: true },
      { jobId: "lv-7", quando: t(-14, "10:00"), autor: "Marina", texto: "Marina iniciou o job", visivelCliente: true },
      { jobId: "lv-7", quando: t(-9, "18:20"), autor: "Carla Mendes", texto: "Cliente pediu ajustes no KV v1: “Produto errado na foto.”", visivelCliente: true },
      { jobId: "lv-7", quando: t(-8, "09:30"), autor: "Ana", texto: "Ana mudou a entrega prevista", visivelCliente: true,
        data: { campo: "entregaPrevista", antes: d(-6), depois: d(1), motivo: "Cliente pediu para trocar o produto da foto principal.", culpa: "cliente", etiqueta: "ajustes" } },
      { jobId: "lv-7", quando: t(-3, "11:05"), autor: "Marina", texto: "Marina pediu aprovação do KV v2 para 2 pessoas", visivelCliente: true },
      { jobId: "lv-7", quando: t(-3, "15:42"), autor: "Carla Mendes", texto: "Carla Mendes aprovou o KV v2 (etapa 1)", visivelCliente: true },
      { jobId: "af-2", quando: t(-6, "10:10"), autor: "Ana", texto: "Ana mudou a entrega prevista", visivelCliente: true,
        data: { campo: "entregaPrevista", antes: d(-7), depois: d(-5), motivo: "Cliente atrasou as fotos da academia.", culpa: "cliente", etiqueta: "material" } },
      { jobId: "cs-4", quando: t(-4, "17:00"), autor: "Ana", texto: "Ana mudou a entrega prevista", visivelCliente: true,
        data: { campo: "entregaPrevista", antes: d(-3), depois: d(-1), motivo: "Equipe com dois jobs urgentes na mesma semana.", culpa: "agencia", etiqueta: "producao" } },
    ],
    rodadas: [
      { id: "r-kv", jobId: "lv-7", objeto: "previa", versao: "Key visual v2", status: "aberta", enviadaEm: t(-3, "11:05"), token: "exemplo-kv-verao",
        etapas: [
          { ordem: 1, nome: "Carla Mendes", cargo: "Gerente de marketing", status: "aprovada", decididoEm: t(-3, "15:42"), ip: "200.10.20.30", navegador: "Chrome no Windows" },
          { ordem: 2, nome: "Paula Reis", cargo: "Diretora", status: "pendente" },
        ] },
      { id: "r-reels", jobId: "ca-10", objeto: "previa", versao: "Roteiros v1", status: "aberta", enviadaEm: t(0, "09:15"), token: "exemplo-reels",
        etapas: [{ ordem: 1, nome: "Joana Lima", cargo: "Sócia", status: "pendente" }] },
      { id: "r-folder", jobId: "cs-3", objeto: "orcamento", versao: "Orçamento v1", status: "aberta", enviadaEm: t(-1, "16:30"), token: "exemplo-folder",
        etapas: [{ ordem: 1, nome: "Dra. Renata", cargo: "Diretora clínica", status: "pendente" }] },
    ],
    orcamentos: [
      { jobId: "lv-7", versao: 1, status: "substituido", enviadoEm: d(-17),
        itens: [{ descricao: "Pacote campanha de verão", quantidade: 1, unidade: "un", valorUnitario: 14100, custoUnitario: 8800 }] },
      { jobId: "lv-7", versao: 2, status: "aprovado", enviadoEm: d(-16), aprovadoEm: d(-16), itens: itensVerao },
      { jobId: "lv-8", versao: 1, status: "rascunho",
        itens: [{ descricao: "Campanha Black Friday", quantidade: 1, unidade: "un", valorUnitario: 15200, custoUnitario: 9600 }] },
      { jobId: "cs-3", versao: 1, status: "enviado", enviadoEm: d(-1),
        itens: [{ descricao: "Criação do folder", quantidade: 1, unidade: "un", valorUnitario: 2600, custoUnitario: 1500 },
                { descricao: "Acompanhamento gráfico", quantidade: 1, unidade: "un", valorUnitario: 1300, custoUnitario: 700 }] },
      { jobId: "af-2", versao: 1, status: "aprovado", enviadoEm: d(-2), aprovadoEm: d(-1),
        itens: [{ descricao: "Campanha plano anual", quantidade: 1, unidade: "un", valorUnitario: 8400, custoUnitario: 5300 }] },
      { jobId: "lv-6", versao: 1, status: "aprovado", enviadoEm: d(-31), aprovadoEm: d(-30),
        itens: [{ descricao: "Dia das crianças", quantidade: 1, unidade: "un", valorUnitario: 4200, custoUnitario: 2500 }] },
    ],
    cobrancas: [
      { id: "c1", clienteId: "loja-verao", jobId: "lv-7", descricao: "Campanha de verão · 50% na aprovação", valor: 6300, vencimento: d(10), status: "emitida" },
      { id: "c2", clienteId: "loja-verao", jobId: "lv-6", descricao: "Dia das crianças", valor: 4200, vencimento: d(-4), status: "paga", pagoEm: d(-2) },
      { id: "c3", clienteId: "moda-rio", descricao: "Fee mensal de setembro", valor: 2400, vencimento: d(-6), status: "atrasada" },
      { id: "c4", clienteId: "moda-rio", descricao: "Fee mensal de outubro", valor: 2400, vencimento: d(-1), status: "atrasada" },
      { id: "c5", clienteId: "cafe-aurora", descricao: "Fee mensal de outubro", valor: 3500, vencimento: d(7), status: "emitida" },
      { id: "c6", clienteId: "clinica-sorriso", descricao: "Fee mensal de novembro", valor: 2900, vencimento: d(12), status: "prevista" },
    ],
    contratos: [
      { clienteId: "cafe-aurora", numero: 1, titulo: "Fee mensal", status: "assinado" },
      { clienteId: "clinica-sorriso", numero: 1, titulo: "Fee mensal", status: "assinado" },
      { clienteId: "moda-rio", numero: 1, titulo: "Fee mensal", status: "enviado" },
    ],
    arquivos: [
      { jobId: "lv-7", pasta: "briefing", nome: "Briefing respondido.pdf", quando: d(-17) },
      { jobId: "lv-7", pasta: "referencias", nome: "Referências de verão (6 imagens)", quando: d(-16) },
      { jobId: "lv-7", pasta: "referencias", nome: "Pinterest da marca", quando: d(-16) },
      { jobId: "lv-7", pasta: "previas", nome: "KV v1", quando: d(-9) },
      { jobId: "lv-7", pasta: "previas", nome: "KV v2", quando: d(-3), emAprovacao: true },
      { jobId: "lv-7", pasta: "orcamentos", nome: "ORC-0001-0007 v1.pdf", quando: d(-17) },
      { jobId: "lv-7", pasta: "orcamentos", nome: "ORC-0001-0007 v2.pdf", quando: d(-16) },
    ],
    valoresHora: [
      { funcao: "Direção de arte", valorHora: 180 },
      { funcao: "Redação", valorHora: 150 },
      { funcao: "Design", valorHora: 140 },
      { funcao: "Atendimento", valorHora: 120 },
    ],
  };
}
