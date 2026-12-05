; SelixyYap's Windows installer. scripts/package-windows.py compiles it with
; Inno Setup 7 under Wine, from the same files as the portable ZIP.
;
; It installs for the person running it, without administrator rights, and can
; start SelixyYap in the tray when they sign in. That is the Run key value
; Settings > Advanced > "Start when you sign in" writes (crates/common/desktop/register/src/autostart), so
; the installer and the setting turn the same thing on and off.

#ifndef AppVersion
  #error Compile through scripts/package-windows.py, which defines AppVersion, VersionNumber and SourceDir
#endif
#define DisplayName "SelixyYap"
#define FileSuffix ""

[Setup]
; Windows knows an installed SelixyYap by this; never change it.
AppId={{19FF8D53-8D7E-4E66-91BB-E2F5BE307E9A}
AppName=SelixyYap
AppVersion={#AppVersion}
AppVerName={#DisplayName} {#AppVersion}
AppPublisher=SelixyYap
AppPublisherURL=https://selixyyap.selixy.dev
AppSupportURL=https://github.com/Selixy/SelixyYap/issues
AppUpdatesURL=https://github.com/Selixy/SelixyYap/releases
VersionInfoVersion={#VersionNumber}
; Per user: %LOCALAPPDATA%\Programs\SelixyYap, with no UAC prompt.
PrivilegesRequired=lowest
DefaultDirName={autopf}\SelixyYap
DisableProgramGroupPage=yes
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
OutputBaseFilename=SelixyYap-{#AppVersion}{#FileSuffix}-windows-x64-setup
SetupIconFile=selixyyap.ico
UninstallDisplayIcon={app}\selixyyap.exe
UninstallDisplayName={#DisplayName}
WizardStyle=modern
Compression=lzma2/max
SolidCompression=yes
; SelixyYap keeps running in the tray with its window closed, so an update or
; uninstall closes it rather than asking.
CloseApplications=force
RestartApplications=no
#ifdef LicenseFile
LicenseFile={#LicenseFile}
#endif

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[CustomMessages]
english.StartOnSignIn=Start SelixyYap automatically when Windows starts
english.StartOnSignInGroup=Startup:

[Tasks]
Name: "startonsignin"; Description: "{cm:StartOnSignIn}"; GroupDescription: "{cm:StartOnSignInGroup}"
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
; README.txt explains the ZIP; the installer needs no instructions.
Source: "{#SourceDir}\*"; Excludes: "README.txt"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{autoprograms}\SelixyYap"; Filename: "{app}\selixyyap.exe"
Name: "{autodesktop}\SelixyYap"; Filename: "{app}\selixyyap.exe"; Tasks: desktopicon

[Registry]
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "SelixyYap"; ValueData: """{app}\selixyyap.exe"" --background"; Tasks: startonsignin
; Chosen here, it starts even if Task Manager had turned it off before.
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run"; ValueType: none; ValueName: "SelixyYap"; Flags: deletevalue dontcreatekey; Tasks: startonsignin
; SelixyYap's own links open here; claiming Discord's stays the person's choice.
Root: HKCU; Subkey: "Software\Classes\selixyyap"; ValueType: string; ValueName: ""; ValueData: "URL:SelixyYap Protocol"; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Classes\selixyyap"; ValueType: string; ValueName: "URL Protocol"; ValueData: ""; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Classes\selixyyap\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: """{app}\selixyyap.exe"",0"; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Classes\selixyyap\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\selixyyap.exe"" --open-link ""%1"""; Flags: uninsdeletekey
; Settings keeps the app discord:// links opened before claiming them here;
; uninstalling gives them back (below) and drops what was kept.
Root: HKCU; Subkey: "Software\SelixyYap"; Flags: uninsdeletekeyifempty dontcreatekey
Root: HKCU; Subkey: "Software\SelixyYap\DiscordProtocol"; Flags: uninsdeletekey dontcreatekey
; Each start registers SelixyYap's name and icon for its notifications
; (crates/common/desktop/signals/notify); uninstalling forgets them.
Root: HKCU; Subkey: "Software\Classes\AppUserModelId\dev.selixy.SelixyYap"; Flags: uninsdeletekey dontcreatekey
; Uninstalling stops starting at sign-in, however it was turned on.
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: none; ValueName: "SelixyYap"; Flags: uninsdeletevalue dontcreatekey
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run"; ValueType: none; ValueName: "SelixyYap"; Flags: uninsdeletevalue dontcreatekey

[Run]
Filename: "{app}\selixyyap.exe"; Description: "{cm:LaunchProgram,SelixyYap}"; Flags: nowait postinstall skipifsilent

[UninstallRun]
; Before the files go: discord:// links open in the app that had them again,
; if Settings claimed them for this SelixyYap.
Filename: "{app}\selixyyap.exe"; Parameters: "--release-discord-links"; Flags: runhidden waituntilterminated; RunOnceId: "ReleaseDiscordLinks"
