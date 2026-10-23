"use client";

import { useState } from "react";
import { reais } from "@oz/agencia-core/formato";
import { faixaHistorico, porHoras, total } from "@oz/agencia-core/preco";

export function Calculadora({ valoresHora, historico }: { valoresHora: { funcao: string; valorHora: number }[]; historico: number[] }) {
  const [horas, setHoras] = useState<Record<string, number>>({ "Direção de arte": 24, Redação: 10, Design: 40, Atendimento: 12 });
  const itens = porHoras(valoresHora.map((v) => ({ ...v, horas: horas[v.funcao] ?? 0 })));
  const faixa = faixaHistorico(historico);

  return (
    <div className="cartao">
      <span className="rotulo">Calcular preço por horas</span>
      {valoresHora.map((v) => (
        <label key={v.funcao} className="campo" style={{ flexDirection: "row", alignItems: "center", justifyContent: "space-between" }}>
          <span>{v.funcao} · {reais(v.valorHora)}/h</span>
          <input
            type="number"
            min={0}
            value={horas[v.funcao] ?? 0}
            onChange={(ev) => setHoras({ ...horas, [v.funcao]: Math.max(0, Number(ev.target.value) || 0) })}
            style={{ width: 90, textAlign: "right" }}
            aria-label={`Horas de ${v.funcao}`}
          />
        </label>
      ))}
      <div className="entre" style={{ borderTop: "1px solid var(--borda)", paddingTop: 10, fontSize: 16 }}>
        <strong>Total</strong>
        <strong>{reais(total(itens))}</strong>
      </div>
      {faixa && (
        <span className="suave" style={{ fontSize: 14 }}>
          Orçamentos já aprovados ficaram entre {reais(faixa.min)} e {reais(faixa.max)}.
        </span>
      )}
      <span className="suave" style={{ fontSize: 13 }}>Também dá para montar pela tabela de serviços ou copiar um job parecido (chega com o banco).</span>
    </div>
  );
}
