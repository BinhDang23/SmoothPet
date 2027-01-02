; =====================================================================
; SmoothPet V5.4.2 — Inno Setup Installer Script
; Hỗ trợ cài mới lẫn tự động cập nhật ngầm (/VERYSILENT /DIR=...)
; =====================================================================

#define MyAppName "SmoothPet"
#define MyAppVersion "5.4.2"
#define MyAppExeName "smooth.exe"
#define MyPetExeName "PetCursor.exe"
#if FileExists(SourcePath + "SmoothPet-V5.4.2-win64\SmoothPet\smooth.exe")
  #define SourceDir "SmoothPet-V5.4.2-win64\SmoothPet"
#elif FileExists(SourcePath + "..\dist\smooth.exe")
  #define SourceDir "..\dist"
#else
  #define SourceDir "SmoothPet"
#endif

[Setup]
AppId={{8F4E2D1A-6B9C-4A3E-9D7F-2C5B8E1A4D60}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
VersionInfoVersion={#MyAppVersion}.0
AppPublisher=SmoothPet Contributors
DefaultDirName={localappdata}\Programs\{#MyAppName}
DefaultGroupName={#MyAppName}
AllowNoIcons=yes
LicenseFile={#SourceDir}\LICENSE
InfoBeforeFile=BeforeInstall-Note.txt
PrivilegesRequired=lowest
OutputDir=Output
OutputBaseFilename=SmoothPet_Setup
Compression=zip
SolidCompression=no
WizardStyle=modern
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
UninstallDisplayIcon={app}\{#MyAppExeName}
CloseApplications=yes
RestartApplications=no

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[CustomMessages]
english.DesktopGroup=Desktop shortcuts:
english.StartMenuGroup=Start Menu shortcuts:
english.CreateSmoothDesktopIcon=Create a &Desktop shortcut for Smooth
english.CreatePetCursorDesktopIcon=Create a D&esktop shortcut for PetCursor (separate app)
english.CreateSmoothStartIcon=Add &Smooth to Start Menu
english.CreatePetCursorStartIcon=Add &PetCursor to Start Menu (separate app)
english.LaunchSmoothAfter=Launch &Smooth after finishing setup

[Tasks]
; Không dùng Flags: checkedonce để cả 4 ô luôn mặc định tích sẵn
Name: "desktopicon"; Description: "{cm:CreateSmoothDesktopIcon}"; GroupDescription: "{cm:DesktopGroup}"
Name: "petdesktopicon"; Description: "{cm:CreatePetCursorDesktopIcon}"; GroupDescription: "{cm:DesktopGroup}"
Name: "startsmoothicon"; Description: "{cm:CreateSmoothStartIcon}"; GroupDescription: "{cm:StartMenuGroup}"
Name: "startpeticon"; Description: "{cm:CreatePetCursorStartIcon}"; GroupDescription: "{cm:StartMenuGroup}"

[Files]
Source: "{#SourceDir}\{#MyAppExeName}"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\{#MyPetExeName}"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\PetCursor-LICENSE.txt"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\PetCursor-Manager.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\README*.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\docs\*"; DestDir: "{app}\docs"; Flags: ignoreversion recursesubdirs createallsubdirs

Source: "{#SourceDir}\SHA256SUMS.txt"; DestDir: "{app}"; Flags: ignoreversion skipifsourcedoesntexist
Source: "{#SourceDir}\TODO.md"; DestDir: "{app}"; Flags: ignoreversion skipifsourcedoesntexist

[Icons]
; Start Menu (theo lựa chọn của người dùng)
Name: "{group}\Smooth"; Filename: "{app}\{#MyAppExeName}"; Tasks: startsmoothicon
Name: "{group}\PetCursor (Standalone)"; Filename: "{app}\{#MyPetExeName}"; Tasks: startpeticon
Name: "{group}\Open SmoothPet Folder (includes PetCursor)"; Filename: "{app}"
Name: "{group}\Uninstall SmoothPet"; Filename: "{uninstallexe}"

; Desktop (theo lựa chọn của người dùng)
Name: "{autodesktop}\Smooth"; Filename: "{app}\{#MyAppExeName}"; Tasks: desktopicon
Name: "{autodesktop}\PetCursor"; Filename: "{app}\{#MyPetExeName}"; Tasks: petdesktopicon

[Run]
; Khi cài thường: hiện checkbox mở Smooth sau khi xong
Filename: "{app}\{#MyAppExeName}"; Description: "{cm:LaunchSmoothAfter}"; Flags: nowait postinstall skipifsilent
; Khi tự động cập nhật ngầm (/VERYSILENT): tự khởi động lại Smooth ngay sau khi ghi đè xong
Filename: "{app}\{#MyAppExeName}"; Flags: nowait skipifnotsilent

[UninstallRun]
Filename: "{app}\{#MyAppExeName}"; Parameters: "--quit"; Flags: runhidden skipifdoesntexist; RunOnceId: "QuitSmooth"
Filename: "{app}\{#MyAppExeName}"; Parameters: "--restore"; Flags: runhidden skipifdoesntexist; RunOnceId: "RestoreTaskbar"

[Code]
procedure InitializeWizard();
var
  NoteLabel: TNewStaticText;
begin
  NoteLabel := TNewStaticText.Create(WizardForm);
  NoteLabel.Parent := WizardForm.SelectDirPage;
  NoteLabel.Left := WizardForm.DirEdit.Left;
  NoteLabel.Top := WizardForm.DirEdit.Top + WizardForm.DirEdit.Height + 12;
  NoteLabel.Width := WizardForm.SelectDirPage.Width - NoteLabel.Left * 2;
  NoteLabel.AutoSize := True;
  NoteLabel.WordWrap := True;
  NoteLabel.Caption :=
    'Luu y: PetCursor la ung dung rieng biet, co san trong thu muc cai dat nay (PetCursor.exe).';
end;
