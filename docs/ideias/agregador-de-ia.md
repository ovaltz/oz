# OZ AI Studio (nome provisório) — agregador de IA do Studio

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

## Máquina de teste do dono (2026-11-15)
i5-11400F · 16 GB RAM · RTX 3060 12 GB (Ampere, sem suporte nativo a NVFP4).
MiniMax H3 (baixado pelo dono): avaliado como 🔴 nessa máquina. Modelo ~21 GB + leitor de texto 32B
não cabem em 12 GB de vídeo e 16 GB de RAM; o leitor em NVFP4 é feito para placas RTX 50.
Serve de caso de teste do aviso de compatibilidade.

## Protótipo visual (v1, 2026-11-15)
Telas: Chat e Loja de modelos com aviso. Fontes em `docs/prototipo/agregador/`.
Link (privado do dono): https://claude.ai/artifact/XKh9VaaUb8t4Fu4QHkxTdy

## Modo Projeto: fluxo de criação guiado pela conversa (ideia do dono, 2026-11-15)
Processo real do dono: roteiro → personagem → ambiente → gerar e aprovar imagens →
prompts de animação a partir das imagens aprovadas → vídeo.
Proposta: dois jeitos de usar o mesmo chat.
- **Solto:** pede e gera (uma imagem, uma voz), sem estrutura.
- **Projeto:** a conversa monta um quadro ao lado do chat, com etapas:
  1. Roteiro (texto, dividido em cenas)
  2. Personagens (ficha + imagem de referência aprovada; mantém o rosto igual nas cenas)
  3. Ambientes (ficha + imagem aprovada)
  4. Cenas (quadro de cada cena usando personagem + ambiente aprovados)
  5. Animação (prompt de movimento gerado a partir da imagem aprovada → vídeo)
  6. Som (voz, música) e envio para a timeline do OZ Vídeo
- Cada item tem estado: rascunho → gerando → **aprovado** (trava como referência) → alterar.
- Alterar algo aprovado avisa o que depende dele (ex.: trocar o personagem afeta 6 cenas).
- Qualquer etapa pode ser pulada; o que foi gerado solto pode entrar num projeto depois.

### Atualização (pedido do dono): Projeto em tela infinita, estilo Figma
Chat vira uma caixa flutuante; tudo o que é gerado cai numa tela infinita onde a pessoa
organiza à vontade (quadros/grupos, notas, ligações, zoom, minimapa). Selecionar algo na tela
dá contexto ao chat ("deixa essa mais escura"). Substitui o quadro de etapas fixo.

## Memória do projeto (.md) e troca de cérebro (2026-11-15)
Cada conversa/projeto mantém, atualizados a cada passo:
- `projeto.md` — resumo vivo e curto: briefing, estilo (paleta, tom), personagens e ambientes
  aprovados (com versão), decisões, o que está pronto, o que falta, próximo passo.
- `conversa.md` — histórico completo, com marcação de qual IA respondeu cada mensagem.
- Prompts usados ficam guardados junto de cada item gerado (reproduzir/ajustar).
Ao trocar de cérebro (ex.: acabou o limite do Claude), o novo lê `projeto.md` + últimas
mensagens, não o histórico inteiro (IA local tem pouca memória de curto prazo).
Para a IA local chegar perto do Claude: tarefa quebrada em passos pequenos, modelos de
prompt prontos por motor, e o app conferindo o resultado. Na escrita criativa longa ela
ainda fica abaixo; para "conversar e gerar prompt com contexto" fica próxima.
Troca pode ser automática (avisa: "limite do Claude acabou, seguindo com Qwen local").

### O que a memória guarda para manter a qualidade na troca (decidido 2026-11-15)
`projeto.md` tem seções fixas, sempre nesta ordem (IA local acha tudo rápido):
1. **Objetivo e briefing** — o que é, para quem, formatos, prazo.
2. **Guia de estilo** — tom, paleta (hex), referências aprovadas, o que evitar.
3. **Itens aprovados** — personagens, ambientes, cenas, com versão, arquivo, **prompt exato,
   motor, semente e ajustes** (para refazer igual).
4. **Recusados e por quê** — evita a próxima IA repetir o erro.
5. **Preferências do dono** — jeito de falar, o que ele costuma pedir/corrigir.
6. **Decisões** — data, o quê, por quê.
7. **Onde paramos** — feito, em andamento, próximo passo.
8. **Bilhete de passagem** — ao trocar de IA, a que sai escreve um resumo do momento
   ("estávamos ajustando a luz da cena 5; dono quer mais névoa") e a que entra confirma
   o que entendeu antes de seguir.
`conversa.md` guarda tudo, com a IA de cada resposta. A memória se atualiza a cada item
aprovado/alterado, não só na troca — se o app fechar, nada se perde.

## Conexões com serviços pagos via MCP (ideia do dono, 2026-11-15)
O Magnific tem servidor MCP oficial (https://mcp.magnific.com, login OAuth, gasta os créditos
da conta Magnific da pessoa). Proposta: o OZ AI Studio é um "cliente MCP"; a pessoa conecta a
conta dela e o Magnific vira mais um motor ao lado dos modelos locais (com estrelas e custo
em créditos mostrados antes de gerar). O resultado cai na tela/bloco como qualquer outro.
Mesma porta serve para outros serviços com MCP (ex.: ElevenLabs, se tiver). Uso via conta do
próprio usuário; o app não revende créditos. Conferir termos de cada serviço.
