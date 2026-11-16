# BUG-0022 — OZ AI Studio: download do modelo de voz (Chatterbox) trava em 67%

- **Status:** corrigido (falta conferir no PC)
- **Aberto em:** 2026-11-16 · por: PC
- **Corrigido em:** 2026-11-16 · por: sessão da nuvem
- **Módulo:** outro (voz / oz-ai-motor `falar`)
- **Gravidade:** trava o app

## Sintoma
`oz-ai falar` liga o motor de voz e começa a baixar o modelo, mas para em
`Fetching 6 files:  67%|██████▋   | 4/6` e nunca termina (esperei 25 min, o comando não tem
limite de tempo e ficaria preso para sempre). Os dois arquivos grandes ficam com **0 bytes**:

```
C:\OZ AI Studio\Modelos\voz\hub\models--ResembleAI--chatterbox\blobs\b1237586…c75.99b2dcee.incomplete   0 bytes (05:27:39)
C:\OZ AI Studio\Modelos\voz\hub\models--ResembleAI--chatterbox\blobs\9b9ff07e…2a3.d937cd21.incomplete   0 bytes (05:27:39)
```
Os pequenos (`ve.pt`, `conds.pt`, `.json`) baixaram.

## Como reproduzir
1. `voz-instalar` concluído (ver relatório `2026-11-16-0841-pc.md`; no PC foi com
   `UV_PYTHON_INSTALL_DIR=C:\OZ AI Studio\uv-python` e dados em `C:\OZ AI Studio\dados-voz`).
2. Na raiz do repositório:
   `oz-ai falar "C:\OZ AI Studio\dados-voz" "C:\OZ AI Studio\Modelos" "Olá! Eu sou a voz do OZ AI Studio. …" "C:\OZ AI Studio\teste-voz-1.wav"`
3. Esperado: baixa ~3 GB e gera o `.wav`. Obtido: preso em 67%, sem erro.

Saída do comando:
```
Ligando o motor de voz…
voz pronta em 127.0.0.1:8199 (NVIDIA GeForce RTX 3060)
Falando (a primeira vez baixa o modelo, uns 3 GB)…
Fetching 6 files:  67%|██████▋   | 4/6 [00:13<00:09,  4.87s/it]
```
Avisos no começo: `huggingface_hub cache-system uses symlinks … your machine does not support them in C:\OZ AI Studio\Modelos\voz\hub` e `You are sending unauthenticated requests to the HF Hub`.

## Registro (`C:\OZ AI Studio\Modelos\voz\xet\logs\xet_20261116T052739365-0300_28768.log`, 1243 linhas)
Versões: `python/3.11.18; huggingface_hub/1.33.0; hf_xet/1.8.0`. Nenhum WARN/ERROR; durante
os 25 min repete sem parar, a cada ~0,6 s:
```
{"level":"INFO","fields":{"message":"Concurrency control for download: Decreased concurrency from 1 to 1; reason: success ratio below threshold (connection struggling) (success_ratio = 1.000, threshold = 0.500)"}}
```
(Contraditório: success_ratio 1,000 e mesmo assim "abaixo do limite"; parece um laço do `hf_xet`.)
A rede estava ok: `https://huggingface.co/api/models/ResembleAI/chatterbox` → 200, e os modelos
do ComfyUI baixaram bem pelo aria2c.

## Causa provável / sugestões
- Laço no download do **hf_xet** (backend Xet do `huggingface_hub`). Opções: desligar o Xet
  (`HF_HUB_DISABLE_XET=1`) para usar o download HTTP comum; ou baixar os arquivos do Chatterbox
  pelo **aria2c** (como a Loja faz) e passar o caminho local ao Chatterbox.
- Pôr **limite de tempo / sem progresso** no `falar` e no download, com mensagem clara, em vez de
  ficar preso para sempre.
- Ligar `HF_HUB_DISABLE_SYMLINKS_WARNING=1` (o aviso de symlinks assusta e não ajuda).

## Teste que reproduz
`voz::testes::modelo_tem_links_fixos`, `voz::testes::aproveita_o_que_o_dono_ja_baixou` (motor) e `TesteModelo.test_nunca_baixa_sozinho` (`apps/oz-ai-studio/voz/teste_servidor_voz.py`).

## Causa
Confirmada pelo registro do PC: o baixador do Hugging Face (hf_xet) entrava em laço sem erro.

## Tentativas que não funcionaram

## Correção
O modelo (Multilingual, 6 arquivos, versão fixa `5bb1f6ee…`) é baixado pelo **aria2c** durante a instalação da voz (Loja / `voz-instalar`), com o tamanho exato conferido, para `Modelos\voz\chatterbox`. O servidor de voz carrega da pasta (`from_local`) com `HF_HUB_OFFLINE=1` e `HF_HUB_DISABLE_XET=1`: nunca baixa sozinho. Arquivos já baixados no cache antigo (`Modelos\voz\hub\…\snapshots`) são aproveitados (movidos) se tiverem o tamanho certo.
