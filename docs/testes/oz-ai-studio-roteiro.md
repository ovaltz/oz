# Teste manual: roteiro em cenas (OZ AI Studio)

1. Abra o app, entre num projeto e abra o chat (com o Claude ou a IA local).
2. Peça: "Escreve um roteiro de 5 cenas de um desenho infantil sobre um urso aprendendo a dividir."
   - **Esperado:** aparece uma nota com o título do roteiro e a lista de cenas e, embaixo, 5 notas
     (uma por cena) ligadas a ela, sem ficar uma em cima da outra.
3. Abra a pasta do projeto (`Documentos\OZ AI Studio\Projetos\<projeto>`).
   - **Esperado:** existe o arquivo `roteiro.md` com o roteiro inteiro.
4. Edite o texto de uma cena e peça: "Gera a imagem da cena 2."
   - **Esperado:** o chat usa o texto da cena (já editado) para criar a imagem.
5. Feche e abra o app de novo.
   - **Esperado:** o roteiro e as cenas continuam na tela.

Sem a interface: `oz-ai roteiro <arquivo.json> <pasta>` confere um roteiro e grava o `roteiro.md`.
