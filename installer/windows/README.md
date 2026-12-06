# Instalador general de NovaApps (Windows)

Un solo programa para instalar y desinstalar las diez aplicaciones, eligiendo una o varias.

- **Instalar:** todas aparecen marcadas; desmarca las que no quieras.
- **Desinstalar:** no hay nada marcado; marca las que quieras quitar. No borra tus archivos ni ajustes.

Los accesos directos quedan en el menú Inicio, carpeta **NovaApps** (los crea y quita cada MSI).
Cada aplicación también aparece por separado en Configuración ▸ Aplicaciones.

```
pwsh installer/windows/build.ps1 -Dist <salida> [-Msi <carpeta con los MSI>]
```

- Por defecto lleva los MSI dentro (un único archivo). Con `-SinPaquetes` usa los `.msi` de su carpeta.
- Hay que volver a compilarlo cada vez que se regeneren los MSI.
- Pide permiso de administrador una vez. No está firmado.
- Usa las opciones por defecto de cada MSI.
- Registros: `%TEMP%\NovaApps-instalacion`.
- Para probarlo sin instalar: `build.ps1 -SinAdministrador` y ejecuta con `--simular`.
- Si se agrega una aplicación, añádela a la lista de `NovaSetup.cs` con el `UpgradeCode` de su `.wxs`.
