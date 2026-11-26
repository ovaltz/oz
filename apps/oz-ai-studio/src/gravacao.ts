// Mensagem de voz do chat: grava pelo microfone e transforma em WAV (PCM 16 bits, mono).
// O WAV vai ao motor para virar texto, ou vira um bloco de áudio (amostra de voz para imitar).

/** WAV PCM 16 bits mono a partir de amostras -1..1. */
export function wavDeAmostras(amostras: Float32Array, taxa: number): Uint8Array<ArrayBuffer> {
  const dados = amostras.length * 2;
  const buf = new ArrayBuffer(44 + dados);
  const v = new DataView(buf);
  const texto = (o: number, s: string) => [...s].forEach((c, i) => v.setUint8(o + i, c.charCodeAt(0)));
  texto(0, "RIFF");
  v.setUint32(4, 36 + dados, true);
  texto(8, "WAVEfmt ");
  v.setUint32(16, 16, true);
  v.setUint16(20, 1, true);
  v.setUint16(22, 1, true);
  v.setUint32(24, taxa, true);
  v.setUint32(28, taxa * 2, true);
  v.setUint16(32, 2, true);
  v.setUint16(34, 16, true);
  texto(36, "data");
  v.setUint32(40, dados, true);
  for (let i = 0; i < amostras.length; i++) {
    const s = Math.max(-1, Math.min(1, amostras[i]));
    v.setInt16(44 + i * 2, s < 0 ? s * 0x8000 : s * 0x7fff, true);
  }
  return new Uint8Array(buf);
}

/** Junta os canais num só (média). */
export function paraMono(canais: Float32Array[]): Float32Array {
  if (canais.length === 1) return canais[0];
  const n = Math.min(...canais.map((c) => c.length));
  const saida = new Float32Array(n);
  for (let i = 0; i < n; i++) {
    let s = 0;
    for (const c of canais) s += c[i];
    saida[i] = s / canais.length;
  }
  return saida;
}

/** Nome do arquivo da amostra de voz ("Minha voz 26-11 14h05.wav"). */
export function nomeDaAmostra(d = new Date()): string {
  const dois = (n: number) => String(n).padStart(2, "0");
  return `Minha voz ${dois(d.getDate())}-${dois(d.getMonth() + 1)} ${dois(d.getHours())}h${dois(d.getMinutes())}.wav`;
}

/** Mensagem clara para cada falha do microfone. */
export function erroDoMicrofone(e: unknown): string {
  const nome = (e as { name?: string })?.name ?? "";
  if (nome === "NotAllowedError" || nome === "SecurityError") return "O microfone foi bloqueado. Libere o microfone para o OZ AI Studio nas configurações de privacidade do Windows.";
  if (nome === "NotFoundError" || nome === "OverconstrainedError") return "Não achei nenhum microfone ligado.";
  if (nome === "NotReadableError") return "O microfone está sendo usado por outro programa.";
  return `Não consegui usar o microfone (${String((e as Error)?.message ?? e)}).`;
}

/** Gravação em andamento: `parar()` devolve o WAV (taxa original do microfone, mono). */
export interface Gravacao {
  parar: () => Promise<Uint8Array<ArrayBuffer>>;
  cancelar: () => void;
}

/** Começa a gravar. Lança erro com mensagem clara se o microfone não estiver disponível. */
export async function gravar(): Promise<Gravacao> {
  if (!navigator.mediaDevices?.getUserMedia || typeof MediaRecorder === "undefined") throw new Error("Este computador não deixa gravar áudio aqui.");
  let fluxo: MediaStream;
  try {
    fluxo = await navigator.mediaDevices.getUserMedia({ audio: { echoCancellation: true, noiseSuppression: true } });
  } catch (e) {
    throw new Error(erroDoMicrofone(e));
  }
  const pedacos: Blob[] = [];
  const rec = new MediaRecorder(fluxo);
  rec.ondataavailable = (e) => {
    if (e.data.size > 0) pedacos.push(e.data);
  };
  rec.start(250);
  const desligar = () => fluxo.getTracks().forEach((t) => t.stop());
  return {
    cancelar: () => {
      if (rec.state !== "inactive") rec.stop();
      desligar();
    },
    parar: () =>
      new Promise<Uint8Array<ArrayBuffer>>((ok, falha) => {
        rec.onstop = async () => {
          desligar();
          try {
            const blob = new Blob(pedacos, { type: rec.mimeType });
            const ctx = new AudioContext();
            try {
              const audio = await ctx.decodeAudioData(await blob.arrayBuffer());
              const canais = Array.from({ length: audio.numberOfChannels }, (_, i) => audio.getChannelData(i));
              ok(wavDeAmostras(paraMono(canais), audio.sampleRate));
            } finally {
              void ctx.close();
            }
          } catch {
            falha(new Error("A gravação veio vazia ou estragada. Tente de novo."));
          }
        };
        if (rec.state !== "inactive") rec.stop();
        else rec.onstop?.(new Event("stop"));
      }),
  };
}
