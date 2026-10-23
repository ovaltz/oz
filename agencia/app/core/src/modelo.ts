// Tipos do app, no mesmo formato das tabelas do banco (agencia/banco/migracoes).
// Datas sem hora: "AAAA-MM-DD". Data com hora: "AAAA-MM-DDTHH:MM".

export type Perfil = "dono" | "atendimento" | "financeiro" | "criacao" | "freelancer";
export type StatusJob = "entrada" | "briefing" | "producao" | "aprovacao" | "ajustes" | "entregue" | "cancelado";
export type Culpa = "cliente" | "agencia" | "externo";
export type Etiqueta = "briefing" | "ajustes" | "aprovacao" | "material" | "producao" | "terceiros";
export type CampoData = "chegada" | "inicioPrevisto" | "inicioReal" | "entregaPrevista" | "entregaReal";
export type StatusOrcamento = "rascunho" | "enviado" | "aprovado" | "recusado" | "substituido";
export type StatusCobranca = "prevista" | "emitida" | "paga" | "atrasada" | "cancelada";
export type StatusContrato = "rascunho" | "enviado" | "assinado" | "encerrado" | "cancelado";
export type Pasta = "briefing" | "referencias" | "previas" | "entregas" | "orcamentos";

export interface Agencia {
  nome: string;
  cor: string;
  endereco: string;
  email: string;
  plano: "basico" | "essencial" | "pro";
}

export interface Membro {
  id: string;
  nome: string;
  perfil: Perfil;
  papel: string;
  acessoAte?: string;
}

export interface Cliente {
  id: string;
  numero: number;
  nome: string;
  driveConectado: boolean;
  analytics: boolean;
}

export interface Job {
  id: string;
  clienteId: string;
  numero: number;
  campanha: string;
  descricao: string;
  status: StatusJob;
  equipe: string[];
  chegada: string;
  inicioPrevisto?: string;
  inicioReal?: string;
  entregaPrevista?: string;
  entregaReal?: string;
  /** O que o job espera do cliente agora (briefing, material...), e desde quando. */
  esperandoCliente?: { oque: string; desde: string };
}

export interface Evento {
  jobId: string;
  quando: string;
  autor: string;
  texto: string;
  /** Só para mudança de data. A etiqueta falta na chegada, que o cliente não vê. */
  data?: { campo: CampoData; antes: string; depois: string; motivo: string; culpa: Culpa; etiqueta?: Etiqueta };
  visivelCliente: boolean;
}

export interface Etapa {
  ordem: number;
  nome: string;
  cargo: string;
  status: "pendente" | "aprovada" | "recusada";
  decididoEm?: string;
  ip?: string;
  navegador?: string;
  comentario?: string;
}

export interface Rodada {
  id: string;
  jobId: string;
  orcamentoId?: string;
  objeto: "briefing" | "previa" | "orcamento" | "entrega";
  versao: string;
  status: "aberta" | "aprovada" | "recusada" | "cancelada";
  enviadaEm: string;
  /** Só existe na agência de exemplo: no banco fica só o hash do link. */
  token: string;
  etapas: Etapa[];
}

export interface ItemOrcamento {
  id?: string;
  descricao: string;
  quantidade: number;
  unidade: string;
  valorUnitario: number;
  /** Custo interno: só Dono e Financeiro veem. */
  custoUnitario?: number;
}

export interface Orcamento {
  id?: string;
  jobId: string;
  versao: number;
  status: StatusOrcamento;
  itens: ItemOrcamento[];
  validade?: string;
  condicoesPagamento?: string;
  enviadoEm?: string;
  aprovadoEm?: string;
}

export interface Cobranca {
  id: string;
  clienteId: string;
  jobId?: string;
  orcamentoId?: string;
  descricao: string;
  valor: number;
  vencimento: string;
  status: StatusCobranca;
  pagoEm?: string;
}

export interface Contrato {
  clienteId: string;
  numero: number;
  titulo: string;
  status: StatusContrato;
}

export interface Arquivo {
  jobId: string;
  pasta: Pasta;
  nome: string;
  quando: string;
  emAprovacao?: boolean;
}

export interface ValorHora {
  funcao: string;
  valorHora: number;
}

export interface Espaco {
  agencia: Agencia;
  membros: Membro[];
  clientes: Cliente[];
  jobs: Job[];
  eventos: Evento[];
  rodadas: Rodada[];
  orcamentos: Orcamento[];
  cobrancas: Cobranca[];
  contratos: Contrato[];
  arquivos: Arquivo[];
  valoresHora: ValorHora[];
}
