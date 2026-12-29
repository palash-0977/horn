[Setup]
AppName=Horn
AppVersion=0.2.0
DefaultDirName={localappdata}\Horn
PrivilegesRequired=lowest
OutputBaseFilename=horn-setup
ChangesEnvironment=yes
ChangesAssociations=yes
SetupIconFile=assets\horn.ico

[Files]
Source: "dist\*"; Excludes: "PUT_FILES_HERE.txt"; DestDir: "{app}"; Flags: recursesubdirs ignoreversion

Source: "assets\horn.ico"; DestDir: "{app}"

[Registry]
Root: HKCU; Subkey: "Environment"; ValueType: expandsz; ValueName: "Path"; ValueData: "{olddata};{app}"; Check: NeedsPath

Root: HKCU; Subkey: "Software\Classes\.horn"; ValueType: string; ValueData: "HornFile"; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\Classes\HornFile"; ValueType: string; ValueData: "Horn source file"; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Classes\HornFile\DefaultIcon"; ValueType: string; ValueData: "{app}\horn.ico"

[Code]
function NeedsPath: Boolean;
var Old: string;
begin
  if not RegQueryStringValue(HKCU, 'Environment', 'Path', Old) then Old := '';
  Result := Pos(';' + Uppercase(ExpandConstant('{app}')) + ';', ';' + Uppercase(Old) + ';') = 0;
end;
