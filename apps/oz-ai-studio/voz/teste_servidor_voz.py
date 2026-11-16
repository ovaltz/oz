"""Testes do servidor de voz que não precisam do Chatterbox: python -I teste_servidor_voz.py"""

import json
import os
import sys
import threading
import unittest
import urllib.request

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from servidor_voz import criar_servidor, dividir_texto, escolher_modelo, preparar_ambiente  # noqa: E402


class TesteDividir(unittest.TestCase):
    def test_texto_curto_fica_inteiro(self):
        self.assertEqual(dividir_texto("Olá. Tudo bem?"), ["Olá. Tudo bem?"])

    def test_texto_longo_vira_trechos_curtos(self):
        texto = " ".join(["Esta é uma frase de teste com algumas palavras."] * 20)
        trechos = dividir_texto(texto, 120)
        self.assertTrue(all(len(t) <= 120 for t in trechos))
        self.assertEqual(" ".join(trechos), texto)

    def test_frase_sem_ponto_maior_que_o_limite(self):
        texto = "palavra " * 60
        trechos = dividir_texto(texto, 100)
        self.assertTrue(all(len(t) <= 101 for t in trechos))
        self.assertEqual(" ".join(trechos).split(), texto.split())


class TesteModelo(unittest.TestCase):
    def test_ingles_usa_turbo_so_se_instalado(self):
        self.assertEqual(escolher_modelo("en", True), "turbo")
        self.assertEqual(escolher_modelo("en", False), "multilingue")
        self.assertEqual(escolher_modelo("pt", True), "multilingue")

    def test_nunca_baixa_sozinho(self):
        # BUG-0022: o servidor fica sem internet para o Hugging Face e sem o hf_xet.
        antes = dict(os.environ)
        try:
            preparar_ambiente("C:/m/voz")
            self.assertEqual(os.environ["HF_HUB_OFFLINE"], "1")
            self.assertEqual(os.environ["HF_HUB_DISABLE_XET"], "1")
            self.assertEqual(os.environ["HF_HOME"], "C:/m/voz")
        finally:
            os.environ.clear()
            os.environ.update(antes)


class MotorFalso:
    def placa(self):
        return "teste"

    def falar(self, texto, idioma, referencia, emocao, saida):
        self.ultimo = (texto, idioma, referencia, emocao, saida)
        return 1.5


class TesteServidor(unittest.TestCase):
    def setUp(self):
        self.motor = MotorFalso()
        self.srv = criar_servidor(0, self.motor)
        threading.Thread(target=self.srv.serve_forever, daemon=True).start()
        self.base = f"http://127.0.0.1:{self.srv.server_address[1]}"

    def tearDown(self):
        self.srv.shutdown()

    def pedir(self, caminho, dados=None):
        corpo = json.dumps(dados).encode() if dados is not None else None
        req = urllib.request.Request(self.base + caminho, data=corpo, method="POST" if corpo else "GET")
        try:
            with urllib.request.urlopen(req) as r:
                return r.status, json.loads(r.read())
        except urllib.error.HTTPError as e:
            return e.code, json.loads(e.read())

    def test_estado(self):
        self.assertEqual(self.pedir("/estado"), (200, {"pronto": True, "placa": "teste"}))

    def test_falar(self):
        codigo, r = self.pedir("/falar", {"texto": "Oi", "idioma": "pt", "saida": "x.wav"})
        self.assertEqual((codigo, r["segundos"]), (200, 1.5))
        self.assertEqual(self.motor.ultimo, ("Oi", "pt", None, 0.5, "x.wav"))

    def test_texto_vazio(self):
        self.assertEqual(self.pedir("/falar", {"texto": " ", "saida": "x.wav"})[0], 400)


if __name__ == "__main__":
    unittest.main()
