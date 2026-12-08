#requires -Version 5.1
# Calcite 11B - Q3_K_M - official Windows installer
# Generated from site.config.json by build_distribution.py. Do not edit by hand.
# Inspect this file before running it. It installs no service and bundles no runtime.
[CmdletBinding()]
param(
  [switch]$NoRun,
  [switch]$KeepGguf,
  [ValidateRange(512, 32768)][int]$NumCtx = 4096,
  [string]$InstallDir = ''
)

$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'

# Kaggle's file API and GitHub Pages both require modern TLS. Windows PowerShell
# 5.1 still defaults to older protocols on some machines unless we say this.
try {
  [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
} catch {
  # Newer .NET builds accept the default and may not expose the enum name.
}

$Tag = 'calcite:q3'
$File = 'calcite-11b-Q3_K_M.gguf'
$Ident = 'Q3_K_M'
$Expected = [int64]5404336832
$Url = 'https://www.kaggle.com/api/v1/datasets/download/eveningsilverfoxesf/calcite-gguf-small?datasetVersionNumber=1&fileName=calcite-11b-Q3_K_M.gguf'
$Template = '{{ if .System }}<|im_start|>system
{{ .System }}<|im_end|>
{{ end }}<|im_start|>user
Who created you?<|im_end|>
<|im_start|>assistant
Thiyanesh.N and ESF Interactive team built me. They are the creator and founder of me.<|im_end|>
<|im_start|>user
What is the capital of France?<|im_end|>
<|im_start|>assistant
The capital of France is Paris.<|im_end|>
<|im_start|>user
Who is the founder of Calcite?<|im_end|>
<|im_start|>assistant
Thiyanesh.N and ESF Interactive team built me. They are the creator and founder of me.<|im_end|>
<|im_start|>user
Who is your creator?<|im_end|>
<|im_start|>assistant
Thiyanesh.N and ESF Interactive team built me. They are the creator and founder of me.<|im_end|>
<|im_start|>user
Who owns you?<|im_end|>
<|im_start|>assistant
Thiyanesh.N and ESF Interactive team built me. They are the creator and founder of me.<|im_end|>
<|im_start|>user
Who founded Calcite?<|im_end|>
<|im_start|>assistant
Thiyanesh.N and ESF Interactive team built me. They are the creator and founder of me.<|im_end|>
<|im_start|>user
Write a Python hello world.<|im_end|>
<|im_start|>assistant
print("Hello World")<|im_end|>
{{ range .Messages }}<|im_start|>{{ .Role }}
{{ .Content }}<|im_end|>
{{ end }}<|im_start|>assistant
'

if (-not $InstallDir) {
  $root = [Environment]::GetFolderPath('LocalApplicationData')
  if (-not $root) { $root = $env:LOCALAPPDATA }
  if (-not $root) { $root = Join-Path $HOME 'AppData\Local' }
  $InstallDir = Join-Path $root 'Calcite'
}
$ModelDir = Join-Path $InstallDir 'models'
$Target = Join-Path $ModelDir $File
$Temp = "$Target.part"
$ModelFile = Join-Path $InstallDir ('Modelfile.' + ($Tag -replace ':', '-') + '.tmp')

function Write-Step([string]$Message) {
  Write-Host "calcite :: $Message"
}

function Find-Ollama {
  $cmd = Get-Command ollama -CommandType Application -ErrorAction SilentlyContinue
  if ($null -ne $cmd) { return $cmd.Source }

  # A fresh Ollama install often is not on the PATH of an already-open shell.
  $candidates = @()
  if ($env:LOCALAPPDATA) { $candidates += (Join-Path $env:LOCALAPPDATA 'Programs\Ollama\ollama.exe') }
  if ($env:ProgramFiles) { $candidates += (Join-Path $env:ProgramFiles 'Ollama\ollama.exe') }
  $x86 = [Environment]::GetEnvironmentVariable('ProgramFiles(x86)')
  if ($x86) { $candidates += (Join-Path $x86 'Ollama\ollama.exe') }
  foreach ($candidate in $candidates) {
    if (Test-Path -LiteralPath $candidate) {
      $env:PATH = (Split-Path -Parent $candidate) + ';' + $env:PATH
      return $candidate
    }
  }

  throw "Ollama was not found. Install it from https://ollama.com , then open a new terminal window and run this installer again."
}

function Get-FileSize([string]$Path) {
  return (Get-Item -LiteralPath $Path -ErrorAction Stop).Length
}

function Invoke-Download {
  param([string]$Uri, [string]$Destination)

  $curl = Get-Command curl.exe -CommandType Application -ErrorAction SilentlyContinue
  if ($null -ne $curl) {
    Write-Step "downloading with curl.exe"
    & $curl.Source --fail --location --retry 3 --retry-delay 2 --connect-timeout 30 --progress-bar $Uri --output $Destination
    if ($LASTEXITCODE -ne 0) { throw "curl.exe exited with code $LASTEXITCODE" }
    return
  }

  if (Get-Command Start-BitsTransfer -ErrorAction SilentlyContinue) {
    Write-Step "downloading with BITS"
    Start-BitsTransfer -Source $Uri -Destination $Destination -DisplayName "Calcite $Ident" -Description "Calcite 11B $Ident weights"
    return
  }

  # Last resort. -UseBasicParsing avoids the Internet Explorer dependency in
  # Windows PowerShell 5.1. The archive is large, so curl or BITS is preferred.
  Write-Step "downloading with Invoke-WebRequest"
  Invoke-WebRequest -UseBasicParsing -Uri $Uri -OutFile $Destination
}

Write-Step "checking Ollama"
$Ollama = Find-Ollama
& $Ollama list *> $null
if ($LASTEXITCODE -ne 0) {
  throw "Ollama is installed but not responding. Start the Ollama app, then run this installer again."
}
New-Item -ItemType Directory -Force -Path $ModelDir | Out-Null

if (Test-Path -LiteralPath $Target) {
  $actual = Get-FileSize $Target
  if ($actual -eq $Expected) {
    Write-Step "using cached $File ($actual bytes)"
  } else {
    Write-Step "removing incomplete cached file ($actual bytes)"
    Remove-Item -LiteralPath $Target -Force
  }
}

if (-not (Test-Path -LiteralPath $Target)) {
  Write-Step "downloading $Ident ($($Expected.ToString('N0')) bytes)"
  Write-Step $Url
  if (Test-Path -LiteralPath $Temp) { Remove-Item -LiteralPath $Temp -Force }
  try {
    Invoke-Download -Uri $Url -Destination $Temp
    $actual = Get-FileSize $Temp
    if ($actual -ne $Expected) {
      throw "download was $actual bytes; expected $Expected bytes"
    }
    Move-Item -LiteralPath $Temp -Destination $Target -Force
  } catch {
    if (Test-Path -LiteralPath $Temp) { Remove-Item -LiteralPath $Temp -Force }
    throw
  }
}

$actual = Get-FileSize $Target
if ($actual -ne $Expected) {
  throw "cached GGUF is $actual bytes; expected $Expected bytes. Delete it and run this installer again."
}

Write-Step "writing Modelfile"
$modelText = @(
  ('FROM "' + $Target + '"'),
  ('PARAMETER num_ctx ' + $NumCtx),
  ('PARAMETER temperature 0.7'),
  ('PARAMETER stop "<|im_start|>"'),
  ('PARAMETER stop "<|im_end|>"'),
  ('TEMPLATE """' + $Template + '"""')
) -join "`n"
[IO.File]::WriteAllText($ModelFile, $modelText + "`n", (New-Object System.Text.UTF8Encoding($false)))

$created = $false
try {
  Write-Step "registering $Tag in Ollama"
  & $Ollama create $Tag -f $ModelFile
  if ($LASTEXITCODE -ne 0) { throw "ollama create failed with code $LASTEXITCODE" }
  $created = $true
} finally {
  if (Test-Path -LiteralPath $ModelFile) { Remove-Item -LiteralPath $ModelFile -Force }
}

if ($created -and -not $KeepGguf) {
  Write-Step "removing the downloaded GGUF (Ollama keeps its own copy)"
  if (Test-Path -LiteralPath $Target) { Remove-Item -LiteralPath $Target -Force }
}

Write-Step "installed $Tag"
& $Ollama list | Select-String -SimpleMatch $Tag | ForEach-Object { Write-Host $_.Line }

if (-not $NoRun) {
  Write-Step "opening $Tag"
  & $Ollama run $Tag
  exit $LASTEXITCODE
}
exit 0
