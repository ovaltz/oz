"use client";

import Link from "next/link";
import { usePathname } from "next/navigation";

export function Abas({ financeiro, equipe }: { financeiro: boolean; equipe: boolean }) {
  const caminho = usePathname();
  const abas = [
    { href: "/", nome: "Hoje" },
    { href: "/esteira", nome: "Esteira" },
    { href: "/clientes", nome: "Clientes" },
    ...(financeiro ? [{ href: "/financeiro", nome: "Financeiro" }] : []),
    ...(equipe ? [{ href: "/equipe", nome: "Equipe" }] : []),
  ];
  const atual = (href: string) => (href === "/" ? caminho === "/" : caminho.startsWith(href) || (href === "/esteira" && caminho.startsWith("/jobs")));
  return (
    <nav className="abas" aria-label="Telas">
      {abas.map((a) => (
        <Link key={a.href} href={a.href} aria-current={atual(a.href) ? "page" : undefined}>
          {a.nome}
        </Link>
      ))}
    </nav>
  );
}
