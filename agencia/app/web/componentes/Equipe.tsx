"use client";

import { useActionState, useState, useTransition } from "react";
import { useRouter } from "next/navigation";
import { NOME_PERFIL } from "@oz/agencia-core/formato";
import type { Perfil } from "@oz/agencia-core/modelo";
import { cancelarConvite, convidar, desativarMembro, escalar, tirarDoJob, type Resultado } from "@/app/acoes.ts";

const PERFIS: { id: Perfil; explica: string }[] = [
  { id: "atendimento", explica: "clientes, jobs, orçamentos e prazos; não vê margem" },
  { id: "financeiro", explica: "orçamentos, contratos e cobranças" },
  { id: "criacao", explica: "só os jobs em que está, sem valores" },
  { id: "freelancer", explica: "como Criação, com data de fim do acesso" },
  { id: "dono", explica: "tudo, inclusive margem e equipe" },
];

/** Botão que chama uma ação e mostra o erro, se houver. */
function useAcao() {
  const router = useRouter();
  const [pendente, iniciar] = useTransition();
  const [erro, setErro] = useState<string>();
  const rodar = (f: () => Promise<Resultado>) =>
    iniciar(async () => {
      const r = await f();
      setErro(r.erro);
      router.refresh();
    });
  return { pendente, erro, rodar };
}

export function Convidar({ agenciaId }: { agenciaId: string }) {
  const [r, acao, enviando] = useActionState(convidar, {} as Resultado);
  const [perfil, setPerfil] = useState<Perfil>("atendimento");
  const [chave, setChave] = useState(0);
  return (
    <form key={chave} action={async (f) => { await acao(f); setChave((k) => k + 1); }} className="cartao">
      <span className="rotulo">Convidar alguém</span>
      <input type="hidden" name="agencia" value={agenciaId} />
      <div className="grade">
        <label className="campo">Nome<input name="nome" required maxLength={120} /></label>
        <label className="campo">E-mail<input name="email" type="email" required maxLength={200} /></label>
      </div>
      <label className="campo">
        Perfil
        <select name="perfil" value={perfil} onChange={(ev) => setPerfil(ev.target.value as Perfil)}>
          {PERFIS.map((p) => <option key={p.id} value={p.id}>{NOME_PERFIL[p.id]} · {p.explica}</option>)}
        </select>
      </label>
      {perfil === "freelancer" && <label className="campo">Acesso até<input name="acesso_ate" type="date" required /></label>}
      {r.erro && <p className="erro" role="alert">{r.erro}</p>}
      {r.ok && <span className="bom" style={{ fontSize: 14 }}>Convite criado. Avise a pessoa para entrar no site com esse e-mail.</span>}
      <div><button className="botao" disabled={enviando}>{enviando ? "Salvando…" : "Convidar"}</button></div>
      <span className="suave" style={{ fontSize: 13 }}>A pessoa entra pelo link no e-mail, como você, e já cai na agência com esse perfil.</span>
    </form>
  );
}

export function CancelarConvite({ id }: { id: string }) {
  const a = useAcao();
  return (
    <span className="linha">
      <button className="botao-linha pequeno" disabled={a.pendente} onClick={() => a.rodar(() => cancelarConvite(id))}>Cancelar</button>
      {a.erro && <span className="ruim">{a.erro}</span>}
    </span>
  );
}

export function Desativar({ agenciaId, userId, nome }: { agenciaId: string; userId: string; nome: string }) {
  const a = useAcao();
  return (
    <span className="linha">
      <button
        className="botao-linha pequeno"
        disabled={a.pendente}
        onClick={() => confirm(`Tirar ${nome} da agência? O histórico dessa pessoa continua guardado.`) && a.rodar(() => desativarMembro(agenciaId, userId))}
      >
        Tirar da agência
      </button>
      {a.erro && <span className="ruim">{a.erro}</span>}
    </span>
  );
}

export function EquipeDoJob({ jobId, naEquipe, disponiveis }: {
  jobId: string; naEquipe: { id: string; nome: string; papel: string }[]; disponiveis: { id: string; nome: string }[];
}) {
  const a = useAcao();
  return (
    <>
      {naEquipe.map((m) => (
        <div key={m.id} className="entre" style={{ fontSize: 14, alignItems: "center" }}>
          <span>{m.nome} <span className="suave">· {m.papel}</span></span>
          <button className="botao-linha pequeno" disabled={a.pendente} onClick={() => a.rodar(() => tirarDoJob(jobId, m.id))} aria-label={`Tirar ${m.nome} do job`}>Tirar</button>
        </div>
      ))}
      {disponiveis.length > 0 && (
        <label className="campo">
          Escalar
          <select value="" disabled={a.pendente} onChange={(ev) => ev.target.value && a.rodar(() => escalar(jobId, ev.target.value))}>
            <option value="">Escolha uma pessoa</option>
            {disponiveis.map((m) => <option key={m.id} value={m.id}>{m.nome}</option>)}
          </select>
        </label>
      )}
      {a.erro && <span className="ruim" role="alert">{a.erro}</span>}
    </>
  );
}
