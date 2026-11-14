# BUG-0009 — Zoom para perto e para longe fazia a timeline andar para a direita

- **Status:** corrigido
- **Aberto em:** 2026-11-14 · por: dono (teste da 0.1.7)
- **Corrigido em:** 2026-11-14
- **Módulo:** timeline
- **Gravidade:** incômodo

## Sintoma
Depois de dar e tirar o zoom algumas vezes, o 00:00 ficava no meio da tela, com espaço vazio à esquerda da área dos clipes.

## Como reproduzir
1. Com o ponteiro no meio da timeline, Ctrl + roda para aproximar e depois para afastar, várias vezes.
2. Resultado esperado: afastando até caber o vídeo inteiro, o 00:00 encosta na esquerda.
3. Resultado obtido: o começo da janela de tempo (`inicio_seg`) ficava negativo, e o 00:00 ia para a direita.

## Teste que reproduz
`testes_tela.rs` → `zoom_vai_e_volta_e_o_comeco_fica_na_esquerda` (falhou antes da correção: `inicio_seg` = -6,76) e `regua.rs` → `zoom_vai_e_volta_sem_andar_a_timeline`.

## Causa
`Regua::zoom_em` mantém fixo o instante sob o ponteiro. Ao afastar, isso pode exigir um começo antes do 00:00, e nada limitava `inicio_seg` (nem a rolagem pela roda). A largura da coluna de nomes não tinha relação com o bug.

## Correção
Novo `Regua::limitar`, chamado todo quadro na timeline depois do zoom e da rolagem: nunca antes do 00:00, e quando o vídeo inteiro cabe na largura o começo volta para o 00:00.

- **Commit:** (sem commit nesta sessão)
- **Teste que impede voltar:** os dois acima.
