# Pack OZ Textos (14/11)

Pack embutido (depois do OZ Looks), `crates/oz-video/src/presets_texto.rs`. 18 textos animados,
Full HD, 30 fps, 4 s, cada um com entrada e saída. Tudo editável (texto, fonte, cor, tamanho,
keyframes). Imagens: `cargo test -p oz-video presets_texto_png -- --ignored` → `C:\jtmp\presets_texto`
(quadros 6, 14, 40, 75 e 115).

| Preset | Como anda |
|---|---|
| Cascata Subindo | letra a letra sobe 0,7 do tamanho com leve desfoque; sai subindo |
| Máquina de Escrever | letra a letra (3 q); cursor âmbar acompanha e pisca no fim |
| Letras Caindo | letras caem do alto em ordem aleatória; a linha quica (mola Quique) |
| Letras Girando | cada letra gira 180° e cresce do zero |
| Foco por Letra | letras entram em foco; sai desfocando |
| Mola por Letra | letras crescem e a palavra balança (mola Elástica) |
| Do Centro | do meio para as pontas |
| Embaralhar | ordem aleatória, tortas e grandes, até se arrumar |
| Palavra Pop | palavra a palavra estourando, com mola Pop |
| Palavras Alternadas | três palavras, uma por linha, da esquerda/direita, com desfoque de movimento |
| Caixa no Destaque | frase por palavra; caixa âmbar cresce da esquerda atrás da palavra |
| Palavras em Mola | palavras sobem com mola elástica |
| Linhas na Máscara | três linhas sobem por trás de máscaras paradas (degraus) |
| Linhas Deslizando | três linhas alinhadas à esquerda, em degraus de 6 q |
| Tracking Abrindo | espaçamento abre o tempo todo (animador de tracking) + foco |
| Título Glitch | Digital Glitch + aberração cromática em picos secos na entrada e na saída |
| Contorno que Enche | contorno letra a letra; o preenchimento sobe por máscara animada |
| Neon Piscando | brilho (Glow) rosa, acende piscando e falha antes de apagar |

Conferido nas imagens: todos legíveis no meio. Limites: o cursor da máquina é posicionado pela
caixa do texto (se trocar o texto, ajustar o keyframe do cursor); "Contorno que Enche" usa duas
camadas de texto (trocar o texto nas duas).
