# Gera o instalador do Devito. Os caminhos desta maquina, que o Rust guarda dentro do programa, sao trocados por nomes neutros.
# Com a chave de assinatura (veja o README), gera tambem a pasta "pronto", com os dois arquivos para publicar no GitHub:
# o instalador e o latest.json, que faz os Devitos ja instalados se atualizarem.
param([string]$Chave = "$env:USERPROFILE\.tauri\devito.key")
$ErrorActionPreference = 'Stop'
if (Test-Path $Chave) { $Chave = (Resolve-Path $Chave).Path }
Set-Location "$PSScriptRoot\src-tauri"
$sep = [string][char]0x1f
$env:CARGO_ENCODED_RUSTFLAGS = @("--remap-path-prefix=$env:USERPROFILE=~", "--remap-path-prefix=$PSScriptRoot=devito") -join $sep

$utf8 = New-Object Text.UTF8Encoding $false
$assina = Test-Path $Chave
$extra = @()
$ajuste = Join-Path $env:TEMP "devito-assinatura-$PID.json"
try {
    if ($assina) {
        # A chave publica vai dentro do programa; e com ela que ele confere as proximas versoes.
        $publica = [IO.File]::ReadAllText("$Chave.pub").Trim()
        $conf = @{ bundle = @{ createUpdaterArtifacts = $true }; plugins = @{ updater = @{ pubkey = $publica } } }
        [IO.File]::WriteAllText($ajuste, ($conf | ConvertTo-Json -Depth 5), $utf8)
        $extra = @('--config', $ajuste)
        $env:TAURI_SIGNING_PRIVATE_KEY = [IO.File]::ReadAllText($Chave).Trim()
        if (-not $env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD) {
            $senha = Read-Host 'Senha da chave de assinatura' -AsSecureString
            $env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD = (New-Object Net.NetworkCredential '', $senha).Password
        }
    } else {
        Write-Warning "Sem a chave em $Chave, este instalador nao vai procurar versoes novas."
    }
    npx --yes '@tauri-apps/cli@2' build --bundles nsis --ci @extra
    if ($LASTEXITCODE) { exit $LASTEXITCODE }
} finally {
    Remove-Item Env:TAURI_SIGNING_PRIVATE_KEY, Env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD -ErrorAction SilentlyContinue
    Remove-Item $ajuste -ErrorAction SilentlyContinue
}
if (-not $assina) { exit 0 }

$versao = ([IO.File]::ReadAllText("$PWD\tauri.conf.json") | ConvertFrom-Json).version
$instalador = "$PWD\target\release\bundle\nsis\Devito_${versao}_x64-setup.exe"
$pronto = "$PSScriptRoot\pronto"
New-Item -ItemType Directory -Force $pronto | Out-Null
Copy-Item $instalador "$pronto\Devito-instalador.exe" -Force
$lista = [ordered]@{
    version = $versao
    pub_date = [DateTime]::UtcNow.ToString('yyyy-MM-ddTHH:mm:ssZ')
    platforms = @{ 'windows-x86_64' = [ordered]@{
        signature = [IO.File]::ReadAllText("$instalador.sig").Trim()
        url = "https://github.com/Matheus-Freitas0/devito/releases/download/v$versao/Devito-instalador.exe"
    } }
}
[IO.File]::WriteAllText("$pronto\latest.json", ($lista | ConvertTo-Json -Depth 5), $utf8)
Write-Host "Pronto. Publique os dois arquivos de $pronto numa versao do GitHub com a tag v$versao."
