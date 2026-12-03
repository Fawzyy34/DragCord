; DragCord's Windows installer. scripts/package-windows.py compiles it with
; Inno Setup 7 on Windows or under Wine, from the same files as the portable ZIP.
;
; It installs for the person running it, without administrator rights, and can
; start DragCord in the tray when they sign in. That is the Run key value
; Settings > Advanced > "Start when you sign in" writes (src/autostart.rs), so
; the installer and the setting turn the same thing on and off.

#ifndef AppVersion
  #error Compile through scripts/package-windows.py, which defines AppVersion, VersionNumber and SourceDir
#endif
; The full preview defines Edition and FileSuffix; the Discord release neither.
; Both share the AppId, so installing one replaces the other.
#ifdef Edition
  #define DisplayName "DragCord (" + Edition + ")"
#else
  #define DisplayName "DragCord"
  #define FileSuffix ""
#endif

[Setup]
; Windows knows an installed DragCord by this; never change it.
AppId={{5037C65B-DF58-45A1-937C-62BDC565D3DE}
AppName=DragCord
AppVersion={#AppVersion}
AppVerName={#DisplayName} {#AppVersion}
AppPublisher=DragCord
AppPublisherURL=https://github.com/Fawzyy34/DragCord
AppSupportURL=https://github.com/Fawzyy34/DragCord/issues
AppUpdatesURL=https://github.com/Fawzyy34/DragCord/releases
VersionInfoVersion={#VersionNumber}
; Per user: %LOCALAPPDATA%\Programs\DragCord, with no UAC prompt.
PrivilegesRequired=lowest
DefaultDirName={autopf}\DragCord
DisableProgramGroupPage=yes
Uninstallable=not PortableUpdate
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
OutputBaseFilename=DragCord-{#AppVersion}{#FileSuffix}-windows-x64-setup
SetupIconFile=..\..\assets\icons\app\yapfast.ico
UninstallDisplayIcon={app}\DragCord.exe
UninstallDisplayName={#DisplayName}
WizardStyle=modern
Compression=lzma2/max
SolidCompression=yes
; DragCord keeps running in the tray with its window closed, so an update or
; uninstall closes it rather than asking.
CloseApplications=force
RestartApplications=no
#ifdef LicenseFile
LicenseFile={#LicenseFile}
#endif

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[CustomMessages]
english.StartOnSignIn=Start DragCord automatically when Windows starts
english.StartOnSignInGroup=Startup:

[Tasks]
Name: "startonsignin"; Description: "{cm:StartOnSignIn}"; GroupDescription: "{cm:StartOnSignInGroup}"
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
; README.txt explains the ZIP; the installer needs no instructions.
Source: "{#SourceDir}\*"; Excludes: "dragcord.portable"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{autoprograms}\DragCord"; Filename: "{app}\DragCord.exe"; Check: not PortableUpdate
Name: "{autodesktop}\DragCord"; Filename: "{app}\DragCord.exe"; Tasks: desktopicon; Check: not PortableUpdate

[Registry]
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "DragCord"; ValueData: """{app}\DragCord.exe"" --background"; Tasks: startonsignin; Check: not PortableUpdate
; Chosen here, it starts even if Task Manager had turned it off before.
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run"; ValueType: none; ValueName: "DragCord"; Flags: deletevalue dontcreatekey; Tasks: startonsignin; Check: not PortableUpdate
; DragCord's own links open here; claiming Discord's stays the person's choice.
Root: HKCU; Subkey: "Software\Classes\dragcord"; ValueType: string; ValueName: ""; ValueData: "URL:DragCord Protocol"; Flags: uninsdeletekey; Check: not PortableUpdate
Root: HKCU; Subkey: "Software\Classes\dragcord"; ValueType: string; ValueName: "URL Protocol"; ValueData: ""; Flags: uninsdeletekey; Check: not PortableUpdate
Root: HKCU; Subkey: "Software\Classes\dragcord\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: """{app}\DragCord.exe"",0"; Flags: uninsdeletekey; Check: not PortableUpdate
Root: HKCU; Subkey: "Software\Classes\dragcord\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\DragCord.exe"" --open-link ""%1"""; Flags: uninsdeletekey; Check: not PortableUpdate
; Settings keeps the app discord:// links opened before claiming them here;
; uninstalling gives them back (below) and drops what was kept.
Root: HKCU; Subkey: "Software\DragCord"; Flags: uninsdeletekeyifempty dontcreatekey; Check: not PortableUpdate
Root: HKCU; Subkey: "Software\DragCord\DiscordProtocol"; Flags: uninsdeletekey dontcreatekey; Check: not PortableUpdate
; Each start registers DragCord's name and icon for its notifications
; (src/notify.rs); uninstalling forgets them.
Root: HKCU; Subkey: "Software\Classes\AppUserModelId\io.github.Fawzyy34.DragCord"; Flags: uninsdeletekey dontcreatekey; Check: not PortableUpdate
; Uninstalling stops starting at sign-in, however it was turned on.
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: none; ValueName: "DragCord"; Flags: uninsdeletevalue dontcreatekey; Check: not PortableUpdate
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run"; ValueType: none; ValueName: "DragCord"; Flags: uninsdeletevalue dontcreatekey; Check: not PortableUpdate

[Run]
Filename: "{app}\DragCord.exe"; Description: "{cm:LaunchProgram,DragCord}"; Flags: nowait postinstall skipifsilent; Check: not PortableUpdate

[UninstallRun]
; Before the files go: discord:// links open in the app that had them again,
; if Settings claimed them for this DragCord.
Filename: "{app}\DragCord.exe"; Parameters: "--release-discord-links"; Flags: runhidden waituntilterminated; RunOnceId: "ReleaseDiscordLinks"

[Code]
function PortableUpdate: Boolean;
var
  I: Integer;
begin
  Result := False;
  for I := 1 to ParamCount do
    if CompareText(ParamStr(I), '/DRAGCORD-PORTABLE-UPDATE') = 0 then
    begin
      Result := True;
      Exit;
    end;
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  Destination: String;
begin
  Result := '';
  if PortableUpdate then
  begin
    Destination := ExpandConstant('{app}');
    if not FileExists(AddBackslash(Destination) + 'dragcord.portable') then
      Result := 'Choose the existing DragCord portable folder.';
  end;
end;
