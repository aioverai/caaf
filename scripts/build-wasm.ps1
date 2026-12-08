$ErrorActionPreference = 'Stop'

$repoRoot = Split-Path -Parent $PSScriptRoot
Push-Location $repoRoot
try {
    rustup target add wasm32-unknown-unknown
    if ($LASTEXITCODE -ne 0) { throw 'Could not install the wasm32 Rust target.' }

    $bindgen = Get-Command wasm-bindgen -ErrorAction SilentlyContinue
    if (-not $bindgen) { throw 'wasm-bindgen CLI is required. Install the version matching Cargo.lock with: cargo install wasm-bindgen-cli --version 0.2.130 --locked' }

    cargo build --locked --release --target wasm32-unknown-unknown --lib
    if ($LASTEXITCODE -ne 0) { throw 'WASM runtime build failed.' }

    New-Item -ItemType Directory -Force -Path 'web/pkg' | Out-Null
    wasm-bindgen --target web --out-dir web/pkg --out-name caaf 'target/wasm32-unknown-unknown/release/caaf_runtime.wasm'
    if ($LASTEXITCODE -ne 0) { throw 'wasm-bindgen wrapper generation failed.' }
}
finally {
    Pop-Location
}
