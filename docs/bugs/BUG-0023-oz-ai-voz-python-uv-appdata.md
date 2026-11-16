# BUG-0023 — OZ AI Studio: instalar a voz falha em "Preparando o Python da voz"

- **Status:** corrigido (falta conferir no PC)
- **Aberto em:** 2026-11-16 · por: dono (no app) e PC (terminal)
- **Corrigido em:** 2026-11-16 · por: sessão da nuvem
- **Módulo:** outro (voz / instalação)
- **Gravidade:** resultado errado (voz não instala)

## Sintoma
No app (Loja → voz) o dono viu:
```
Preparando o Python da voz falhou: error: Missing expected target directory for Python minor version link at `C:\Users\Valter Kobayashi\AppData\Roaming\uv\python\cpython-3.11.18-windows-x86_64-none`
```
O mesmo erro saiu no terminal com `oz-ai voz-instalar "$env:APPDATA\com.oz.aistudio"`
(relatório `2026-11-16-0841-pc.md`).

## Como reproduzir
1. Abrir o app de dentro de um processo empacotado (no PC de teste, o app foi aberto pelo
   Claude, que é um pacote MSIX) — ou rodar `oz-ai voz-instalar "%APPDATA%\com.oz.aistudio"` daí.
2. Instalar a voz.
3. Obtido: erro acima no passo 2/4.

## Causa provável
O motor deixa o `uv` instalar o Python na pasta **global** `%APPDATA%\uv\python`. Em processos
empacotados (MSIX) o Windows redireciona gravações em `AppData\Roaming` para
`AppData\Local\Packages\<pacote>\LocalCache\Roaming`. O `uv` cria a junção
`cpython-3.11-windows-x86_64-none` apontando para o caminho **real**
`…\Roaming\uv\python\cpython-3.11.18-…`, que não existe (a pasta real `%APPDATA%\uv` nem existe;
tudo foi para `…\Packages\Claude_pzs8sxrjxfjjc\LocalCache\Roaming\uv\python`).
Confirmado: com `UV_PYTHON_INSTALL_DIR=C:\OZ AI Studio\uv-python` instalou em 9 min.

Mesmo fora do MSIX, usar a pasta global do `uv` mistura o Python do app com o de outros
programas do usuário.

## Correção
Todos os comandos do uv recebem `UV_PYTHON_INSTALL_DIR=<dados do app>\voz\python`, `UV_CACHE_DIR=<dados do app>\voz\cache` e `UV_PYTHON_PREFERENCE=only-managed`. sugerida
No `voz-instalar` (e onde mais o motor chama o `uv`), definir para o processo do `uv`:
`UV_PYTHON_INSTALL_DIR=<pasta de dados do app>\voz\python` e `UV_CACHE_DIR=<pasta de dados>\voz\cache`
(e talvez `UV_PYTHON_PREFERENCE=only-managed`). Tudo fica dentro da pasta do app.

## Teste que reproduz
`voz::testes::uv_usa_so_a_pasta_do_app`.

## Causa
Confirmada: o uv usava a pasta global `%APPDATA%\uv\python`, redirecionada em processos empacotados (MSIX).

## Tentativas que não funcionaram

## Correção
