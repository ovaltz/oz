# oz agência — site

Mesma estrutura do OZ Analytics: Next.js 16.4.2 + TypeScript, Node 22.

```
app/
  core/   contas sem tela: prazos, esteira, "o que fazer agora", preço, permissões,
          agência de exemplo. Testável pela linha de comando.
  web/    as telas (Next.js): Hoje, Esteira, Job, Clientes, Financeiro e a
          página de aprovação que o cliente abre pelo link (/a/<token>).
```

## Comandos (dentro de `agencia/app`)

```
npm install                 # uma vez
npm test                    # testes do núcleo e do site
npm run dev                 # abre o site em http://localhost:3000
npm run hoje -w core        # resumo do dia pela linha de comando
npm run hoje -w core -- 2026-10-23 marina   # outra data, como outra pessoa
```

## Por enquanto

- Os dados são da **agência de exemplo** (inventados), com as datas contadas a partir de hoje.
- **Ver como** (no topo) troca a pessoa, para conferir o que cada perfil enxerga.
- Nada é gravado: mudar data e aprovar mostram o resultado, mas ainda não salvam.
- As regras de quem vê o quê (`core/src/permissoes.ts`) espelham as do banco
  (`agencia/banco`). Quem bloqueia de verdade é o banco; a tela só não mostra o botão.

## Próximo

Ligar ao Supabase (login, dados reais, gravar mudança de data e aprovação) usando o banco
de `agencia/banco`.
