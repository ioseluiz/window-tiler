# WindowTiler

Gestor de ventanas por atajos de teclado para Windows, al estilo de
[Rectangle](https://rectangleapp.com) en macOS.

Windows trae Snap (`Win`+flechas), pero es rígido: no tiene tercios, no cicla
tamaños al repetir el atajo, no centra, no deshace, y mover una ventana entre
monitores obliga a arrastrarla. WindowTiler cubre ese hueco sin reemplazar Snap:
usa `Ctrl`+`Alt` como modificador, así que las dos cosas conviven.

Vive en la bandeja del sistema, arranca con Windows, funciona **sin red** y se
instala sin permisos de administrador.

> **Estado:** usable. Las 20 acciones funcionan en ambos monitores, la
> aplicación vive en la bandeja y arranca con Windows. Los atajos se reasignan
> editando `config.json`; hacerlo desde la ventana de ajustes está pendiente.

## Qué lo diferencia

- **Consciente de la orientación.** En un monitor vertical los tercios se
  reparten como filas, no como columnas de 480 px.
- **Ciclado al repetir.** Pulsar `Ctrl`+`Alt`+`←` tres veces recorre ½ → ⅓ → ⅔.
- **Sin huecos.** Compensa los bordes invisibles que Windows añade desde Vista,
  que son la causa de que muchos gestores dejen 7 px de margen alrededor de cada
  ventana.
- **Coordenadas negativas.** Un monitor colocado a la izquierda del primario se
  maneja igual que cualquier otro.

## Atajos previstos

| Acción | Atajo | Ciclo al repetir |
|---|---|---|
| Mitad izquierda / derecha | `Ctrl+Alt+←` / `→` | ½ → ⅓ → ⅔ |
| Mitad superior / inferior | `Ctrl+Alt+↑` / `↓` | ½ → ⅓ → ⅔ |
| Esquinas | `Ctrl+Alt+U` / `I` / `J` / `K` | — |
| Maximizar | `Ctrl+Alt+Enter` | — |
| Casi maximizar | `Ctrl+Alt+Shift+Enter` | — |
| Maximizar altura | `Ctrl+Alt+Shift+↑` | — |
| Centrar | `Ctrl+Alt+C` | — |
| Restaurar (deshacer) | `Ctrl+Alt+Backspace` | — |
| Tercio primero / central / último | `Ctrl+Alt+D` / `F` / `G` | — |
| Dos tercios primeros / últimos | `Ctrl+Alt+E` / `T` | — |
| Monitor siguiente / anterior | `Ctrl+Alt+Shift+→` / `←` | — |

Al cambiar de pantalla la ventana conserva su posición y tamaño **relativos**:
una ventana que ocupa la mitad izquierda sigue ocupándola al pasar de una
pantalla de 1920 a una de 1440.

### Reasignar un atajo

Menú de la bandeja → **Editar atajos (config.json)**. El archivo vive en
`%APPDATA%\com.pancanal.windowtiler\config.json` y solo necesita las acciones
que quieras cambiar:

```json
{
  "version": 1,
  "atajos": {
    "maximizar": "Ctrl+Alt+M",
    "centrar": "Ctrl+Alt+Numpad5"
  }
}
```

Las claves son las de la columna izquierda de la tabla, en minúsculas y con
guiones bajos (`mitad_izquierda`, `esquina_superior_derecha`, `tercio_central`…);
la ventana de ajustes marca como *reasignada* cada acción que tomes del archivo.
Los cambios se aplican al reiniciar la aplicación. Un atajo mal escrito se
ignora y se mantiene el de fábrica, con un aviso en el log.

## Requisitos verificados

| Herramienta | Versión probada |
|---|---|
| Rust | 1.98.1 (`x86_64-pc-windows-msvc`) |
| tauri-cli | 2.12.1 |
| WebView2 Runtime | 159.0.4402.78 |
| Windows | 11 Enterprise 26200 |

No hace falta Node: el frontend son módulos ES servidos tal cual desde `src/`.

## Puesta en marcha

```sh
cargo install tauri-cli --locked      # solo la primera vez
cp .cargo/config.example.toml .cargo/config.toml
# edita target-dir con tu usuario si el repositorio vive en OneDrive
cargo tauri dev
```

El `target-dir` fuera de la carpeta sincronizada no es un capricho: son miles de
archivos pequeños que suman varios GB y saturan al cliente de OneDrive.

## Comprobaciones

```sh
cd src-tauri
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

`cargo test` cubre `geometria.rs`, que calcula los rectángulos sin tocar Win32 y
usa como casos de prueba la geometría real de un escritorio de dos monitores con
orientaciones distintas.

## Arquitectura

```
src/                 frontend: módulos ES, sin bundler
  api.js             único punto de contacto con Tauri
src-tauri/src/
  geometria.rs       cálculo PURO de rectángulos (sin Win32)
  monitores.rs       área útil de cada pantalla (rcWork)
  marco.rs           compensación de los bordes invisibles de DWM
  ventanas.rs        ventana activa, filtrado y colocación
  acciones.rs        despacho y memoria del ciclo
  historial.rs       punto de retorno para deshacer
  bandeja.rs         icono de bandeja, menú y arranque con Windows
  config.rs          configuración persistente en %APPDATA%
  atajos.rs          registro de los atajos globales
  comandos.rs        superficie IPC
  lib.rs             arranque, plugins, ciclo de vida
```

**Invariante:** `geometria.rs` no conoce Windows. Recibe un área de trabajo y una
acción, y devuelve un rectángulo. Todo lo demás solo traduce entre esa función
pura y las llamadas al sistema. Es lo que hace que la aritmética de reparto sea
comprobable sin abrir una ventana.

## Publicar una versión

Sube `src-tauri/Cargo.toml` y `src-tauri/tauri.conf.json` a la misma versión,
actualiza `.github/notas-de-release.md`, y después:

```sh
git tag v0.1.0
git push origin main --follow-tags
```

El workflow `release.yml` compila, empaqueta el instalador NSIS y lo adjunta a la
release de GitHub.

## Licencia

Pendiente de decidir.
