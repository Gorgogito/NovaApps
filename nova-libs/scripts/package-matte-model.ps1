# The models of nova-matte, for a package: fills -Destination (the app's models\ folder).
# By default the packages stay small: they carry only the licence notices, and the models come from
# the general installer, which downloads them once into %ProgramData%\NovaApps\models for every app
# (the apps look there, see nova-libs/crates/matte). -Bundle puts the model files inside the package
# too (a self-contained package, for a computer that is never online).
#   NOVA_MATTE_DIR: a folder with the subject model (*.onnx) and its licence (*.LICENSE.txt).
#   -SceneModels: also the sky, people and face-parts models (for the apps that mask by scene), from
#   NOVA_SCENE_DIR (skyseg.onnx, u2net_human_seg.onnx, face-parsing-resnet18.onnx and their *.LICENSE.txt).
param([Parameter(Mandatory)] [string] $Destination, [switch] $SceneModels, [switch] $Bundle)
$ErrorActionPreference = 'Stop'

New-Item -ItemType Directory -Force -Path $Destination | Out-Null
$notice = 'Subject model: IS-Net general use (DIS, https://github.com/xuebinqin/DIS), Apache License 2.0.'
if ($SceneModels) {
  $notice += "`r`nSky model: skyseg (MIT License). People model: U2-Net human segmentation (Apache License 2.0)."
  $notice += "`r`nFace parts model: BiSeNet ResNet-18 face parsing, yakhyo/face-parsing (MIT License), trained on CelebAMask-HQ, whose data is for non-commercial research."
}
if (-not $Bundle) {
  $notice += "`r`nThe model files are not in this package: the general installer downloads them into %ProgramData%\NovaApps\models, or copy them into this folder. Without them the app uses its classical method."
}
Set-Content (Join-Path $Destination 'NOTICE.txt') $notice

if (-not $env:NOVA_MATTE_DIR) {
  Write-Warning 'NOVA_MATTE_DIR is not set: this package has no subject model licence'
  return
}
$sources = @($env:NOVA_MATTE_DIR)
if ($SceneModels) {
  if (-not $env:NOVA_SCENE_DIR) { Write-Warning 'NOVA_SCENE_DIR is not set: this package has no sky or people licence' }
  else { $sources += $env:NOVA_SCENE_DIR }
}

$expected = @{
  'isnet-general-use.onnx' = '60920E99C45464F2BA57BEE2AD08C919A52BBF852739E96947FBB4358C0D964A'
  'skyseg.onnx'            = 'AB9C34C64C3D821220A2886A4A06DA4642FFA14D5B30E8D5339056A089AA1D39'
  'u2net_human_seg.onnx'   = '01EB6A29A5C4D8EDB30B56ADAD9BB3A2A0535338E480724A213E0ACFD2D1C73C'
  'face-parsing-resnet18.onnx' = 'E2BE78C67F667D59D2AB4A21071B00954824C4C3B329DD92593AFD319DD70A16'
}
foreach ($dir in $sources) {
  Copy-Item (Join-Path $dir '*.LICENSE.txt') $Destination
  if (-not $Bundle) { continue }
  foreach ($file in Get-ChildItem $dir -Filter *.onnx) {
    if ($expected.ContainsKey($file.Name) -and (Get-FileHash $file.FullName -Algorithm SHA256).Hash -ne $expected[$file.Name]) {
      throw "$($file.Name) does not match its expected SHA-256"
    }
    Copy-Item $file.FullName $Destination
  }
}
if ($Bundle -and -not (Get-ChildItem $Destination -Filter *.onnx)) { throw "no *.onnx model in $($sources -join ', ')" }
