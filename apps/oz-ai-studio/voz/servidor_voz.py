"""Servidor de voz do OZ AI Studio (Chatterbox, licença MIT, Resemble AI).

Roda num ambiente Python só dele (o Chatterbox pede uma versão própria do PyTorch, diferente da
do ComfyUI). O app liga este servidor escondido e conversa com ele só pelo próprio computador:

    GET  /estado  -> {"pronto": true, "placa": "..."}
    POST /falar   -> corpo JSON {"texto", "idioma", "referencia"?, "emocao"?, "saida"}
                     grava um .wav em "saida" e devolve {"arquivo": saida, "segundos": n}

Uso: python servidor_voz.py --porta 8199 --modelos <pasta onde guardar os modelos>
"""

import argparse
import json
import os
import re
import sys
import threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

MAX_TRECHO = 280  # o Chatterbox fica melhor com frases curtas; texto longo é dividido


def preparar_ambiente(pasta_modelos):
    """O modelo já vem baixado pelo app (aria2c). O servidor nunca baixa nada sozinho: o baixador
    do Hugging Face (hf_xet) ficava preso em laço no PC do dono (BUG-0022)."""
    os.environ["HF_HOME"] = pasta_modelos
    os.environ["HF_HUB_OFFLINE"] = "1"
    os.environ["HF_HUB_DISABLE_XET"] = "1"
    os.environ["HF_HUB_DISABLE_SYMLINKS_WARNING"] = "1"


def escolher_modelo(idioma, tem_turbo):
    """Inglês usa o Turbo (mais rápido) se estiver instalado; o resto, o Multilingual."""
    return "turbo" if idioma == "en" and tem_turbo else "multilingue"


def dividir_texto(texto, maximo=MAX_TRECHO):
    """Divide em trechos de até `maximo` caracteres, quebrando em fim de frase quando possível."""
    frases = [f.strip() for f in re.split(r"(?<=[.!?…])\s+", texto.strip()) if f.strip()]
    trechos, atual = [], ""
    for f in frases:
        while len(f) > maximo:  # frase longa demais: quebra em vírgula ou espaço
            corte = max(f.rfind(",", 0, maximo), f.rfind(" ", 0, maximo))
            corte = corte if corte > 0 else maximo
            if atual:
                trechos.append(atual)
                atual = ""
            trechos.append(f[: corte + 1].strip())
            f = f[corte + 1 :].strip()
        if len(atual) + len(f) + 1 <= maximo:
            atual = f"{atual} {f}".strip()
        else:
            trechos.append(atual)
            atual = f
    if atual:
        trechos.append(atual)
    return [t for t in trechos if t]


class Motor:
    """Carrega os modelos só quando precisa e um pedido por vez (a placa é uma só)."""

    def __init__(self, pasta_modelos):
        self.trava = threading.Lock()
        self.pasta = pasta_modelos
        self.modelos = {}
        import torch

        self.torch = torch
        self.dispositivo = "cuda" if torch.cuda.is_available() else "cpu"

    def placa(self):
        if self.dispositivo == "cuda":
            return self.torch.cuda.get_device_name(0)
        return "cpu"

    def _modelo(self, qual):
        if qual not in self.modelos:
            if qual == "turbo":
                from chatterbox.tts_turbo import ChatterboxTurboTTS

                pasta = os.path.join(self.pasta, "chatterbox-turbo")
                self.modelos[qual] = ChatterboxTurboTTS.from_local(pasta, device=self.dispositivo)
            else:
                from chatterbox.mtl_tts import ChatterboxMultilingualTTS

                pasta = os.path.join(self.pasta, "chatterbox")
                if not os.path.isfile(os.path.join(pasta, "t3_mtl23ls_v2.safetensors")):
                    raise RuntimeError(f"o modelo de voz não está em {pasta}; instale a voz pela Loja")
                self.modelos[qual] = ChatterboxMultilingualTTS.from_local(pasta, device=self.dispositivo)
        return self.modelos[qual]

    def falar(self, texto, idioma, referencia, emocao, saida):
        import torchaudio

        with self.trava:
            tem_turbo = os.path.isdir(os.path.join(self.pasta, "chatterbox-turbo"))
            qual = escolher_modelo(idioma, tem_turbo)
            modelo = self._modelo(qual)
            if qual == "turbo":
                gerar = lambda t: modelo.generate(t, audio_prompt_path=referencia)
            else:
                gerar = lambda t: modelo.generate(
                    t, language_id=idioma, audio_prompt_path=referencia, exaggeration=emocao
                )
            pedacos = [gerar(t) for t in dividir_texto(texto)]
            silencio = self.torch.zeros(1, int(modelo.sr * 0.25))
            juntos = []
            for i, p in enumerate(pedacos):
                juntos.append(p.cpu())
                if i < len(pedacos) - 1:
                    juntos.append(silencio)
            audio = self.torch.cat(juntos, dim=-1)
            os.makedirs(os.path.dirname(os.path.abspath(saida)), exist_ok=True)
            torchaudio.save(saida, audio, modelo.sr)
            return audio.shape[-1] / modelo.sr


def criar_servidor(porta, motor):
    class Pedido(BaseHTTPRequestHandler):
        def _responder(self, codigo, dados):
            corpo = json.dumps(dados, ensure_ascii=False).encode("utf-8")
            self.send_response(codigo)
            self.send_header("Content-Type", "application/json; charset=utf-8")
            self.send_header("Content-Length", str(len(corpo)))
            self.end_headers()
            self.wfile.write(corpo)

        def log_message(self, *args):  # sem barulho no terminal
            pass

        def do_GET(self):
            if self.path == "/estado":
                self._responder(200, {"pronto": True, "placa": motor.placa()})
            else:
                self._responder(404, {"erro": "não existe"})

        def do_POST(self):
            if self.path != "/falar":
                return self._responder(404, {"erro": "não existe"})
            try:
                tamanho = int(self.headers.get("Content-Length", "0"))
                d = json.loads(self.rfile.read(tamanho).decode("utf-8"))
                texto = str(d["texto"]).strip()
                if not texto:
                    return self._responder(400, {"erro": "texto vazio"})
                segundos = motor.falar(
                    texto,
                    str(d.get("idioma") or "pt"),
                    d.get("referencia") or None,
                    float(d.get("emocao", 0.5)),
                    str(d["saida"]),
                )
                self._responder(200, {"arquivo": d["saida"], "segundos": round(segundos, 2)})
            except Exception as e:  # o app mostra a mensagem para a pessoa
                self._responder(500, {"erro": f"{type(e).__name__}: {e}"})

    return ThreadingHTTPServer(("127.0.0.1", porta), Pedido)


def main():
    p = argparse.ArgumentParser()
    p.add_argument("--porta", type=int, default=8199)
    p.add_argument("--modelos", required=True, help="pasta dos modelos de voz (com chatterbox/ dentro)")
    a = p.parse_args()
    preparar_ambiente(a.modelos)
    motor = Motor(a.modelos)
    servidor = criar_servidor(a.porta, motor)
    print(f"voz pronta em 127.0.0.1:{a.porta} ({motor.placa()})", flush=True)
    servidor.serve_forever()


if __name__ == "__main__":
    sys.exit(main())
