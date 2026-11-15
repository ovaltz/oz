; Instalador do OZ Video (Inno Setup 6). O launcher do OZ Suite baixa este
; setup e roda em modo silencioso; acha o app instalado pela chave
; OZSuite_ozvideo_is1 do Registro (AppId) e abre o .exe pelo DisplayIcon.
; Gerar: ISCC oz-video.iss (depois de cargo build --release -p oz-video).
#define MyAppName "OZ Vídeo"
#define MyAppVersion "0.1.16"
#define MyAppPublisher "ovaltz"
#define MyAppExeName "oz-video.exe"

[Setup]
AppId=OZSuite_ozvideo
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppPublisher={#MyAppPublisher}
DefaultDirName={localappdata}\Programs\{#MyAppName}
DefaultGroupName={#MyAppName}
OutputDir=..\..\OZ_Project\Assets Todos Projetos\builds\OZ Video
OutputBaseFilename=ozvideo_setup
SetupIconFile=crates\oz-video\assets\oz-video.ico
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
; um arquivo só: fontes e ícone vão dentro do .exe; modelos de transcrição e
; o detector de rosto são baixados pelo app quando a pessoa usa (em
; %APPDATA%\oz-video\modelos), não vão no instalador
Source: "target\release\{#MyAppExeName}"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; Tasks: desktopicon

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "Abrir {#MyAppName}"; Flags: nowait postinstall skipifsilent

[Code]
// Fecha o OZ Vídeo aberto antes de copiar (o Restart Manager nem sempre
// consegue, e a atualização silenciosa do launcher falharia).
function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  Codigo: Integer;
begin
  Exec(ExpandConstant('{sys}\taskkill.exe'), '/F /T /IM {#MyAppExeName}', '', SW_HIDE, ewWaitUntilTerminated, Codigo);
  Sleep(500);
  Result := '';
end;
