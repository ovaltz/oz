# 2026-11-16 (madrugada) — OZ AI Studio: cérebro do chat e geração

O dono pediu para adiantar o máximo enquanto dormia. Tudo com testes automáticos; nada foi
testado ainda no PC (o Claude do PC não mandou relatório desde 21:10).

## Feito
- **aria2c automático:** acha o do OZ Downloader / do sistema; sem nenhum, instala o oficial 1.37.0
  conferindo o SHA-256.
- **Marco 3 — cérebro do chat:** Claude Opus/Sonnet/Haiku 5.5 pela chave de API (cofre do Windows),
  seletor de modelo no próprio chat, resposta aos poucos, o chat lê a tela, memória `projeto.md`
  (8 seções, atualizada pelo Haiku) e `conversa.md`.
- **Tela salva no projeto** (`tela.json` + cópias em `arquivos/`), reabre igual.
- **Loja de modelos** (pedido do dono): 5 pacotes oficiais Comfy-Org com links conferidos, estrelas,
  selo, licença, baixar com um clique na pasta certa, aviso de modelo pesado com sugestão.
- **Geração pelo chat**, com fluxos copiados dos oficiais do ComfyUI: imagem (Z-Image Turbo), vídeo
  (Wan 2.2 5B, inclusive animando uma imagem da tela) e música (ACE-Step 1.5 Turbo). Comandos
  `oz-ai gerar-imagem|gerar-video|gerar-musica` para testar sem chave.
- Bugs: BUG-0016 e BUG-0017 corrigidos (falta conferir no PC); BUG-0018 (teste instável) corrigido.

## Pendente / para o dono
- Testar no PC: roteiros `docs/testes/oz-ai-studio-fase3.md` e os pedidos em
  `docs/testes/relatorios/*-nuvem.md` (00:40 → 05:00).
- Criar a chave de API da Anthropic e cadastrar no app (só o dono).
- O MiniMax H3 que o dono tem usa o leitor nvfp4 (só RTX 50); a Loja oferece a versão int8.
- Voz/narração: precisa de nós extras no ComfyUI (decisão a tomar).
- Estrelas da Loja ainda são estimadas: falta a bancada de testes.
