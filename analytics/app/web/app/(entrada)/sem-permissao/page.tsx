import Link from "next/link";

export default function SemPermissao() {
  return (
    <section className="entrada-cartao">
      <h1>Sem permissão</h1>
      <p className="suave" style={{ margin: 0 }}>Seu acesso não permite fazer isso. Fale com o dono da agência.</p>
      <p style={{ margin: 0 }}><Link href="/">Voltar para os clientes</Link></p>
    </section>
  );
}
