# Starts what is in the ZIP file, then installs, starts and removes Cartlift: windows/check.ps1 <folder with both files>
param([Parameter(Mandatory)][string]$Folder)
$ErrorActionPreference = 'Stop'

function Test-Window([string]$File) {
  $program = Start-Process $File -PassThru
  try {
    foreach ($i in 1..60) {
      Start-Sleep -Milliseconds 500
      $program.Refresh()
      if ($program.HasExited) { throw "Cartlift ended by itself with $($program.ExitCode)" }
      if ($program.MainWindowTitle -eq 'Cartlift') { "It has a window: $File"; return }
    }
    throw "There is no window: $File"
  } finally {
    if (-not $program.HasExited) { $program.Kill(); $program.WaitForExit() }
  }
}

function Invoke-Silently([string]$File, [string[]]$More = @()) {
  (Start-Process $File (@('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART') + $More) -PassThru -Wait).ExitCode
}

$installed = "$env:LOCALAPPDATA\Programs\Cartlift"
$shortcut = "$([Environment]::GetFolderPath('Programs'))\Cartlift.lnk"
$entry = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\io.github.ferrichrome.cartlift_is1'
$entryBefore = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\io.github.mindus1.cartlift_is1'
if ((Test-Path $installed) -or (Test-Path $entry) -or (Test-Path $entryBefore)) { throw 'Cartlift is installed here already. This check would remove it.' }

$unpacked = Join-Path ([IO.Path]::GetTempPath()) "cartlift-check-$PID"
try {
  Expand-Archive (Get-Item "$Folder\*.zip") $unpacked
  Test-Window (Get-ChildItem $unpacked -Recurse -Filter Cartlift.exe).FullName
} finally {
  Remove-Item $unpacked -Recurse -Force -ErrorAction SilentlyContinue
}

$setup = (Get-Item "$Folder\*-setup.exe").FullName

# Up to 0.2.1 Cartlift had another ID. The new one has to take its place, also in a folder that somebody chose.
$work = New-Item -ItemType Directory (Join-Path ([IO.Path]::GetTempPath()) "cartlift-before-$PID")
try {
  $before, $chosen = "$work\setup.exe", "$work\My programs\Cartlift"
  $ProgressPreference = 'SilentlyContinue'
  # From the address that 0.2.1 itself asks for updates, so this also finds out if GitHub no longer sends it on.
  Invoke-WebRequest 'https://github.com/Mindus1/cartlift/releases/download/v0.2.1/Cartlift-v0.2.1-windows-x64-setup.exe' -OutFile $before
  if ((Get-FileHash $before).Hash -ne 'ca3349f9a5c01db5d24c76328da7141738b3b0c6db6988a4a740e86231e2ad70') { throw 'This is not the installer of 0.2.1' }
  $code = Invoke-Silently $before "/DIR=`"$chosen`""
  if ($code -ne 0 -or -not (Test-Path $entryBefore)) { throw "The installer of 0.2.1 ended with $code" }
  $program = (Get-FileHash "$chosen\Cartlift.exe").Hash
  $code = Invoke-Silently $setup
  if ($code -ne 0) { throw "The installer ended with $code over 0.2.1" }
  if (Test-Path $installed) { throw 'Cartlift is there twice' }
  if ((Test-Path $entryBefore) -or -not (Test-Path $entry)) { throw 'Windows still knows the one before' }
  if ((Get-FileHash "$chosen\Cartlift.exe").Hash -eq $program) { throw 'Nothing was replaced' }
  if (@(Get-ChildItem $chosen -Filter 'unins*.exe').Count -ne 1) { throw 'There are two uninstallers' }
  $code = Invoke-Silently (Get-ItemProperty $entry).UninstallString.Trim('"')
  if ($code -ne 0) { throw "The uninstaller ended with $code after 0.2.1" }
  if (Test-Path $chosen) { throw "Left behind after 0.2.1: $(@(Get-ChildItem $chosen -Force).Name)" }
  if ((Test-Path $shortcut) -or (Test-Path $entry)) { throw 'Windows still knows Cartlift after 0.2.1' }
} finally {
  Remove-Item $work -Recurse -Force -ErrorAction SilentlyContinue
}

# The second time is like installing a newer version over an older one.
foreach ($i in 1..2) {
  $code = Invoke-Silently $setup
  if ($code -ne 0) { throw "The installer ended with $code" }
}
if (-not (Test-Path $shortcut)) { throw 'There is no entry in the start menu' }
if ((Get-ItemProperty $entry).PSObject.Properties['DisplayVersion']) { throw 'Windows shows a version that gets old' }
Test-Window "$installed\Cartlift.exe"

# What an update leaves, and what the user put there.
Set-Content "$installed\~cartlift-old.tmp" 'old'
Set-Content "$installed\mine.txt" 'mine'
$program = Start-Process "$installed\Cartlift.exe" -PassThru
Start-Sleep 2
# A running Cartlift removes what an update left, so it has to be there again.
Set-Content "$installed\~cartlift-old.tmp" 'old'
$code = Invoke-Silently "$installed\unins000.exe"
$program.Kill(); $program.WaitForExit()
if ($code -eq 0 -or -not (Test-Path "$installed\Cartlift.exe")) { throw 'It was removed while it was running' }

$code = Invoke-Silently "$installed\unins000.exe"
if ($code -ne 0) { throw "The uninstaller ended with $code" }
$left = @(Get-ChildItem $installed -Force).Name
if ("$left" -ne 'mine.txt') { throw "Left behind: $left" }
if ((Test-Path $shortcut) -or (Test-Path $entry)) { throw 'Windows still knows Cartlift' }
Remove-Item $installed -Recurse
'Installed, started and removed.'
