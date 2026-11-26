# Decisões

Formato: data · decisão · motivo. A mais nova no topo.
Decisão de produto é do dono; a IA registra.

## 2026-11-15 — Novo app: OZ AI Studio (agregador de IA do Studio)

- **Nome provisório: OZ AI Studio.**

### Decidido pelo dono
- **Novo app do OZ Suite Studio**: agregador de IA para gerar imagem, vídeo, áudio e texto, com interface fácil na linha do Magnific/Higgsfield. · O ComfyUI é poderoso, mas confuso de configurar.
- **Começa pelo chat.** A pessoa conversa e a IA gera o que for preciso. · Igual à conversa dono ↔ Claude.
- **Cérebro do chat à escolha:** conectar o Claude da própria pessoa ou usar uma IA que roda local.
- **Todos os tipos já na primeira versão** (imagem, vídeo, áudio, texto e vetor).
- **Começa com poucos modelos bons por tipo (2 ou 3)**, com o app já desenhado para todos. · Sai mais rápido e sem bugs; outros modelos entram depois. Os primeiros saem dos que o dono já baixou.
- **Loja de modelos com download de um clique** e aviso de compatibilidade com a máquina (memória, placa de vídeo); dá para baixar mesmo com aviso.
- **Todo modelo aprovado fica disponível para baixar**, mesmo os pesados; o selo 🟢🟡🔴 só avisa.
- **Nota de qualidade de 0 a 5 estrelas em cada modelo**, para a pessoa escolher entre qualidade e peso. · Junto do selo de compatibilidade, a pessoa decide sabendo o que ganha e o que custa.
- **Caminho C: local primeiro, nuvem como opção.** Como a nuvem funciona fica para depois (em aberto).
- **Ao baixar um modelo pesado demais, o app avisa e sugere uma alternativa** que roda bem na máquina, com qualidade próxima (mostrando as estrelas das duas). A pessoa ainda pode baixar o pesado.
- **(Substituída mais abaixo no mesmo dia: o modo Conversa foi descartado.)** **Dois modos: Conversa e Studio.** Conversa = chat simples que vai gerando. Studio = tela infinita (estilo Figma) com chat flutuante: a pessoa sobe briefing, textos, referências, anotações, e ali ficam as imagens, vídeos e áudios gerados, com o histórico do que aprovou e alterou. É a tela onde ela organiza e enxerga o projeto inteiro; a IA enxerga tudo o que está nela.
- **Blocos ligados no Studio, para dar contexto (não para montar motor).** Diferente do ComfyUI: o bloco é uma etapa do trabalho (texto da cena → imagem → vídeo → áudio); puxar uma ligação de um bloco gera o próximo usando o anterior como contexto. O motor é escolhido pelo app.
- **Memória do projeto em Markdown, escrita durante a conversa**, para trocar de IA (Claude ↔ open source) no meio sem perder contexto. Mesma ideia do nosso `docs/estado.md`.
- **Várias contas Claude por chave de API, troca manual.** Cada projeto escolhe a conta (pessoal, agência…); nada de pular de conta sozinho para fugir de limite. Acabou o limite → segue com IA local. Pendente: conferir nos termos da Anthropic se assinatura Pro/Max pode ser usada no app.
- **Passagem de bastão com qualidade:** toda troca de IA deixa registro completo para a próxima continuar no mesmo nível (ver "Memória do projeto" em `docs/ideias/agregador-de-ia.md`).
- **Bloco do meio alterado → os seguintes ficam marcados "desatualizado", nada é refeito sozinho nem cobrado.** O bloco antigo continua lá, utilizável, como histórico do que deu errado; refazer só se a pessoa pedir. · Às vezes o desatualizado ainda serve para alguma coisa.
- **Blocos são opcionais.** O chat pode fazer tudo e criar os blocos sozinho; quem quiser enxerga e mexe no fluxo.
- **Conexões via MCP, começando pelo Magnific.** A pessoa conecta a conta dela (login OAuth); o serviço vira mais um motor ao lado dos locais, com estrelas e custo em créditos mostrado antes de gerar. O gasto é da conta da pessoa; o app nunca gasta crédito sem avisar. Outros serviços com MCP entram pela mesma porta.
- **Só tela infinita: o modo Conversa foi descartado.** O app inteiro é o Studio. O chat continua como caixa flutuante dentro da tela (confirmado pelo dono).
- **Técnica: Tauri 2 + React/TypeScript na interface, Rust no motor (detecção da máquina, downloads, ComfyUI, chaves, Claude, MCP).** · Tela infinita e chat com mídia ficam muito melhores em web; Rust mantém a família OZ e facilita a ponte com o OZ Vídeo; app leve; só Windows = WebView2 (Chromium) sem surpresas. egui e Electron descartados.
- **Motor OZ por cima do ComfyUI.** ComfyUI roda escondido como processo separado; nossa camada (fluxos prontos, escolha de modelo, fila, memória, conexões) é trocável no futuro. Conferir licença GPL-3.0 do ComfyUI antes de distribuir.
- **Downloads de modelos pelo OZ Downloader, não pelo do ComfyUI**, que é lento. O OZ Downloader já existe (criado pelo dono em 2026-11-15, estilo OZ Clips, baseado no aria2c: vários pedaços ao mesmo tempo, retomada). Falta saber em que repositório está para integrar.
- **O OZ AI Studio usa o seu próprio ComfyUI portátil** (versão NVIDIA oficial, com Python embutido), instalado pelo app numa pasta dele. · Versão controlada por nós e testada com os nossos fluxos, isolada do que a pessoa tiver instalado: menos bugs e suporte mais simples. Quem já tem ComfyUI (portátil ou Comfy Desktop) pode apontar para ele, como opção avançada. Pasta de modelos separada do ComfyUI, para trocar de versão sem perder modelos.
- **Pedidos do dono no teste (2026-11-16):** (1) **Loja de modelos** dentro do app, com busca e botão Baixar que já cai na pasta do tipo certo, no lugar de colar link (é a Loja já decidida, com estrelas e selo; entra num próximo marco); (2) **modelo novo disponível sem reiniciar** (feito: a lista se atualiza ao voltar para o app e tem botão Atualizar; o ComfyUI já enxerga arquivo novo porque relê a pasta quando ela muda); (3) **trocar o modelo do chat na hora**, num seletor no próprio chat, sem ir em configurações (entra no marco 3, do cérebro do chat).
- **Loja de modelos no app (pedido do dono, primeira versão em 2026-11-16):** catálogo curado embutido (`crates/oz-ai-motor/dados/loja.json`), só pacotes oficiais do ComfyUI (Comfy-Org no Hugging Face, sem nós extras): Z-Image Turbo, FLUX.2 Klein 4B, Wan 2.2 5B, MiniMax H3, ACE-Step 1.5 Turbo. Cada um com estrelas (estimadas até a bancada medir), selo, licença e os arquivos; Baixar baixa só o que falta, direto na subpasta certa; modelo vermelho abre o aviso com a sugestão mais leve. Versões escolhidas para placas sem NVFP4 (RTX 30/40): int8/fp8 em vez de nvfp4. Voz (ex.: Chatterbox) ainda não entra: precisa de nós extras no ComfyUI.
- **Fluxos de geração (Motor OZ) sempre copiados dos fluxos oficiais do ComfyUI** (blueprints e pacote `comfyui-workflow-templates`), com nós e valores conferidos no código-fonte do ComfyUI; ajustes só de tamanho/duração para caber na placa de 12 GB. Primeiros: Z-Image Turbo (imagem), Wan 2.2 5B (vídeo, 960×544, até 5 s), ACE-Step 1.5 Turbo (música). O chat chama a geração por ferramentas (`gerar_imagem`, `gerar_video`, `gerar_musica`), com a entrada conferida antes de executar.
- **IA local no chat pelo Ollama** (programa gratuito, `127.0.0.1:11434`): aparece no mesmo seletor ("IA local (Ollama, grátis)"), não precisa de chave, usa a mesma memória do projeto e as mesmas ferramentas de geração; a memória também é atualizada por ela. Modelo sugerido para 12 GB: Qwen3.5 9B. A troca é manual (decisão anterior).
- **Voz (narração) com o Chatterbox, motor próprio do app (decisão do dono, 2026-11-16: "o que é bem próximo do ElevenLabs").** O ComfyUI não tem voz local (só serviços pagos). O app instala sozinho, pela Loja, um ambiente Python só da voz (uv 0.13.8 conferido por SHA-256, Python 3.11, PyTorch 2.6 cu124, `chatterbox-tts` 0.1.7, MIT) e liga um servidor nosso (`apps/oz-ai-studio/voz/servidor_voz.py`) só no próprio computador. Multilingual (português e mais 22 idiomas) e Turbo (inglês); clona uma voz de um áudio da tela. Os modelos ficam em `Modelos\voz`. Ferramenta do chat `gerar_voz`.
- **Tela inicial com os projetos (pedido do dono, 2026-11-16):** o app abre no Início: "O que vamos criar hoje?", criar projeto com nome, cartões dos projetos (capa = primeira imagem, quantos blocos, há quanto tempo) e o botão Modelos de IA (a Loja). Cada projeto é uma pasta em `Documentos\OZ AI Studio\Projetos`; o último aberto fica lembrado. Dentro do projeto: clicar em "OZ AI Studio" volta ao Início; botão **Salvar** (e Ctrl+S), além do salvamento automático.
- **No chat, Enter pula linha e Ctrl+Enter envia** (pedido do dono).
- **Rumo novo do OZ AI Studio (decidido pelo dono em 16/11, via PC; detalhes em `docs/testes/relatorios/2026-11-16-1010-pc.md`):** foco em imagem, voz e texto; vídeo só se o MiniMax H3 reduzido (GGUF) rodar bem na 3060, senão vira opção paga ou sai. Ordem: (1) decidir o vídeo; (2) sites e protótipos pelo chat com o Claude, com prévia ao vivo num bloco e exportar a pasta; (3) ferramentas de texto prontas usando o `projeto.md`; (4) IA local de ~14B e escolha automática entre local e Claude (com "rascunho local, revisão no Claude"); (5) ajustes de voz (voz de referência, pontuação). A voz foi achada "meio estranha, mas passa".
- **DeepSeek como mais um cérebro do chat (pedido do dono, 2026-11-16; fazer quando o projeto voltar).** A DeepSeek tem endereço oficial no formato da API do Claude (`https://api.deepseek.com/anthropic`), então reaproveita o `cerebro` trocando endereço, chave e modelo (`deepseek-v4-pro`, `deepseek-v4-flash`). No seletor: grupo "DeepSeek (sua chave de API)"; chave no cofre do Windows; mesma memória e ferramentas. Não mandar `fallbacks`/`anthropic-beta` nem `output_config.effort` para ela. Antes de liberar: conferir na prática o uso de ferramentas e comparar a qualidade lado a lado com o Claude. Avisar na tela que os servidores ficam na China (privacidade de projetos de cliente).
- **Visão do OZ AI Studio (decidida pelo dono em 21/11):** ser a ferramenta de criação dele, onde um projeto inteiro nasce e termina dentro do app: texto, roteiro, imagem, vídeo, voz, música, site e aplicativo. A tela infinita (Studio) é o lugar do projeto; o chat é quem faz. Próximo passo: a IA propõe a ordem das fases para o dono escolher.
- **Decisões do dono em 26/11 (respostas da nuvem; só anotar, não programar ainda):**
  (1) **Vídeo MiniMax H3: opção A** — stable-diffusion.cpp (MIT) como 2º motor só para o H3, com
  os GGUF do unsloth (ref2va para personagem fixo); ver `docs/ideias/video-minimax-h3.md`.
  (2) **Flow: pode ser pelo Chrome logado** do dono (MCP de terceiros que controla o navegador),
  aceitando o risco de quebrar quando o Google mudar o site. (3) **Magnific: sim**, pelo MCP
  oficial (entra pela conta dele no navegador; gasta créditos do plano pago; confirmar antes de
  gastar). (4) **PC do dono: 16 GB de RAM e 12 GB de vídeo (3060).** Consequência para o H3: o
  leitor de texto Q2_K_M (13,1 GB) mal cabe em 16 GB junto do Windows; testar primeiro e, se
  travar, usar o leitor menor de 4B (P-H3 / Qwen3-VL-4B com conector, que o stable-diffusion.cpp
  aceita) — conferir se ele mantém o ref2va (precisa da parte de visão). **Atenção (dono achou que
  o arquivo de 13 GB serviria para programar):** não serve. É um Qwen3-VL-32B cortado (50 camadas,
  sem a parte final) que só "lê" o pedido para o vídeo; não conversa nem escreve código. Para
  texto, site e apps no PC dele, a IA local é outra (Qwen 3.5 9B ou ~14B reduzido, pelo Ollama),
  e as duas não rodam ao mesmo tempo com 16 GB.
  Pergunta do dono: o resultado sai no site ou no app? Resposta: no app — o resultado volta para a
  tela como bloco (e no Magnific também fica no histórico da conta dele; no Flow também fica no
  projeto do Flow).
- **Pedidos do dono em 26/11 (OZ AI Studio):** (1) adicionar o **Inkling 2 Mini** (Thinking
  Machines Lab, Apache-2.0, 26B total / ~3,4B ativos, lê texto e imagem; no Ollama como
  `inkling-2-mini`, 18–20 GB → 🟡 na 3060) como IA local, junto de uma categoria "IA local" na
  Loja com download pelo Ollama; (2) **seletor de imagens/elementos na tela** (escolher blocos e
  mandar para o chat como contexto); (3) **mensagem de voz no chat**, para conversar falando ou
  gravar uma amostra de voz para usar de exemplo (clonar); (4) **opções de geração** de imagem e
  vídeo: quantidade e esforço (qualidade × rapidez); (5) **conexões por MCP** (Flow, Magnific e
  outros). Também: cenas montadas por **fios** (cada elemento ligado à nota da cena vira
  referência; feito em 21/11).
- **Ordem das fases do OZ AI Studio (aprovada pelo dono em 21/11, proposta pelo PC):** (1) base firme: Início, Salvar/Novo projeto, Ctrl+Enter (feitos em 16/11, falta o dono testar na tela), BUG-0023 da voz em AppData e o roteiro de tela da fase 3; (2) texto e roteiro: ferramentas prontas (roteiro, legenda, anúncio, briefing), IA local de ~14B, escolha automática local × Claude, DeepSeek; (3) imagem e personagem: FLUX 3 Klein × Z-Image na bancada, imagem a partir de referências, personagem fixo; (4) vídeo (decisão): MiniMax H3 reduzido (GGUF) + ref2va, Wan2GP como 2º motor, fila noturna; o teste decide se o vídeo fica local, vira opção paga ou sai; (5) voz e música: voz de referência, pontuação e pausas, música ligada ao roteiro; (6) site e app: prévia ao vivo num bloco, exportar a pasta, depois a orquestração (Claude planeja e revisa, executor faz) com tarefa piloto; (7) ponte com o OZ Vídeo (o gerado entra na timeline). · Começa pelo que já funciona e deixa o mais incerto (vídeo) para quando a base estiver firme. A ordem pode mudar se vídeo virar prioridade (fase 4 logo após a 1) ou se sites para clientes virarem o uso principal (fase 6 no lugar da 3).
- **Wan2GP (ideia registrada em 21/11):** programa gratuito e aberto feito para placas fracas; candidato a segundo motor de vídeo (Wan, LTX, Hunyuan), e a ideia de fila noturna de vídeos em lote.
- **Ideias registradas para quando o projeto voltar (conversas de 16 a 21/11; o dono não decidiu fazer ainda, só registrar):**
  - **Orquestração (o app como harness multiagente):** Claude como comandante (conversa, planeja) e revisor; DeepSeek ou IA local como executor (escreve código/texto); ciclo com limite de voltas; cada etapa como bloco ligado na tela. Serve para sites/protótipos e para economizar os limites do Claude. Também vale para o nosso fluxo de desenvolvimento (Claude planeja e revisa, agente com DeepSeek programa pelo repositório): fazer uma tarefa piloto antes de adotar.
  - **Gemini como cérebro:** plano grátis do AI Studio (Flash, Flash-Lite, Gemma) sem cartão; no grátis o Google pode usar os dados (não usar com material de cliente). Imagem/vídeo/música pela API só pagos; o Google AI Plus não libera API; o AI Pro traz US$ 10/mês de créditos de API (conferir antes de assinar).
  - **DeepSeek grátis para teste:** V4 Flash "free" pelo OpenRouter (50–200 pedidos/dia, instável); uso de verdade pela API paga.
  - **IA local na Loja:** categoria "IA local" com download de um clique pelo Ollama; 7–9B 🟢, ~14B 🟢/🟡 (comprimido), 32B 🔴 na 3060.
  - **FLUX 3 Image Klein na Loja:** 5,6B, aberto (out/2026), roda em 8 GB (INT8), edição e várias referências, comercial grátis abaixo de US$ 5 mi/ano (FLUX Kommunity License). Candidato a modelo de imagem principal; comparar com o Z-Image na bancada. Nenhum FLUX está instalado hoje (FLUX.2 Klein 4B está na Loja, não baixado).
- **aria2c automático:** o app procura sozinho (o escolhido → junto do app → OZ Downloader em `%LOCALAPPDATA%\OZ Downloader\bin` → o do sistema → a cópia que ele instalou). Se não achar nenhum, **instala sozinho** no primeiro download a versão oficial fixa 1.37.0, conferida pela impressão digital (SHA-256), na pasta de dados do app, com os arquivos de licença (GPL-2.0). Pedido do dono, 2026-11-16.
- **Só uma cópia do app aberta** (abrir de novo traz a janela existente para a frente): cada cópia ligaria o próprio ComfyUI.
- **O Claude do PC do dono pode baixar o que for preciso para testar** (autorizado pelo dono em 2026-11-15).
- **No PC do dono: mover os modelos (não duplicar 40 GB) para `C:\OZ AI Studio\Modelos` e desinstalar o Comfy Desktop**, ficando só o portátil do OZ (pedido do dono, 2026-11-15; com backup dos fluxos e saídas antes).
- **Código numa pasta deste repositório:** motor em `crates/oz-ai-motor`, app em `apps/oz-ai-studio` (fora do workspace Rust principal, que segue compilando no Linux).
- **Tela infinita com React Flow (`@xyflow/react`, licença MIT).** · Pronto para blocos ligados, zoom, minimapa; evita construir do zero.
- **aria2c embutido** (programa separado, licença GPL-2.0: só chamado, nunca misturado) e **pasta fácil de modelos** com subpastas no padrão do ComfyUI; o ComfyUI lê essa pasta via `extra_model_paths.yaml`. Modelos baixados por fora (OZ Downloader, navegador) é só colocar na subpasta.
- **Chat é chat de verdade, sem escrever prompt.** A pessoa fala do jeito dela; a IA pergunta com opções clicáveis, escreve o prompt sozinha e mostra o prompt só se a pessoa quiser ver.
- **Integração futura com o OZ Vídeo:** pedir dentro do OZ Vídeo, gerar no app novo e o resultado entrar direto na timeline.

### Como a IA propõe resolver (o dono pode mudar)
- ComfyUI roda escondido como motor; cada ação é um fluxo pronto, montado e testado por nós.
- A loja mostra a licença de cada modelo (alguns proíbem uso comercial).

## 2026-11-14 — Motion na lógica do After Effects, com IA própria

### Pedido do dono
- **Adiantar ao máximo a parte de motion: a base é a interface do After Effects e a versão de IA dela**, com os painéis internos e as configurações que essas ferramentas têm.

### Como a IA resolveu (o dono pode mudar)
- **Painéis dentro dos dois painéis que já existiam**, em vez de painéis novos no layout: esquerda vira "Elementos · Efeitos" e direita vira "Propriedades · Efeitos · Camada". · Não quebra o layout salvo de quem já usa e mantém a tela limpa; separar em painéis soltos fica para quando houver mais deles.
- ~~Nomes dos efeitos em inglês~~ → **mudado pelo dono (14/11): efeitos e parâmetros em português**, e ao passar o mouse uma explicação curta do que o efeito faz (e o nome no After). A busca acha pelos dois nomes; o projeto guarda o nome do After para o pacote.
- **"Criar com IA" devolve um roteiro de motion** (JSON) que vira camadas, keyframes e efeitos de verdade, tudo editável; nunca um vídeo pronto. · Segue a regra "nada fica travado". Mesmos dois caminhos da IA do editor: chave do Claude ou pelo site.
- **Trocar de pai não tira o elemento do lugar** (posição, rotação e escala são refeitas no espaço do pai novo, lidas no meio do motion).

## 2026-11-13 — Cortes entram dentro do OZ Vídeo

### Decidido pelo dono
- **O "app de cortes" (estilo OpusClip) não será um app separado: entra dentro do OZ Vídeo**, como modo "Cortes" na tela inicial. · Quase tudo já existe no OZ Vídeo (transcrição, seguir rosto, legenda, IA, 9:16, exportar) e o corte vai direto para a edição. Muda a decisão de 27/10 (app próprio).
- **Completo já na primeira versão:** podcast/vídeo falado (cortes pela fala) e live de jogo (cortes pelo relatório do OZ Live).
- Fluxo aprovado: escolher o vídeo (e o relatório, se for live) → lista de cortes com nota, título e legenda → exportar direto em 9:16 ou abrir no editor.
- Fica para depois: link do VOD baixando só as janelas, aba Desempenho, publicação direta.

## 2026-10-29 — Relatório do OZ Live completado para o app de cortes

### Decidido pelo dono
- **Aprovados os 4 ajustes no OZ Live:** (1) gravar cada evento com o tempo exato: presente (combo contado uma vez, no fim), Live Pix, Super Chat, bits e cada "clipa" do chat (sem guardar o texto inteiro); (2) manter as `fatias` (curva a cada 10 s) no arquivo final; (3) corrigir a soma dos combos; (4) guardar a hora de início informada pela plataforma, para acertar o zero do VOD. · Sem isso o app de cortes não acha o segundo certo nem o começo e o fim dos momentos. O código do OZ Live só está no PC do dono: os ajustes são feitos numa sessão lá.

## 2026-10-27 — Designer na linha Apple e design do dia a dia com a IA

### Decidido pelo dono
- **O agente `designer` também segue a linha Apple** (sofisticado, minimalista, limpo): ele cuida de como o app se apresenta; o `ux-ui`, de como se comporta.
- **O design do dia a dia passa a ser da IA.** · O dono é designer, mas nestes apps cuida mais da ideia; entra no design quando a IA não estiver acertando ou quando quiser algo específico. O que ele mudar vira regra. Identidade (cores da marca, fontes, logo) e a linha visual continuam com o dono. (Registrado no `AGENTS.md`, seção 3, e nos dois agentes.)

## 2026-10-27 — App de cortes alimentado pelo OZ Live

### Decidido pelo dono
- **App próprio, local (no PC), separado do OZ Clips.** · O OZ Clips tem que continuar super simples; somar funções faria ele quebrar com frequência.
- **Usa o VOD, mas analisa só os pontos marcados** no relatório do OZ Live (hora no tempo da live), não a live inteira.
- **No app de cortes:** ajuste rápido, legenda com alguns presets (mais limitados), vídeo/vinheta pronta e música. **No OZ Vídeo:** efeitos, transições e motion (o refinamento), recebendo o corte por `.ozvideo`. · Sair pronto rápido num app leve; o editor completo fica para quem quer refinar.

- **Três níveis na suíte:** só baixar → **OZ Clips** (apresentação, ou quando o layout da live já deixa o corte pronto); baixar + legenda + vinheta + música, rápido → **app novo** (nome provisório "OZ Vídeo Viral"); edição profissional → **OZ Vídeo**.
- **O app novo também analisa:** ranking dos momentos, sugestão de título e descrição e **nota de viral**. · A nota de viral entra só nele; a Análise do OZ Vídeo continua sem nota de viralidade (decisão de 20/10).

- **Os apps não se juntam: o OZ Analytics continua focado em agências, sem versão para criadores.** · São produtos diferentes; e não está claro se a parte de criador teria apelo suficiente como diferencial para agências.

- **Publicação no app novo: subir uma vez, deixar programado em todas as redes, com título e tags adaptados a cada uma.** · Evitar entrar em cada plataforma, fazer o upload e preencher título e tags em cada lugar. Ver `docs/ideias/app-de-cortes.md`.
- **Começar pelo "assistente de postagem", sem aprovação das redes:** o app deixa arquivo e textos prontos por rede, abre a página de envio e a pasta, tem "copiar" em cada texto e uma lista do que já foi postado; a pessoa arrasta, cola, põe a data e programa nas ferramentas das próprias redes. Postagem automática depois, rede por rede (YouTube primeiro), conforme as aprovações saírem. · Já tira a parte chata (pensar e digitar título e tags em cada rede) sem custo, sem servidor e sem esperar semanas de aprovação. Robô que clica no navegador descartado: contra as regras das redes, pode derrubar a conta do criador.

- **Aba "Desempenho" no app novo: confirmada.** O criador importa as planilhas que o YouTube Studio, o Instagram e o TikTok deixam baixar; a nota de viral aprende com os cortes que deram certo com o público dele. Sem aprovação das redes, sem servidor, tudo no PC; ideias do OZ Analytics sem código em comum. Conexão direta com as redes, depois. · Fecha o ciclo postar → medir → escolher melhor sem juntar os apps.

### Ideia em debate: app de "tráfego" para criadores
- Analisar as redes sociais do criador e usar esses números para alimentar o app novo (a nota de viral aprende com o público daquele criador). Proposta da IA (depois da decisão acima): aba "Desempenho" no app novo, começando por planilhas exportadas das redes, aproveitando ideias do Analytics sem código em comum; só a conta do próprio criador (sem raspar perfis de outros); atenção às regras de cada rede e à LGPD. Detalhes em `docs/ideias/app-de-cortes.md`.

### Ideia inicial (em debate antes das decisões acima)
- **Produto próprio para cortes**, inspirado no SupoClip: podcast pela fala; live de jogo pelas marcações do relatório do OZ Live (chat agitado, doações, combos, Live Pix, `!clipe`/"clipa"), analisando minutos antes e depois de cada marcação. Edição simples nele; edição pesada no OZ Vídeo por um `.ozvideo`. Detalhes, caminhos (app OZ do zero × partir do SupoClip/AGPL) e perguntas em `docs/ideias/app-de-cortes.md`.

## 2026-10-27 — Linha de UX/UI: estilo Apple

### Decidido pelo dono
- **UX/UI segue uma linha estilo Apple: sofisticado, intuitivo, minimalista e limpo.** Registrado no agente `ux-ui`. · O dono quer apps elegantes e fáceis, com o conteúdo como protagonista.
- Convive com o que já foi decidido: o feeling do Illustrator vale para *como se edita*; o estilo Apple, para *como a interface se apresenta e se comporta*; a identidade continua OZ (monocromática). Inspirar-se na filosofia da Apple, sem copiar a aparência (SF Symbols, telas, componentes, marca).

## 2026-10-26 — Agentes especializados (conversa no Claude Code)

### Decidido pelo dono
- **Cinco agentes no repositório** (`.claude/agents/`): `testador-de-bugs`, `designer`, `ux-ui`, `professor` (design instrucional: o app ensina como um professor ensinando uma criança) e `revisor-de-codigo`. · Ajudantes com uma função só, chamados pela sessão principal; valem para qualquer sessão do projeto.

### Técnico (a IA decidiu)
- Só o testador muda arquivos (escreve o teste que falha e o arquivo do bug; corrige só quando a tarefa pede). Designer, UX/UI e professor só leem e propõem; o revisor lê e roda testes. · Decisão de produto continua com o dono; os agentes propõem e recomendam.

## 2026-10-23 — Formato duplo: cópias sincronizadas (no lugar do espelho)

### Produto (o dono decidiu)
- Opção "completa": cada formato pode ter ajuste próprio por elemento. O dono vai descobrir no uso do dia a dia como prefere; dá para mudar depois.

### Técnico (a IA decidiu; impacto registrado)
- **Formato = cópia de cada clipe da principal**, na mesma trilha e tempo, posicionada onde o original aparece dentro da janela: `posição' = (posição - centro da janela)·k + meio do formato`, `escala' = escala·k`. A janela (centro no tempo, k) e o vínculo cópia↔original ficam nos metadados da sequência (`oz.formato`), que vão no arquivo do projeto.
- **Sincronização fora do histórico**: depois de cada mudança (revisão nova), o app reconstrói os formatos e troca o projeto atual no lugar (`bump_view`, sem passo novo). Como cada passo do desfazer guarda o projeto inteiro já sincronizado, Ctrl+Z/Ctrl+Y voltam principal e formatos juntos. Sem mudança, nada é trocado (comparação da sequência inteira).
- **Ajustes só do formato**: posição/tamanho mexidos na cópia (detectados comparando o Motion com o último que a sincronização escreveu) e motion refeito para o formato ("Ajustar só no 9:16": legenda refeita em pé, no máximo 2 palavras por vez, mesmo tamanho na tela). O tempo continua seguindo a principal.
- Formatos do jeito antigo (principal aninhada) são convertidos sozinhos, com a mesma janela.
- Limites: cortar/mover uma cópia dentro do formato volta ao tempo da principal na próxima sincronização; o motion ajustado não acompanha mudanças de estilo feitas depois na legenda da principal (refazer o ajuste).

## 2026-10-22 — IA: roteiro → vídeo

### Produto (o dono decidiu)
- Só o Claude. Dois caminhos: chave da API, ou "pelo site" para quem tem o Claude grátis (o app gera o pedido, a pessoa cola no claude.ai e traz a resposta). Modelo local só como download à parte, depois.

### Técnico (a IA decidiu; impacto registrado)
- **Script OZ (JSON) entre a IA e o app**: cenas (fala, mídia, duração, texto na tela, tarja, transição) + legenda, música, voz e cor. O mesmo script nos dois caminhos; o app executa com os comandos de sempre, num passo só de desfazer, depois do que já está na timeline.
- API por HTTP direto (Rust não tem SDK oficial), com o `ureq` que já baixava o modelo de transcrição: `claude-opus-5-5`, esforço `medium`, saída estruturada no esquema do script, `fallbacks: "default"` (se os filtros recusarem, outro modelo tenta no servidor).
- Legenda do roteiro com tempo estimado (palavras espalhadas pela cena); com a transcrição do áudio fica exata.
- Mídia citada que não existe vira cartão de texto (e aparece no resumo).

## 2026-10-22 — Ajuste só num formato

### Técnico (a IA decidiu; impacto registrado)
- **"Reposicionar só no 9:16" = cópia do clipe no formato, por cima da principal aninhada**, trazida para dentro da janela (reduzida só se não couber, folga de 4%), com o nome "<clipe> · só no 9:16". · O FilmCraft desenha a sequência aninhada inteira (não dá para esconder um clipe só dentro de um formato); como o original está fora da janela, a cópia não aparece em dobro. Um passo só no desfazer. O aviso do clipe some quando existe a cópia.
- Limite conhecido: a cópia não acompanha edições posteriores do original (corte, posição na timeline); se a janela andar até o original, ele aparece junto. Para isso e para "Quebrar linha só no 9:16" (a legenda está dentro da janela e não pode ser escondida no aninhamento) o formato precisaria virar cópias sincronizadas de todos os clipes, em vez de aninhar a principal. Não feito.
- **RESULTADO 9:16 ao lado do visor**: o formato montado pelo servidor de quadros em ¼ do tamanho, sem a tela esperar.

## 2026-10-20 — Formato de pack

### Técnico (a IA decidiu; impacto registrado)
- **Pack = pasta** em `%APPDATA%/oz-video/packs/<nome>/` com `pack.json` (`nome`, `autor`, `versao`, `app`) e um `.ozmotion` por preset (nome do arquivo = nome do preset). Simples de copiar, abrir no Explorer e versionar.
- Aplicar um preset **copia** o arquivo para a pasta de motions do projeto: o projeto nunca depende do pack (apagar/mudar o pack não estraga projetos).
- "OZ Básico" vem com o app, gerado pelo código, é só leitura e volta se apagado. Packs da pessoa são criados no próprio app ("Salvar como preset"), como o dono pediu (criar packs dentro do OZ Vídeo).
- Distribuir packs (arquivo único) fica para depois do lançamento com packs gratuitos.

## 2026-10-20 — Configurações: pasta de cache, memória e GPU/CPU

### Decidido pelo dono
- A pessoa escolhe a **pasta de cache**, **quanta memória RAM** o app usa e se a imagem é feita pela **placa de vídeo ou pelo processador**.

### Técnico (a IA decidiu; impacto registrado)
- Arquivo `%APPDATA%/oz-video/configuracoes.json` (gravação atômica; arquivo estragado = padrão, nunca impede de abrir).
- Cache padrão em `%LOCALAPPDATA%/oz-video/cache` (fora do perfil itinerante). Vai para lá: prévias de render do FilmCraft (`prefs.media_cache.location`), motions de projetos ainda não salvos e o projeto de exemplo. Botão "Limpar" mostra o tamanho e não apaga o que o projeto aberto está usando.
- Memória: de 0,5 GB até **metade da RAM do computador** (padrão 0,75 GB, o do FilmCraft); muda o cache do servidor de quadros na hora.
- "Processador (CPU)" desliga a prévia de GPU, a decodificação pela placa (`playback.hardwareDecoding = off`) e já abre a exportação sem a placa. Trocar de volta para GPU religa a prévia sem reiniciar.

## 2026-10-20 — Prévia pela placa de vídeo e regra de qualidade do Studio

### Decidido pelo dono
- **Regra do Studio: otimizado, sem bugs, fluido, fácil de usar e completo.** A regra de "app extremamente leve" não vale para o Studio. (Registrada no AGENTS.md.)

### Técnico (a IA decidiu; impacto registrado)
- **Visor pelo servidor de quadros + compositor de GPU do FilmCraft** (`filmcraft-ui-egui::frames::FrameServer` e `filmcraft-gpu::GpuCompositor`), mostrando a textura da GPU direto na tela; sem GPU (ou em erro de GPU) volta para a montagem no processador. Cache de quadros de 768 MB (o do FilmCraft).
- **Meia resolução tocando, resolução cheia parado.**
- Medido no PC do dono (projeto de exemplo, 5 s de play, meia resolução): mesma fluidez (~23,5 de 24 quadros/s) com **39% menos processador** (17,6 s contra 28,7 s de CPU).
- `Cargo.lock`: `gpu-allocator` apontado para `windows 0.62.2` (o do FilmCraft); com 0.54 o DirectX 12 do wgpu não compila.

## 2026-10-20 — Ajustes do primeiro teste do dono

### Pedidos do dono
- **Exportar no estilo CapCut:** nome do arquivo no topo, editável com um clique; escolher o formato na hora de exportar.
- **Selecionar vários keyframes com uma caixa** e mover juntos.
- **Mãozinha** sobre os clipes da timeline.

### Técnico (a IA decidiu; impacto registrado)
- Cursor de mão = `PointingHand` (no Windows, `Grab`/`Grabbing` viram as setas de mover). No visor continua a seta de mover (padrão de editor de imagem).
- Exportar: proporção (16:9 / 9:16 / 1:1; se o formato não existe, é criado ao exportar), arquivo (MP4 H.264, MP4 H.265, MOV ProRes HQ, GIF sem som), resolução pelo lado menor (720p, 1080p, 2K, 4K). A sequência exportada vai pelo parâmetro `sequence`, sem trocar a que está aberta. Nome com caracteres proibidos do Windows vira "-"; se já existir, "nome 2".
- **Resolução personalizada** (pedido do dono): largura × altura (16 a 7680, números pares), "Manter proporção" ligado por padrão; com proporção diferente do vídeo, escolha entre Encaixar (barras pretas, padrão), Preencher (corta) e Esticar — os modos de ajuste da exportação do FilmCraft.
- Grupo de keyframes: move com o mesmo deslocamento (na ordem certa para um não cair em cima do outro); um passo de desfazer.

## 2026-10-20 — Pacote para o After Effects (primeira versão)

### Técnico (a IA decidiu; impacto registrado)
- **Script `.jsx` gerado a partir do projeto do EffectCraft**, sem `.aep` (formato fechado). Cobre composições, precomps, texto, sólido, nulo, transformação com keyframes, interpolação e Easy Ease. Formas, mídia, câmera, efeitos, máscaras e expressões entram no relatório como "sem equivalente".
- **Teste de ida e volta no próprio EffectCraft** (`script.run` numa sessão limpa), que imita o modelo de objetos do After. · Valida o script sem ter o After na máquina; um teste num After de verdade continua pendente.
- **Destaque por palavra** só com `TextDocument.characterRange` (After novo), protegido por `if`, para não quebrar em versões antigas.
- **Keyframes do OZ em quadros inteiros** (o After empurra para o quadro ao importar; melhor nascerem certos).

## 2026-10-20 — Formato duplo (primeira versão)

### Técnico (a IA decidiu; impacto registrado)
- **Formato extra = sequência que contém a principal aninhada** (`timeline.place` com `sequence.nestSequences`), escala que preenche o quadro novo. · Conteúdo compartilhado de verdade (uma edição, todos os formatos) usando só recursos do FilmCraft; a janela do formato é a posição do clipe aninhado, animável.
- **Leitura da janela direto dos dados** (sem abrir a sequência do formato), porque é desenhada a cada quadro; escrita abre o formato, grava e volta.
- **Avisos:** elemento visível no cursor que atravessa a borda da janela; o que cobre a janela de lado a lado (vídeo de fundo) não conta. Calculados só quando algo muda.
- Ainda não há "conteúdo compartilhado, ajustes por formato" para elementos individuais (o plano pede: posição e tamanho de cada elemento por formato). Fica para a próxima etapa.

## 2026-10-20 — Roda de ferramentas (primeira versão)

### Técnico (a IA decidiu; impacto registrado — atalho e posições a confirmar com o dono)
- **Tecla provisória Q**, segurar/apontar/soltar; clique também escolhe; Esc cancela. · Q fica perto da mão esquerda e não é usada por outro atalho do OZ Vídeo.
- **8 posições fixas por contexto** (timeline / motion / keyframe no cursor). Curvas disponíveis: Linear, Ease in, Ease out, Ease in-out, Hold. Overshoot, Bounce e Elastic ficam para depois (não existem prontas no EffectCraft).

## 2026-10-20 — Análise de qualidade (primeira versão)

### Técnico (a IA decidiu; impacto registrado)
- **Medidor EBU R128 do FilmCraft** (LUFS integrado, pico real) sobre a mesma mixagem da exportação, numa thread.
- **Réguas por destino:** volume alvo -14 LUFS nos dois; silêncio máximo 0,7 s (curto) / 1,5 s (longo); primeira fala até 1,5 s (curto) / 6 s (longo). · Valores de mercado para cortes e YouTube; ajustáveis depois.
- **Silêncios pela transcrição quando existe** (entre palavras), senão pelo áudio (abaixo de -45 dBFS). Corte deixa 0,15 s de respiro de cada lado.
- **Correções pelos comandos do FilmCraft:** corte = marcar entrada/saída + `sequence.extract` (fecha o buraco em todas as trilhas); volume = `clip.audioGain` relativo em todos os clipes de áudio, limitado para o pico não passar de -1 dBTP.
- Notas sem dado para medir aparecem como "—" (não inventa nota).

## 2026-10-20 — Presets de legenda e entradas de texto

### Técnico (a IA decidiu; impacto registrado)
- **Pack "Essenciais" de legendas (grátis, de fábrica):** Clássico, Pop, Neon, Uma palavra, Karaokê, Minimalista. · Cobre os estilos mais pedidos em cortes; todos são só combinações do "nível rápido".
- **O `.ozmotion` de legenda guarda as palavras e o estilo** (campo opcional `oz.legendas`); trocar o preset refaz as camadas. Ajustes feitos camada por camada se perdem nessa troca (a tela avisa; Ctrl+Z volta). · Deixa o estilo "nunca travado" sem precisar transcrever de novo.
- **Entradas prontas:** Subir, Escala, Deslizar, Aparecer (nomes do protótipo; "Revelar" e "Glitch" ficam para quando houver máscara/efeito).

## 2026-10-20 — Alças dentro do motion

### Técnico (a IA decidiu; impacto registrado)
- **Arrastar uma camada na imagem desloca a posição inteira (valor e todos os keyframes)**; mudar o número no painel continua criando/atualizando o keyframe do cursor (regra do After). · Quem arrasta um texto espera levar o texto com a animação junto (como no Illustrator e no CapCut); com a regra do After, a entrada animada continuaria nascendo no lugar antigo.
- Caixa de cada camada pela `content_bounds` + `layer_to_comp` do EffectCraft, combinada com a matriz do clipe na timeline (vista "Vídeo completo") ou direto (vista "Só motion").
- Clicar no visor/timeline solta o foco de qualquer campo, para Ctrl+Z, Delete etc. voltarem a ser da edição.

## 2026-10-20 — Som no play

### Técnico (a IA decidiu; impacto registrado)
- **Saída de som com cpal (a mesma biblioteca do FilmCraft), uma thread por reprodução**; parar sinaliza e espera a thread soltar o dispositivo (`join`). · Regra da suíte: abrir o mesmo dispositivo duas vezes ao mesmo tempo já derrubou o OZ Sound Live.
- **Mixagem = `mix_sequence` do FilmCraft**, a mesma da exportação. · O que se ouve no play é o que sai no arquivo.
- O relógio do play continua sendo o do vídeo; o som abre antes do relógio começar para andarem juntos.

## 2026-10-20 — Alças no visor

### Técnico (a IA decidiu; impacto registrado)
- **Caixa de cada clipe calculada com a mesma função do FilmCraft (`motion_matrix`)** que desenha a imagem. · A caixa sempre bate com o que aparece, inclusive com escala, rotação e âncora.
- **Clique pega o clipe de cima naquele ponto**; arrastar move a Posição; puxar um canto muda a Escala pelo centro, proporcional. Edição pelos mesmos comandos do painel (um passo de desfazer por arraste).

## 2026-10-20 — Legendas automáticas (primeira versão)

### Técnico (a IA decidiu; impacto registrado)
- **Transcrição com o Whisper do FilmCraft** (Rust puro, candle, no processador), modelos multilíngues tiny/base/small, padrão "Equilibrado" (base, 291 MB). · Roda offline no PC, sem serviço pago; o próprio FilmCraft já testa essa peça.
- **Modelo baixado só quando a pessoa clica** num botão que mostra o tamanho; fica em `%APPDATA%/oz-video/modelos`; o download confere o SHA-256 de cada arquivo (feito pelo FilmCraft).
- **Transcrição numa thread nossa** (as mesmas peças que o comando do FilmCraft usa), com progresso e cancelar; o resultado entra no projeto por `transcript.set` (desfazer) e as palavras no tempo da timeline vêm de `transcript.inspect` (já respeita cortes). · O comando pronto do FilmCraft travaria a tela durante minutos.
- **Legenda = um motion** ("Legendas"): blocos de até N palavras (quebra também em pausas acima de 0,45 s e em fim de frase); uma camada de texto por bloco; a palavra falada troca de cor por keyframes "hold" no texto com trechos de estilo. · Fica editável no nível motion, como o plano pede; nada travado.
- **Estilo padrão:** branco, palavra falada amarela (#F5D90A), MAIÚSCULAS, contorno preto, 7,5% do lado menor, a 72% da altura, 3 palavras por vez. · Padrão de legenda de corte (Shorts/Reels); o dono ajusta.

## 2026-10-20 — Transformação dos clipes comuns

### Técnico (a IA decidiu; impacto registrado)
- **Clipe comum usa os efeitos fixos "Motion" e "Opacity" do FilmCraft**, pelos comandos `effects.setParam`, `effects.toggleAnimation` e `effects.addKeyframe`. · Entra no desfazer e na exportação sem código novo de renderização.
- **Mesmo desenho de painel para camada de motion e clipe comum** (função única `linha_propriedade`). · A pessoa aprende uma vez.
- Armadilha registrada: esses comandos precisam de `"mask": null` explícito; sem isso o FilmCraft procura o parâmetro numa máscara e não faz nada, sem erro.

## 2026-10-20 — Texto do zero

### Técnico (a IA decidiu; impacto registrado)
- **Texto novo = um motion próprio** (um `.ozmotion` com uma camada de texto), não um título do FilmCraft. · Tudo que é motion passa pelo mesmo caminho (timeline de motion, propriedades, keyframes), e o texto já nasce editável no nível motion, como pede o plano.
- **Texto nasce com entrada e saída** (aparece e sobe em 0,35 s; some nos últimos 0,3 s), 3 s de duração, centralizado, tamanho = 9% do lado menor do vídeo. · Um ponto de partida que já fica bonito em 16:9 e 9:16; os presets vão substituir isso.
- **Motions criados antes de salvar o projeto** ficam numa pasta provisória e vão para "<nome> motions" ao salvar.

## 2026-10-20 — Projeto: novo, abrir, salvar

### Técnico (a IA decidiu; impacto registrado)
- **Arquivo do projeto `.ozvideo`** (por dentro é o projeto do FilmCraft). · Extensão própria; não expõe o nome do motor.
- **Motions ficam na pasta "<nome do projeto> motions" ao lado do `.ozvideo`.** Ao salvar, os que estão fora são copiados para lá e a timeline passa a apontar para as cópias (`media.replaceFootage`). · Mover a pasta do projeto leva tudo junto.
- **Formatos da tela de entrada:** Horizontal 16:9 (1920×1080), Vertical 9:16 (1080×1920), Quadrado 1:1 (1080×1080); 30 ou 60 FPS. · Os destinos do plano (YouTube; Shorts/Reels/TikTok; feed). O formato duplo (um projeto, vários formatos) vem depois.
- **Diálogos de arquivo do Windows** pela biblioteca `rfd` (a mesma do FilmCraft).
- **Recentes** guardados em `%APPDATA%/oz-video/recentes.json` (8 últimos).

## 2026-10-20 — Painel de propriedades e exportação

### Técnico (a IA decidiu; impacto registrado)
- **Painel segue a regra do After Effects:** sem cronômetro, mudar o valor muda o valor fixo; com cronômetro (ANIMAR), cria ou atualiza o keyframe no cursor. · Quem vem do After já sabe usar; código vem pronto do EffectCraft (`set_value_at`, `set_animated`, `easy_ease`).
- **Escala no painel é uniforme** (um número só). · Mais simples para o uso comum; escala separada X/Y fica para o nível motion completo.
- **Suavizações iniciais: Linear, Ease in, Ease out, Ease in-out**, aplicadas ao keyframe do cursor em todas as propriedades da camada. · Os nomes do protótipo; a roda de curvas (8 posições) vem depois.
- **Exportação em segundo plano** (`file.exportMedia` com `wait: false`, acompanhando o trabalho do FilmCraft). Placa de vídeo ligada por padrão. Arquivo padrão em Vídeos, "oz video N.mp4". Atalho Ctrl+M (o mesmo do Premiere).

## 2026-10-20 — Edição básica

### Técnico (a IA decidiu; impacto registrado)
- **Toda edição da timeline principal passa pelos comandos do FilmCraft** (`timeline.move`, `timeline.trim`, `timeline.razor`, `edit.clear`, `edit.rippleDelete`, `edit.undo/redo`). · Desfazer, clipes ligados e regras de trilha travada vêm prontos e testados pelo FilmCraft.
- **Arraste mostra prévia e só manda o comando ao soltar.** · Um passo de desfazer por gesto, e o FilmCraft não recalcula a cada pixel.
- **Keyframe arrastado move o instante inteiro da camada** (todas as propriedades com keyframe naquele tempo), como o losango único que a timeline mostra. Edição em propriedade isolada fica para o painel de propriedades.
- **Desfazer do motion é próprio do OZ Vídeo** (pilha de versões do projeto do EffectCraft enquanto o motion está aberto); fora do motion, Ctrl+Z é o do FilmCraft.
- **Atalhos iniciais:** V seleção, C navalha, Ctrl+K cortar no cursor, Delete/Backspace apagar, Shift+Delete apagar fechando o buraco, Ctrl+Z, Ctrl+Shift+Z, Ctrl+Y. · Padrões conhecidos de editores; podem mudar quando a roda de ferramentas existir.
- **Testes de tela com egui_kittest** (mouse e teclado simulados, sem abrir janela).

## 2026-10-20 — Fase 1: junção dos motores e primeira interface

### Produto (pedido do dono nesta sessão)
- **Motion como precomp na timeline principal; dois cliques abrem a timeline do motion "numa subcamada".** Na timeline do motion, a régua fica no tempo do vídeo inteiro, o vídeo completo aparece embaixo como uma faixa única de referência, e as camadas do motion começam no ponto onde o clipe está. · O usuário se guia pelo tempo do vídeo enquanto anima.

- **Abrir o motion troca a tela inteira** (não abre num painel por cima da timeline principal). · Decisão do dono.
- **A timeline do motion mostra, embaixo, o vídeo completo e uma faixa de áudio** com a onda do som já mixado da sequência. · Guiar o tempo da animação também pela fala e pela música.

### Técnico (a IA decidiu; impacto registrado)
- **Onda do áudio calculada numa thread separada** (`oz_motor::CalculoOnda`, 50 pontos por segundo, pico de cada trecho) para não travar a tela em vídeos longos.
- **Junção pelo `MediaSource` do FilmCraft.** O motion vira uma fonte de mídia com transparência, aberta de um arquivo `.ozmotion` por um abridor registrado no `MediaPool`. · Não precisa mexer no código dos motores: o FilmCraft trata o motion como um clipe qualquer (corte, posição, exportação).
- **Formato `.ozmotion` v1:** JSON com `ozMotion` (versão), `comp` (id da composição) e `projeto` (projeto do EffectCraft inteiro). · Simples, legível e já serve para reaproveitar o mesmo motion em vários clipes.
- **Crates `oz-ponte` (junção, testável sem tela), `oz-motor` (liga placa de vídeo e encoders) e `oz-video` (o app).** Detalhes em `docs/arquitetura.md`.
- **Exportação pela placa de vídeo (NVENC) como padrão.** · Medido no PC do dono (RTX 3060), vídeo real de 26,8 s + motion: 7,6 s com NVENC contra 26,8 s com o encoder próprio. Também resolve a questão das patentes de H.264.
- **Fontes da interface: Inter e JetBrains Mono (OFL), embutidas no app.** · Suíte offline-first. A Unbounded do protótipo não está nos motores; o wordmark usa Inter SemiBold por enquanto.

## 2026-10-20 — Versões do ArtCraft usadas como referência

- **FilmCraft `fb4cbda4` (2026-10-19, v0.9.0)** e **EffectCraft `ef74d829` (2026-10-18, v0.12.0)**, clonados em `Downloads\oz-studio\referencias\` (fora deste repositório). · Primeira compilação no PC do dono; base para o teste de junção da Fase 1.

## 2026-10-20 — Monetização (conversa no Claude Code)

### Decidido
- **Lançar o OZ Vídeo só com packs gratuitos.** Loja de packs pagos fica para depois. · Os packs são criados dentro do próprio OZ Vídeo; não dá para produzi-los fora (After, Premiere, CapCut) antes de a ferramenta funcionar.
- **OZ Studio Mobile (app de transmissão por RTMP) descontinuado e retirado da loja da OZ Suite.** · Não fazia sentido no momento; e o nome colidia com o "OZ Studio" desta suíte.
- **Monetização da OZ é renda complementar**, e hoje não há nenhum custo fixo (nada pago por mês). · Define o tamanho do investimento: nada que crie custo antes de ter receita.

### Ideias em debate (nada decidido)
- **OZ Suite Pro:** uma assinatura única barata (anotado R$ 9,90/mês) que libera o Pro em todos os apps. O essencial continua grátis; o Pro concentra o que tem custo de nuvem ou é de uso profissional. No Studio, poderia incluir todos os packs.
- **Packs pagos depois:** avulsos ou incluídos no Pro (modelo Envato / Mister Horse). Prender o pack à conta, sem proteção pesada contra pirataria.
- **Doação por Pix no OZ Live:** primeiro com o streamer conectando a própria conta do gateway (sem taxa da OZ, sem risco jurídico, recurso do Pro); depois, se crescer, split com subcontas (OZ fica com uma porcentagem; exige CNPJ). Receber o dinheiro na conta da OZ e repassar foi descartado (problema fiscal e regulatório).
- **Não cobrar por download de mídia nem emulação** (OZ Music, OZ Clips, OZ Link): cobrar transforma zona cinzenta em lucro com conteúdo protegido.
- Antes de cobrar qualquer coisa: CNPJ, termos de uso e política de privacidade (LGPD), e saber quantos usuários ativos cada app tem.

### Técnico (a verificar na Fase 1)
- **Patentes de H.264/HEVC:** avaliar exportação por Media Foundation ou NVENC/AMF em vez de encoder próprio. · Licença MIT/Apache não cobre patentes; vender ou distribuir encoder próprio tem risco.

## 2026-10-20 — Planejamento inicial (conversa no claude.ai)

### Ecossistema
- **OZ Suite vira OZ Suite Live** (transmissão). Criada a **OZ Suite Studio** (criação). · Separar ferramentas de live das de criação.
- **OZ Suite Studio = 3 apps:** OZ Vídeo (After + CapCut), OZ Design (Illustrator + InDesign, depois slides e camada tipo Figma), OZ Photo (Photoshop + Lightroom, em dois modos: Revelar e Editar). · Edição de pixel, layout/vetor e vídeo são formas de trabalhar diferentes.
- **Os três apps compartilham um núcleo** (canvas, camadas, texto, cores, exportação). · Não manter três apps do zero; arquivos passam de um para outro.
- **Começar pelo OZ Vídeo.** · Tem base pronta no ArtCraft e conecta OZ Live e OZ Clips.
- **Terceira suíte** (entretenimento/gamer) com OZ Aim, OZ Music, OZ Link: nome e conteúdo em aberto.
- **PC Check na gaveta** por enquanto.

### Base técnica
- **Usar motores do FilmCraft e do EffectCraft como bibliotecas; interface própria do zero.** · Evita herdar bugs e risco jurídico da interface clonada da Adobe; licença MIT/Apache permite, mantendo créditos.
- **Só Windows.** · Simplifica testes.
- **Desenvolvimento no Claude Code no PC do dono**; planejamento pode continuar no chat. · Build e testes no próprio Windows.
- **Repositório privado separado** do `oz-suite` (público).

### Produto
- **Editor livre**, não fluxo automático. · O corte já chega pronto do OZ Clips; o usuário edita.
- **Presets estilo CapCut / Animation Composer, totalmente editáveis**, em dois níveis (rápido e motion). · No CapCut não dá para trocar a cor de um preset animado.
- **Análise de qualidade com nota por categoria, sem nota de viralidade.** · Só o que dá para medir: áudio, ritmo, falas vazias, legendas.
- **Motion:** clipe de motion (precomp) + mini timeline no painel de propriedades + timeline de motion separada + preview único com "vídeo completo / só motion".
- **Play sempre manual; buffer de render só do trecho do clipe em edição.**
- **Formato duplo:** um projeto com vários formatos; conteúdo compartilhado, posição e tamanho por formato.
- **Sem salvar em .aep.** Em vez disso, pacote para o After: assets, script .jsx, precomps separadas (script + ProRes 4444) e relatório.

### Interação e design
- **Feeling do Illustrator em todos os apps do Studio**, com a aparência do OZ.
- **Roda de ferramentas no Studio, com 8 posições fixas**, contextual, incluindo curvas de animação.
- **Interface monocromática** (preto, cinza, branco). Cor só nos clipes da timeline (por tipo, trocável) e em status.

### Monetização (em debate)
- Proposta: editor grátis, packs pagos numa loja dentro do app. Presets criados do zero.

### Método de trabalho
- **Memória do projeto no próprio repositório** (`AGENTS.md`, `docs/estado.md`, `docs/sessoes/`, `docs/decisoes.md`, `docs/bugs/`), inspirado no método do Fabio Akita. · Qualquer IA ou sessão retoma de onde parou; histórico de bugs e correções.
- **Salvar por marco**, não só no fim da sessão.
- **Todo bug começa com um teste que reproduz o problema.**
