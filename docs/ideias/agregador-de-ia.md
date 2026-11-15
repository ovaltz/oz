# Agregador de IA do Studio (nome em aberto)

Decisões em `docs/decisoes.md` (2026-11-15). Aqui fica o desenho em debate.

## Ideia
Chat como tela principal. A pessoa pede ("faz uma vinheta de 5 s com fumaça azul")
e o assistente escolhe o modelo, monta o pedido, gera e mostra o resultado na conversa,
com botões rápidos: variar, aumentar resolução, animar, mandar para o OZ Vídeo.

## Tipos de geração
Imagem, vídeo, áudio, texto e **vetor** (SVG editável: gerar do zero ou vetorizar imagem).
Vetor conecta com o OZ Design (editar) e o OZ Vídeo (motion).

## Peças
1. **Chat** — cérebro: Claude da pessoa (conta/chave dela) ou modelo local.
   O cérebro não gera mídia; ele chama "ferramentas" (gerar imagem, vídeo, voz, música).
2. **Motor** — ComfyUI invisível, rodando local. Cada ferramenta = um fluxo pronto nosso.
3. **Loja de modelos** — cartão com exemplos, tamanho, licença e selo
   🟢 roda bem / 🟡 roda devagar / 🔴 não recomendado, calculado pela máquina da pessoa.
4. **Galeria** — tudo o que foi gerado, com o pedido que gerou, para refazer ou reaproveitar.
5. **Ponte com o OZ Vídeo** (depois) — pedido feito no OZ Vídeo, resultado direto na timeline.

## Dúvidas para o dono
- Nome do app.
- Opção de geração em nuvem (APIs pagas) para quem tem computador fraco?
- Público: criador leigo, ou também modo avançado com os fluxos à mostra?
