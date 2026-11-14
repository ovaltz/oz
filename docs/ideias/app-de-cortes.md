# Ideia: app de cortes alimentado pelo OZ Live

> **Atualização de 13/11/2026:** o dono decidiu que os cortes entram **dentro do OZ Vídeo** (modo "Cortes"), completos na primeira versão (fala + relatório do OZ Live). O que este arquivo diz sobre "app próprio" fica como histórico; o motor está em `crates/oz-video/src/cortes.rs`. Ver `docs/decisoes.md`.
>
> **Em debate** (conversa com o dono, 27/10/2026). Já decidido: app próprio, local, e o que fica nele × no OZ Vídeo (ver abaixo).
> Inspirado no estudo do SupoClip (`docs/estudos/supoclip.md`).

## O que o dono descreveu

- Um **produto próprio para cortes** (o dono ainda vai pensar onde encaixa).
- **Podcast e entrevista:** o app acha os momentos pela fala, como o SupoClip.
- **Live de jogo:** a fala não basta; o app usa os **relatórios do OZ Live**.
- **Edição simples** no app de cortes; **edição pesada** no OZ Vídeo, por um
  arquivo que o OZ Vídeo abre e edita (`.ozvideo`).

## O que o relatório do OZ Live marca (com a hora exata)

- Momentos de grande movimentação no chat.
- Doações, combos de doação e Live Pix.
- Marcação por comando `!clipe` ou quando alguém escreve "clipa" no chat.

## Relatório do OZ Live

> Conferido no código em 29/10/2026 (worker do OZ Live, Node.js:
> `ochatz-dashboard/worker/src/relatorios.js`, `melhoresMomentos.js`,
> `marcador.js`). O código está fora dos repositórios do GitHub, só no PC do dono.

### Arquivo

- **Um JSON por live** em `Documentos\OZ Live\Relatórios\<id>.json`. O `id` é
  a hora de início em UTC (ex.: `2026-10-29T22-15-03`).
- A sessão começa no **primeiro aviso de live iniciada ou na primeira
  mensagem de chat**. Ela fecha **só no botão** "Encerrar live e ver
  relatório": o fim da live na plataforma é ignorado. Se o OZ Live reinicia
  no meio, ele retoma o mesmo arquivo (o arquivo ainda está sem `fim`).
- O arquivo é gravado a cada 15 s enquanto a live está aberta, e de novo ao
  fechar.
- Campos principais:
  - `inicio`, `fim`, `duracaoMs`, `plataformas`, `titulos`;
  - totais: `mensagens`, `chattersUnicos`, `topChatters`, `presentes`
    (quantidade e diamantes por plataforma), `seguidores`, `membros`,
    `viewers` (pico e média), `comandos`, `raids`;
  - listas com tempo: `listaMarcadores`, `listaClipes`, `listaReplays`;
  - `melhoresMomentos`: até 20, calculados ao fechar.
- **Ao fechar, as `fatias` saem do arquivo.** Com elas saem a curva de
  eventos a cada 10 s, a lista completa de chatters e o histórico de
  viewers. Só ficam os totais e os melhores momentos.

### Como marca o tempo

- `t` = **milissegundos desde o `inicio` da sessão**, medido pelo relógio do
  PC (`Date.now() - inicio`). As marcações também guardam `em` (data e hora
  ISO, em UTC).
- A live é dividida em **fatias de 10 s**: fatia `i` = `t` de `i×10 s` a
  `(i+1)×10 s`. Melhores momentos guardam `inicioMs`/`fimMs` e o mesmo tempo
  em texto (`inicio`/`fim`, `HH:MM:SS`).
- **Cuidado para o app de cortes:** o zero do relatório é quando o OZ Live
  viu a live (aviso de início ou primeira mensagem), **não o zero do VOD**.
  Abrir o OZ Live depois de começar, ou o chat demorar, desloca tudo. Somar
  isso ao atraso da transmissão (ver "Fluxo proposto"): o ajuste de diferença
  é obrigatório.
- O `.txt` de marcações (`Documentos\OZ Live\Marcações`) usa **outro zero**: a
  última conexão de plataforma. O tempo do `.txt` e o do JSON podem não bater;
  o app de cortes deve ler o JSON.

### Como grava cada marcação

| Marcação | O que o relatório guarda | Precisão do tempo |
| --- | --- | --- |
| **Chat agitado** | Não é uma marcação. Cada mensagem conta +1 na fatia. Ao fechar, cada fatia ganha uma nota (pesos: chat 1, seguidor 3, presente 5, membro 8, "clipa" 10, raid 25, diamante 0,05, gente entrando 2). Vira **pico** se a nota for ≥ 12 e ≥ 2,5× a média dos 10 min anteriores; picos a menos de 30 s se juntam. Entra em `melhoresMomentos` com o motivo "chat acelerado". | Fatia de 10 s |
| **"clipa" escrito no chat** | Mensagem que bate na lista ("clipa", "clipe", "cortou", "que jogada", "olha isso", "insano", "absurdo", "kkkk", "gg"…) conta na fatia como `clipes` (peso 10). **Não guarda a mensagem, o autor nem o segundo exato**: só aparece como motivo "o chat pediu clipe" num melhor momento. | Fatia de 10 s, e só se virar pico |
| **`!clipa` / `!clipe` (comando)** | É uma regra do bot com a ação "marcar tempo". O nome do comando é o que o dono configurou (o exemplo do código é `!clipa`). O texto depois do comando vira o rótulo. Grava em `listaMarcadores` `{t, rotulo, em}`, igual ao botão do Dashboard e ao atalho do OZ Keys. Não guarda quem marcou nem por onde. Marcação a até 30 s de um pico vira momento **"duplo"**; sozinha vira **"manual"**. | Segundo exato (ms) |
| **Doação / presente** (TikTok, Kick, presente de inscrição na Twitch, Gamerfy) | Soma `quantidade` e `diamantes` nos totais e na fatia. **Não fica uma lista de presentes** (quem, o quê, quanto, quando). | Fatia de 10 s, e só se virar pico |
| **Combo** (TikTok) | Não tem tratamento próprio no relatório. O TikTok manda o mesmo presente várias vezes com a contagem subindo, e o relatório **soma todas** (combo de 5 conta 1+2+3+4+5 = 15). Os diamantes somam o valor de um presente a cada aviso. **Os totais de combo saem inflados.** (A Live Infinita já trata isso direito; o relatório não.) | Fatia de 10 s |
| **Live Pix** | **Não entra no relatório.** O evento existe (alerta, ranking, Live Infinita), mas o relatório ignora. O mesmo vale para Super Chat (YouTube) e bits (Twitch). | — |

Também com tempo exato: `listaClipes` (clipe criado pela Gamerfy: título,
link, autor) e `listaReplays` (Replay Buffer do OBS salvo num pico, numa
marcação ou na mão: motivo e arquivo).

### O que isso muda no app de cortes

- **Prontos para usar:** `listaMarcadores` (tempo exato), `listaClipes`,
  `listaReplays` e `melhoresMomentos` (janela de 10 s ou mais, com motivos e
  tipo duplo/automático/manual).
- **Faltam para a análise descrita acima.** **Aprovados pelo dono em 29/10** (feitos numa sessão no PC):
  1. lista de eventos com tempo exato: presente (valor; combo contado uma
     vez, no fim), Live Pix, Super Chat, bits e cada "clipa" do chat (sem
     guardar o texto inteiro);
  2. manter as `fatias` no arquivo final (curva do chat para achar começo e
     fim; um número por 10 s, pouco espaço);
  3. corrigir a soma dos combos;
  4. guardar a hora de início que a plataforma informa (quando houver),
     para acertar o zero do VOD.

### Ajustes feitos no OZ Live (29/10, aprovados pelo dono)

Os 4 itens acima estão no código, no worker. Os testes ficam em
`worker/test/relatorios.test.js` (`npm test`): são 10 testes e todos passam. Antes
o worker não tinha nenhum teste. A mudança ainda não foi publicada numa versão
do OZ Live.

1. **Eventos com tempo exato:** o campo novo `eventos` traz `[{t, tipo, plataforma, usuario, ...}]`.
   - `presente`: com `presente`, `quantidade` e `diamantes`.
   - `livepix`: com `valor` em R$.
   - `superchat`: com `valor` como texto da moeda, por exemplo "R$ 10,00".
   - `bits`: com `bits`.
   - `clipa`: cada mensagem do chat que bate na lista do "clipa".
   - Não guarda o texto de nenhuma mensagem.
   - O Live Pix de teste (botão "testar") não entra.
   - Os totais ficam no campo novo `doacoes`: `livepix {quantidade, valor}`,
     `superchat {quantidade}` e `bits {quantidade, total}`.
   - Live Pix, Super Chat e bits também contam como "presente" na fatia.
     Assim eles passam a pesar nos melhores momentos, o que antes não acontecia.
   - Limite de 20.000 eventos por live.
2. **Fatias no arquivo final:** `fatias` (a curva a cada 10 s) não sai mais
   ao fechar.
3. **Combos:** a regra está em `worker/src/combos.js` e é a mesma da Live
   Infinita.
   - No TikTok, um combo conta uma vez só, no fim, com a quantidade total.
   - `diamantes` = valor de um presente × quantidade.
   - Os outros presentes do TikTok contam na hora.
   - Sem os campos de combo, a quantidade é deduzida pela contagem.
   - Presentes das outras plataformas somam direto, como antes.
4. **Zero do VOD:**
   - `inicioPlataforma` guarda a primeira hora de início informada por cada plataforma:
     - Twitch: `started_at`;
     - Kick: `created_at`, convertido de "AAAA-MM-DD HH:MM:SS" em UTC.
   - `deslocamentoVodMs` = início do relatório − início na plataforma.
   - O tempo no VOD é `t + deslocamentoVodMs[plataforma]`.
   - YouTube e TikTok ainda não informam a hora: nesses, o ajuste manual de
     diferença continua necessário.

**Relatórios antigos:** continuam abrindo. Os campos novos são opcionais, e um
relatório antigo ainda aberto é retomado e ganha os campos novos (há testes dos
dois casos).

## Como a análise funcionaria (proposta da IA)

As marcações são de momentos que já passaram: o app olha minutos antes e
depois de cada uma.

1. **Janela por tipo de marcação** (valores iniciais, a ajustar com lives reais):
   - `!clipe` / "clipa": o momento está **antes** (uns 10 s a 1 min).
   - Chat agitado: **antes** (uns 5 a 30 s).
   - Doação, combo, Live Pix: o bom costuma ser **depois** (a reação do streamer).
   - Somar o atraso da transmissão (5 a 15 s entre streamer e público).
2. **Juntar marcações próximas** num momento só; mais sinais = momento mais
   forte. Ordena por fato medido (quantas pessoas reagiram), sem "nota de
   viralidade" (decisão de 20/10).
3. **Achar começo e fim exatos** na janela: volume do streamer (grito, risada)
   e do jogo, o que o streamer fala (transcrição), a curva do chat. Começa num
   ponto calmo antes (contexto) e termina quando a reação acalma.
4. **Lista de momentos** para a pessoa aprovar/descartar, ajuste simples,
   exportar `.ozvideo` já em 9:16 com legenda.

## Caminhos

- **A (recomendado pela IA):** app OZ próprio, do zero, com as ideias do
  estudo. Código e marca nossos, sem internet, Windows, reaproveita o OZ Vídeo.
- **B:** partir do código do SupoClip. Mais rápido, mas o app inteiro precisa
  ser de código aberto (AGPL), depende de nuvem/servidor (custo fixo) e é
  Python + site. Não pode usar o nome "SupoClip" (marca de outra pessoa).

O arquivo `.ozvideo` ligando os dois apps não "contamina" o OZ Vídeo em
nenhum dos caminhos: são programas separados.

## Respostas do dono (27/10)

- **Vídeo vem do VOD**, mas o app **não analisa a live inteira**: vai direto
  nos pontos marcados.
- **App local** (no PC, sem servidor). Com isso o caminho fica o **A**.
- **A hora da marcação é o tempo da live** (não o relógio do PC).
- **OZ Live** é um app de chat multistream com a parte de relatórios.
- **OZ Clips** só baixa: lives, vídeos e cortes de lives (a pessoa cola o link
  e diz o tempo de início e de fim).

## Fluxo proposto (com as respostas)

1. Pessoa abre o relatório do OZ Live e cola o link do VOD.
2. O app lê as marcações (tempo da live = tempo do VOD).
3. Para cada momento, **baixa só a janela em volta** (ex.: 2 min) pelo
   download por trecho do OZ Clips. Live de 3 h com 15 marcações vira uns
   30 min baixados e analisados.
4. Analisa cada janela no PC e acha começo e fim exatos.
5. Lista para aprovar, ajuste simples, exporta `.ozvideo`.

Cuidado: Twitch e YouTube às vezes cortam ou mudam o começo do VOD, e uma
live que caiu e voltou vira dois VODs. Prever um ajuste de diferença (o app
confere; a pessoa corrige).

## Onde mora (conversa de 27/10)

- **Dentro do OZ Clips: descartado pelo dono.** O OZ Clips deve continuar super
  simples; somar funções aumenta o risco de ele quebrar com frequência.
- Ficam duas opções (decisão do dono):
  - **App próprio de cortes** (a IA recomenda): função clara, leve; usa o
    motor de download do OZ Clips como peça compartilhada, preso a uma versão,
    sem mudar o OZ Clips.
  - **Dentro do OZ Vídeo** ("Cortes da live" na tela inicial): quase tudo já
    existe (transcrição, legenda, rosto, IA, `.ozvideo`), mas pesa o editor e
    aumenta o risco de quebra nele.

## Legenda e publicação (propostas da IA, 27/10)

- **Legenda:** o app de cortes já transcreve para achar as bordas, então gera
  a legenda com um preset simples; o `.ozvideo` chega com ela e o OZ Vídeo
  edita. Mesmo motor e mesma pasta de modelos nos dois apps (sem baixar o
  modelo duas vezes). Alternativa: legenda só no OZ Vídeo.
- **Publicação direta: depois.** YouTube só fica público após auditoria do
  Google; TikTok exige aprovação (senão, posts privados); Instagram exige
  conta comercial, aprovação da Meta e o vídeo num link público (servidor =
  custo fixo). Primeira versão: exportar pronto + botão que abre a pasta e a
  página de envio de cada rede.

## O que fica em cada app (decidido pelo dono, 27/10)

- **App de cortes (app próprio, novo):** achar os momentos, ajuste rápido do
  corte, **legenda com alguns presets (mais limitados)**, juntar vídeo/vinheta
  pronta (abertura/encerramento) e adicionar música. Foco: sair pronto rápido.
- **OZ Vídeo:** o refinamento: efeitos, transições, motion. O app de cortes
  manda para ele pelo `.ozvideo`.

Propostas da IA para isso:
- Música com o "abaixa sozinha na fala" que o OZ Vídeo já tem.
- Presets de legenda e vinhetas vindos dos mesmos packs (`.ozpack`) do OZ
  Vídeo; o app de cortes mostra só uma parte.
- Primeira versão: só música do próprio usuário (biblioteca embutida envolve
  licença e custo).

## Três níveis e análise (decidido pelo dono, 27/10)

| Quer… | App |
| --- | --- |
| Só baixar (apresentação, ou o layout da live já deixa o corte pronto) | OZ Clips |
| Baixar + legenda + vinheta + música, rápido, com análise | App novo ("OZ Vídeo Viral", nome provisório) |
| Edição profissional | OZ Vídeo |

O app novo também faz **ranking** dos momentos, **sugere título e
descrição** e dá **nota de viral**. A nota de viral fica só nele; a Análise
do OZ Vídeo continua sem ela.

Observação da IA: nota de viral só da IA é palpite; fica confiável quando é
comparada com o resultado real dos posts (como o SupoClip faz).

## Ideia em debate: "tráfego" para criadores

Um app (ou parte de um) que analisa as redes sociais do criador e vira base
de dados para a nota de viral aprender com o público dele.

- **A favor:** fecha o ciclo postar → medir → escolher melhor; dá para fazer
  no PC (o criador entra com a conta dele; o app busca os números ao abrir).
- **Regras das redes:** YouTube libera os números do próprio canal; Instagram
  exige conta comercial/criador e aprovação da Meta; TikTok libera pouco e
  exige aprovação.
- **Só a conta do próprio criador:** analisar perfis de outros é raspagem,
  contra as regras das redes (bloqueio, risco jurídico).
- **LGPD:** termos de uso e política de privacidade.
- **Proposta da IA:** começar como aba "Desempenho" no app novo; virar app
  próprio só se crescer (foco: já são vários produtos antes do lançamento do
  OZ Vídeo).

## OZ Analytics como base do "tráfego para criadores" (27/10)

O dono contou que o "App de Tráfego" é o **OZ Analytics** (`ovaltz/oz-analytics`,
foco em gestão de tráfego para empresas/agências) e pensou numa **versão para
criadores** que alimente o app novo com dados além dos relatórios do OZ Live.

O que a IA viu no OZ Analytics (commit `1659d7d`, 24/10):
- **App web com servidor** (Next.js na Vercel + banco Neon, plano grátis);
  núcleo sem tela em TypeScript.
- Já tem o objetivo **Orgânico** (engajamento por post, alcance, seguidores,
  visualizações), ranking com mínimo de dados e alerta de **gancho fraco**
  (retenção dos 3 primeiros segundos).
- Entrada por **planilha** (YouTube, Meta, TikTok…) desde o primeiro dia;
  conexão direta pelas APIs conforme as aprovações saem; página de
  privacidade (LGPD) já prevista para a Meta e o Google aprovarem.
- Regra do Claude: sugere, pessoa aprova; botão "Levar para o Claude".

Consequência: **as aprovações das redes e as conexões são a parte difícil, e
o Analytics já está fazendo.** Fazer de novo no app de cortes seria dobrado.

**Decisão do dono (27/10): não juntar os apps.** O OZ Analytics continua focado
em agências; a parte de criador talvez não tivesse apelo como diferencial lá.
A proposta abaixo ficou **descartada** e foi trocada pela aba "Desempenho"
(seção seguinte).

Proposta descartada:
- **Versão criador = um perfil do OZ Analytics** (mesmo núcleo, mesmas
  conexões e aprovações), com telas para o criador: "o que funcionou",
  melhores ganchos, duração e horários.
- **O app de cortes (local) recebe só o resumo** "o que funciona com o meu
  público" do Analytics e usa como desempate na nota de viral (como o SupoClip).
- Começar sem conexão: o criador importa a planilha do YouTube Studio /
  Instagram / TikTok, como o Analytics já faz.
- Atenção: o Analytics é web e com servidor; o app de cortes é local. A
  ligação entre os dois precisa funcionar sem internet (o app de cortes
  funciona sem o resumo).

## Aba "Desempenho" no app de cortes (confirmada pelo dono, 27/10)

- O criador importa a planilha do YouTube Studio / Instagram / TikTok: sem
  aprovação das redes, sem servidor, tudo no PC.
- A nota de viral aprende com os cortes que deram certo com o público dele.
- Aproveita as ideias do Analytics (ler planilhas, mínimo de dados, gancho
  fraco) sem código em comum: cada app independente.
- Conexão direta com as redes: depois, se crescer.

## Publicação direta (27/10)

**Objetivo decidido pelo dono:** subir uma vez, o app adapta título e tags
para cada rede e deixa tudo programado.

Como as redes funcionam hoje (pesquisa de 27/10; conferir ao implementar):
- **YouTube:** envio direto e **agendamento pelo próprio YouTube** (publica
  com o PC desligado). Sem auditoria do Google, tudo fica privado; há limite
  de envios por dia para o app inteiro (fontes divergem no número).
- **TikTok:** envio direto ou rascunho para a pessoa terminar no app. Sem
  agendamento pela ligação oficial. Sem auditoria: no máximo 5 pessoas por
  dia, só conta privada.
- **Instagram/Facebook:** o vídeo precisa estar num **link público**; o
  Instagram não agenda pela ligação oficial (quem segura o post é o app).
  Conta comercial/criador ligada a página, aprovação da Meta, normalmente
  verificação de empresa (CNPJ). Limite de posts por dia por conta.
- **Kwai** sem ligação oficial; **X** cobra.

Título e tags por rede: a IA escreve uma versão por rede (YouTube: título,
descrição, tags; TikTok e Instagram: legenda com hashtags; Facebook: texto);
uma tela com uma aba por rede para revisar; o app confere os limites.

Caminhos para agendar TikTok e Instagram (o YouTube agenda sozinho):
- **A. App no PC rodando escondido** (perto do relógio): grátis, local; se o
  PC estiver desligado, posta quando ligar e avisa. Instagram ainda precisa
  de um espaço temporário na internet para o link público.
- **B. Servidor pequeno nosso:** funciona com o PC desligado e resolve o
  link do Instagram; servidor para manter e espaço de vídeo (custo cresce).
- **C. Serviço pronto** (já auditado): mais rápido; mensalidade por usuário.

**Decidido pelo dono (27/10): começar pelo "assistente de postagem"**, sem
aprovação das redes. Por rede: um botão abre a página de envio e a pasta com
o arquivo pronto; "copiar" ao lado de cada texto, na ordem que a rede pede;
lista por corte (YouTube ✓ · TikTok ✓ · Instagram pendente); data sugerida.
A pessoa arrasta, cola, põe a data e programa (YouTube Studio, Meta Business
Suite, TikTok Studio agendam). Uns 30 s por rede.

Depois: postagem automática rede por rede (YouTube primeiro) conforme as
aprovações saírem; os caminhos A/B/C acima voltam a valer nessa hora. A
verificação da empresa na Meta (CNPJ, privacidade, termos) é por empresa e
serve para o OZ Analytics e este app.

Descartado: robô que clica no navegador como se fosse a pessoa (contra as
regras das redes; pode derrubar a conta do criador; quebra quando o site muda).

## Linguagem do OZ Clips

O repositório `ovaltz/oz-suite` (público) só tem o arquivo de atualização do
app "OZ Suite", feito em **Tauri** (Rust por baixo, tela em web). O código do
OZ Clips e do OZ Live não está nos repositórios que a IA consegue ver
(`oz`, `oz-agencia`, `oz-analytics`, `oz-suite`).

Conferido no PC do dono (29/10): **OZ Clips é Python** (tela web em pywebview,
empacotado com PyInstaller). O **OZ Live** tem a tela em Tauri e o worker
(chat, relatórios) em **Node.js**.

## Perguntas em aberto para o dono

- **Nome** do app novo ("OZ Vídeo Viral" é provisório).
- **Onde está o código** do OZ Clips (o do OZ Live e o formato do relatório: ver "Relatório do OZ Live").
- **Relatório de exemplo** do OZ Live: o dono vai gerar e mandar (a pasta está vazia neste PC).
- **Completar o relatório** do OZ Live com os eventos que faltam (ver "O que isso muda no app de cortes").
