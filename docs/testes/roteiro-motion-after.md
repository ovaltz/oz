# Roteiro de teste: motion na lógica do After + Criar com IA

Abra o OZ Vídeo, clique em **Exemplo** e dê dois cliques no clipe roxo (o motion) na timeline. Leve o cursor para dentro da área roxa.

## A. Efeitos
1. Na esquerda, clique em **Efeitos**. → Aparecem as categorias (Desfoque e nitidez, Correção de cor, Distorção…) com a contagem.
2. Escolha um elemento em **Elementos** e volte para **Efeitos**. Digite "blur" na busca. → Só os efeitos com esse nome.
3. Dê dois cliques em **Gaussian Blur**. → A direita muda para a aba **Efeitos** e mostra o efeito.
4. Arraste o número de **Blurriness**. → O elemento borra no visor. Ctrl+Z volta de uma vez.
5. Clique no losango ao lado de Blurriness, ande com o cursor e mude o valor. → Nasce um keyframe; a timeline do motion mostra o losango.
6. Adicione **Glow**. No "···" do Glow use **Subir**, **Duplicar**, **Voltar ao padrão** e **Remover efeito**. → Cada um faz o que diz.
7. Desligue a chave ao lado do nome do efeito. → O efeito some do visor sem ser apagado.

## B. Camada
1. Na direita, clique em **Camada**.
2. Troque o **Modo de mesclagem** para Tela, Multiplicar e Adicionar. → A mistura com o vídeo muda.
3. Em **+ Novo elemento**, crie um **Nulo**. Escolha um texto e, em **Pai**, escolha o Nulo. → O texto não sai do lugar. Mova o Nulo: o texto vai junto.
4. Em **Recortar por outro elemento**, escolha uma forma. → O elemento só aparece onde a forma está. Teste "invertido" e "pelo brilho".
5. Ligue **Desfoque de movimento** num elemento que se move e dê play. → Ele borra no movimento. Mude o **Obturador**.
6. Crie uma **Camada de ajuste** e ponha um efeito de cor nela. → Tudo o que está embaixo muda.
7. Crie um **Sólido** e mude o modo dele. **Duplicar o escolhido** faz uma cópia com animação e efeitos.

## C. Criar com IA
1. Em **Elementos**, clique em **Criar com IA**. Escreva, por exemplo: "tarja de nome roxa em pílula entrando da esquerda, nome em branco e a função menor embaixo; some no fim".
2. **Com a chave do Claude salva:** clique **Criar**. → Em alguns segundos os elementos aparecem na lista, com keyframes na timeline.
3. **Sem a chave:** clique **Copiar pedido**, cole numa conversa nova em claude.ai, copie a resposta inteira, cole no campo e clique **Usar resposta**.
4. → A janela diz quantos elementos criou e avisa o que não existia. Tudo é editável como qualquer elemento. Um Ctrl+Z desfaz tudo.

## O que conferir
- Nenhum painel trava ao arrastar valores.
- Depois de salvar e reabrir o projeto, efeitos, modo, pai e recorte continuam lá.
- Exportar um trecho com efeito e conferir que sai igual ao visor.
