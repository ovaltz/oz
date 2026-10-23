import Link from "next/link";
import type { Metadata } from "next";
import { FormSimples } from "@/componentes/FormSimples.tsx";
import { acaoUsarConvite } from "@/app/acoes-acesso.ts";
import { banco } from "@/lib/banco.ts";
import { lerConvite, NOME_PAPEL, SENHA_MIN } from "@/lib/acesso.ts";

export const dynamic = "force-dynamic";
export const metadata: Metadata = { robots: { index: false, follow: false }, referrer: "no-referrer" };

export default async function Convite({ params }: { params: Promise<{ codigo: string }> }) {
  const { codigo } = await params;
  const c = await lerConvite(await banco(), codigo);
  if (!c) {
    return (
      <section className="entrada-cartao">
        <h1>Link inválido ou vencido</h1>
        <p className="suave" style={{ margin: 0 }}>Os links valem 7 dias e só uma vez. Peça um novo ao dono da agência.</p>
        <p style={{ margin: 0 }}><Link href="/entrar">Ir para Entrar</Link></p>
      </section>
    );
  }
  const senha = (
    <>
      <label className="campo"><span>{c.tipo === "senha" ? "Nova senha" : "Senha"} <span className="suave">(pelo menos {SENHA_MIN} caracteres)</span></span><input name="senha" type="password" required minLength={SENHA_MIN} autoComplete="new-password" /></label>
      <label className="campo"><span>Repita a senha</span><input name="senha2" type="password" required minLength={SENHA_MIN} autoComplete="new-password" /></label>
    </>
  );
  return (
    <section className="entrada-cartao">
      {c.tipo === "senha" ? (
        <>
          <h1>Nova senha</h1>
          <p className="suave" style={{ margin: 0 }}>{c.usuario?.nome} · {c.usuario?.email} · {c.agencia}</p>
          <FormSimples acao={acaoUsarConvite.bind(null, codigo)} botao="Salvar e entrar">{senha}</FormSimples>
        </>
      ) : (
        <>
          <h1>Entrar na equipe de {c.agencia}</h1>
          <p className="suave" style={{ margin: 0 }}>Acesso: {NOME_PAPEL[c.papel ?? "ve"]}.</p>
          <FormSimples acao={acaoUsarConvite.bind(null, codigo)} botao="Criar meu acesso">
            <label className="campo"><span>Seu nome</span><input name="nome" required maxLength={80} autoComplete="name" autoFocus /></label>
            <label className="campo"><span>E-mail</span><input name="email" type="email" required autoComplete="email" /></label>
            {senha}
          </FormSimples>
        </>
      )}
    </section>
  );
}
