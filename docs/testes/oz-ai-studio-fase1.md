# OZ AI Studio — roteiro de teste da fase 1 (esqueleto)

O que existe: a tela infinita com a caixa de chat (ainda sem cérebro) e o motor que lê a
máquina. Rodar no seu PC com Windows.

## Preparar (uma vez só)
1. Ter o **Node.js** (versão 22 ou mais nova) e o **Rust** instalados.
2. Abrir o terminal na pasta `apps/oz-ai-studio` do repositório.
3. Rodar `npm install`.

## Abrir o app
1. Na pasta `apps/oz-ai-studio`, rodar `npm run tauri dev`.
   - A primeira vez demora alguns minutos (compila tudo). Depois é rápido.
2. **Esperado:** abre a janela "OZ AI Studio", fundo preto pontilhado, chat à esquerda.
3. **Esperado:** no canto de cima à direita aparece **"RTX 3060 · 12 GB · 16 GB de RAM"**.
   Se aparecer outra coisa, mande um print.

## Testar a tela
1. Clique em **Nota**, escreva algo. **Esperado:** nota amarela no meio da tela.
2. Clique em **Nota** de novo. **Esperado:** a segunda nota não cai em cima da primeira.
3. Arraste do Windows para a tela: uma imagem, um vídeo, um áudio e um `.txt`.
   **Esperado:** cada um vira um bloco; imagem aparece, vídeo e áudio tocam, texto mostra o conteúdo.
4. Puxe a bolinha do lado direito de um bloco até a bolinha esquerda de outro.
   **Esperado:** aparece uma ligação entre os dois.
5. Arraste a tela com o mouse, use a roda para zoom. **Esperado:** tudo fluido, sem travar.
6. Selecione um bloco e aperte **Delete**. **Esperado:** some.
7. Escreva no chat e aperte Enter. **Esperado:** resposta dizendo que o cérebro chega no próximo marco.

## Testar o motor sem abrir o app (terminal, na raiz do repositório)
- `cargo run -p oz-ai-motor --bin oz-ai -- maquina` → mostra placa e memória.
- `cargo run -p oz-ai-motor --bin oz-ai -- selo 24 16` → MiniMax H3: **"Pesado demais para o seu PC"**.
- `cargo run -p oz-ai-motor --bin oz-ai -- selo 10 16` → Wan 5B: **"Roda bem no seu PC"**.
- `cargo run -p oz-ai-motor --bin oz-ai -- modelos "C:\caminho\da\sua\pasta\models"` → lista os
  modelos; o `minimax_h3_video_vae_fp16.safetensors.1` deve aparecer como **nome_errado** com a
  sugestão do nome certo.
