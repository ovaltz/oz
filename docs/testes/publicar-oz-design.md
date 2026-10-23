# Publicar uma versão do OZ Design no OZ Suite

Mesmo caminho do OZ Vídeo: um release no repositório público `ovaltz/oz-suite` com a tag
`ozdesign-vX.Y.Z` e o arquivo `ozdesign_setup.exe`. O launcher baixa o setup e instala em modo
silencioso; acha o app pela chave `OZSuite_ozdesign_is1` do Registro.

## No PC do dono (Windows)

1. Subir a versão em `oz-design.iss` (`MyAppVersion`).
2. `cargo build --release -p oz-design`
3. `ISCC oz-design.iss` → `ozdesign_setup.exe` na pasta de builds (`...\builds\OZ Design`).
4. No GitHub (`ovaltz/oz-suite` › Releases › Draft a new release): tag `ozdesign-vX.Y.Z`, título
   `OZ Design X.Y.Z`, uma linha do que mudou, anexar `ozdesign_setup.exe`, publicar.
5. No launcher, marcar o OZ Design como **Dark** (onde o OZ Vídeo foi marcado).

## Na nuvem (Linux), como foi feita a 0.1.0

- `rustup target add x86_64-pc-windows-gnu`, `apt install mingw-w64 wine64 wine32:i386` (multiarch i386).
- `CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc cargo build --release -p oz-design --target x86_64-pc-windows-gnu`
  e `x86_64-w64-mingw32-strip` no .exe (139 MB → 98 MB).
- Inno Setup 6.7.3 instalado no Wine (`/VERYSILENT /CURRENTUSER /DIR=C:\InnoSetup`) e
  `wine ISCC.exe /Q /DExe=<exe> /O<pasta> oz-design.iss`.
- Testado no Wine: instalação silenciosa (pasta `Programs\OZ Design`, chave do Registro) e o app
  abrindo com o exemplo. No Wine o DirectX 12 não inicia; o app reabre sozinho pelo Vulkan.
- A sessão na nuvem **não pode criar releases** no GitHub (regra do tipo de sessão): o passo 4 é do dono.
