# Fase 4: vídeo com o MiniMax H3 reduzido (pesquisa de 26/11 — decisão do dono)

## O que descobri (conferido nos arquivos, não só no texto das páginas)

1. Os GGUF do `unsloth/MiniMax-H3-GGUF` existem nos tamanhos que interessam à 3060 (12 GB):
   - motor de referências (ref2va, personagem fixo): Q2_K 6,7 GB · Q3_K 8,7 GB · Q4_K 11,4 GB
   - motor de quadros (fl2va, texto ou imagem inicial/final): Q2_K 6,7 GB · UD-Q2_K_XL 8,1 GB · Q3_K 8,8 GB
   - leitor de texto (Qwen3-VL 32B reduzido): Q2_K_M 13,1 GB · Q4_K_M 18,2 GB (roda no processador)
   - VAE de vídeo 5,2 GB e de áudio 0,6 GB (o vídeo já sai **com som**).
   - Licença: MiniMax H3 Community License (tem regras de território; ler antes de uso comercial).
2. **O ComfyUI-GGUF não abre esses arquivos.** Abri o cabeçalho de cada GGUF: eles não dizem
   que modelo são, e o ComfyUI-GGUF (versão mais nova) recusa o leitor de texto ("incompatível")
   e não reconhece o motor do H3. Eles foram feitos para o **stable-diffusion.cpp**.
   Por isso **não programei** o caminho pelo ComfyUI-GGUF: daria erro no PC.
3. O ComfyUI tem suporte **nativo** ao H3 (nós `MiniMaxH3ReferenceToVideo`, fluxo oficial
   conferido), mas só com arquivos grandes: motor 16–21 GB + leitor de texto 15,7 GB.
4. O **stable-diffusion.cpp** (programa gratuito, licença MIT, tem versão pronta para Windows com
   CUDA) roda exatamente esses GGUF, inclusive o **ref2va** com as imagens do personagem
   (`-r imagem.png`), com `--offload-to-cpu` para caber em placa menor. Sai `.webm` ou `.avi`
   com som.

## Opções

- **A (recomendo): stable-diffusion.cpp como 2º motor**, chamado pelo app do mesmo jeito que o
  aria2c (programa separado, baixado com conferência da impressão digital). Usa os GGUF pequenos
  (ref2va Q3_K + leitor Q2_K_M ≈ 28 GB de download). A Loja ganha "MiniMax H3 (vídeo com som)".
  O ComfyUI continua para imagem, Wan e música.
- **B: ComfyUI nativo com os arquivos grandes** (≈ 37 GB, mais lento, depende de muita memória
  RAM e de passar parte para o processador). Menos peças, mas pode não caber na 3060.
- **C: esperar** o ComfyUI-GGUF passar a aceitar o H3.

## Para o dono

1. Qual opção (A, B ou C)?
2. Quanta memória RAM o PC tem? (o leitor de texto de 13 GB roda no processador e precisa caber)
3. A licença da MiniMax tem regra de território: quer que eu resuma o que ela permite para uso
   comercial no Brasil antes de baixar?

Fontes: huggingface.co/unsloth/MiniMax-H3-GGUF · huggingface.co/Comfy-Org/MiniMax-H3 ·
github.com/leejet/stable-diffusion.cpp (docs/models/minimax_h3.md) · github.com/city96/ComfyUI-GGUF
(loader.py) · github.com/Comfy-Org/workflow_templates (video_minimax_h3_r2v.json).
