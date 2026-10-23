"use client";

import { useActionState, useState } from "react";
import type { Objetivo } from "@oz/analytics-core/modelo";
import type { ErroCliente } from "@/app/acoes.ts";

const OPCOES: { valor: Objetivo; nome: string; explica: string; meta: string; exemploMeta: string }[] = [
  { valor: "vender", nome: "Vender", explica: "Loja ou e-commerce. Número principal: ROAS.", meta: "ROAS que você quer (cada R$ 1 investido volta quanto)", exemploMeta: "3" },
  { valor: "contatos", nome: "Contatos", explica: "WhatsApp, formulário, ligação. Número principal: custo por contato.", meta: "Custo máximo por contato (R$)", exemploMeta: "15" },
  { valor: "alcance", nome: "Alcance", explica: "Marca e perfil. Número principal: custo por mil pessoas.", meta: "Custo máximo por mil pessoas (R$)", exemploMeta: "10" },
  { valor: "organico", nome: "Orgânico", explica: "Sem anúncio. Número principal: engajamento.", meta: "Engajamento mínimo a cada mil visualizações", exemploMeta: "30" },
];

export interface ValoresCliente { nome: string; objetivo: Objetivo; meta?: number; margem?: number }

export function FormCliente({ acao, valores, botao }: {
  acao: (e: ErroCliente, f: FormData) => Promise<ErroCliente>;
  valores?: ValoresCliente;
  botao: string;
}) {
  const [erro, enviar, enviando] = useActionState(acao, null);
  const [objetivo, setObjetivo] = useState<Objetivo>(valores?.objetivo ?? "vender");
  const atual = OPCOES.find((o) => o.valor === objetivo)!;
  const br = (n?: number) => (n === undefined ? "" : String(n).replace(".", ","));
  // Campos controlados: depois de um erro, o que a pessoa digitou continua lá.
  const [nome, setNome] = useState(valores?.nome ?? "");
  const [meta, setMeta] = useState(br(valores?.meta));
  const [margem, setMargem] = useState(br(valores?.margem === undefined ? undefined : Math.round(valores.margem * 1000) / 10));
  return (
    <form action={enviar} className="formulario">
      <label className="campo">
        <span>Nome do cliente</span>
        <input name="nome" required maxLength={80} value={nome} onChange={(e) => setNome(e.target.value)} placeholder="Ex.: Clínica Sorriso" autoFocus={!valores} />
      </label>

      <fieldset className="campo">
        <legend>Qual é o objetivo dos anúncios?</legend>
        <div className="opcoes">
          {OPCOES.map((o) => (
            <label key={o.valor} className="opcao" data-escolhida={objetivo === o.valor}>
              <input type="radio" name="objetivo" value={o.valor} checked={objetivo === o.valor} onChange={() => setObjetivo(o.valor)} />
              <strong>{o.nome}</strong>
              <span className="suave">{o.explica}</span>
            </label>
          ))}
        </div>
      </fieldset>

      <label className="campo">
        <span>Meta <span className="suave">(opcional) · {atual.meta}</span></span>
        <input name="meta" inputMode="decimal" value={meta} onChange={(e) => setMeta(e.target.value)} placeholder={`Ex.: ${atual.exemploMeta}`} />
        <span className="suave dica">Com meta, o número fica verde quando está dentro e laranja quando está fora. Sem meta, o app só compara com a semana anterior.</span>
      </label>

      {objetivo === "vender" && (
        <label className="campo">
          <span>Margem de lucro do cliente <span className="suave">(opcional, em %)</span></span>
          <input name="margem" inputMode="decimal" value={margem} onChange={(e) => setMargem(e.target.value)} placeholder="Ex.: 40" />
          <span className="suave dica">Do preço de venda, quanto sobra depois do custo do produto. Com ela, o app mostra se os anúncios dão lucro ou prejuízo.</span>
        </label>
      )}

      {erro && <p className="erro" role="alert">{erro}</p>}
      <div><button className="botao" disabled={enviando}>{enviando ? "Salvando…" : botao}</button></div>
    </form>
  );
}
