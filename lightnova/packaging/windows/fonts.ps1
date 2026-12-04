# Font setup for local packaging; dot-sourced by package.ps1.
function Initialize-NovaFonts([string] $WorkspaceRoot) {
  $fontDir = $env:NOVA_FONTS_DIR
  if (-not $fontDir) { $fontDir = Join-Path $WorkspaceRoot '../nova-fonts' }
  if (-not [IO.Path]::IsPathRooted($fontDir)) { $fontDir = Join-Path $WorkspaceRoot $fontDir }

  if (-not $env:NOVA_FONTS_DIR -and -not (Test-Path -LiteralPath $fontDir)) {
    # Same revision as release.yml and packaging/fonts.sh. Existing checkouts stay untouched.
    $revision = '3d9ab3a132ed0eff457e424226a435a901da30d3'
    Write-Output "==> downloading nova-fonts ($revision) to $fontDir"
    & git clone --no-checkout https://github.com/Gorgogito/NovaApps $fontDir
    if ($LASTEXITCODE -ne 0) { throw 'Could not download nova-fonts; provide a complete checkout with NOVA_FONTS_DIR' }
    & git -C $fontDir checkout --detach $revision
    if ($LASTEXITCODE -ne 0) { throw 'Could not check out nova-fonts; provide a complete checkout with NOVA_FONTS_DIR' }
  }

  $manifest = Join-Path $fontDir 'fonts/manifest.txt'
  if (-not (Test-Path -LiteralPath $manifest -PathType Leaf)) {
    throw "Missing $manifest; set NOVA_FONTS_DIR to a complete nova-fonts checkout"
  }
  $env:NOVA_FONTS_DIR = (Resolve-Path -LiteralPath $fontDir).Path
  $env:NOVA_FONTS_REQUIRED = '1'
  Write-Output "==> embedding fonts from $env:NOVA_FONTS_DIR"
}
