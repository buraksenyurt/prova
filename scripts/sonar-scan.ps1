<#
.SYNOPSIS
  Runs Clippy and test coverage for Prova on this machine, then sends everything
  to a SonarQube server through the sonar-scanner-cli container.

.DESCRIPTION
  Steps:
    1. Loads the Visual Studio C++ build environment (x64) when the MSVC linker
       is not already on PATH (Windows + MSVC toolchain only).
    2. cargo clippy   -> clippy.json   (UTF-8, read by the Rust analyzer)
    3. cargo llvm-cov -> lcov.info     (Windows paths rewritten to /usr/src)
    4. sonarsource/sonar-scanner-cli container with the settings in
       sonar-project.properties. Rust, JavaScript, CSS and HTML are analysed
       in the same run, under one project.

  By default the container reaches the server at http://host.docker.internal:9000,
  which is the host's localhost:9000. If SonarQube runs in a docker-compose
  network, pass -Network and -HostUrl (e.g. http://sonarqube:9000).

.EXAMPLE
  $env:SONAR_TOKEN = "squ_..."
  .\scripts\sonar-scan.ps1

.EXAMPLE
  .\scripts\sonar-scan.ps1 -Network my-compose_default -HostUrl http://sonarqube:9000

.EXAMPLE
  # Execution policy blocks the script? Start it like this:
  powershell -ExecutionPolicy Bypass -File scripts\sonar-scan.ps1
#>
[CmdletBinding()]
param(
    # SonarQube token (User, Global Analysis or Project Analysis token).
    [string]$Token = $env:SONAR_TOKEN,
    # Server address as seen from inside the scanner container.
    [string]$HostUrl = $(if ($env:SONAR_HOST_URL) { $env:SONAR_HOST_URL } else { "http://host.docker.internal:9000" }),
    # Docker network the SonarQube container is attached to. Empty = default bridge.
    [string]$Network = $env:SONAR_DOCKER_NETWORK,
    [switch]$SkipClippy,
    [switch]$SkipCoverage
)

$ErrorActionPreference = "Stop"

function Write-Step([string]$Text) { Write-Host "`n==> $Text" -ForegroundColor Cyan }

function Assert-LastExit([string]$What) {
    if ($LASTEXITCODE -ne 0) { throw "$What failed (exit code $LASTEXITCODE)." }
}

# Runs a native command silently and returns its exit code. ErrorAction is relaxed
# because Windows PowerShell 5.1 turns redirected stderr into terminating errors.
function Invoke-Silently([scriptblock]$Block) {
    $old = $ErrorActionPreference
    $ErrorActionPreference = "Continue"
    try { & $Block *> $null } finally { $ErrorActionPreference = $old }
    return $LASTEXITCODE
}

function Test-Command([string]$Name) {
    return [bool](Get-Command $Name -ErrorAction SilentlyContinue)
}

# Loads the latest Visual Studio x64 C++ environment into this session when the
# MSVC linker is not reachable yet. Does nothing outside Windows.
function Import-VsDevEnvironment {
    if (-not $IsWindows -and $PSVersionTable.PSEdition -eq "Core") { return }
    # Git for Windows / MSYS ship an unrelated link.exe, so it does not count.
    $msvcLink = Get-Command link.exe -ErrorAction SilentlyContinue | Where-Object { $_.Source -notmatch "Git|msys" }
    if ($env:VCToolsInstallDir -or $msvcLink) {
        Write-Host "MSVC build environment already available."
        return
    }

    $vswhere = Join-Path ${env:ProgramFiles(x86)} "Microsoft Visual Studio\Installer\vswhere.exe"
    if (-not (Test-Path $vswhere)) {
        Write-Warning "vswhere.exe not found; continuing with the current environment."
        return
    }

    $vsPath = & $vswhere -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 `
        -latest -property installationPath
    if (-not $vsPath) {
        Write-Warning "No Visual Studio install with the C++ x64 tools was found; continuing with the current environment."
        return
    }

    $devCmd = Join-Path $vsPath "Common7\Tools\VsDevCmd.bat"
    Write-Host "Loading build environment from: $vsPath"
    $envDump = & cmd.exe /c "`"$devCmd`" -arch=x64 -host_arch=x64 -no_logo && set"
    Assert-LastExit "VsDevCmd.bat"

    foreach ($line in $envDump) {
        $i = $line.IndexOf("=")
        if ($i -gt 0) {
            [Environment]::SetEnvironmentVariable($line.Substring(0, $i), $line.Substring($i + 1), "Process")
        }
    }
}

# Writes lines as UTF-8 without BOM (Windows PowerShell 5.1 would add a BOM).
function Write-Utf8NoBom([string]$Path, [string[]]$Lines) {
    $utf8 = New-Object System.Text.UTF8Encoding($false)
    [System.IO.File]::WriteAllLines($Path, $Lines, $utf8)
}

$repoRoot = Split-Path -Parent $PSScriptRoot
Push-Location $repoRoot
try {
    Write-Step "Checking prerequisites"
    if (-not (Test-Path "sonar-project.properties")) { throw "sonar-project.properties not found in $repoRoot." }
    if (-not $Token) { throw "No token. Set `$env:SONAR_TOKEN or pass -Token." }
    foreach ($cmd in "cargo", "docker") {
        if (-not (Test-Command $cmd)) { throw "'$cmd' is not on PATH." }
    }
    if (-not $SkipCoverage) {
        if ((Invoke-Silently { cargo llvm-cov --version }) -ne 0) {
            throw "cargo-llvm-cov is missing. Install it once with:`n  rustup component add llvm-tools-preview`n  cargo install cargo-llvm-cov"
        }
    }
    if ($Network) {
        if ((Invoke-Silently { docker network inspect $Network }) -ne 0) {
            throw "Docker network '$Network' not found. (docker network ls)"
        }
    }

    Write-Step "Preparing the C++ build environment"
    Import-VsDevEnvironment

    if (-not $SkipClippy) {
        Write-Step "cargo clippy -> clippy.json"
        # cmd redirection writes plain bytes; PowerShell's '>' would write UTF-16.
        & cmd.exe /c "cargo clippy --all-targets --message-format=json > clippy.json"
        Assert-LastExit "cargo clippy"
        $messages = (Select-String -Path "clippy.json" -Pattern '"reason":"compiler-message"' | Measure-Object).Count
        Write-Host "Clippy messages in report: $messages"
    }

    if (-not $SkipCoverage) {
        Write-Step "cargo llvm-cov -> lcov.info"
        & cargo llvm-cov --lcov --output-path lcov.info
        Assert-LastExit "cargo llvm-cov"

        # SF:C:\Users\...\prova\src\lib.rs  ->  SF:/usr/src/src/lib.rs
        $rootSlash = ($repoRoot -replace '\\', '/').TrimEnd('/')
        $rootPattern = "^SF:" + [regex]::Escape($rootSlash) + "/"
        $lines = Get-Content "lcov.info" | ForEach-Object {
            if ($_.StartsWith("SF:")) { ($_ -replace '\\', '/') -ireplace $rootPattern, "SF:/usr/src/" } else { $_ }
        }
        Write-Utf8NoBom (Join-Path $repoRoot "lcov.info") $lines

        $unmapped = @($lines | Where-Object { $_.StartsWith("SF:") -and -not $_.StartsWith("SF:/usr/src/") })
        if ($unmapped.Count -gt 0) {
            Write-Warning "$($unmapped.Count) file(s) in lcov.info are outside the repository and will be ignored, e.g. $($unmapped[0])"
        }
    }

    Write-Step "Running sonar-scanner-cli in Docker"
    $dockerArgs = @("run", "--rm")
    if ($Network) { $dockerArgs += @("--network", $Network) }
    else { $dockerArgs += @("--add-host", "host.docker.internal:host-gateway") }
    # The token is passed by name so it never shows up in the command line.
    $env:SONAR_TOKEN = $Token
    $dockerArgs += @(
        "-e", "SONAR_HOST_URL=$HostUrl",
        "-e", "SONAR_TOKEN",
        "-v", "${repoRoot}:/usr/src",
        "sonarsource/sonar-scanner-cli"
    )
    & docker @dockerArgs
    Assert-LastExit "sonar-scanner"

    $projectKey = (Select-String -Path "sonar-project.properties" -Pattern '^sonar.projectKey=(.+)$').Matches[0].Groups[1].Value
    Write-Host "`nDone. Results: http://localhost:9000/dashboard?id=$projectKey" -ForegroundColor Green
}
finally {
    Pop-Location
}
