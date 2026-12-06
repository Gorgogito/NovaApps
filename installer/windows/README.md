# Instalador general de NovaApps (Windows)

Muestra las diez aplicaciones, todas marcadas, e instala las que elijas con los MSI que estén en su misma carpeta.
Cada una queda registrada por separado en Windows y se desinstala desde Configuración ▸ Aplicaciones.

```
pwsh installer/windows/build.ps1 -Dist <carpeta con los MSI>
```

- No incluye los MSI dentro: para llevarlo a otro lugar, copia `Instalar NovaApps.exe` junto con los `.msi`.
- Pide permiso de administrador una vez. No está firmado.
- Usa las opciones por defecto de cada MSI.
- Registros: `%TEMP%\NovaApps-instalacion`.
- Para probarlo sin instalar: `build.ps1 -SinAdministrador` y ejecuta con `--simular`.
- Si se agrega una aplicación, añádela a la lista de `NovaSetup.cs` con el `UpgradeCode` de su `.wxs`.
