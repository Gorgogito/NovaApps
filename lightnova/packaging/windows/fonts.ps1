# Font setup for local packaging; dot-sourced by package.ps1.
function Initialize-NovaFonts([string] $WorkspaceRoot) {
  $fontDir = $env:NOVA_FONTS_DIR
  if (-not $fontDir) { $fontDir = Join-Path $WorkspaceRoot '../nova-fonts' }
  if (-not [IO.Path]::IsPathRooted($fontDir)) { $fontDir = Join-Path $WorkspaceRoot $fontDir }

  # nova-fonts is part of this repository; there is nothing to download.
  $manifest = Join-Path $fontDir 'fonts/manifest.txt'
  if (-not (Test-Path -LiteralPath $manifest -PathType Leaf)) {
    throw "Missing $manifest; set NOVA_FONTS_DIR to a complete nova-fonts checkout"
  }
  $env:NOVA_FONTS_DIR = (Resolve-Path -LiteralPath $fontDir).Path
  $env:NOVA_FONTS_REQUIRED = '1'
  Write-Output "==> embedding fonts from $env:NOVA_FONTS_DIR"
}
