# OZ AI Studio — roteiro de teste da fase 3 (cérebro do chat)

Precisa de uma **chave de API da Anthropic** (console.anthropic.com → API Keys). É cobrada por
uso, à parte da assinatura do Claude. Quem cadastra é o dono.

## Pelo terminal (raiz do repositório)
1. `$env:ANTHROPIC_API_KEY="sk-ant-..."` (só nesse terminal; não salve em arquivo).
2. `cargo run -p oz-ai-motor --bin oz-ai -- chat haiku "diga oi"` → resposta aparecendo aos poucos
   e no fim `[claude-haiku-5-5 · end_turn]`. Repita com `sonnet` e `opus`.
3. Com chave errada (`$env:ANTHROPIC_API_KEY="sk-ant-errada-1234567890"`): mensagem clara de que
   a chave não foi aceita.

## No app (`npm run tauri dev` em `apps/oz-ai-studio`)
1. Sem chave: embaixo do chat aparece **"Ligue o Claude"** com o campo da chave. Cole e salve.
   Esperado: o campo some e aparece a caixa "Fale do seu jeito…".
   A chave fica no Gerenciador de Credenciais do Windows ("OZ AI Studio").
2. Crie uma nota "Curta sombrio de 60 s" e pergunte **"o que tem na tela?"** → a resposta cita a nota.
3. Converse: a resposta aparece aos poucos, e embaixo dela o nome do modelo que respondeu.
4. Troque o modelo no seletor de cima (Opus → Haiku) e mande outra mensagem → embaixo aparece
   "Claude Haiku 5.5". Ela continua o assunto (lê a memória do projeto).
5. Clique em **Memória** → mostra o `projeto.md` com as 8 seções, atualizado depois de cada resposta.
   Os arquivos ficam em `Documentos\OZ AI Studio\Projetos\Novo projeto\` (`projeto.md`, `conversa.md`).
6. Feche e abra o app → o seletor lembra o último modelo; a memória continua lá.
7. Em Memória → **Remover chave de API** → volta o "Ligue o Claude".

## Tela salva no projeto (sem chave)
1. Crie notas, solte imagens/vídeos/áudios/textos, ligue blocos.
2. Feche o app e abra de novo → **tudo volta igual** (posições, textos das notas, ligações, mídias).
3. Em `Documentos\OZ AI Studio\Projetos\Novo projeto\` existem `tela.json` e a pasta `arquivos\`
   com uma cópia de cada arquivo solto (nome repetido vira "nome (2).png").
4. Apague um bloco, feche e abra → continua apagado.

## Gerar imagem pelo chat (com chave e Z-Image Turbo instalado)
1. ComfyUI verde (painel Motor). Z-Image Turbo "Instalado" na Loja.
2. No chat: **"faz uma imagem de um cavaleiro numa floresta queimada ao pôr do sol"**.
   Esperado: o Claude responde e aparece um bloco **"Gerando…"** na tela; em seguida vira a imagem.
   O chat não pediu para você escrever prompt.
3. Peça "agora em retrato" → nova imagem vertical.
4. Sem o Z-Image instalado (ou com o ComfyUI desligado): o bloco mostra o motivo em português
   ("Instale o Z-Image Turbo na Loja…" / "O ComfyUI está desligado…").
5. Feche o app durante uma geração e abra de novo → o bloco mostra "A geração foi interrompida".
6. Memória: o `conversa.md` registra "[gerou imagem: …]" com a descrição usada.
