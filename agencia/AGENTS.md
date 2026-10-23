# AGENTS.md — regras do App de gestão para agências (nome a definir)

Este arquivo vale para qualquer IA ou pessoa que trabalhe **nesta pasta** (`agencia/`).
Leia inteiro antes de começar.

Este é um **projeto separado** do OZ Studio (OZ Vídeo, OZ Design, OZ Photo) e do OZ Analytics.
Os projetos vão conversar entre si no futuro, mas cada um tem seus próprios documentos,
decisões, bugs e sessões. **Não misture:** nada deste projeto vai para o `docs/` da raiz,
e nada do OZ Studio vem para cá. As regras do `AGENTS.md` da raiz que falam de vídeo,
ArtCraft e apps de desktop não valem aqui.

O dono do projeto (Valter) é designer e não programa. Ele decide produto, design e
prioridades; a IA escreve, testa e documenta o código. Explique em português simples,
sem jargão desnecessário.

## 1. Começo de toda sessão

1. Leia `agencia/docs/estado.md` (onde paramos).
2. Leia a última entrada em `agencia/docs/sessoes/`.
3. Se a tarefa tocar numa decisão de produto, confira `agencia/docs/decisoes.md`
   e `agencia/docs/escopo.md`.
4. Diga em uma ou duas frases o que vai fazer antes de começar.

## 2. Durante a sessão: salvar por marco

A cada tarefa concluída (um marco):

1. Rode os testes da parte que mudou.
2. Faça um commit pequeno, com mensagem em português dizendo o que mudou e por quê.
3. Atualize `agencia/docs/estado.md`.
4. Faça push.

Se o contexto estiver ficando longo, pare e faça o fechamento da seção 5.

## 2b. Regra de qualidade

O app é um SaaS web usado por agências com dados de clientes e valores. Prioridades:

1. **Segurança e privacidade.** Uma agência nunca vê dados de outra. Cada perfil só vê o
   que pode. O bloqueio fica **no banco de dados** (regras de acesso por linha), nunca só
   na interface.
2. **Simplicidade.** Se uma tela precisa de explicação, está complicada demais.
3. **Rápido e estável** em Mac e Windows, pelo navegador.

## 3. Decisões

- Decisão de produto, design ou escopo é do dono. A IA propõe, discorda quando achar
  que deve e pergunta; não decide sozinha.
- Toda decisão entra em `agencia/docs/decisoes.md`, com data, o que foi decidido e o porquê.
- Decisões técnicas pequenas a IA toma e registra no commit; as com impacto (trocar
  biblioteca, banco, hospedagem, formato de dados) entram em `agencia/docs/decisoes.md`.

## 4. Bugs

Todo bug vira um arquivo em `agencia/docs/bugs/`, a partir de `_modelo.md`, com número
sequencial próprio deste projeto: `BUG-0001-descricao-curta.md`.

1. **Reproduzir.** Passos exatos até o bug aparecer.
2. **Escrever um teste que falha** mostrando o bug. Sem teste, não há correção.
3. **Corrigir** até o teste passar, sem quebrar os outros.
4. **Registrar** no arquivo do bug: causa, correção, commit e nome do teste.
5. Se a primeira tentativa não resolver, não insista no mesmo caminho: reduza o escopo,
   isole o problema, troque a estratégia e anote o que não funcionou.

## 5. Fim de toda sessão

1. Atualize `agencia/docs/estado.md`: o que ficou pronto, o que está pela metade,
   próximo passo, dúvidas para o dono.
2. Crie `agencia/docs/sessoes/AAAA-MM-DD-assunto.md` com um resumo curto.
3. Commit e push.

## 6. Testes

- Toda funcionalidade nova vem com teste automático.
- Nenhum comportamento existente muda sem um teste cobrindo a mudança.
- **Toda regra de permissão tem teste no banco** provando o que cada perfil consegue e
  o que não consegue (ex.: Criação não lê valores; orçamento aprovado não aceita edição).
- Para o dono, cada fase tem um roteiro de teste manual em `agencia/docs/testes/`.
- Dados reais de clientes **nunca** entram no repositório. Testes usam dados inventados.

## 7. Segurança e cuidados

- Nunca coloque senhas, tokens ou chaves (Google, banco, e-mail) no código nem nos documentos.
- Antes de cada push, revise `git status` e `git diff --cached`.
- Nada destrutivo (apagar arquivos do dono, reescrever histórico, force push) sem pedir permissão.
- Não copie aparência de Asana, Runrun ou outros produtos. Lógica de interação pode; visual, não.

## 8. Mapa dos documentos

| Arquivo | Para quê |
| --- | --- |
| `agencia/docs/estado.md` | Onde paramos. Lido no início, atualizado a cada marco. |
| `agencia/docs/referencias.md` | Links: protótipo, projeto Supabase. |
| `agencia/docs/escopo.md` | O que o produto faz: perfis, job, aprovação, orçamento, financeiro, Drive. |
| `agencia/docs/decisoes.md` | Todas as decisões, com data e motivo. |
| `agencia/docs/sessoes/` | Um resumo por sessão de trabalho. |
| `agencia/docs/bugs/` | Um arquivo por bug, com histórico completo. |
| `agencia/docs/testes/` | Roteiros de teste manual. |
| `agencia/banco/` | Banco de dados (migrações) e testes automáticos (`testar.sh`). |
| `agencia/app/` | O site: `core` (contas, testável por linha de comando) e `web` (telas). |
