# Windows · persönlicher Ordnerabgleich mit KIONOV.cde
[CmdletBinding()]
param([string]$Server,[int]$Projekt,[string]$Ordner,[string]$Programm,
      [string]$Konflikt,[ValidateSet('lokal','online')][string]$Behalten,
      [switch]$Archivieren,[switch]$Einmal)
$ErrorActionPreference = 'Stop'
if (!$Programm) { $Programm = Join-Path $PSScriptRoot 'kionov-cde.exe' }
$Programm = (Resolve-Path -LiteralPath $Programm).Path
if (!$Server) { $Server = Read-Host 'HTTPS-Adresse des Projektdienstes' }
if (!$Projekt) { $Projekt = [int](Read-Host 'Projektnummer aus Arbeitsdateien') }
if (!$Ordner) { $Ordner = Join-Path $HOME "KIONOV-CDE-$Projekt" }
if ($Projekt -lt 1) { throw 'Projektnummer fehlt' }
Write-Host "Projekt $Projekt auf $Server"
Write-Host "Die Dateien im Unterordner Arbeit werden automatisch mit dem Projekt geteilt. Ausgaben werden nur heruntergeladen."
Write-Host $Ordner
if ($Konflikt -or $Behalten) {
    if (!$Konflikt -or !$Behalten) { throw 'Konfliktpfad und Auswahl fehlen' }
    $Konflikt = $Konflikt.Replace('\','/')
    if (!$Konflikt.StartsWith('Arbeit/')) { throw 'Relativen Pfad ab Arbeit/ angeben' }
    Write-Host "Konflikt $Konflikt entscheiden. Es gilt $Behalten. Eine gewählte Löschung archiviert die andere Fassung."
    $Einmal = $true
}
if ($Archivieren) { Write-Host 'Lokale Löschungen werden auch online archiviert.' }
if ((Read-Host 'Synchronisation starten? [ja]') -ne 'ja') { return }
$secure = Read-Host 'Sync-Code aus Mein Zugang oder lokaler Schlüssel' -AsSecureString
$ptr = [Runtime.InteropServices.Marshal]::SecureStringToBSTR($secure)
try {
    $env:CDE_SYNC_KEY = [Runtime.InteropServices.Marshal]::PtrToStringBSTR($ptr)
    $env:CDE_SYNC_PROJECT = "$Projekt"
    $env:CDE_SYNC_URL = $Server
    $env:CDE_SYNC_ARCHIVE = if ($Archivieren) { '1' } else { '0' }
    $env:CDE_SYNC_PATH = $Konflikt
    $env:CDE_SYNC_CHOICE = $Behalten
    if ($Einmal) { & $Programm --sync-once $Ordner } else { & $Programm --sync $Ordner }
    if ($LASTEXITCODE -ne 0) { throw "Abgleich beendet ($LASTEXITCODE)" }
} finally {
    [Runtime.InteropServices.Marshal]::ZeroFreeBSTR($ptr)
    Remove-Item -LiteralPath Env:CDE_SYNC_KEY,Env:CDE_SYNC_PATH,Env:CDE_SYNC_CHOICE,Env:CDE_SYNC_ARCHIVE -ErrorAction SilentlyContinue
}
