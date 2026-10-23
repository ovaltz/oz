import type { Metadata } from "next";
import { redirect } from "next/navigation";
import { sair } from "@/app/acoes.ts";
import { ComecarAgencia } from "@/componentes/Formularios.tsx";
import { carregarEspaco } from "@/lib/dados.ts";
import { usuario } from "@/lib/sessao.ts";

export const dynamic = "force-dynamic";
export const metadata: Metadata = { title: "Começar · oz agência" };

export default async function Comecar() {
  const u = await usuario();
  if (!u) redirect("/entrar");
  if (await carregarEspaco(u.sb, u.user.id)) redirect("/");
  return (
    <main className="pagina" style={{ maxWidth: 520, minHeight: "100vh", justifyContent: "center" }}>
      <span className="rotulo">{u.user.email}</span>
      <h1>Vamos criar a sua agência.</h1>
      <div className="cartao"><ComecarAgencia /></div>
      <p className="suave" style={{ fontSize: 14, margin: 0 }}>
        Foi convidado por uma agência e caiu aqui? Peça para quem convidou conferir o seu e-mail ou a data do seu acesso.
      </p>
      <form action={sair}><button className="botao-linha">Sair</button></form>
    </main>
  );
}
