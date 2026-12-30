#define MyAppName "SmoothPet"
#define MyAppVersion "5.3.3"
#define MyAppExeName "smooth.exe"
#define MyPetExeName "PetCursor.exe"
#define SourceDir "SmoothPet-V5.3.3"

[Setup]
AppId={{8F4E2D1A-6B9C-4A3E-9D7F-2C5B8E1A4D60}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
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
Name: "desktopicon"; Description: "{cm:CreateSmoothDesktopIcon}"; GroupDescription: "{cm:DesktopGroup}"
Name: "petdesktopicon"; Description: "{cm:CreatePetCursorDesktopIcon}"; GroupDescription: "{cm:DesktopGroup}"
Name: "startsmoothicon"; Description: "{cm:CreateSmoothStartIcon}"; GroupDescription: "{cm:StartMenuGroup}"
Name: "startpeticon"; Description: "{cm:CreatePetCursorStartIcon}"; GroupDescription: "{cm:StartMenuGroup}"

[Files]
Source: "{#SourceDir}\{#MyAppExeName}"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\{#MyPetExeName}"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\PetCursor-LICENSE.txt"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\Smooth"; Filename: "{app}\{#MyAppExeName}"; Tasks: startsmoothicon
Name: "{group}\PetCursor (Standalone)"; Filename: "{app}\{#MyPetExeName}"; Tasks: startpeticon
Name: "{group}\Open SmoothPet Folder (includes PetCursor)"; Filename: "{app}"
Name: "{group}\Uninstall SmoothPet"; Filename: "{uninstallexe}"

Name: "{autodesktop}\Smooth"; Filename: "{app}\{#MyAppExeName}"; Tasks: desktopicon
Name: "{autodesktop}\PetCursor"; Filename: "{app}\{#MyPetExeName}"; Tasks: petdesktopicon

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "{cm:LaunchSmoothAfter}"; Flags: nowait postinstall skipifsilent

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
