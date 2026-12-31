![RustyCalculator: calculadora gráfica en español para Windows, Linux, macOS y Android, escrita en Rust, con su logotipo naranja brillante con un rayo](assets/banner.png)

<p align="center">
  <a href="https://github.com/Rocan2007yt/RustyCalculator/actions/workflows/build.yml"><img alt="Build" src="https://github.com/Rocan2007yt/RustyCalculator/actions/workflows/build.yml/badge.svg"></a>
  <a href="https://github.com/Rocan2007yt/RustyCalculator/releases/latest"><img alt="Descargar última versión" src="https://img.shields.io/github/v/release/Rocan2007yt/RustyCalculator?label=download&color=f97316&style=flat-square"></a>
  <img alt="Descargas totales" src="https://img.shields.io/github/downloads/Rocan2007yt/RustyCalculator/total?label=downloads&color=1f1f1f&style=flat-square">
  <img alt="Windows x64" src="https://img.shields.io/badge/Windows-x64-1f1f1f?style=flat-square&logo=windows&logoColor=white">
  <img alt="Linux x64" src="https://img.shields.io/badge/Linux-x64-1f1f1f?style=flat-square&logo=linux&logoColor=white">
  <img alt="macOS Apple Silicon" src="https://img.shields.io/badge/macOS-Apple%20Silicon-1f1f1f?style=flat-square&logo=apple&logoColor=white">
  <img alt="Android ARM64" src="https://img.shields.io/badge/Android-ARM64-1f1f1f?style=flat-square&logo=android&logoColor=white">
  <img alt="Licencia MIT" src="https://img.shields.io/badge/license-MIT-1f1f1f?style=flat-square">
</p>

<p align="center">
  <a href="https://github.com/Rocan2007yt/RustyCalculator/releases/latest"><img alt="Descargar para Windows" src="https://img.shields.io/badge/DESCARGAR_PARA_WINDOWS-f97316?style=for-the-badge&logo=windows&logoColor=white"></a>
  <a href="https://github.com/Rocan2007yt/RustyCalculator/releases/latest"><img alt="Descargar para macOS" src="https://img.shields.io/badge/DESCARGAR_PARA_MACOS-111111?style=for-the-badge&logo=apple&logoColor=white"></a>
  <a href="https://github.com/Rocan2007yt/RustyCalculator/releases/latest"><img alt="Descargar para Linux" src="https://img.shields.io/badge/DESCARGAR_PARA_LINUX-111111?style=for-the-badge&logo=linux&logoColor=white"></a>
  <a href="https://github.com/Rocan2007yt/RustyCalculator/releases/latest"><img alt="Descargar para Android" src="https://img.shields.io/badge/DESCARGAR_PARA_ANDROID-111111?style=for-the-badge&logo=android&logoColor=white"></a>
</p>

# RustyCalculator

Versión de código: **0.3.0**.

Calculadora gráfica multiplataforma (Windows, Linux, macOS y Android) escrita en Rust con **eframe** y **egui**. No necesita internet, no envía datos a ningún sitio y no usa código `unsafe` en los cálculos; Android lo limita al símbolo de entrada y a las referencias de JNI necesarias para el portapapeles.

La carpeta contenía el proyecto desde cero (`rustycalculator`), por lo que la aplicación se creó completa en esta estructura modular:

| Archivo | Responsabilidad |
|---|---|
| `src/main.rs` | Binario de escritorio: delega en `rustycalculator::run()` (en Android no se usa) |
| `src/lib.rs` | Arranque común: ventana de escritorio (430 × 680) y entry point `android_main` |
| `src/app.rs` | Interfaz gráfica: pantalla, botones, teclado, paneles e historial |
| `src/parser.rs` | Análisis de la expresión (léxico y sintaxis, con precedencia y asociatividad correctas) |
| `src/calc.rs` | Cálculo de resultados y formato en español |
| `src/history.rs` | Historial de cálculos completados |
| `src/tests.rs` | Tests unitarios del analizador y del cálculo |

## Funciones disponibles

- **Básicas:** suma, resta, multiplicación, división, porcentaje (`50 %` → `0,5`), cambio de signo (`±`), borrar último carácter (`⌫`) y limpiar (`C`).
- **Modo científico** (botón «Científico»): paréntesis, potencia `x^y`, raíz cuadrada `√`, cuadrado `x²`, inverso `1/x`, valor absoluto `|x|`, constantes `π` y `e`, además de `e^x`, `10^x` y `Ans` (último resultado). Al activar `√`, `1/x` o `|x|` con un número en pantalla, la función se aplica sobre ese número.
- **Precedencia correcta:** `2 + 3 × 4 = 14`, `(2 + 3) × 4 = 20`, y la potencia es asociativa por la derecha: `2^3^2 = 512`.
- **Después del resultado:** si pulsas un operador se sigue calculando desde el resultado; si pulsas un número, empieza una operación nueva.
- **Errores en español, sin cerrar la aplicación:** división entre cero, raíz de un número negativo, paréntesis sin cerrar y expresiones incompletas. Se muestra el mensaje en la pantalla y basta escribir para empezar otra operación.
- **Formato en español:** coma decimal, sin ceros innecesarios, enteros sin decimales y notación científica solo para valores extremadamente grandes (≥ 10¹⁵) o pequeños (< 10⁻⁷).
- **Historial** (botón «Historial»): guarda los cálculos completados durante la sesión actual. Al pulsar una entrada se carga su resultado en la calculadora. Incluye botón para borrar todo el historial.
- **Copiar resultado:** el botón copia un resultado válido al portapapeles del sistema; en Android también hay un botón «Pegar». Se pueden pegar expresiones completas, incluidas las cifras en notación científica. El texto inválido no se convierte silenciosamente en otro cálculo. La constante de Euler junto a un número se escribe como `2×e` para distinguirla de `2e3` (notación científica).
- **Diseño:** modo oscuro con fondo oscuro, botones redondeados, acentos verde neón (botón `=`) y morado, efectos al pasar el ratón y al pulsar. La ventana se puede redimensionar: los botones mantienen su tamaño uniforme y no se deforman. La fuente DejaVu Sans empaquetada (`assets/fonts/`, licencia en `assets/fonts/LICENSE-DejaVu.txt`) hace de respaldo en todas las plataformas para que símbolos como `⌫`, `⚙`, `√`, `π` o `²` se vean correctamente. En pantallas estrechas (móvil) el historial pasa a mostrarse debajo en vez de a la derecha, y el teclado se puede desplazar si falta espacio vertical.
- **Modo claro/oscuro:** el icono de ajustes (`⚙`) de la esquina superior derecha alterna entre el tema oscuro (el inicial) y el tema claro; toda la interfaz (fondo, pantalla, botones, historial y textos) cambia de paleta al instante.

## Atajos de teclado

| Tecla | Acción |
|---|---|
| `0`–`9` (principal o numérico) | Escribir un número |
| `+`, `-`, `*`, `/`, `%`, `^`, `(`, `)` | Operadores y paréntesis |
| `,` o `.` | Separador decimal |
| `Intro` o `=` | Calcular |
| `Retroceso` | Borrar el último carácter |
| `Supr` o `Esc` | Limpiar toda la operación |

Cada tecla se procesa una sola vez: los caracteres llegan como eventos de texto y las teclas de control como eventos de tecla, nunca ambos a la vez.

## Descargas (Windows, Linux, macOS y Android)

Las versiones oficiales están en [GitHub Releases](https://github.com/Rocan2007yt/RustyCalculator/releases/latest). La versión 0.3.0 prepara estos siete instaladores:

| Plataforma | Instalador |
|---|---|
| Windows x64 | `RustyCalculator-v0.3.0-windows-x64-Setup.exe` |
| Windows x64 portable | `RustyCalculator-v0.3.0-windows-x64-portable.zip` |
| Linux x64 (Debian/Ubuntu) | `RustyCalculator-v0.3.0-linux-x64.deb` |
| Linux x64 portable | `RustyCalculator-v0.3.0-linux-x64.AppImage` |
| macOS Intel | `RustyCalculator-v0.3.0-macos-x64.dmg` |
| macOS Apple Silicon | `RustyCalculator-v0.3.0-macos-arm64.dmg` |
| Android ARM64 | `RustyCalculator-v0.3.0-android-arm64.apk` |

**Validación y firma.** El flujo `.github/workflows/build.yml` genera artefactos de prueba al actualizar una rama `fix/release-v*` o por lanzamiento manual (no publica nada). El APK `-debug-candidate.apk` se compila en modo release pero se firma con una clave de prueba; no es una versión oficial. La publicación es manual desde `main`, utilizando exclusivamente los siete instaladores de un commit y una ejecución validados, firmando el mismo APK con el certificado permanente de ROCANSTUDIO y comprobando los hashes SHA-256 y su contenido. En la primera instalación con el certificado permanente, hay que desinstalar el APK previo si tenía firma de depuración; las actualizaciones siguientes conservan la identidad y firma. El código de versión Android se deriva de la versión Cargo (0.3.0 → 16777984, mayor que 16777472 de la versión anterior).

- El Setup de Windows, creado con [NSIS 3.13](https://nsis.sourceforge.io/License) (licencia zlib/libpng), instala para el usuario actual, crea accesos en el menú Inicio y registra el desinstalador. Conserva los archivos no gestionados por el instalador. Incluye la licencia NSIS.
- Windows no está firmado con certificado de pago. macOS lleva firma ad hoc, no notarizada. Linux usa el controlador gráfico del sistema.
- Cada release oficial incluye `SHA256SUMS` y `release-manifest.json` con versión, commit, formatos, tamaños y huellas de los siete archivos.

## Cómo ejecutarla en modo desarrollo

Necesitas Rust estable (con `rustup`):

- **Windows / macOS:** `cargo run`
- **Linux** (primero las dependencias del sistema): `sudo apt-get install libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev libxkbcommon-dev libxkbcommon-x11-0 libssl-dev` y después `cargo run`
- **Android:** requiere Android SDK/NDK y `cargo-apk`; ver el [ejemplo oficial `hello_android` de egui](https://github.com/emilk/egui/tree/main/examples/hello_android). Con el entorno preparado: `cargo apk run --lib`

## Cómo compilar la versión final en local

```bash
cargo fmt
cargo test
cargo build --release
```

- Windows: `target/release/rustycalculator.exe`
- Linux: `target/release/rustycalculator`
- macOS: `bash packaging/macos/build_app.sh` crea `RustyCalculator.app`
- Android: `cargo apk build --lib --release` (APK en `target/**/apk/`, firmado en CI si viene sin firmar)

## Tests

```powershell
cargo test
```

Hay 28 tests que cubren las operaciones básicas, la prioridad de operadores, paréntesis, potencias (incluida la asociatividad), porcentajes, números negativos y decimales, raíz cuadrada/cuadrado/inverso/valor absoluto, las constantes π y e, división entre cero, raíz de un número negativo, expresiones incorrectas, el formato en español, el historial, el alternado entre modo claro y oscuro y el comportamiento tras pulsar `=`.

Las pruebas incluyen interacción de teclado y ratón con la interfaz egui real, historial, copia de resultados, navegación en ventanas estrechas y entradas excesivamente largas. El portapapeles Android necesita una prueba adicional en un dispositivo real.

En Windows, si OpenGL falla antes de abrir la aplicación, RustyCalculator prueba DirectX 12 (incluido WARP en máquinas sin GPU compatible). Puedes probar DirectX 12 directamente con la variable `RUSTYCALCULATOR_RENDERER=dx12`; los errores de inicio quedan localmente en `%LOCALAPPDATA%/RustyCalculator/startup-error.log`. No se envían datos.
