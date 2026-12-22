; Fintrack v0.1.0 — Per-User Windows Installer (Inno Setup 6)
; Installs to %LOCALAPPDATA%\Programs\Fintrack with zero admin elevation required.
; Folder layout orders items cleanly: Applications -> PDFs -> .txt files.

#define MyAppName "Fintrack"
#define MyAppVersion "0.1.0"
#define MyAppPublisher "Ashwin Chhawaniya (Java-Mx)"
#define MyAppURL "https://github.com/Java-Mx/fintrack-rustpy"
#define MyAppExeName "Fintrack.exe"

[Setup]
AppId={{A7C5E8F1-4B92-4D31-8E6F-9A2C1D7B5E04}
AppName={#MyAppName}
AppVerName={#MyAppName} v{#MyAppVersion}
AppVersion={#MyAppVersion}
AppPublisher={#MyAppPublisher}
AppPublisherURL={#MyAppURL}
AppSupportURL={#MyAppURL}/issues
AppUpdatesURL={#MyAppURL}/releases
DefaultDirName={localappdata}\Programs\Fintrack
DefaultGroupName=Fintrack
UninstallFilesDir={app}\assets
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
LicenseFile=..\..\LICENSE
OutputDir=..\..\release\v{#MyAppVersion}\Installers
OutputBaseFilename=FinTrack-v{#MyAppVersion}-Windows-x64-Setup
SetupIconFile=assets\fintrack-midnight.ico
WizardImageFile=assets\wizard-sidebar.bmp
WizardSmallImageFile=assets\wizard-banner.bmp
WizardStyle=modern
UninstallDisplayIcon={app}\assets\fintrack-mono.ico
UninstallDisplayName={#MyAppName} v{#MyAppVersion}
Compression=lzma2/max
SolidCompression=yes
CloseApplications=yes
RestartApplications=no
VersionInfoVersion=0.1.0.0
VersionInfoCompany={#MyAppPublisher}
VersionInfoDescription={#MyAppName} Installer
VersionInfoProductName={#MyAppName}
VersionInfoProductVersion={#MyAppVersion}
VersionInfoCopyright=Copyright (c) 2026 {#MyAppPublisher}. MIT License.

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "Create a &desktop shortcut for {#MyAppName}"; GroupDescription: "Additional shortcuts:"; Flags: unchecked

[Dirs]
; Internal branding assets folder marked hidden so visible folder order starts directly with Fintrack.exe
Name: "{app}\assets"; Attribs: hidden

[Files]
; 1. Applications
Source: "staging\Fintrack.exe"; DestDir: "{app}"; Flags: ignoreversion
; 2. PDFs (sorted directly after Applications)
Source: "..\..\release\v{#MyAppVersion}\Documentation\FinTrack-v{#MyAppVersion}-Official-Documentation.pdf"; DestDir: "{app}"; DestName: "Manual - Official Documentation.pdf"; Flags: ignoreversion
Source: "..\..\release\v{#MyAppVersion}\Documentation\FinTrack-v{#MyAppVersion}-Installation-Guide.pdf"; DestDir: "{app}"; DestName: "Manual - Installation Guide.pdf"; Flags: ignoreversion
Source: "..\..\release\v{#MyAppVersion}\Documentation\FinTrack-v{#MyAppVersion}-Troubleshooting-Guide.pdf"; DestDir: "{app}"; DestName: "Manual - Troubleshooting Guide.pdf"; Flags: ignoreversion
Source: "..\..\release\v{#MyAppVersion}\Documentation\FinTrack-v{#MyAppVersion}-Developer-Reference.pdf"; DestDir: "{app}"; DestName: "Manual - Developer Reference.pdf"; Flags: ignoreversion
; 3. .txt guides and licenses (sorted after PDFs)
Source: "docs\INSTALLATION_GUIDE.md"; DestDir: "{app}"; DestName: "Readme - Installation Guide.txt"; Flags: ignoreversion
Source: "docs\BACKUP_AND_RESTORE.md"; DestDir: "{app}"; DestName: "Readme - Backup and Restore.txt"; Flags: ignoreversion
Source: "..\..\LICENSE"; DestDir: "{app}"; DestName: "Readme - License.txt"; Flags: ignoreversion
Source: "..\..\ACKNOWLEDGMENTS.md"; DestDir: "{app}"; DestName: "Readme - Acknowledgments.txt"; Flags: ignoreversion
; Hidden internal icon assets
Source: "assets\fintrack-midnight.ico"; DestDir: "{app}\assets"; Flags: ignoreversion
Source: "assets\fintrack-mono.ico"; DestDir: "{app}\assets"; Flags: ignoreversion
Source: "..\..\FinTrack Logo\fintrack-midnight-icon.png"; DestDir: "{app}\assets"; Flags: ignoreversion
Source: "..\..\FinTrack Logo\fintrack-primary-lockup.png"; DestDir: "{app}\assets"; Flags: ignoreversion

[Icons]
; Start Menu -> Fintrack (Ordered cleanly: Applications -> PDFs -> .txt)
; 1. Applications
Name: "{userprograms}\Fintrack\Fintrack"; Filename: "{app}\{#MyAppExeName}"; WorkingDir: "{app}"; IconFilename: "{app}\assets\fintrack-midnight.ico"; Comment: "Launch Fintrack Personal Finance Manager"
Name: "{userprograms}\Fintrack\Fintrack Uninstaller"; Filename: "{uninstallexe}"; IconFilename: "{app}\assets\fintrack-mono.ico"; Comment: "Uninstall Fintrack safely"
; 2. PDFs
Name: "{userprograms}\Fintrack\Manual - Official Documentation (PDF)"; Filename: "{app}\Manual - Official Documentation.pdf"; Comment: "Fintrack v0.1.0 Official Product Documentation"
Name: "{userprograms}\Fintrack\Manual - Installation Guide (PDF)"; Filename: "{app}\Manual - Installation Guide.pdf"; Comment: "Fintrack v0.1.0 Installation Guide"
Name: "{userprograms}\Fintrack\Manual - Troubleshooting Guide (PDF)"; Filename: "{app}\Manual - Troubleshooting Guide.pdf"; Comment: "Fintrack v0.1.0 Troubleshooting Guide"
Name: "{userprograms}\Fintrack\Manual - Developer Reference (PDF)"; Filename: "{app}\Manual - Developer Reference.pdf"; Comment: "Fintrack v0.1.0 Developer Reference"
; 3. .txt Guides
Name: "{userprograms}\Fintrack\Readme - Installation Guide (.txt)"; Filename: "{app}\Readme - Installation Guide.txt"; Comment: "Installation Guide (Plain Text)"
Name: "{userprograms}\Fintrack\Readme - Backup and Restore (.txt)"; Filename: "{app}\Readme - Backup and Restore.txt"; Comment: "Backup and Restore Guide (Plain Text)"
Name: "{userprograms}\Fintrack\Readme - License (.txt)"; Filename: "{app}\Readme - License.txt"; Comment: "MIT License"
; Optional Desktop shortcut
Name: "{userdesktop}\Fintrack"; Filename: "{app}\{#MyAppExeName}"; WorkingDir: "{app}"; IconFilename: "{app}\assets\fintrack-midnight.ico"; Tasks: desktopicon; Comment: "Launch Fintrack Personal Finance Manager"

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "Launch {#MyAppName}"; Flags: nowait postinstall skipifsilent

[UninstallDelete]
Type: dirifempty; Name: "{app}\assets"
Type: dirifempty; Name: "{app}"

[Code]
function ManagedDataDir(): String;
begin
  Result := ExpandConstant('{userappdata}\PersonalFinanceManager\PersonalFinanceManager\data');
end;

function ManagedDataRoot(): String;
begin
  Result := ExpandConstant('{userappdata}\PersonalFinanceManager');
end;

function ManagedLocalCacheDir(): String;
begin
  Result := ExpandConstant('{localappdata}\FinTrack');
end;

function RemoveEmptyDirSafe(const DirPath: String): Boolean;
begin
  Result := False;
  if DirExists(DirPath) then
    Result := RemoveDir(DirPath);
end;

procedure PerformCompleteDataRemoval();
var
  DataDir, LocalCache, ParentAppDir, RootDir: String;
begin
  DataDir := ManagedDataDir();
  LocalCache := ManagedLocalCacheDir();
  ParentAppDir := ExpandConstant('{userappdata}\PersonalFinanceManager\PersonalFinanceManager');
  RootDir := ManagedDataRoot();

  if DirExists(DataDir) then
    DelTree(DataDir, True, True, True);

  RemoveEmptyDirSafe(ParentAppDir);
  RemoveEmptyDirSafe(RootDir);

  if DirExists(LocalCache) then
    DelTree(LocalCache, True, True, True);
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  DataDir, LocalCache, PromptMsg, ConfirmMsg, RemoveDataParam: String;
  HasData: Boolean;
begin
  if CurUninstallStep <> usPostUninstall then
    Exit;

  RemoveEmptyDirSafe(ExpandConstant('{app}\assets'));
  RemoveEmptyDirSafe(ExpandConstant('{app}'));

  DataDir := ManagedDataDir();
  LocalCache := ManagedLocalCacheDir();
  HasData := DirExists(DataDir) or DirExists(LocalCache);

  if not HasData then
    Exit;

  { Silent / automated uninstall behavior:
    Option A (preserve financial data) is ALWAYS the safe default.
    Option B (complete removal) runs in silent mode ONLY if explicitly requested via /REMOVEDATA=YES. }
  if UninstallSilent then
  begin
    RemoveDataParam := Uppercase(ExpandConstant('{param:REMOVEDATA|NO}'));
    if RemoveDataParam = 'YES' then
      PerformCompleteDataRemoval();
    Exit;
  end;

  PromptMsg :=
    'Fintrack program files have been removed.' + #13#10 + #13#10 +
    'Choose how to handle your local financial records:' + #13#10 + #13#10 +
    '  Option A — Click NO (Recommended): Uninstall application only.' + #13#10 +
    '    Preserves your financial database, settings, and local backups.' + #13#10 + #13#10 +
    '  Option B — Click YES: Complete removal.' + #13#10 +
    '    Permanently deletes the managed Fintrack data directory:' + #13#10 +
    '    ' + DataDir + #13#10 + #13#10 +
    'Do you want to proceed with Option B (Complete Removal)?';

  if MsgBox(PromptMsg, mbConfirmation, MB_YESNO or MB_DEFBUTTON2) = IDYES then
  begin
    ConfirmMsg :=
      'FINAL CONFIRMATION — PERMANENT DATA LOSS WARNING' + #13#10 + #13#10 +
      'All financial transactions, debtor records, contributions, settings, and in-directory backups stored in:' + #13#10 +
      '  ' + DataDir + #13#10 + #13#10 +
      'will be permanently deleted and cannot be recovered unless you saved an external backup.' + #13#10 + #13#10 +
      'User exports stored outside this directory will NOT be touched.' + #13#10 + #13#10 +
      'Permanently delete managed financial data now?';

    if MsgBox(ConfirmMsg, mbCriticalError, MB_YESNO or MB_DEFBUTTON2) = IDYES then
      PerformCompleteDataRemoval();
  end;
end;
