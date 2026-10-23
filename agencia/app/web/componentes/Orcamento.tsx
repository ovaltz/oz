"use client";

import { useState, useTransition } from "react";
import { useRouter } from "next/navigation";
import { reais } from "@oz/agencia-core/formato";
import { porHoras, total } from "@oz/agencia-core/preco";
import { adicionarItens, criarOrcamento, removerItem, salvarCondicoes, type Resultado } from "@/app/acoes.ts";

function useAcao() {
  const router = useRouter();
  const [pendente, iniciar] = useTransition();
  const [erro, setErro] = useState<string>();
  const rodar = (f: () => Promise<Resultado>, depois?: () => void) =>
    iniciar(async () => {
      const r = await f();
      setErro(r.erro);
      if (r.ok) depois?.();
      router.refresh();
    });
  return { pendente, erro, rodar };
}

const numero = (s: string) => Number(s.replace(/\./g, "").replace(",", "."));

export function CriarOrcamento({ jobId, texto }: { jobId: string; texto: string }) {
  const a = useAcao();
  return (
    <span className="linha">
      <button className="botao" disabled={a.pendente} onClick={() => a.rodar(() => criarOrcamento(jobId))}>{texto}</button>
      {a.erro && <span className="ruim" role="alert">{a.erro}</span>}
    </span>
  );
}

export function RemoverItem({ itemId, jobId }: { itemId: string; jobId: string }) {
  const a = useAcao();
  return (
    <button className="botao-linha pequeno" disabled={a.pendente} onClick={() => a.rodar(() => removerItem(itemId, jobId))} aria-label="Tirar item">
      Tirar
    </button>
  );
}

export function NovoItem({ orcamentoId, jobId, comCusto }: { orcamentoId: string; jobId: string; comCusto: boolean }) {
  const a = useAcao();
  const [f, setF] = useState({ descricao: "", quantidade: "1", unidade: "un", valor: "", custo: "" });
  const set = (k: keyof typeof f) => (ev: React.ChangeEvent<HTMLInputElement>) => setF({ ...f, [k]: ev.target.value });
  return (
    <form
      className="cartao"
      onSubmit={(ev) => {
        ev.preventDefault();
        a.rodar(
          () => adicionarItens(orcamentoId, jobId, [{
            descricao: f.descricao, quantidade: numero(f.quantidade), unidade: f.unidade, valorUnitario: numero(f.valor),
            custoUnitario: comCusto && f.custo ? numero(f.custo) : undefined,
          }]),
          () => setF({ descricao: "", quantidade: "1", unidade: "un", valor: "", custo: "" }),
        );
      }}
    >
      <span className="rotulo">Novo item</span>
      <label className="campo">Descrição<input value={f.descricao} onChange={set("descricao")} required maxLength={300} /></label>
      <div className="grade">
        <label className="campo">Quantidade<input value={f.quantidade} onChange={set("quantidade")} inputMode="decimal" required /></label>
        <label className="campo">Unidade<input value={f.unidade} onChange={set("unidade")} maxLength={20} /></label>
        <label className="campo">Valor unitário (R$)<input value={f.valor} onChange={set("valor")} inputMode="decimal" required /></label>
        {comCusto && <label className="campo">Custo interno (R$)<input value={f.custo} onChange={set("custo")} inputMode="decimal" /></label>}
      </div>
      {a.erro && <p className="erro" role="alert">{a.erro}</p>}
      <div><button className="botao" disabled={a.pendente}>{a.pendente ? "Salvando…" : "Adicionar"}</button></div>
    </form>
  );
}

export function PorHoras({ orcamentoId, jobId, valoresHora }: { orcamentoId: string; jobId: string; valoresHora: { funcao: string; valorHora: number }[] }) {
  const a = useAcao();
  const inicial = valoresHora.length ? valoresHora : [{ funcao: "Criação", valorHora: 0 }];
  const [linhas, setLinhas] = useState(inicial.map((v) => ({ funcao: v.funcao, valorHora: String(v.valorHora || ""), horas: "" })));
  const itens = porHoras(linhas.map((l) => ({ funcao: l.funcao, horas: numero(l.horas) || 0, valorHora: numero(l.valorHora) || 0 })));
  return (
    <div className="cartao">
      <span className="rotulo">Calcular por horas</span>
      {linhas.map((l, i) => (
        <div key={i} className="linha" style={{ flexWrap: "wrap" }}>
          <input aria-label="Função" value={l.funcao} onChange={(ev) => setLinhas(linhas.map((x, n) => (n === i ? { ...x, funcao: ev.target.value } : x)))} style={{ flex: "2 1 140px" }} />
          <input aria-label="Valor da hora" placeholder="R$/h" inputMode="decimal" value={l.valorHora} onChange={(ev) => setLinhas(linhas.map((x, n) => (n === i ? { ...x, valorHora: ev.target.value } : x)))} style={{ width: 90 }} />
          <input aria-label="Horas" placeholder="horas" inputMode="decimal" value={l.horas} onChange={(ev) => setLinhas(linhas.map((x, n) => (n === i ? { ...x, horas: ev.target.value } : x)))} style={{ width: 80 }} />
        </div>
      ))}
      <div><button type="button" className="botao-linha pequeno" onClick={() => setLinhas([...linhas, { funcao: "", valorHora: "", horas: "" }])}>+ Função</button></div>
      <div className="entre" style={{ borderTop: "1px solid var(--borda)", paddingTop: 10 }}><strong>Total</strong><strong>{reais(total(itens))}</strong></div>
      {a.erro && <p className="erro" role="alert">{a.erro}</p>}
      <div>
        <button className="botao" disabled={a.pendente || itens.length === 0} onClick={() => a.rodar(() => adicionarItens(orcamentoId, jobId, itens.map((i) => ({ ...i, origem: "horas" as const }))))}>
          Pôr no orçamento
        </button>
      </div>
    </div>
  );
}

export function Condicoes({ orcamentoId, jobId, validade, condicoes }: { orcamentoId: string; jobId: string; validade?: string; condicoes?: string }) {
  const a = useAcao();
  const [v, setV] = useState(validade ?? "");
  const [c, setC] = useState(condicoes ?? "");
  const [salvo, setSalvo] = useState(false);
  return (
    <form className="cartao" onSubmit={(ev) => { ev.preventDefault(); a.rodar(() => salvarCondicoes(orcamentoId, jobId, v, c), () => setSalvo(true)); }}>
      <span className="rotulo">Condições</span>
      <label className="campo">Válido até<input type="date" value={v} onChange={(ev) => { setV(ev.target.value); setSalvo(false); }} /></label>
      <label className="campo">Pagamento<textarea rows={2} value={c} onChange={(ev) => { setC(ev.target.value); setSalvo(false); }} placeholder="ex.: 50% na aprovação, 50% na entrega" /></label>
      {a.erro && <p className="erro" role="alert">{a.erro}</p>}
      <div className="linha"><button className="botao-linha pequeno" disabled={a.pendente}>Salvar condições</button>{salvo && <span className="bom">Salvo.</span>}</div>
    </form>
  );
}
