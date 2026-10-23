# Roteiro de teste — OZ Design, Fase 0 (teste de junção)

Para o dono testar no PC, sem precisar entender código. Ainda não tem tela: é um programa que
gera arquivos para você abrir nos seus programas de sempre.
Se algo der errado, anote o número do passo e o que aconteceu: vira um arquivo em `docs/bugs/`.

## Rodar

- [ ] 1. No terminal, dentro da pasta do projeto: `cargo run --release -p oz-design-ponte --bin oz-design-juncao`
  (a primeira vez demora: compila os quatro motores). Esperado: uma lista de passos com tempos e
  "Arquivos em oz-design-juncao-saida". Anote o "Total": ____ s e a memória, se aparecer: ____.

## Conferir (pasta `oz-design-juncao-saida`)

A peça é um círculo com uma estrela branca. Em `1-antes` ela é **vermelha**; em `2-depois`, **azul**
(a cor foi mudada só no Vetor e as outras abas atualizaram sozinhas).

- [ ] 2. `1-antes/paginas.pdf` no leitor de PDF: círculo vermelho no canto de cima de uma página
  carta. Dê bastante zoom: a borda continua lisa (é vetor, não imagem).
- [ ] 3. `1-antes/apresentacao.pptx` **no PowerPoint**: um slide 16:9 com o círculo vermelho no meio.
  Dê zoom: borda lisa. Clique na imagem: o PowerPoint deve tratá-la como imagem (EMF).
- [ ] 4. `1-antes/tela.png`: uma tela de celular branca com o círculo no meio.
- [ ] 5. Os mesmos arquivos em `2-depois`: tudo igual, só que **azul**.
- [ ] 6. (Opcional) `1-antes/peca.svg` e `tela.pdf` abrem no Illustrator com o desenho em vetor.

Passo mais importante: o **3** (o EMF gerado pelo nosso motor de vetor abrindo no PowerPoint de verdade).
