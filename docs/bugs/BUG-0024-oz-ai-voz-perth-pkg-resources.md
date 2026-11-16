# BUG-0024 — OZ AI Studio: voz falha com "'NoneType' object is not callable" (perth sem pkg_resources)

- **Status:** corrigido (falta conferir no PC)
- **Aberto em:** 2026-11-16 · por: PC
- **Corrigido em:** 2026-11-16 · por: sessão da nuvem
- **Módulo:** outro (voz / instalação do ambiente)
- **Gravidade:** resultado errado (voz não fala)

## Sintoma
Com o modelo completo no lugar (o dono baixou à mão `t3_mtl23ls_v2.safetensors` 2044,7 MB e
`s3gen.pt` 1008,2 MB para `Modelos\voz\hub\models--ResembleAI--chatterbox\snapshots\5bb1f6ee…`,
por causa do BUG-0022), `oz-ai falar` liga o motor, carrega o modelo e falha:
```
Ligando o motor de voz…
voz pronta em 127.0.0.1:8199 (NVIDIA GeForce RTX 3060)
Falando (a primeira vez baixa o modelo, uns 3 GB)…
Erro na voz: TypeError: 'NoneType' object is not callable
```
1ª vez 73 s (baixou mais um arquivo de ~33 MB), 2ª vez 29 s. Nenhum `.wav` gerado.

## Causa (confirmada no ambiente da voz)
O Chatterbox cria o marca-d'água com `perth.PerthImplicitWatermarker()`, mas no ambiente ele é
`None`:
```
> python -c "import perth; print(perth.PerthImplicitWatermarker)"
None
> python -c "import perth.perth_net"
  File "…\site-packages\perth\perth_net\__init__.py", line 1, in <module>
    from pkg_resources import resource_filename
ModuleNotFoundError: No module named 'pkg_resources'
```
O pacote `resemble-perth` usa `pkg_resources` (do `setuptools`), que não está no ambiente criado
pelo `uv` (o `uv` não instala `setuptools` por padrão, e o `setuptools` novo não traz mais o
`pkg_resources`). Sem ele, o `perth` engole o erro e deixa `PerthImplicitWatermarker = None`.

## Correção
A instalação inclui `setuptools<81` e termina com um passo "Conferindo a instalação" que roda `import perth` e falha com mensagem clara se `PerthImplicitWatermarker` não carregar. sugerida
No `voz-instalar`, instalar junto `setuptools<81` (que ainda tem `pkg_resources`) e conferir no
fim com `import perth; assert perth.PerthImplicitWatermarker`. Mensagem clara se falhar.

## Outras observações
- Com `HF_HUB_OFFLINE=1` aparece `Could not load Cangjie mapping` (só aviso; o arquivo
  `Cangjie5_TC.json` está no snapshot, mas o Chatterbox o procura de outro jeito).
- Ambiente: `C:\OZ AI Studio\dados-voz\voz\ambiente` (instalado com
  `UV_PYTHON_INSTALL_DIR=C:\OZ AI Studio\uv-python`, ver BUG-0023).

## Teste que reproduz
`voz::testes::instala_setuptools_e_confere_o_perth`.

## Causa
Confirmada pelo PC: `resemble-perth` precisa do `pkg_resources`, que o uv não instala e o setuptools ≥ 81 não traz.

## Tentativas que não funcionaram

## Correção
