# Revisão de código — oz-video (56c7f35..HEAD) — 15/11/2026

Escopo lido a fundo: `script_oz.rs`, `app/pasta_projeto.rs`, `encoder.rs` (fila), `edicao.rs` (fade de áudio, esticar motion, colar efeitos). Os demais módulos da lista não foram revisados linha a linha nesta rodada.

## Alto

### 1. Script deixa passar comandos que gravam arquivos e mudam preferências
`crates/oz-video/src/script_oz.rs:28-34`
O bloqueio é por prefixo (`file.`, `app.`, `prefs.`…), mas o FilmCraft tem comandos perigosos com outros prefixos:
- `export.quick` (`filmcraft engine/src/export_tools.rs:902`) aceita `"path"` livre e dispara um export em segundo plano: um script colado pode gravar/sobrescrever arquivo em qualquer pasta. Além disso o job de export é efeito colateral **fora** do projeto — o rollback do `edit_group` não cancela o job nem apaga o arquivo.
- `export.sendToQueue`, `export.location`, `export.fileName` etc. mudam estado de export.
- `media.createProxies` grava arquivos em disco; `media.writeXmpId` / `media.writeClipMarkersToXmp` / `media.hardwareDecoding` / `media.enableProxies`… são preferências (prefixo `media.`, não `prefs.`) que persistem e não voltam no Ctrl+Z.
Cenário: o texto colado (vindo de uma IA ou de alguém) traz `{"cmd":"export.quick","params":{"path":"C:\Users\...\Documents\algo.mp4"}}` → passa no `conferir` e roda.
Correção: trocar para **lista de permitidos** (prefixos de edição: `timeline.`, `clip.`, `markers.`, `effects.`, `sequence.`, `edit.`, `masks.`, `captions.`, `trim.`, + `file.import*`), ou no mínimo bloquear `export.`, `render.`, `mediaCache.`, `media.createProxies`, `media.write*` e os comandos de configuração do `settings.rs`.

### 2. Trocar pela cópia da pasta do projeto pode entrar no Ctrl+Z e apagar o passo mais antigo
`crates/oz-video/src/app/pasta_projeto.rs:157-160`
`n = undo.len(); execute("media.replaceFootage"); undo.truncate(n)`. Quando a pilha está no limite (`history.limit`), o `execute` empurra o passo novo e remove o mais antigo (`remove(0)`), então `len()` continua igual a `n` e o `truncate` não faz nada: o "Substituir mídia" fica na pilha (um Ctrl+Z do usuário volta o clipe para o arquivo original fora da pasta — justamente o que a feature quer evitar) e o passo mais antigo do usuário some. Além disso o `execute` limpa a pilha de **refazer**: se a cópia chega logo depois de um Ctrl+Z, o Ctrl+Y do usuário é perdido em silêncio.
Correção: guardar `undo` e `redo` inteiros (clone) antes e restaurar os dois depois, ou aplicar a troca de caminho direto no `project` (sem passar pelo histórico) e corrigir o caminho também nas entradas do histórico.

## Médio

### 3. "Mesmo nome e mesmo tamanho" reaproveita arquivo diferente
`crates/oz-video/src/app/pasta_projeto.rs:75-77`
Dois arquivos diferentes com o mesmo nome e mesmo tamanho (ex.: `clip.mp4` de duas câmeras/gravações com bitrate constante, `audio.wav` de mesma duração) → o segundo é trocado pelo primeiro na timeline, sem aviso. Perda silenciosa de mídia no projeto.
Correção: comparar também data de modificação e/ou um hash parcial (primeiros/últimos MB), ou manter um índice origem→cópia.

### 4. Esticar motion pelo começo deixa arquivo órfão se a edição falhar
`crates/oz-video/src/edicao.rs:166-185`
O `.ozmotion` novo é gravado antes do `edit_group`; se `timeline.move`/`timeline.trim` falha, o grupo é desfeito mas o arquivo `... (2).ozmotion` fica na pasta. Repetir a operação acumula cópias. (Não é perda de dados, é sujeira.)
Correção: apagar `novo` no ramo de erro.

### 5. Cancelar no instante errado não para o ffmpeg
`crates/oz-video/src/encoder.rs:322-333` e `:362-377`, `:404-409`
Há duas janelas: (a) a thread já clonou o trabalho como "Esperando" e ainda não marcou "Convertendo"; (b) o ffmpeg já foi `spawn`ado mas ainda não foi guardado em `rodando`. Cancelar nessas janelas só marca `Cancelado`; o `kill` não acontece e a conversão roda até o fim (CPU/tempo gastos, depois o arquivo é apagado). Não perde dado, mas o "Cancelar" parece não funcionar em arquivos grandes.
Correção: depois de guardar o filho em `rodando`, conferir se o trabalho já está `Cancelado` e matar na hora; idem antes de começar.

## Baixo

### 6. Descompactação do ffmpeg quebra com apóstrofo no caminho
`crates/oz-video/src/encoder.rs:229-230`
O caminho entra entre aspas simples no `-Command` do PowerShell sem escapar `'`. Usuário com `'` no nome da pasta (ex.: `C:\Users\D'Ávila`) → falha (e é uma injeção de comando teórica no PowerShell). Correção: escapar `'` como `''` ou passar os caminhos por variável de ambiente/argumento.

### 7. Script com lista vazia `[]` é aceito
`crates/oz-video/src/script_oz.rs:49-52`
O caminho da lista solta não confere `passos.is_empty()` (o caminho do objeto confere). Resultado: "rodou 0 passos". Correção: mesma checagem nos dois ramos.

## Conferido sem problema
- Rollback do script: `edit_group` restaura projeto, estado, undo e redo em erro e em pânico (FilmCraft `engine/src/lib.rs:876`).
- `saida_livre` nunca devolve o próprio arquivo de entrada (o laço `exists()` cobre o caso de pasta escrita diferente).
- `rampas`/`keys_de_volume`: índices protegidos por `n >= 2`; sem pânico com 0/1 keyframe.
- `copiar_para` grava em `.copiando` e renomeia: não deixa arquivo pela metade com o nome final.
