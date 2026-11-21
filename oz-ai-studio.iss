; Instalador do OZ AI Studio (Inno Setup 6). O launcher do OZ Suite baixa este
; setup e roda em modo silencioso; acha o app instalado pela chave
; OZSuite_ozaistudio_is1 do Registro (AppId) e abre o .exe pelo DisplayIcon.
; Gerar: (em apps\oz-ai-studio) cargo tauri build --no-bundle; depois ISCC oz-ai-studio.iss.
#define MyAppName "OZ AI Studio"
#define MyAppVersion "0.1.0"
#define MyAppPublisher "ovaltz"
#define MyAppExeName "oz-ai-studio.exe"

[Setup]
AppId=OZSuite_ozaistudio
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppPublisher={#MyAppPublisher}
DefaultDirName={localappdata}\Programs\{#MyAppName}
DefaultGroupName={#MyAppName}
OutputDir=..\..\OZ_Project\Assets Todos Projetos\builds\OZ AI Studio
OutputBaseFilename=ozaistudio_setup
SetupIconFile=apps\oz-ai-studio\src-tauri\icons\icon.ico
Compression=lzma2/max
SolidCompression=yes
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
PrivilegesRequired=lowest
UninstallDisplayIcon={app}\{#MyAppExeName}
DisableProgramGroupPage=yes
WizardStyle=modern
CloseApplications=force
RestartApplications=no

[Languages]
Name: "brazilianportuguese"; MessagesFile: "compiler:Languages\BrazilianPortuguese.isl"

[Tasks]
Name: "desktopicon"; Description: "Criar atalho na area de trabalho"; GroupDescription: "Atalhos adicionais:"

[Files]
; O .exe leva a tela dentro. O servidor de voz (Python) vai ao lado, no caminho que o app
; procura como recurso (voz\servidor_voz.py). ComfyUI, modelos, voz e aria2c são baixados pelo
; app quando a pessoa usa; nada disso vai no instalador.
Source: "apps\oz-ai-studio\src-tauri\target\release\{#MyAppExeName}"; DestDir: "{app}"; Flags: ignoreversion
Source: "apps\oz-ai-studio\voz\servidor_voz.py"; DestDir: "{app}\voz"; Flags: ignoreversion

[Icons]
Name: "{group}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; Tasks: desktopicon

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "Abrir {#MyAppName}"; Flags: nowait postinstall skipifsilent

[Code]
// Fecha o OZ AI Studio aberto antes de copiar (a atualização silenciosa do launcher falharia).
function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  Codigo: Integer;
begin
  Exec(ExpandConstant('{sys}\taskkill.exe'), '/F /T /IM {#MyAppExeName}', '', SW_HIDE, ewWaitUntilTerminated, Codigo);
  Sleep(500);
  Result := '';
end;
