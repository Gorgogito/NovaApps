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
- **Modelos de IA (descarga):** los paquetes no los llevan (pesarían más de 1 GB). Al instalar hay dos casillas,
  marcadas por defecto: el modelo para recortar sujetos (PhotoNova, LightNova y FigNova, 170 MB) y los de cielo y
  personas (LightNova, 335 MB). Se descargan una sola vez a `%ProgramData%\NovaApps\models`, con reanudación y
  verificación de tamaño y SHA-256, y las tres aplicaciones los comparten. Si no hay internet, las aplicaciones
  funcionan con su método clásico; vuelve a ejecutar el instalador para descargarlos. Al desinstalar no se borran:
  quita esa carpeta a mano si quieres recuperar el espacio.
- Para pruebas: `--sin-modelos`, `--solo-sujeto`, `--modelos-en <carpeta>` (esta última descarga de verdad, incluso con `--simular`).
- Hay que volver a compilarlo cada vez que se regeneren los MSI.
- Pide permiso de administrador una vez. No está firmado.
- Usa las opciones por defecto de cada MSI.
- Registros: `%TEMP%\NovaApps-instalacion`.
- Para probarlo sin instalar: `build.ps1 -SinAdministrador` y ejecuta con `--simular`.
- Si se agrega una aplicación, añádela a la lista de `NovaSetup.cs` con el `UpgradeCode` de su `.wxs`.
