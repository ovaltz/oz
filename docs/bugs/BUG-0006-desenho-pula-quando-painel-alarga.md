# BUG-0006 — O desenho "pula" quando o painel de propriedades alarga

- **Status:** corrigido
- **Aberto em:** 2026-10-23 · por: IA (teste automático que passou a falhar)
- **Corrigido em:** 2026-10-23
- **Módulo:** interface (OZ Design, aba Vetor)
- **Gravidade:** resultado errado

## Sintoma
Ao desenhar um retângulo arrastando, a forma saía mais larga do que o arraste (400 virava 440).
Na tela, o visor muda de tamanho no meio do gesto e o desenho pula para o lado.

## Como reproduzir
1. Abrir o OZ Design, ferramenta Retângulo (M).
2. Arrastar de um ponto a outro no visor.
3. Resultado esperado: o retângulo termina onde o mouse soltou.
4. Resultado obtido: termina uns 20 pixels de tela à direita (o visor encolheu durante o arraste).

## Teste que reproduz
`crates/oz-design/src/testes_tela.rs`: `visor_nao_muda_de_tamanho_quando_o_painel_muda_de_conteudo`
(e `desenhar_retangulo_arrastando_no_visor`, que foi o que pegou o bug).

## Causa
As opções de contorno novas (pontas, cantos, posição) numa linha só eram mais largas que o painel
de propriedades. O egui alarga o painel para caber o conteúdo; assim que o retângulo novo aparecia
selecionado (no meio do arraste), o painel alargava, o visor estreitava e o mesmo ponto da tela
passava a ser outro ponto do documento.

## Tentativas que não funcionaram
- Usar o último ponto do arraste quando o botão é solto sem posição do mouse (fora da janela). Não
  era a causa; ficou mesmo assim, porque soltar fora da janela terminava o desenho no centro do visor
  (teste `soltar_fora_da_janela_termina_onde_o_mouse_estava`).
- Limitar a largura do conteúdo (`set_max_width`): o egui alarga o painel do mesmo jeito.

## Correção
As opções de contorno passaram a ter uma linha cada, quebrando quando falta espaço; o painel ficou
redimensionável só pela borda (300 de largura, entre 260 e 520).

- **Commit:** (este marco: "OZ Design: colocar imagem, exportar prancheta, máscara, mesclagem e contorno")
- **Teste que impede voltar:** `visor_nao_muda_de_tamanho_quando_o_painel_muda_de_conteudo`
