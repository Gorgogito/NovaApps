# Compila el instalador general: "Instalar NovaApps.exe" en -Dist, con los MSI más recientes de
# -Msi (por defecto, la misma carpeta) metidos dentro.
#   pwsh installer/windows/build.ps1 -Dist <salida> [-Msi <carpeta>] [-SinPaquetes] [-SinAdministrador]
# -SinPaquetes deja el .exe pequeño, que usa los MSI de su carpeta.
# -SinAdministrador genera una copia para pruebas que no pide permisos (solo útil con --simular).
param(
    [Parameter(Mandatory)][string]$Dist,
    [string]$Msi,
    [switch]$SinPaquetes,
    [switch]$SinAdministrador
)
$ErrorActionPreference = 'Stop'
$here = $PSScriptRoot
$root = (Resolve-Path (Join-Path $here '..\..')).Path
$csc = Join-Path $env:WINDIR 'Microsoft.NET\Framework64\v4.0.30319\csc.exe'
if (-not (Test-Path $csc)) { throw "no se encontró el compilador de .NET Framework: $csc" }
New-Item -ItemType Directory -Force $Dist | Out-Null
$Dist = (Resolve-Path $Dist).Path
$work = Join-Path ([IO.Path]::GetTempPath()) "novasetup-$PID"
New-Item -ItemType Directory -Force $work | Out-Null
try {
    # Icono: el logo de la suite a 256 px, como PNG dentro de un .ico.
    Add-Type -AssemblyName System.Drawing
    $logo = [Drawing.Image]::FromFile((Join-Path $root 'logo.png'))
    $square = [Drawing.Bitmap]::new(256, 256)
    $g = [Drawing.Graphics]::FromImage($square)
    $g.InterpolationMode = 'HighQualityBicubic'
    $scale = 256 / [Math]::Max($logo.Width, $logo.Height)
    $w = [int]($logo.Width * $scale); $h = [int]($logo.Height * $scale)
    $g.DrawImage($logo, [int]((256 - $w) / 2), [int]((256 - $h) / 2), $w, $h)
    $png = [IO.MemoryStream]::new()
    $square.Save($png, [Drawing.Imaging.ImageFormat]::Png)
    $g.Dispose(); $square.Dispose(); $logo.Dispose()
    $icon = Join-Path $work 'nova.ico'
    $out = [IO.BinaryWriter]::new([IO.File]::Create($icon))
    $out.Write([uint16]0); $out.Write([uint16]1); $out.Write([uint16]1)          # cabecera
    $out.Write([byte]0); $out.Write([byte]0); $out.Write([byte]0); $out.Write([byte]0) # 256 x 256
    $out.Write([uint16]1); $out.Write([uint16]32)
    $out.Write([uint32]$png.Length); $out.Write([uint32]22)
    $out.Write($png.ToArray()); $out.Dispose()

    $manifest = Join-Path $here 'app.manifest'
    if ($SinAdministrador) {
        $text = (Get-Content $manifest -Raw).Replace('requireAdministrator', 'asInvoker')
        $manifest = Join-Path $work 'app.manifest'
        Set-Content $manifest $text -Encoding utf8
    }
    $exe = Join-Path $Dist 'Instalar NovaApps.exe'
    & $csc /nologo /codepage:65001 /target:winexe /platform:x64 /optimize+ `
        "/out:$exe" "/win32icon:$icon" "/win32manifest:$manifest" `
        "/resource:$(Join-Path $root 'logo.png'),logo.png" `
        /reference:System.dll /reference:System.Core.dll /reference:System.Drawing.dll /reference:System.Windows.Forms.dll `
        (Join-Path $here 'NovaSetup.cs')
    if ($LASTEXITCODE -ne 0) { throw "csc terminó con $LASTEXITCODE" }

    if (-not $SinPaquetes) {
        # [programa][msi 1]…[msi n][índice: nombre|posición|tamaño][tamaño del índice][marca]
        if (-not $Msi) { $Msi = $Dist }
        $packages = Get-ChildItem (Resolve-Path $Msi).Path -Filter '*-windows-x64.msi' |
            Where-Object Name -match '^(?<id>[a-z]+)-(?<v>\d+(\.\d+){1,3})-windows-x64\.msi$' |
            Group-Object { $_.Name.Split('-')[0] } |
            ForEach-Object { $_.Group | Sort-Object { [version]$_.Name.Split('-')[1] } | Select-Object -Last 1 }
        if (-not $packages) { throw "no hay archivos .msi en $Msi" }
        $stream = [IO.File]::Open($exe, 'Append', 'Write')
        try {
            $index = [Text.StringBuilder]::new()
            foreach ($package in $packages) {
                $offset = $stream.Position
                $source = [IO.File]::OpenRead($package.FullName)
                try { $source.CopyTo($stream, 1MB) } finally { $source.Dispose() }
                $null = $index.Append("$($package.Name)|$offset|$($package.Length)`n")
                Write-Output "  incluido $($package.Name)"
            }
            $bytes = [Text.Encoding]::UTF8.GetBytes($index.ToString())
            $stream.Write($bytes, 0, $bytes.Length)
            $stream.Write([BitConverter]::GetBytes([long]$bytes.Length), 0, 8)
            $mark = [Text.Encoding]::ASCII.GetBytes('NOVAAPPS-PAQUETE')
            $stream.Write($mark, 0, $mark.Length)
        }
        finally { $stream.Dispose() }
    }
    Write-Output "Listo: $exe"
}
finally { Remove-Item -Recurse -Force $work -ErrorAction SilentlyContinue }
