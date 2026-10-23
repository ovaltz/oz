; Instalador do OZ Design (Inno Setup 6), no mesmo modelo do OZ Video. O launcher
; do OZ Suite baixa este setup e roda em modo silencioso; acha o app instalado
; pela chave OZSuite_ozdesign_is1 do Registro (AppId) e abre o .exe pelo DisplayIcon.
; Gerar: ISCC oz-design.iss (depois de cargo build --release -p oz-design).
; Na nuvem (Linux): ISCC pelo Wine com /DExe=<caminho do .exe> e /O<pasta>.
#define MyAppName "OZ Design"
#define MyAppVersion "0.2.0"
#define MyAppPublisher "ovaltz"
#define MyAppExeName "oz-design.exe"
#ifndef Exe
  #define Exe "target\release\" + MyAppExeName
#endif

[Setup]
AppId=OZSuite_ozdesign
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppPublisher={#MyAppPublisher}
DefaultDirName={localappdata}\Programs\{#MyAppName}
DefaultGroupName={#MyAppName}
OutputDir=..\..\OZ_Project\Assets Todos Projetos\builds\OZ Design
OutputBaseFilename=ozdesign_setup
SetupIconFile=crates\oz-design\assets\oz-design.ico
Compression=lzma2/max
SolidCompression=yes
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
PrivilegesRequired=lowest
UninstallDisplayIcon={app}\{#MyAppExeName}
DisableProgramGroupPage=yes
WizardStyle=modern
; atualizar com o app aberto: fecha antes de trocar o .exe (sem o aviso
; "o instalador não conseguiu fechar")
CloseApplications=force
RestartApplications=no

[Languages]
Name: "brazilianportuguese"; MessagesFile: "compiler:Languages\BrazilianPortuguese.isl"

[Tasks]
Name: "desktopicon"; Description: "Criar atalho na area de trabalho"; GroupDescription: "Atalhos adicionais:"

[Files]
; um arquivo só: fontes e ícone vão dentro do .exe
Source: "{#Exe}"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; Tasks: desktopicon

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "Abrir {#MyAppName}"; Flags: nowait postinstall skipifsilent

[Code]
// Fecha o OZ Design aberto antes de copiar (o Restart Manager nem sempre
// consegue, e a atualização silenciosa do launcher falharia).
function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  Codigo: Integer;
begin
  Exec(ExpandConstant('{sys}\taskkill.exe'), '/F /T /IM {#MyAppExeName}', '', SW_HIDE, ewWaitUntilTerminated, Codigo);
  Sleep(500);
  Result := '';
end;
