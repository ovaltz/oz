# Ideia (15/11): Cortes por link — SÓ ANOTADO

O dono pediu para anotar e fazer depois; ele ainda vai pensar em como melhorar o download.

Hoje a tela Cortes só aceita vídeo já baixado.

## Como seria
1. Colar o link da live (YouTube ou Twitch).
2. Analisar sem baixar o vídeo:
   - YouTube: legenda automática (fala com tempo) + replay do chat, via yt-dlp.
   - Twitch: VOD sem legenda; baixar só o áudio para transcrever no PC; chat do VOD pela API.
   - Live feita com o OZ Live: usar o relatório (sinais do chat, picos, marcações).
3. Achar os momentos como hoje; o dono revisa a lista.
4. Exportar baixando só os trechos escolhidos (yt-dlp `--download-sections`, com margem de alguns segundos).

## Cuidados
- yt-dlp precisa de atualização quando as plataformas mudam.
- Chat de VOD da Twitch some com o VOD (~7 dias afiliado, ~60 parceiro).
- Vídeo privado ou só para membros não funciona.
