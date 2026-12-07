# The subject model of nova-matte, for a package: fills -Destination (the app's models\ folder).
# NOVA_MATTE_DIR: a folder with the model (*.onnx) and its licence (*.LICENSE.txt). Without it the
# folder only holds the notice, and the app uses its classical method.
# -SceneModels adds the sky and people models (for the apps that mask by scene), from
# NOVA_SCENE_DIR (skyseg.onnx, u2net_human_seg.onnx and their *.LICENSE.txt).
param([Parameter(Mandatory)] [string] $Destination, [switch] $SceneModels)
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

if ($SceneModels) {
  Add-Content (Join-Path $Destination 'NOTICE.txt') 'Sky model: skyseg (MIT License). People model: U2-Net human segmentation (Apache License 2.0).'
  if (-not $env:NOVA_SCENE_DIR) {
    Write-Warning 'NOVA_SCENE_DIR is not set: this package has no sky or people model'
    return
  }
  $expected = @{
    'skyseg.onnx'          = 'AB9C34C64C3D821220A2886A4A06DA4642FFA14D5B30E8D5339056A089AA1D39'
    'u2net_human_seg.onnx' = '01EB6A29A5C4D8EDB30B56ADAD9BB3A2A0535338E480724A213E0ACFD2D1C73C'
  }
  foreach ($name in $expected.Keys) {
    $file = Join-Path $env:NOVA_SCENE_DIR $name
    if (-not (Test-Path $file)) { throw "$name is missing from NOVA_SCENE_DIR ($($env:NOVA_SCENE_DIR))" }
    if ((Get-FileHash $file -Algorithm SHA256).Hash -ne $expected[$name]) { throw "$name does not match its expected SHA-256" }
    Copy-Item $file $Destination
  }
  Copy-Item (Join-Path $env:NOVA_SCENE_DIR '*.LICENSE.txt') $Destination
}
