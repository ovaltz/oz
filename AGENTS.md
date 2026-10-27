# AGENTS.md — regras do projeto OZ Studio

Este arquivo vale para qualquer IA ou pessoa que trabalhe neste repositório
(Claude Code, Claude no chat, Codex, outras). Leia inteiro antes de começar.

O dono do projeto é designer e não programa. Ele decide produto, design e
prioridades; a IA escreve, testa e documenta o código. Explique as coisas em
português simples, sem jargão desnecessário.

## 1. Começo de toda sessão

1. Leia `docs/estado.md` (onde paramos).
2. Leia a última entrada em `docs/sessoes/`.
3. Se a tarefa tocar numa decisão de produto, confira `docs/decisoes.md`.
4. Diga em uma ou duas frases o que vai fazer antes de começar.

## 2. Durante a sessão: salvar por marco

Não espere o fim da sessão nem o contexto acabar para documentar.
A cada tarefa concluída (um marco):

1. Rode os testes da parte que mudou.
2. Faça um commit pequeno, com mensagem em português dizendo o que mudou e por quê.
3. Atualize `docs/estado.md`.
4. Faça push.

Se a sessão cair no meio, o máximo que se perde é a tarefa em andamento.

Se perceber que o contexto está ficando longo, ou antes de qualquer
compactação, pare e faça o fechamento da seção 5 imediatamente.

## 2b. Regra de qualidade do OZ Suite Studio

Os apps do Studio (OZ Vídeo, OZ Design, OZ Photo) devem ser **otimizados, sem bugs, fluidos,
fáceis de usar e completos**. A regra de "app extremamente leve" dos apps de live da OZ **não**
vale aqui (quem edita não está jogando ao mesmo tempo): usar memória, GPU e pré-carga quando
isso deixa o app mais fluido ou completo. "Otimizado" quer dizer **não travar o computador da
pessoa**: a tela sempre responde, o trabalho pesado roda fora da thread da interface e nada
consome memória ou processador a ponto de congelar a máquina.

## 3. Decisões

- Decisão de produto ou escopo é do dono. A IA propõe, discorda quando
  achar que deve e pergunta; não decide sozinha.
- **Design do dia a dia** (visual e interação) a IA decide, seguindo a
  identidade OZ e a linha Apple (agentes `designer` e `ux-ui`), e conta em uma
  frase o que escolheu. O dono entra quando achar que não está acertando ou
  quiser algo específico; o que ele mudar vira regra. Mudar a identidade
  (cores da marca, fontes, logo) ou a linha visual continua sendo do dono.
- Toda decisão tomada (aqui ou numa conversa fora do repositório) entra em
  `docs/decisoes.md`, com data, o que foi decidido e o porquê.
- Decisões técnicas pequenas (nome de função, estrutura interna) a IA toma e
  registra no commit; decisões técnicas com impacto (trocar biblioteca, mudar
  formato de arquivo) entram em `docs/decisoes.md`.

## 4. Bugs

Todo bug encontrado vira um arquivo em `docs/bugs/`, a partir de
`docs/bugs/_modelo.md`, com número sequencial: `BUG-0001-descricao-curta.md`.

Fluxo obrigatório:

1. **Reproduzir.** Escreva os passos exatos até o bug aparecer.
2. **Escrever um teste que falha** mostrando o bug. Sem teste, não há correção.
3. **Corrigir** até o teste passar, sem quebrar os outros.
4. **Registrar** no arquivo do bug: causa, correção, commit e nome do teste.
5. Se a primeira tentativa não resolver, **não insista no mesmo caminho**:
   reduza o escopo, isole o problema, troque a estratégia e anote o que não
   funcionou no arquivo do bug.

## 5. Fim de toda sessão

1. Atualize `docs/estado.md`: o que ficou pronto, o que está pela metade,
   próximo passo, dúvidas para o dono.
2. Crie `docs/sessoes/AAAA-MM-DD-assunto.md` com um resumo curto: o que foi
   feito, o que mudou, por quê, bugs abertos ou fechados.
3. Commit e push.

## 6. Testes

- Toda funcionalidade nova vem com teste automático.
- Nenhum comportamento existente muda sem um teste cobrindo a mudança.
- Cada módulo (timeline, legendas, motion, exportação, análise) precisa ser
  testável sozinho, por linha de comando, sem abrir a interface.
- Para o dono, cada fase tem um roteiro de teste manual em `docs/testes/`,
  com passos simples e o resultado esperado.
- Vídeos de teste **nunca** entram no repositório (limite de 100 MB por arquivo
  e repositório pesado). Ficam numa pasta local do dono; o repositório guarda
  só a lista em `docs/testes/videos.md`.

## 7. Código de terceiros (ArtCraft)

- O projeto usa os motores do FilmCraft e do EffectCraft (licença MIT OU
  Apache-2.0) como bibliotecas. Ver `docs/referencias.md`.
- Mantenha sempre os avisos de licença e créditos originais (arquivos
  LICENSE, NOTICE e ATTRIBUTION de cada projeto usado).
- Nunca use o nome, a marca ou os logos do ArtCraft.
- A interface é nossa, do zero. Não copie layout, ícones ou aparência da Adobe
  nem do ArtCraft. Copiar a lógica de interação é permitido; a aparência, não.
- Ao puxar atualizações do ArtCraft, registre em `docs/decisoes.md` qual
  versão (commit) foi usada.

## 8. Segurança e cuidados

- Nunca coloque senhas, tokens ou chaves no código nem nos documentos.
- Antes de cada push, revise `git status` e `git diff --cached`.
- Nada destrutivo (apagar arquivos do dono, reescrever histórico, force push)
  sem pedir permissão.
- Experimentos descartáveis vão em `experiments/`; o que deve sobreviver vai
  em `docs/`.

## 9. Mapa dos documentos

| Arquivo | Para quê |
| --- | --- |
| `docs/estado.md` | Onde paramos. Lido no início, atualizado a cada marco. |
| `docs/plano.md` | Visão, funcionalidades e fases do OZ Vídeo. |
| `docs/decisoes.md` | Todas as decisões, com data e motivo. |
| `docs/sessoes/` | Um resumo por sessão de trabalho. |
| `docs/bugs/` | Um arquivo por bug, com histórico completo. |
| `docs/testes/` | Roteiros de teste manual e lista de vídeos de teste. |
| `docs/estudos/` e `docs/ideias/` | Estudos de outros produtos e ideias em debate (nada decidido). |
| `docs/referencias.md` | Links externos: ArtCraft, protótipo, plano. |
| `.claude/agents/` | Agentes especializados (testador de bugs, designer, UX/UI, professor, revisor de código). |
