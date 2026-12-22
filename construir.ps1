# Gera o instalador do Devito. Os caminhos desta maquina, que o Rust guarda dentro do programa, sao trocados por nomes neutros.
$ErrorActionPreference = 'Stop'
Set-Location "$PSScriptRoot\src-tauri"
$sep = [string][char]0x1f
$env:CARGO_ENCODED_RUSTFLAGS = @("--remap-path-prefix=$env:USERPROFILE=~", "--remap-path-prefix=$PSScriptRoot=devito") -join $sep
npx --yes '@tauri-apps/cli@2' build --bundles nsis --ci
exit $LASTEXITCODE
