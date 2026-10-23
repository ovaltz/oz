import Link from "next/link";
import { FormSimples } from "@/componentes/FormSimples.tsx";
import { acaoEntrar } from "@/app/acoes-acesso.ts";

export default function Entrar() {
  return (
    <section className="entrada-cartao">
      <h1>Entrar</h1>
      <FormSimples acao={acaoEntrar} botao="Entrar">
        <label className="campo"><span>E-mail</span><input name="email" type="email" autoComplete="email" required autoFocus /></label>
        <label className="campo"><span>Senha</span><input name="senha" type="password" autoComplete="current-password" required /></label>
      </FormSimples>
      <p className="suave" style={{ margin: 0, fontSize: 14 }}>Esqueceu a senha? Peça ao dono da agência um link de nova senha (menu Equipe).</p>
      <p style={{ margin: 0 }}>Agência nova? <Link href="/criar-conta">Criar conta</Link></p>
    </section>
  );
}
