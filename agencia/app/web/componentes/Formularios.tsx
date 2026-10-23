"use client";

// Formulários que gravam no banco pelas ações do servidor (app/acoes.ts).

import { useActionState, useState, useTransition } from "react";
import { useRouter } from "next/navigation";
import { NOME_STATUS } from "@oz/agencia-core/formato";
import type { StatusJob } from "@oz/agencia-core/modelo";
import { criarAgencia, criarCliente, criarJob, entrarComEmail, mudarStatus, type Resultado } from "@/app/acoes.ts";

const vazio: Resultado = {};

export function Entrar() {
  const [r, acao, enviando] = useActionState(entrarComEmail, vazio);
  if (r.ok) {
    return (
      <div className="alerta ok">
        <strong>Pronto. Abra o seu e-mail.</strong>
        <span style={{ fontSize: 14 }}>Mandamos um link para entrar. Abra o link neste mesmo navegador. Se não chegar em 2 minutos, olhe o spam.</span>
      </div>
    );
  }
  return (
    <form action={acao} className="linha" style={{ flexDirection: "column", alignItems: "stretch", gap: 12 }}>
      <label className="campo">
        Seu e-mail
        <input name="email" type="email" autoComplete="email" required placeholder="voce@agencia.com.br" />
      </label>
      {r.erro && <p className="erro" role="alert">{r.erro}</p>}
      <button className="botao" disabled={enviando}>{enviando ? "Mandando…" : "Mandar link para entrar"}</button>
      <span className="suave" style={{ fontSize: 13 }}>Sem senha: a gente manda um link para o seu e-mail.</span>
    </form>
  );
}

export function ComecarAgencia() {
  const [r, acao, enviando] = useActionState(criarAgencia, vazio);
  return (
    <form action={acao} className="linha" style={{ flexDirection: "column", alignItems: "stretch", gap: 12 }}>
      <label className="campo">Nome da agência<input name="agencia" required maxLength={120} /></label>
      <label className="campo">Seu nome<input name="nome" required maxLength={120} /></label>
      {r.erro && <p className="erro" role="alert">{r.erro}</p>}
      <button className="botao" disabled={enviando}>{enviando ? "Criando…" : "Criar agência"}</button>
      <span className="suave" style={{ fontSize: 13 }}>Você vira o Dono. Depois dá para convidar a equipe.</span>
    </form>
  );
}

export function NovoCliente({ agenciaId, proximo }: { agenciaId: string; proximo: string }) {
  const [r, acao, enviando] = useActionState(criarCliente, vazio);
  const [chave, setChave] = useState(0);
  return (
    <form key={chave} action={async (f) => { await acao(f); setChave((k) => k + 1); }} className="cartao">
      <span className="rotulo">Novo cliente · recebe o número {proximo}</span>
      <input type="hidden" name="agencia" value={agenciaId} />
      <label className="campo">Nome<input name="nome" required maxLength={160} /></label>
      <div className="grade">
        <label className="campo">Contato<input name="contato_nome" maxLength={120} /></label>
        <label className="campo">E-mail<input name="contato_email" type="email" maxLength={200} /></label>
        <label className="campo">Telefone<input name="contato_telefone" maxLength={40} /></label>
      </div>
      {r.erro && <p className="erro" role="alert">{r.erro}</p>}
      {r.ok && <span className="bom" style={{ fontSize: 14 }}>Cliente criado.</span>}
      <div><button className="botao" disabled={enviando}>{enviando ? "Salvando…" : "Criar cliente"}</button></div>
    </form>
  );
}

export function NovoJob({ clientes }: { clientes: { id: string; nome: string; codigo: string }[] }) {
  const [r, acao, enviando] = useActionState(criarJob, vazio);
  return (
    <form action={acao} className="cartao" style={{ maxWidth: 640 }}>
      <label className="campo">
        Cliente
        <select name="cliente" required defaultValue="">
          <option value="" disabled>Escolha</option>
          {clientes.map((c) => <option key={c.id} value={c.id}>{c.codigo} · {c.nome}</option>)}
        </select>
      </label>
      <label className="campo">Nome da campanha<input name="campanha" required maxLength={160} /></label>
      <label className="campo">Briefing curto<textarea name="descricao" rows={3} /></label>
      <label className="campo">Entrega prevista<input name="entrega" type="date" /></label>
      {r.erro && <p className="erro" role="alert">{r.erro}</p>}
      <div><button className="botao" disabled={enviando}>{enviando ? "Criando…" : "Criar job"}</button></div>
      <span className="suave" style={{ fontSize: 13 }}>O número do job é dado pelo sistema e nunca muda.</span>
    </form>
  );
}

const ORDEM: StatusJob[] = ["entrada", "briefing", "producao", "aprovacao", "ajustes", "entregue", "cancelado"];

export function MudarStatus({ jobId, atual }: { jobId: string; atual: StatusJob }) {
  const router = useRouter();
  const [pendente, iniciar] = useTransition();
  const [erro, setErro] = useState<string>();
  return (
    <label className="ver-como">
      Etapa
      <select
        value={atual}
        disabled={pendente}
        onChange={(ev) => {
          const novo = ev.target.value as StatusJob;
          iniciar(async () => {
            const r = await mudarStatus(jobId, novo);
            setErro(r.erro);
            router.refresh();
          });
        }}
      >
        {ORDEM.map((s) => <option key={s} value={s}>{NOME_STATUS[s]}</option>)}
      </select>
      {erro && <span className="ruim" role="alert">{erro}</span>}
    </label>
  );
}
