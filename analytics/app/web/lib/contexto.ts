import "server-only";
import { banco, agenciaPadrao } from "./banco.ts";
import { hojeIso, semearExemplo } from "./demo.ts";

// Banco + agência de quem está usando. Até o login existir, é a agência padrão.
export async function contexto() {
  const b = await banco();
  const agenciaId = await agenciaPadrao(b);
  await semearExemplo(b, agenciaId, hojeIso());
  return { b, agenciaId };
}
