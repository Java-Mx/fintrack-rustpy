; FinTrack-Rustpy v0.1.0 — Per-User Windows Installer (Inno Setup 6)
; Installs to %LOCALAPPDATA%\Programs\FinTrack with zero admin elevation required.

#define MyAppName "FinTrack-Rustpy"
#define MyAppShortName "FinTrack (Midnight)"
#define MyAppVersion "0.1.0"
#define MyAppPublisher "Ashwin Chhawaniya (Java-Mx)"
#define MyAppURL "https://github.com/Java-Mx/fintrack-rustpy"
#define MyAppExeName "FinTrack.exe"

[Setup]
AppId={{A7C5E8F1-4B92-4D31-8E6F-9A2C1D7B5E04}
AppName={#MyAppName}
AppVerName={#MyAppName} v{#MyAppVersion}
AppVersion={#MyAppVersion}
AppPublisher={#MyAppPublisher}
AppPublisherURL={#MyAppURL}
AppSupportURL={#MyAppURL}/issues
AppUpdatesURL={#MyAppURL}/releases
DefaultDirName={localappdata}\Programs\FinTrack
DefaultGroupName={#MyAppShortName}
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
Name: "desktopicon"; Description: "Create a &desktop shortcut for {#MyAppShortName}"; GroupDescription: "Additional shortcuts:"; Flags: unchecked

[Files]
; Native optimized Rust Windows executable
Source: "staging\FinTrack.exe"; DestDir: "{app}"; Flags: ignoreversion
; Official branding assets (Midnight app icon + Monochrome uninstaller icon)
Source: "assets\fintrack-midnight.ico"; DestDir: "{app}\assets"; Flags: ignoreversion
Source: "assets\fintrack-mono.ico"; DestDir: "{app}\assets"; Flags: ignoreversion
Source: "..\..\FinTrack Logo\fintrack-midnight-icon.png"; DestDir: "{app}\assets"; Flags: ignoreversion
Source: "..\..\FinTrack Logo\fintrack-primary-lockup.png"; DestDir: "{app}\assets"; Flags: ignoreversion
; Licenses and attributions
Source: "..\..\LICENSE"; DestDir: "{app}\licenses"; DestName: "LICENSE.txt"; Flags: ignoreversion
Source: "..\..\ACKNOWLEDGMENTS.md"; DestDir: "{app}\licenses"; Flags: ignoreversion
; User Documentation (Official Editorial PDF Suite + Markdown Guides)
Source: "..\..\release\v{#MyAppVersion}\Documentation\FinTrack-v{#MyAppVersion}-Official-Documentation.pdf"; DestDir: "{app}\documentation"; Flags: ignoreversion
Source: "..\..\release\v{#MyAppVersion}\Documentation\FinTrack-v{#MyAppVersion}-Installation-Guide.pdf"; DestDir: "{app}\documentation"; Flags: ignoreversion
Source: "..\..\release\v{#MyAppVersion}\Documentation\FinTrack-v{#MyAppVersion}-Troubleshooting-Guide.pdf"; DestDir: "{app}\documentation"; Flags: ignoreversion
Source: "..\..\release\v{#MyAppVersion}\Documentation\FinTrack-v{#MyAppVersion}-Developer-Reference.pdf"; DestDir: "{app}\documentation"; Flags: ignoreversion
Source: "docs\INSTALLATION_GUIDE.md"; DestDir: "{app}\documentation"; Flags: ignoreversion
Source: "docs\BACKUP_AND_RESTORE.md"; DestDir: "{app}\documentation"; Flags: ignoreversion

[Icons]
; Start Menu -> FinTrack (Midnight)
Name: "{userprograms}\{#MyAppShortName}\{#MyAppShortName}"; Filename: "{app}\{#MyAppExeName}"; WorkingDir: "{app}"; IconFilename: "{app}\assets\fintrack-midnight.ico"; Comment: "Launch FinTrack-Rustpy Personal Finance Manager"
; Start Menu -> Documentation
Name: "{userprograms}\{#MyAppShortName}\Documentation\Official Documentation (PDF)"; Filename: "{app}\documentation\FinTrack-v{#MyAppVersion}-Official-Documentation.pdf"; Comment: "FinTrack-Rustpy v0.1.0 Official Product Documentation"
Name: "{userprograms}\{#MyAppShortName}\Documentation\Installation Guide (PDF)"; Filename: "{app}\documentation\FinTrack-v{#MyAppVersion}-Installation-Guide.pdf"; Comment: "FinTrack-Rustpy v0.1.0 Installation Guide"
Name: "{userprograms}\{#MyAppShortName}\Documentation\Troubleshooting Guide (PDF)"; Filename: "{app}\documentation\FinTrack-v{#MyAppVersion}-Troubleshooting-Guide.pdf"; Comment: "FinTrack-Rustpy v0.1.0 Troubleshooting Handbook"
Name: "{userprograms}\{#MyAppShortName}\Documentation\Developer Reference (PDF)"; Filename: "{app}\documentation\FinTrack-v{#MyAppVersion}-Developer-Reference.pdf"; Comment: "FinTrack-Rustpy v0.1.0 Developer & Architecture Reference"
Name: "{userprograms}\{#MyAppShortName}\Documentation\Backup and Restore Guide"; Filename: "{app}\documentation\BACKUP_AND_RESTORE.md"; Comment: "Database Backup and Restore Instructions"
; Start Menu -> Uninstall Application (Monochrome FinTrack branding)
Name: "{userprograms}\{#MyAppShortName}\Uninstall Application"; Filename: "{uninstallexe}"; IconFilename: "{app}\assets\fintrack-mono.ico"; Comment: "Uninstall FinTrack-Rustpy safely"
; Optional Desktop shortcut
Name: "{userdesktop}\{#MyAppShortName}"; Filename: "{app}\{#MyAppExeName}"; WorkingDir: "{app}"; IconFilename: "{app}\assets\fintrack-midnight.ico"; Tasks: desktopicon; Comment: "Launch FinTrack-Rustpy Personal Finance Manager"

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "Launch {#MyAppName}"; Flags: nowait postinstall skipifsilent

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
    'FinTrack-Rustpy program files have been removed.' + #13#10 + #13#10 +
    'Choose how to handle your local financial records:' + #13#10 + #13#10 +
    '  Option A — Click NO (Recommended): Uninstall application only.' + #13#10 +
    '    Preserves your financial database, settings, and local backups.' + #13#10 + #13#10 +
    '  Option B — Click YES: Complete removal.' + #13#10 +
    '    Permanently deletes the managed FinTrack data directory:' + #13#10 +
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
