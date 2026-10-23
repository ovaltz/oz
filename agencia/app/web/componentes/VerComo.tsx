"use client";

import { useRouter } from "next/navigation";

// Troca a pessoa da agência de exemplo, para conferir o que cada perfil enxerga.
export function VerComo({ atual, opcoes }: { atual: string; opcoes: { id: string; nome: string }[] }) {
  const router = useRouter();
  return (
    <label className="ver-como">
      Ver como
      <select
        value={atual}
        onChange={(ev) => {
          document.cookie = `oz-como=${ev.target.value}; path=/; max-age=31536000; samesite=lax`;
          router.refresh();
        }}
      >
        {opcoes.map((o) => (
          <option key={o.id} value={o.id}>
            {o.nome}
          </option>
        ))}
      </select>
    </label>
  );
}
