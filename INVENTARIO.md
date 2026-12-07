# Inventario de NovaApps: IA, servicios externos e idioma

Fecha: 2026-12-04. Alcance pedido: cada app igualada a su equivalente comercial, gratis, uso personal,
IA local o APIs libres, e interfaz en español latino para Perú.

**Cómo se hizo:** revisión del código, los `Cargo.toml` y los documentos de brechas (`docs/gaps.md`,
`ROADMAP.md`) de cada app. No se probó cada función a mano. Las horas son las estimaciones que traen
esos documentos del proyecto original («horas de agente»), no mediciones propias.

## 1. IA que ya existe

| App | Función | Motor local | ¿Está en el instalador actual? | Modelo |
|---|---|---|---|---|
| LightNova | Máscaras por objeto o descripción | SAM 3 | Sí, pero sin descarga: no hay servidor configurado (`LIGHTNOVA_SAM3_MIRRORS`) | ~3,4 GB, licencia propia de Meta |
| LightNova | Reducción de ruido con IA | CPU/GPU propio | Sí | Solo Bayer; los pesos RawNIND son GPL y opcionales |
| LightNova | Reconocimiento de rostros | ONNX en CPU | Sí | El usuario instala el modelo (p. ej. AuraFace, Hugging Face) |
| EffectNova | Roto Brush y seguimiento facial | MobileSAM y MediaPipe | Sí | Se descargan bajo pedido (con `curl`) o desde archivo |
| FilmNova | Transcripción de voz | Whisper (multilingüe, sirve para español) | **No**: se compila sin `--features whisper` | Descarga de Hugging Face |
| FilmNova | Texto a voz neural | Kokoro-82M | **No**: se compila sin `neural-voices` | Solo voces en inglés |
| PdfNova | OCR de escaneos | ocrs | Sí | **Lee solo alfabeto latino sin tildes**: falla con español. El servidor oficial de modelos responde 403 |

Las máscaras «Sujeto, Cielo, Personas, Fondo» de LightNova no son IA: son heurísticas.

PhotoNova, VectorNova, DesignNova, SoundNova, CADNova y FigNova no incluyen ningún motor de IA.

## 2. IA que falta frente al programa comercial

| App (equivalente) | Falta | Horas |
|---|---|---|
| PhotoNova (Photoshop) | Relleno y expansión generativos, filtros neuronales, reemplazo de cielo, escalado, seleccionar sujeto/cielo | 300–600 |
| LightNova (Lightroom) | Máscaras automáticas reales, super resolución, quitar objetos generativo | 120–220 |
| VectorNova (Illustrator) | Texto a vector, recoloreado y rellenos generativos | 30–60 |
| DesignNova (InDesign) | Expansión generativa, texto a imagen, estilo automático | sin cifra |
| FilmNova (Premiere) | Máscara de objetos, extensión generativa; activar transcripción | 150–300 (activar: 5–10) |
| EffectNova (After Effects) | Resto de herramientas asistidas | 40–80 |
| FigNova (Figma) | Borradores, renombrar capas, quitar fondo, generar imágenes | 30–60 |
| SoundNova (Audition) | Voz a texto, reducción de ruido con IA | 30–50 |
| CADNova (AutoCAD) | Bloques inteligentes, asistente, importar marcas | 45–90 |
| PdfNova (Acrobat) | Proveedor de IA local: resumir, preguntar con citas, texto alternativo | 20–40 |

Varias apps ya traen servidor MCP, así que un agente puede manejarlas; eso no es IA dentro de la app.

## 3. Conexiones a servicios externos

| App | Servicio | Cuándo | Observación |
|---|---|---|---|
| FigNova | Servidor de colaboración | Al compartir | Ya no trae servidor ajeno; solo el que configure el usuario |
| PdfNova | API de GitHub | Ayuda ▸ Buscar actualizaciones | Apunta a este repositorio; aún no tiene versiones publicadas |
| LightNova | GeoNames | Descarga de datos de ubicación | CC-BY 4.0, luego funciona sin conexión |
| LightNova | OpenStreetMap | Abrir un mapa en el navegador | Gratis |
| LightNova, FilmNova, EffectNova | Hugging Face, GitHub, Google Storage | Solo al descargar un modelo | Gratis; revisar la licencia de cada modelo |

No encontré cuentas, claves de pago ni telemetría. La búsqueda fue sobre dependencias y direcciones
del código, no con un monitor de red.

## 4. Idioma (español latino, Perú)

| App | Español hoy | Entradas | Textos propios de España (aprox.) |
|---|---|---|---|
| PhotoNova | Sí | ~4065 | 26 |
| LightNova | Sí | ~2339 (menor que otros idiomas) | 10 |
| VectorNova | Sí | ~4887 | 0 |
| DesignNova | Sí, parcial (tabla propia, menos entradas que otros idiomas) | ~1550 | 0 |
| FilmNova | Sí | ~3586 | 10 |
| EffectNova | Sí | sin contar | 16 |
| FigNova | Sí, y además `es-419` con solo ~100 diferencias | ~2185 | 10 |
| **SoundNova** | **No: solo inglés** | 0 | — |
| CADNova | Sí | ~1237 | 12 |
| PdfNova | Sí | ~2526 | 11 |

**Avance (2026-12-04):** vocabulario corregido en los 9 catálogos, y LightNova y DesignNova arrancan en
español. La tabla y el párrafo siguiente describen la situación anterior a ese cambio.

«Textos de España»: cuenta de `vídeo`, `ordenador`, `ratón`, `pulsar`, `fichero`; en Perú se dice
`video`, `computadora`, `mouse`, `presionar/hacer clic`, `archivo`. Falta además revisar a mano el
tono, los textos que sigan en inglés y el formato de números, fechas y moneda (S/).

PhotoNova, VectorNova, FilmNova, EffectNova, FigNova, CADNova y PdfNova se abrieron en español en
un equipo configurado en español. LightNova y DesignNova se abrían en inglés aunque tienen
traducción. SoundNova solo tiene inglés.

## 5. Plan propuesto

1. **Español latino (es-PE).** Corregir vocabulario en los 9 catálogos, fijarlo por defecto, completar
   DesignNova y LightNova, y traducir SoundNova desde cero.
2. **Activar lo que ya existe.** Compilar FilmNova con transcripción; PdfNova con un OCR que lea tildes
   y `ñ` (candidato a evaluar: Tesseract o un modelo multilingüe); configurar la descarga de SAM 3.
3. **Una base común de IA local** (descarga, verificación y ejecución de modelos) que compartan las
   apps, para no repetirla diez veces.
4. **Funciones con más uso:** quitar fondo y seleccionar sujeto (PhotoNova, LightNova, FigNova),
   transcripción (SoundNova), asistente de documentos (PdfNova).
5. **IA generativa** al final: es lo más costoso y depende de la tarjeta gráfica del equipo.

Antes del punto 3 hace falta conocer el equipo donde se usará (tarjeta gráfica, memoria, disco).

## 6. Avance (2026-12-06)

Hecho desde la fecha de este inventario (la tabla de la sección 1 describe la situación anterior):

- **Español para Perú:** vocabulario, «tú» y formatos corregidos; SoundNova traducido.
- **FilmNova:** transcripción de voz activada.
- **PdfNova:** OCR con Tesseract (tildes y `ñ`), incluido en el instalador; asistente con Ollama
  (resumir, preguntar) y sugerencia de texto alternativo con un modelo de visión local.
- **PhotoNova, LightNova, FigNova:** quitar fondo y sujeto con IS-Net local.
- **LightNova:** descarga de SAM 3 con el token de Hugging Face del propio usuario (requiere aceptar
  la licencia de Meta; solo CPU en Windows; sin probar la descarga real).
- **LightNova:** máscara «Personas» (nueva en el panel) con partes reales: piel del rostro y del cuerpo, cejas,
  ojos, labios, dientes, cabello, ropa y lentes, con BiSeNet ResNet-18 (MIT, 53 MB; datos de CelebAMask-HQ solo
  para investigación no comercial). No distingue vello facial ni el iris del resto del ojo.
- **PhotoNova:** «Seleccionar ▸ Cielo» usa el modelo de cielo (el mismo de LightNova) si está instalado; si no, el método clásico.
- **SoundNova:** transcripción de voz local (falta probarla con una grabación real).
- **Instalador general** (`installer/windows`): un solo `Instalar NovaApps.exe` (~710 MB) con los 10 MSI,
  casillas para instalar o desinstalar varias apps, y accesos directos en Inicio ▸ NovaApps. Los modelos de IA (sujeto 170 MB; cielo, personas y partes del rostro 388 MB) van aparte: el instalador los descarga una vez, con SHA-256, a `%ProgramData%\NovaApps\models` y las apps los comparten.

Pendiente: base común de IA local, revisión humana de las traducciones a otros idiomas, firma del instalador.
