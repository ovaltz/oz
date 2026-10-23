"use client";

import { useActionState, useState, useTransition } from "react";
import { useRouter } from "next/navigation";
import type { StatusCobranca } from "@oz/agencia-core/modelo";
import { mudarCobranca, registrarCobranca, type Resultado } from "@/app/acoes.ts";

const NOMES: Record<StatusCobranca, string> = { prevista: "prevista", emitida: "emitida", paga: "paga", atrasada: "atrasada", cancelada: "cancelada" };

export function NovaCobranca({ agenciaId, jobs }: { agenciaId: string; jobs: { id: string; nome: string; orcamentoId?: string }[] }) {
  const [r, acao, enviando] = useActionState(registrarCobranca, {} as Resultado);
  const [job, setJob] = useState("");
  const [chave, setChave] = useState(0);
  return (
    <form key={chave} action={async (f) => { await acao(f); setChave((k) => k + 1); }} className="cartao">
      <span className="rotulo">Registrar cobrança</span>
      <input type="hidden" name="agencia" value={agenciaId} />
      <input type="hidden" name="orcamento" value={jobs.find((j) => j.id === job)?.orcamentoId ?? ""} />
      <label className="campo">
        Job (opcional)
        <select name="job" value={job} onChange={(ev) => setJob(ev.target.value)}>
          <option value="">Sem job (ex.: fee mensal)</option>
          {jobs.map((j) => <option key={j.id} value={j.id}>{j.nome}</option>)}
        </select>
      </label>
      <label className="campo">Descrição<input name="descricao" required maxLength={200} placeholder="ex.: 50% na aprovação" /></label>
      <div className="grade">
        <label className="campo">Valor (R$)<input name="valor" required inputMode="decimal" /></label>
        <label className="campo">Vencimento<input name="vencimento" type="date" required /></label>
      </div>
      {r.erro && <p className="erro" role="alert">{r.erro}</p>}
      {r.ok && <span className="bom" style={{ fontSize: 14 }}>Cobrança registrada.</span>}
      <div><button className="botao" disabled={enviando}>{enviando ? "Salvando…" : "Registrar"}</button></div>
      <span className="suave" style={{ fontSize: 13 }}>O app só organiza: o dinheiro entra pelo banco ou sistema de cobrança da agência.</span>
    </form>
  );
}

export function SituacaoCobranca({ id, atual }: { id: string; atual: StatusCobranca }) {
  const router = useRouter();
  const [pendente, iniciar] = useTransition();
  const [erro, setErro] = useState<string>();
  return (
    <span className="linha" style={{ gap: 6 }}>
      <select
        aria-label="Situação da cobrança"
        value={atual}
        disabled={pendente}
        onChange={(ev) => iniciar(async () => { const r = await mudarCobranca(id, ev.target.value as StatusCobranca); setErro(r.erro); router.refresh(); })}
        style={{ background: "var(--fundo)", color: "var(--texto)", border: "1px solid #333", borderRadius: 8, padding: "4px 8px", font: "inherit", fontSize: 14 }}
      >
        {(Object.keys(NOMES) as StatusCobranca[]).map((s) => <option key={s} value={s}>{NOMES[s]}</option>)}
      </select>
      {erro && <span className="ruim" style={{ fontSize: 13 }} role="alert">{erro}</span>}
    </span>
  );
}
