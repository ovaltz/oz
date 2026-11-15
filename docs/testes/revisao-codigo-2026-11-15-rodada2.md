# Revisão de código: rodada 2 (15/11/2026), diff 48408cb..HEAD

Confirmado pela leitura do código. Os testes não foram rodados nesta rodada.

## Alto

### 1. Pré-compor deixa os índices de camada desatualizados
- `crates/oz-video/src/app/menu_contexto.rs:258-263` (Item::Precompor)
- Depois do `editar_motion`, `camada_sel`, `sel_motion`, `keys_sel` e a lista `camadas-abertas-timeline` continuam apontando para os índices antigos. Compare com `AcaoCamada::Apagar` (`app.rs:7549-7556`), que corrige `camada_sel` e limpa `keys_sel`.
- Cenário: há 5 camadas, as camadas 1 e 2 estão escolhidas e há keyframes escolhidos na camada 3. Depois de pré-compor, a antiga camada 3 passa a ser a 2. O F9 (`atalhos_motion.rs:19`) chama `suavizar(i=3, t)` na camada errada, ou na que não tem key e então não faz nada. A propriedade aberta também aparece em outra camada. Não há pânico, porque `selecao()` filtra `< n`.
- Correção: depois de pré-compor, fazer `camada_sel = Some(min(sel))` (a camada nova ocupa o lugar da primeira), `sel_motion.clear()`, `keys_sel.clear()` e limpar `id_abertas()`.

## Médio

### 2. "Traço que se desenha" empilha um Trim Paths novo a cada clique
- `crates/oz-ponte/src/extras_motion.rs:71`: `conteudo.children.push(g)` não verifica se já existe um trim. Ao clicar duas vezes, ficam dois Trim Paths animados e o traço deixa de bater com o tempo (os dois "end" se multiplicam). O item do menu não tem "desligar".
- Correção: procurar um trim já existente em `contents` e reaproveitá-lo (ou trocá-lo); ou mostrar o item como liga/desliga, como o Tremor.

## Baixo

### 3. Custo da curva por quadro
- `camadas_timeline.rs:146-171`: são 25 `propriedades::ler` por trecho, por propriedade aberta, a cada quadro, mais uma `Vec` por trecho. Isso só acontece nas camadas abertas e nos trechos visíveis com ≥ 8 px, então é aceitável. Se houver muitos keys, dá para reduzir `n` conforme a largura (`((xb-xa)/6).clamp(4,24)`) ou guardar o resultado em cache por versão do projeto.

### 4. Ids de interação: sem colisão
- `("trecho-curva", i, prop.nome(), a.0)` é único, porque não existem dois keys no mesmo tick. Não é bug.

### 5. Atalhos: sem conflito
- O F9 e o U só aparecem em `atalhos_motion.rs`. O U exige `!modifiers.any()` e há a guarda `egui_wants_keyboard_input`. O Ctrl+F9 sem Shift cai em "entrada e saída". É aceitável, mas não está documentado.

### 6. Itens verificados sem problema
- `next_id` em `traco_que_desenha`: os ids saem de `p.next_id` e são gravados de volta só no sucesso. Num retorno antecipado, `next_id` não muda e nada é inserido. Ok.
- `com_motor` trabalha num clone e só grava se der Ok. O desfazer passa por `editar_motion`/`trocar_versao_motion` e guarda o projeto inteiro, então o comp criado pelo precompose também é desfeito. Ok.
