# BUG-0001 — Motion fica "offline" ao reabrir o projeto

- **Status:** corrigido
- **Aberto em:** 2026-10-20 · por: IA (teste automático)
- **Corrigido em:** 2026-10-20
- **Módulo:** outro (projeto / ponte entre os motores)
- **Gravidade:** perde trabalho (o motion some do vídeo ao reabrir)

## Sintoma
Depois de salvar e abrir de novo um projeto, o clipe de motion aparece como mídia ilegível:
`unsupported media: ...ozmotion: unrecognised format`.

## Como reproduzir
1. Projeto com um clipe de motion (`.ozmotion`).
2. Salvar e abrir o arquivo salvo.
3. Resultado esperado: o motion aparece no visor.
4. Resultado obtido: o motion fica offline ("unreadable").

## Teste que reproduz
`crates/oz-video/src/projeto.rs` → `salvar_e_abrir_de_novo_mantem_a_timeline_e_leva_os_motions`.

## Causa
Ao abrir ou criar um projeto, o FilmCraft troca a lista de mídias da sessão inteira
(`install_project` cria um `MediaPool` novo). O abridor de `.ozmotion`, registrado na lista antiga,
deixa de existir.

## Tentativas que não funcionaram
- Nenhuma: a causa apareceu na primeira investigação.

## Correção
`oz_motor::religar_motions` registra o abridor de novo; é chamado logo depois de `file.open`,
`file.newProject` e `file.openDemoProject`.

- **Commit:** (este commit)
- **Teste que impede voltar:** o mesmo teste acima.
