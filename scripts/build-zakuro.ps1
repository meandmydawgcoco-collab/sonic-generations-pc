# Builds Zakuro with this repo's Sonic Generations patch.
# Downloads fearkov/zakuro at the version the patch was made for, applies
# zakuro-patch\sonic-generations.patch and builds it. Run from the repo folder:
#   powershell -ExecutionPolicy Bypass -File scripts\build-zakuro.ps1
# The result is zakuro\target\release\zakuro.exe. No game files are involved.

# not 'Stop': Windows PowerShell treats any message git prints as a failure. exit codes are checked instead
$ErrorActionPreference = 'Continue'
$tag = 'v0.2.33'
$repo = Split-Path -Parent $PSScriptRoot
$patch = Join-Path $repo 'zakuro-patch\sonic-generations.patch'
$zakuro = Join-Path $repo 'zakuro'

foreach ($tool in 'git', 'cargo') {
    if (-not (Get-Command $tool -ErrorAction SilentlyContinue)) {
        Write-Host "MISSING: $tool. Install it first (see README.md)." -ForegroundColor Red
        exit 1
    }
}

if (-not (Test-Path (Join-Path $zakuro 'Cargo.toml'))) {
    Write-Host "Downloading Zakuro $tag..."
    # into the folder even when a build cache (zakuro\target) is already there, w/ the line endings
    # the patch was made against, whatever Git's set to convert
    New-Item -ItemType Directory -Force $zakuro | Out-Null
    git -C $zakuro -c init.defaultBranch=main init -q
    git -C $zakuro config core.autocrlf false
    git -C $zakuro fetch -q --depth 1 https://github.com/fearkov/zakuro.git "refs/tags/${tag}:refs/tags/$tag"
    if ($LASTEXITCODE -ne 0) { exit 1 }
    git -C $zakuro checkout -q $tag
    if ($LASTEXITCODE -ne 0) { exit 1 }
}

Push-Location $zakuro
try {
    cmd /c "git apply --reverse --check `"$patch`" 2>nul"
    if ($LASTEXITCODE -eq 0) {
        Write-Host 'The Sonic Generations patch is already applied.'
    } else {
        cmd /c "git apply --check `"$patch`" 2>nul"
        if ($LASTEXITCODE -ne 0) {
            # an older version of the patch: back to plain Zakuro $tag first (the build cache in target stays)
            Write-Host 'Replacing an older Sonic Generations patch...'
            git checkout -- .
            git clean -fdq
            git apply --check $patch
            if ($LASTEXITCODE -ne 0) {
                Write-Host "The patch doesn't apply. Delete the zakuro folder and run this again." -ForegroundColor Red
                exit 1
            }
        }
        git apply $patch
        Write-Host 'Applied the Sonic Generations patch.'
    }

    Write-Host 'Building (the first time takes several minutes)...'
    cargo build --release -p zakuro
    if ($LASTEXITCODE -ne 0) { exit 1 }
} finally {
    Pop-Location
}

Write-Host ''
Write-Host "Done: $zakuro\target\release\zakuro.exe" -ForegroundColor Green
