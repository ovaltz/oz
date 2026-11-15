# OZ AI Studio — roteiro de teste da fase 2 (ComfyUI e downloads)

Precisa da fase 1 funcionando (`docs/testes/oz-ai-studio-fase1.md`).

## Preparar
- O código está na ramificação `ccr-9c96a163-9c33wv` (ainda não na principal). Na pasta do
  repositório `oz`: `git fetch origin`, `git checkout ccr-9c96a163-9c33wv`, `git pull`.
- Todo comando abaixo roda **dentro da pasta do repositório** (onde está o `AGENTS.md`), e o
  caminho do ComfyUI é o **real** da sua máquina (copie da barra de endereço do Explorador).

## Antes: testar o motor pelo terminal (sem abrir o app)
Na raiz do repositório:
1. `cargo run -p oz-ai-motor --bin oz-ai -- comfy-testar "C:\caminho\do\seu\ComfyUI"`
   (a pasta de fora da versão portátil, ou a pasta `ComfyUI` de dentro: as duas valem).
2. **Esperado:** mostra a pasta e o Python achados, "Ligando…", depois
   **"Pronto: versão … · cuda:0 NVIDIA GeForce RTX 3060…"** e a lista de modelos por tipo
   (os do MiniMax H3 devem aparecer). No fim ele desliga o ComfyUI sozinho.
3. Se der erro, mande o texto e o arquivo de registro que ele indicar (`oz-ai-comfy.log`).

## No app
1. `npm run tauri dev` na pasta `apps/oz-ai-studio`.
2. **Primeira vez:** o painel **Motor** abre sozinho à direita.
3. Em **Pasta do ComfyUI**, cole o caminho do seu ComfyUI. Deixe "Pasta de modelos" vazio
   (usa a do ComfyUI). Clique **Salvar e ligar**.
4. **Esperado:** o status fica amarelo "Ligando o ComfyUI…" e depois verde "ComfyUI <versão>".
   A tela continua respondendo enquanto liga (mexa na tela para conferir).
5. **Esperado:** em **Modelos na pasta**, aparecem os seus modelos por tipo, com tamanho. O
   `minimax_h3_video_vae_fp16.safetensors.1` aparece com o aviso **"Nome errado: renomeie para…"**.
6. Feche o app e abra de novo. **Esperado:** liga o ComfyUI sozinho (sem abrir o painel).
7. Feche o app. **Esperado:** o ComfyUI também fecha (confira no Gerenciador de Tarefas que não
   sobrou `python.exe` do ComfyUI).

## Download
1. Em **aria2c**, cole o caminho do `aria2c.exe` do OZ Downloader e clique **Salvar e ligar**.
2. Em **Baixar modelo**, cole um link direto de um arquivo pequeno do Hugging Face, por exemplo
   `https://huggingface.co/Comfy-Org/Wan_2.2_ComfyUI_Repackaged/resolve/main/split_files/vae/wan2.2_vae.safetensors`,
   escolha o tipo **vae** e clique **Baixar**.
3. **Esperado:** barra de progresso com tamanho, velocidade e tempo restante; no botão do canto
   de cima aparece "· 1 baixando". Ao terminar, a barra fica verde e o modelo aparece na lista.
4. Compare a velocidade com o download pelo navegador ou pelo ComfyUI.
