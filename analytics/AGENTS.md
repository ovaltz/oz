# AGENTS.md — regras do OZ Analytics

Este arquivo vale para qualquer IA ou pessoa que trabalhe **nesta pasta** (`analytics/`).
Leia inteiro antes de começar.

Este é um **projeto separado** do OZ Studio (OZ Vídeo, OZ Design, OZ Photo) e do app de
gestão para agências (`agencia/`). Os projetos vão conversar entre si no futuro, mas cada um
tem seus próprios documentos, decisões, bugs e sessões. **Não misture:** nada deste projeto
vai para o `docs/` da raiz nem para `agencia/docs/`, e nada deles vem para cá. As regras do
`AGENTS.md` da raiz que falam de vídeo, ArtCraft e apps de desktop não valem aqui.

O dono do projeto é designer e não programa. Ele decide produto, design e
prioridades; a IA escreve, testa e documenta o código. Explique em português simples,
sem jargão desnecessário. O dono **não é de tráfego pago**: explique métricas e termos
de anúncio quando aparecerem.

## 1. Começo de toda sessão

1. Leia `analytics/docs/estado.md` (onde paramos).
2. Leia a última entrada em `analytics/docs/sessoes/`.
3. Se a tarefa tocar numa decisão de produto, confira `analytics/docs/decisoes.md`
   e `analytics/docs/escopo.md`.
4. Diga em uma ou duas frases o que vai fazer antes de começar.

## 2. Durante a sessão: salvar por marco

Não espere o fim da sessão nem o contexto acabar para documentar.
A cada tarefa concluída (um marco):

1. Rode os testes da parte que mudou.
2. Faça um commit pequeno, com mensagem em português dizendo o que mudou e por quê.
3. Atualize `analytics/docs/estado.md`.
4. Faça push.

Se a sessão cair no meio, o máximo que se perde é a tarefa em andamento.
Se o contexto estiver ficando longo, ou antes de qualquer compactação, pare e faça o
fechamento da seção 5.

## 2b. Regra de qualidade

O OZ Analytics é um site (SaaS web) usado por agências com dados de anúncios e de
dinheiro dos clientes. Prioridades:

1. **Segurança e privacidade.** Uma agência nunca vê dados de outra; um cliente só vê os
   dados dele. O bloqueio fica **no servidor e no banco**, nunca só na interface. Chaves de
   acesso às contas de anúncio ficam guardadas com proteção e somem ao desconectar.
2. **Simplicidade.** A tela responde três perguntas: como estou, o que funciona e o que
   fazer agora. Se uma tela precisa de explicação, está complicada demais.
3. **Números certos.** Uma conta errada vira decisão errada com dinheiro do cliente. Todo
   cálculo tem teste, e nada é julgado com poucos dados.
4. **Rápido.** O painel abre em menos de 1 segundo; o trabalho pesado (buscar dados nas
   plataformas, gerar relatório, publicar) roda fora da tela, numa fila.
5. **Nunca mexe em dinheiro sozinho.** Pausar, mudar verba ou duplicar anúncio sempre pede
   confirmação de uma pessoa e fica registrado (quem e quando). O Claude só sugere.

## 3. Decisões

- Decisão de produto, design ou escopo é do dono. A IA propõe, discorda quando achar
  que deve e pergunta; não decide sozinha.
- Toda decisão entra em `analytics/docs/decisoes.md`, com data, o que foi decidido e o porquê.
- Decisões técnicas pequenas (nome de função, estrutura interna) a IA toma e registra no
  commit; as com impacto (trocar biblioteca, banco, hospedagem, formato de dados) entram
  em `analytics/docs/decisoes.md`.

## 4. Bugs

Todo bug vira um arquivo em `analytics/docs/bugs/`, a partir de `_modelo.md`, com número
sequencial próprio deste projeto: `BUG-0001-descricao-curta.md`.

1. **Reproduzir.** Passos exatos até o bug aparecer.
2. **Escrever um teste que falha** mostrando o bug. Sem teste, não há correção.
3. **Corrigir** até o teste passar, sem quebrar os outros.
4. **Registrar** no arquivo do bug: causa, correção, commit e nome do teste.
5. Se a primeira tentativa não resolver, **não insista no mesmo caminho**: reduza o escopo,
   isole o problema, troque a estratégia e anote o que não funcionou no arquivo do bug.

## 5. Fim de toda sessão

1. Atualize `analytics/docs/estado.md`: o que ficou pronto, o que está pela metade,
   próximo passo, dúvidas para o dono.
2. Crie `analytics/docs/sessoes/AAAA-MM-DD-assunto.md` com um resumo curto: o que foi
   feito, o que mudou, por quê, bugs abertos ou fechados.
3. Commit e push.

## 6. Testes

- Toda funcionalidade nova vem com teste automático.
- Nenhum comportamento existente muda sem um teste cobrindo a mudança.
- Cada parte (importar planilhas, cálculos, alertas, relatório, conexão com cada
  plataforma) precisa ser testável sozinha, por linha de comando, sem abrir a interface.
  O núcleo fica em `analytics/app/core`, sem tela.
- **Toda regra de acesso tem teste** provando o que cada perfil vê e o que não vê
  (ex.: cliente A não vê dados do cliente B).
- Para o dono, cada fase tem um roteiro de teste manual em `analytics/docs/testes/`,
  com passos simples e o resultado esperado.
- Dados reais de clientes **nunca** entram no repositório (nem planilhas exportadas).
  Testes e o cliente de exemplo usam dados inventados.

## 7. Segurança e cuidados

- Nunca coloque senhas, tokens ou chaves (Meta, TikTok, Google, Anthropic, banco, e-mail)
  no código nem nos documentos.
- Antes de cada push, revise `git status` e `git diff --cached`.
- Nada destrutivo (apagar arquivos do dono, reescrever histórico, force push) sem pedir permissão.
- Bibliotecas: use versões sem falha de segurança conhecida (`npm audit` limpo antes do push).
- Não copie aparência do Gerenciador de Anúncios, Reportei, mLabs ou outros produtos.
  Lógica de interação pode; visual, não. Nunca use marcas ou logos das plataformas além do
  necessário para identificar a conexão.
- Experimentos descartáveis vão em `analytics/experiments/`; o que deve sobreviver vai em
  `analytics/docs/`.

## 8. Mapa

| Caminho | Para quê |
| --- | --- |
| `analytics/docs/estado.md` | Onde paramos. Lido no início, atualizado a cada marco. |
| `analytics/docs/escopo.md` | O que o produto faz: telas, números, alertas, Claude, fases. |
| `analytics/docs/decisoes.md` | Todas as decisões, com data e motivo. |
| `analytics/docs/sessoes/` | Um resumo por sessão de trabalho. |
| `analytics/docs/bugs/` | Um arquivo por bug, com histórico completo. |
| `analytics/docs/testes/` | Roteiros de teste manual. |
| `analytics/app/core` | Núcleo sem tela: importar planilhas, cálculos, ranking, alertas, resumo. |
| `analytics/app/web` | O site (Next.js). |
