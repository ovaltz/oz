"use client";

import { useState, useTransition } from "react";
import { useRouter } from "next/navigation";
import { alterarData } from "@/app/acoes.ts";
import { NOME_CAMPO, NOME_CULPA, NOME_ETIQUETA, dataCurta } from "@oz/agencia-core/formato";
import { validarMudancaData } from "@oz/agencia-core/prazos";
import type { CampoData, Culpa, Etiqueta } from "@oz/agencia-core/modelo";

const CULPAS: Culpa[] = ["cliente", "agencia", "externo"];
const ETIQUETAS: Etiqueta[] = ["briefing", "ajustes", "aprovacao", "material", "producao", "terceiros"];

/** Com jobId grava no banco; sem ele (agência de exemplo) só mostra o resultado. */
export function MudarData({ datas, jobId }: { datas: Partial<Record<CampoData, string>>; jobId?: string }) {
  const router = useRouter();
  const [salvando, iniciar] = useTransition();
  const [erroBanco, setErroBanco] = useState<string>();
  const [campo, setCampo] = useState<CampoData>("entregaPrevista");
  const [depois, setDepois] = useState("");
  const [motivo, setMotivo] = useState("");
  const [culpa, setCulpa] = useState<Culpa>();
  const [etiqueta, setEtiqueta] = useState<Etiqueta>();
  const [tentou, setTentou] = useState(false);
  const [salvo, setSalvo] = useState<string>();

  const antes = datas[campo];
  const ehMudanca = !!antes && !!depois && antes !== depois;
  const erros = validarMudancaData({ campo, antes, depois, motivo, culpa, etiqueta });

  return (
    <form
      className="cartao laranja"
      onSubmit={(ev) => {
        ev.preventDefault();
        setTentou(true);
        if (erros.length > 0) return;
        const feito = `${NOME_CAMPO[campo]} → ${dataCurta(depois)}`;
        if (!jobId) return setSalvo(`${feito}. (Exemplo: não grava no banco.)`);
        iniciar(async () => {
          const r = await alterarData({ jobId, campo, antes, depois, motivo, culpa, etiqueta });
          setErroBanco(r.erro);
          if (r.ok) {
            setSalvo(`${feito}. Salvo no histórico.`);
            setDepois(""); setMotivo(""); setCulpa(undefined); setEtiqueta(undefined); setTentou(false);
            router.refresh();
          }
        });
      }}
    >
      <span className="rotulo ruim">Mudar uma data</span>
      <label className="campo">
        Qual data
        <select value={campo} onChange={(ev) => { setCampo(ev.target.value as CampoData); setSalvo(undefined); }}>
          {(Object.keys(NOME_CAMPO) as CampoData[]).map((c) => (
            <option key={c} value={c}>
              {NOME_CAMPO[c]} {datas[c] ? `(hoje: ${dataCurta(datas[c]!)})` : "(vazia)"}
            </option>
          ))}
        </select>
      </label>
      <label className="campo">
        Nova data
        <input type="date" value={depois} onChange={(ev) => { setDepois(ev.target.value); setSalvo(undefined); }} />
      </label>

      {ehMudanca && (
        <>
          <label className="campo">
            Motivo (só a equipe vê)
            <textarea rows={2} value={motivo} onChange={(ev) => setMotivo(ev.target.value)} />
          </label>
          <div className="campo" role="group" aria-label="De quem foi">
            De quem foi?
            <div className="linha">
              {CULPAS.map((c) => (
                <button type="button" key={c} className="botao-linha pequeno" aria-pressed={culpa === c} onClick={() => setCulpa(c)}>
                  {NOME_CULPA[c][0].toUpperCase() + NOME_CULPA[c].slice(1)}
                </button>
              ))}
            </div>
          </div>
          {campo !== "chegada" && (
            <div className="campo" role="group" aria-label="Etiqueta que o cliente vê">
              Etiqueta que o cliente vê
              <div className="linha">
                {ETIQUETAS.map((t) => (
                  <button type="button" key={t} className="botao-linha pequeno" aria-pressed={etiqueta === t} onClick={() => setEtiqueta(t)}>
                    {NOME_ETIQUETA[t][0].toUpperCase() + NOME_ETIQUETA[t].slice(1)}
                  </button>
                ))}
              </div>
              <span className="suave" style={{ fontSize: 12 }}>
                O cliente vê “{NOME_CAMPO[campo]} mudou para {dataCurta(depois)}{etiqueta ? ` · ${NOME_ETIQUETA[etiqueta]}` : ""}”. Motivo e culpa ficam aqui dentro.
              </span>
            </div>
          )}
        </>
      )}

      {tentou && erros.length > 0 && (
        <ul className="erro">
          {erros.map((x) => <li key={x}>{x}</li>)}
        </ul>
      )}
      {erroBanco && <p className="erro" role="alert">{erroBanco}</p>}
      {salvo && <span className="bom" style={{ fontSize: 14 }}>Pronto: {salvo}</span>}
      <button className="botao" disabled={salvando}>{salvando ? "Salvando…" : "Salvar no histórico"}</button>
    </form>
  );
}
