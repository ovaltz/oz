# Estudo: SupoClip (27/10/2026)

O que é, como funciona por dentro e o que serve de ideia para o OZ Studio
(a parte de "achar os cortes" do OZ Clips junto com o OZ Vídeo).

- Código: https://github.com/FujiwaraChoki/supoclip (lido no commit `8b8c683`, 27/10/2026)
- Site: https://www.supoclip.com
- Feito em Python (motor) + Next.js (site). Roda na nuvem ou num servidor próprio (Docker).

> **Licença AGPL-3.0: nada do código dele entra no OZ.** A AGPL obriga a abrir
> o código de quem usa o código dela. Aqui só registramos ideias e a lógica de
> funcionamento, escritas com nossas palavras. Quem for implementar escreve do
> zero, sem copiar trechos.
>
> Exceção: o detector de rostos **YuNet** que ele usa não é dele. É um modelo
> do OpenCV com licença **MIT** (Shiqi Yu), que podemos usar mantendo o aviso.

## O caminho de um vídeo longo até os cortes

1. **Entrada:** arquivo enviado, YouTube, Twitch ou Kick.
2. **Transcrição com o tempo de cada palavra.** Pela nuvem (AssemblyAI) ou no
   computador (Whisper). Pela AssemblyAI vem também **quem está falando**
   (Pessoa A, Pessoa B), que é usado depois no enquadramento.
3. **Sinais automáticos** (sem IA), para ajudar a IA a escolher (detalhes abaixo).
4. **IA escolhe os trechos** (Gemini, GPT, Claude ou modelo local).
5. **Acerto das bordas** do corte: começa no início de uma frase e termina
   no fim dela (detalhes abaixo).
6. **Limpeza:** tira "hum", "éé" e encurta pausas longas.
7. **Enquadramento 9:16** (detalhes abaixo).
8. **Legenda palavra por palavra + título de gancho** gravados no vídeo.
9. **B-roll opcional** (vídeos de banco de imagens da Pexels por cima da fala).
10. **Editor simples** e **publicação direta** no YouTube, TikTok e Instagram.
11. **Os números de cada post** (visualizações, curtidas) voltam e influenciam
    as próximas escolhas.

## Como a IA escolhe os trechos

- **Vídeo longo é dividido em janelas** de 12 minutos que se sobrepõem 2 minutos,
  analisadas 3 de cada vez. Vídeos até 15 minutos vão inteiros.
- Em cada janela a IA devolve de 3 a 5 candidatos com 15 a 60 s (ideal 25 a 50 s).
- **Candidatos repetidos** (mais da metade do tempo em comum) ficam só com o melhor.
- **Segunda rodada comparando todos juntos:** como cada janela deu notas
  isoladas, uma segunda chamada põe todos lado a lado e ordena do melhor ao
  pior, espalhando as notas (o melhor perto de 80 a 95, os fracos abaixo de 50).
- **Quantos cortes:** cerca de 1 a cada 5 minutos de vídeo, entre 5 e 20.
- **Nota de 0 a 100 em quatro partes de 0 a 25:** gancho, prende a atenção,
  valor (ensina algo), dá vontade de compartilhar. Mais o tipo de gancho
  (pergunta, afirmação forte, número, história, contraste).
- **O pedido para a IA é bem rígido:** usar só o que está na transcrição, um
  trecho contínuo, sem inventar, e "entre viral e correto, escolha o correto".
  Pede para evitar abertura de vídeo, patrocínio, "se inscreva", frase solta
  que depende do que veio antes.
- **Título de gancho:** de 3 a 9 palavras, no idioma do vídeo, sem emoji nem
  hashtag, sem prometer o que o corte não mostra. Fica no topo nos primeiros segundos.
- **"Cold open" (opcional, desligado por padrão):** repete uma frase forte de
  2 a 5 s do meio do corte antes do começo.
- **Histórico do criador:** os números reais dos cortes já publicados entram
  no pedido, mas só como desempate ("o que funcionou para esse público").

### Sinais automáticos (sem IA)

Cada linha da transcrição ganha pontos por: palavra-gatilho ("espera",
"ninguém", "segredo", "erro", "por quê"…), pergunta, exclamação, virada de
história ("eu percebi", "eu perdi"), frase curta, pausa antes, troca rápida
entre pessoas, pico de volume no áudio. As 12 linhas com mais pontos vão para
a IA como dica. **As palavras são só em inglês.**

### Acerto das bordas do corte

- O corte não pode começar com "tipo", "sim", "né", "então" solto, nem com
  "ele/ela/eles" (a pessoa ainda não sabe quem é), nem com "como eu disse".
  Se começar, volta uma ou duas frases (no máximo 8 s).
- Termina na palavra que fecha a frase, sem pegar o começo da próxima ideia.
- Na limpeza, pausa longa não é cortada inteira: fica um respiro dos dois lados
  para o corte não soar seco.
- **Português não tem vez:** a lista de "hum/éé" existe só para inglês, alemão e
  francês (os outros idiomas ficam só com "hm", "uh"), e os inícios fracos são
  só em inglês.

## Como ele enquadra em 9:16

Usa o detector **YuNet** (com outro mais simples como reserva), 3 quadros por
segundo em tamanho reduzido. Escolhe, por trecho, entre vários jeitos:

| Jeito | Quando |
| --- | --- |
| **Recorte seguindo o rosto** | Uma pessoa falando (o mais comum). |
| **Imagem inteira com fundo desfocado** | Tela de computador, slide, jogo, esporte, várias pessoas espalhadas; ou quando não tem certeza. |
| **Duas pessoas empilhadas** (uma em cima, outra embaixo) | Chamada de vídeo lado a lado, ou quando as duas falam ao mesmo tempo. |
| **Corta para quem está falando** | Podcast com duas a quatro pessoas no mesmo plano aberto. |
| **Reação** (webcam embaixo, conteúdo em cima) | Quando há uma webcam fixa no canto. |

- **Quem está falando:** junta a transcrição (quem fala quando) com o
  **movimento da boca** de cada rosto. O rosto cuja boca mais mexe enquanto a
  Pessoa A fala é a Pessoa A. Se a diferença não for clara, não arrisca e volta
  a seguir o rosto maior.
- Troca de jeito só em trechos de pelo menos alguns segundos e encaixa a
  troca no corte de câmera mais próximo, para não ficar pulando.
- Tem um conjunto de vídeos de teste (basquete, apresentador, podcast de 4
  pessoas, tela de computador, jogo, desenho animado) que roda a cada mudança.

## Editor e o resto

- O editor dele é bem simples: trechos (aparar, dividir, juntar), legenda
  (fonte, tamanho, cor, cor da palavra falada, palavras por linha, posição),
  enquadramento (vertical, quadrado ou original; zoom e posição), brilho,
  contraste, saturação e volume. **O OZ Vídeo já faz muito mais que isso.**
- B-roll: no máximo 4 por corte, de 1,5 a 4 s cada, cobrindo no máximo 40% do corte.

## Comparando com o OZ hoje

| Peça | SupoClip | OZ Vídeo hoje |
| --- | --- | --- |
| Transcrição | Nuvem (AssemblyAI) ou Whisper local | Whisper local (offline) |
| Quem está falando | Sim (pela nuvem) | **Não tem** |
| Achar os melhores trechos | Sim (o centro do produto) | **Não tem** (era papel do OZ Clips) |
| Seguir rosto | YuNet, vários jeitos de enquadrar, troca para quem fala | SeetaFace, só rosto de frente, um rosto |
| Fundo desfocado quando não cabe | Sim | Não |
| Cortar silêncios | Sim, com respiro | Sim, com respiro (0,15 s) |
| Tirar "hum/éé" | Sim | Acha os vícios na Análise |
| Legenda por palavra, presets | Sim, básico | Sim, bem mais completo |
| Título de gancho | Sim (IA) | Não |
| Editor | Simples, no navegador | Editor completo com motion |
| Funciona sem internet | Só no modo servidor próprio com Whisper + Ollama | Sim (regra da suíte) |

## Ideias para o OZ Studio (para o dono decidir)

1. **Achar cortes num vídeo longo**, no mesmo fluxo: janelas que se sobrepõem,
   candidatos por janela, tirar repetidos, segunda rodada comparando todos.
   Usaria o Claude que o OZ Vídeo já tem (chave da API ou "pelo site").
2. **Regras de borda em português**: não começar com "né", "tipo", "aí",
   "então", "ele/ela", "como eu falei"; voltar uma frase. Isso também melhora
   o "Cortar aqui" e os cortes de silêncio que já temos.
3. **Sinais automáticos em português** (gatilhos, perguntas, pausas, pico de
   volume), que funcionam sem internet e ajudam a IA a escolher.
4. **Trocar o detector de rosto pelo YuNet** (MIT, arquivo pequeno), que pega
   rosto de lado. Resolve a limitação "só pega rosto de frente" do OZ.
5. **Novos jeitos de enquadrar no formato 9:16:** fundo desfocado, duas
   pessoas empilhadas, corte para quem fala, webcam de reação.
6. **Título de gancho** como preset de texto, gerado pela IA e editável.
7. **Conjunto fixo de vídeos de teste para o enquadramento** (fora do
   repositório, como manda a regra), com uma página que mostra o antes e depois.

## Pontos de atenção

- **Nota de viralidade:** está decidido (20/10) que a Análise do OZ dá nota por
  categoria **sem nota de viralidade**. O SupoClip é todo baseado nela. Uma
  saída seria dar nota só ao que dá para conferir no texto ("o gancho é forte?",
  "o corte se entende sozinho?", "tem final?"), sem prometer viralizar.
  **Decisão do dono.**
- **Quem está falando** precisa de outro modelo no computador (o Whisper não
  separa pessoas). Baixar modelo novo só com autorização do dono.
- **Publicação direta e o histórico dos números** exigem contas e servidor:
  vai contra "nenhum custo fixo" e "offline-first". Fica para depois.
- **O nome:** no `docs/decisoes.md`, "OZ Suite Studio" são três apps (Vídeo,
  Design, Photo) e o OZ Vídeo é **editor livre** (o corte chega pronto do OZ
  Clips). Juntar a escolha de cortes dentro do Studio muda isso. **Decisão do dono.**
