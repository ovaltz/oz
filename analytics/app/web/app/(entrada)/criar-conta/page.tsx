import Link from "next/link";
import { FormSimples } from "@/componentes/FormSimples.tsx";
import { acaoCriarConta } from "@/app/acoes-acesso.ts";
import { SENHA_MIN } from "@/lib/acesso.ts";

export default function CriarConta() {
  return (
    <section className="entrada-cartao">
      <h1>Criar conta da agência</h1>
      <p className="suave" style={{ margin: 0 }}>Você vira o dono da conta e depois convida a equipe.</p>
      <FormSimples acao={acaoCriarConta} botao="Criar conta">
        <label className="campo"><span>Nome da agência</span><input name="agencia" required maxLength={80} autoFocus /></label>
        <label className="campo"><span>Seu nome</span><input name="nome" required maxLength={80} autoComplete="name" /></label>
        <label className="campo"><span>E-mail</span><input name="email" type="email" required autoComplete="email" /></label>
        <label className="campo"><span>Senha <span className="suave">(pelo menos {SENHA_MIN} caracteres)</span></span><input name="senha" type="password" required minLength={SENHA_MIN} autoComplete="new-password" /></label>
        <label className="campo"><span>Repita a senha</span><input name="senha2" type="password" required minLength={SENHA_MIN} autoComplete="new-password" /></label>
      </FormSimples>
      <p style={{ margin: 0 }}>Já tem conta? <Link href="/entrar">Entrar</Link></p>
    </section>
  );
}
