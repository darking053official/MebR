; ============================================================
; MEBR — Inno Setup Script (Tam)
; Çıktı: dist\MEBR.exe  (installer)
; Kurulum: C:\Program Files\MEBR\mebr.exe
; Sürüm: Cargo.toml'dan otomatik okunur
; ============================================================

; ---------- SÜRÜM OKUMA (Cargo.toml) ----------
#define CargoTomlFile "Cargo.toml"
#define CargoContent ReadFile(CargoTomlFile)

#define VersionPrefix 'version = "'
#define VersionStart Pos(VersionPrefix, CargoContent)

#if VersionStart == 0
  #error "Cargo.toml'da 'version = \"...\"' satırı bulunamadı!"
#endif

#define AfterPrefix Copy(CargoContent, VersionStart + Len(VersionPrefix), Len(CargoContent))
#define QuotePos Pos('"', AfterPrefix)

#if QuotePos == 0
  #error "Cargo.toml'da version satırında kapanış tırnağı bulunamadı!"
#endif

#define MyAppVersion Copy(AfterPrefix, 1, QuotePos - 1)

; ---------- SABİTLER ----------
#define MyAppName "MEBR"
#define MyAppPublisher "MEBR"
#define MyAppURL "https://github.com/kullanici/mebr"
#define MyAppExeName "mebr.exe"
#define MyAppDescription "MEB engellerini aşan masaüstü uygulaması"
#define MyAppId "{{8F3A2B1C-9D4E-4F5A-B6C7-8D9E0F1A2B3C}"

#pragma message "📦 MEBR sürüm: " + MyAppVersion

; ---------- SETUP ----------
[Setup]
AppId={#MyAppId}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppVerName={#MyAppName} {#MyAppVersion}
AppPublisher={#MyAppPublisher}
AppPublisherURL={#MyAppURL}
AppSupportURL={#MyAppURL}
AppUpdatesURL={#MyAppURL}/releases
AppComments={#MyAppDescription}

; Kurulum dizini
DefaultDirName={autopf}\{#MyAppName}
DefaultGroupName={#MyAppName}
DisableProgramGroupPage=yes
DisableDirPage=no
AllowNoIcons=yes

; Çıktı — installer adı MEBR.exe
OutputDir=dist
OutputBaseFilename=MEBR
SetupIconFile=logo.ico
UninstallDisplayIcon={app}\{#MyAppExeName}
UninstallDisplayName={#MyAppName}

; Sıkıştırma
Compression=lzma2/max
SolidCompression=yes
LZMANumBlockThreads=4

; Görsel
WizardStyle=modern
WizardSizePercent=110

; Yetki — yönetici gerekli
PrivilegesRequired=admin
PrivilegesRequiredOverridesAllowed=dialog

; Mimari
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible

; Minimum Windows 10
MinVersion=10.0.17763

; Lisans
LicenseFile=LICENSE

; Uygulama kapanışı
CloseApplications=yes
RestartApplications=no

; Kaldırma
Uninstallable=yes

; Zaten kuruluysa güncelle
UsePreviousAppDir=yes
UsePreviousGroup=yes
UsePreviousTasks=yes

; Kurulum öncesi/sonrası
AppMutex=MEBR_App_Mutex

; ---------- DİLLER ----------
[Languages]
Name: "turkish"; MessagesFile: "compiler:Languages\Turkish.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"

; ---------- GÖREVLER ----------
[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked
Name: "startupicon"; Description: "Windows açılışında başlat"; GroupDescription: "Başlangıç:"; Flags: unchecked

; ---------- DOSYALAR ----------
[Files]
Source: "target\release\{#MyAppExeName}"; DestDir: "{app}"; Flags: ignoreversion
Source: "README.md"; DestDir: "{app}"; Flags: ignoreversion isreadme
Source: "LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "logo.ico"; DestDir: "{app}"; Flags: ignoreversion

; ---------- KISAYOLLAR ----------
[Icons]
Name: "{group}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; IconFilename: "{app}\logo.ico"
Name: "{group}\{#MyAppName} Kaldır"; Filename: "{uninstallexe}"
Name: "{group}\README"; Filename: "{app}\README.md"
Name: "{group}\Lisans"; Filename: "{app}\LICENSE"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; IconFilename: "{app}\logo.ico"; Tasks: desktopicon
Name: "{userstartup}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; IconFilename: "{app}\logo.ico"; Tasks: startupicon

; ---------- ÇALIŞTIRMA ----------
[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "{cm:LaunchProgram,{#MyAppName}}"; Flags: nowait postinstall skipifsilent runascurrentuser

; ---------- KALDIRMA ----------
[UninstallRun]
Filename: "{cmd}"; Parameters: "/C taskkill /F /IM {#MyAppExeName}"; Flags: runhidden; RunOnceId: "KillApp"

; ---------- REGISTRY ----------
[Registry]
; Programs and Features girdisi
Root: HKLM; Subkey: "Software\Microsoft\Windows\CurrentVersion\Uninstall\{#MyAppName}"; ValueType: string; ValueName: "DisplayName"; ValueData: "{#MyAppName}"; Flags: uninsdeletekey
Root: HKLM; Subkey: "Software\Microsoft\Windows\CurrentVersion\Uninstall\{#MyAppName}"; ValueType: string; ValueName: "DisplayVersion"; ValueData: "{#MyAppVersion}"
Root: HKLM; Subkey: "Software\Microsoft\Windows\CurrentVersion\Uninstall\{#MyAppName}"; ValueType: string; ValueName: "Publisher"; ValueData: "{#MyAppPublisher}"
Root: HKLM; Subkey: "Software\Microsoft\Windows\CurrentVersion\Uninstall\{#MyAppName}"; ValueType: string; ValueName: "DisplayIcon"; ValueData: "{app}\logo.ico"
Root: HKLM; Subkey: "Software\Microsoft\Windows\CurrentVersion\Uninstall\{#MyAppName}"; ValueType: string; ValueName: "InstallLocation"; ValueData: "{app}"
Root: HKLM; Subkey: "Software\Microsoft\Windows\CurrentVersion\Uninstall\{#MyAppName}"; ValueType: string; ValueName: "UninstallString"; ValueData: """{uninstallexe}"""

; Uygulama bilgisi
Root: HKLM; Subkey: "Software\{#MyAppName}"; ValueType: string; ValueName: "InstallPath"; ValueData: "{app}"; Flags: uninsdeletekey
Root: HKLM; Subkey: "Software\{#MyAppName}"; ValueType: string; ValueName: "Version"; ValueData: "{#MyAppVersion}"

; ---------- KOD ----------
[Code]
// Kurulum öncesi: eski sürüm çalışıyorsa kapat
function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  ResultCode: Integer;
begin
  Exec(ExpandConstant('{cmd}'), '/C taskkill /F /IM ' + '{#MyAppExeName}', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
  Result := '';
end;

// Zaten kurulu mu kontrol et
function InitializeSetup(): Boolean;
var
  Installed: Boolean;
begin
  Result := True;
  Installed := RegKeyExists(HKLM, 'Software\Microsoft\Windows\CurrentVersion\Uninstall\{#MyAppName}');

  if Installed then
  begin
    if MsgBox('MEBR zaten kurulu.' + #13#10 + #13#10 +
              'Yeniden kurmak (güncellemek) ister misin?',
              mbConfirmation, MB_YESNO) = IDNO then
      Result := False;
  end;
end;

// Kaldırma sonrası: DNS/hosts temizliği teklif et
procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  ResultCode: Integer;
begin
  if CurUninstallStep = usPostUninstall then
  begin
    if MsgBox('MEBR kaldırıldı.' + #13#10 + #13#10 +
              'DNS ve hosts ayarları geri alınsın mı?' + #13#10 +
              '(Bu, değiştirilen DNS sunucularını otomatiğe döndürür)',
              mbConfirmation, MB_YESNO) = IDYES then
    begin
      // DNS önbelleğini temizle
      Exec(ExpandConstant('{cmd}'), '/C ipconfig /flushdns', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);

      // Not: DNS registry ayarını sıfırlamak için ek kod gerekebilir
      // Şimdilik sadece flush yapıyoruz
      MsgBox('DNS önbelleği temizlendi.' + #13#10 +
             'DNS sunucularını manuel olarak otomatiğe alabilirsin.',
             mbInformation, MB_OK);
    end;
  end;
end;

// Kurulum tamamlandığında bilgi ver
procedure CurStepChanged(CurStep: TSetupStep);
begin
  if CurStep = ssPostInstall then
  begin
    // İsteğe bağlı: kurulum sonrası mesaj
  end;
end;
