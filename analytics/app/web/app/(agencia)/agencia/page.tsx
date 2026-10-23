import { contexto } from "@/lib/contexto.ts";
import { nomeAgencia } from "@/lib/banco.ts";
import { acaoAgencia } from "@/app/acoes.ts";
import { FormLogo } from "@/componentes/FormLogo.tsx";

export const dynamic = "force-dynamic";

export default async function Agencia() {
  const { b, agenciaId } = await contexto("dono");
  const a = await nomeAgencia(b, agenciaId);
  return (
    <main className="pagina">
      <h1>Agência</h1>
      <p className="suave" style={{ margin: 0 }}>O nome e o logo da agência aparecem em todos os relatórios enviados aos clientes.</p>
      <FormLogo acao={acaoAgencia} atual={a.temLogo ? "/logos/agencia" : null}>
        <label className="campo">
          <span>Nome da agência</span>
          <input name="nome" required maxLength={80} defaultValue={a.nome} />
        </label>
      </FormLogo>
    </main>
  );
}
