# Windows · persönlicher Ordnerabgleich mit KIONOV.cde
[CmdletBinding()]
param([string]$Server,[int]$Projekt,[string]$Ordner,[string]$Programm)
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
if ((Read-Host 'Synchronisation starten? [ja]') -ne 'ja') { return }
$secure = Read-Host 'Sync-Code aus Mein Zugang oder lokaler Schlüssel' -AsSecureString
$ptr = [Runtime.InteropServices.Marshal]::SecureStringToBSTR($secure)
try {
    $env:CDE_SYNC_KEY = [Runtime.InteropServices.Marshal]::PtrToStringBSTR($ptr)
    $env:CDE_SYNC_PROJECT = "$Projekt"
    $env:CDE_SYNC_URL = $Server
    & $Programm --sync $Ordner
    if ($LASTEXITCODE -ne 0) { throw "Abgleich beendet ($LASTEXITCODE)" }
} finally {
    [Runtime.InteropServices.Marshal]::ZeroFreeBSTR($ptr)
    Remove-Item -LiteralPath Env:CDE_SYNC_KEY -ErrorAction SilentlyContinue
}
