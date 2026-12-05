# The subject model of nova-matte, for a package: fills -Destination (the app's models\ folder).
# NOVA_MATTE_DIR: a folder with the model (*.onnx) and its licence (*.LICENSE.txt). Without it the
# folder only holds the notice, and the app uses its classical method.
param([Parameter(Mandatory)] [string] $Destination)
$ErrorActionPreference = 'Stop'

New-Item -ItemType Directory -Force -Path $Destination | Out-Null
Set-Content (Join-Path $Destination 'NOTICE.txt') 'Subject model: IS-Net general use (DIS, https://github.com/xuebinqin/DIS), Apache License 2.0.'
if (-not $env:NOVA_MATTE_DIR) {
  Write-Warning 'NOVA_MATTE_DIR is not set: this package has no subject model'
  return
}
$onnx = @(Get-ChildItem $env:NOVA_MATTE_DIR -Filter *.onnx)
if (-not $onnx) { throw "no *.onnx model in NOVA_MATTE_DIR ($($env:NOVA_MATTE_DIR))" }
$onnx | Copy-Item -Destination $Destination
Copy-Item (Join-Path $env:NOVA_MATTE_DIR '*.LICENSE.txt') $Destination
$isnet = Join-Path $Destination 'isnet-general-use.onnx'
if ((Test-Path $isnet) -and (Get-FileHash $isnet -Algorithm SHA256).Hash -ne '60920E99C45464F2BA57BEE2AD08C919A52BBF852739E96947FBB4358C0D964A') {
  throw 'isnet-general-use.onnx does not match its expected SHA-256'
}
