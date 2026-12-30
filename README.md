# WindowTiler

Gestor de ventanas por atajos de teclado para Windows, al estilo de
[Rectangle](https://rectangleapp.com) en macOS.

Windows trae Snap (`Win`+flechas), pero es rígido: no tiene tercios, no cicla
tamaños al repetir el atajo, no centra, no deshace, y mover una ventana entre
monitores obliga a arrastrarla. WindowTiler cubre ese hueco sin reemplazar Snap:
usa `Ctrl`+`Alt` como modificador, así que las dos cosas conviven.

Vive en la bandeja del sistema, arranca con Windows, funciona **sin red** y se
instala sin permisos de administrador.

## Instalación

Descarga `WindowTiler_x.y.z_x64-setup.exe` de la
[última release](https://github.com/ioseluiz/window-tiler/releases/latest) y
ejecútalo. Se instala en `%LOCALAPPDATA%\WindowTiler` **sin pedir permisos de
administrador**. Requiere el WebView2 Runtime, que viene de serie en Windows 11.

Al arrancar no abre ninguna ventana: deja su icono en la bandeja. Desde ahí se
abren los ajustes y se activa el arranque con Windows.

Cifras medidas en la máquina de desarrollo:

| | |
|---|---|
| Instalador | 1,20 MB |
| Ejecutable | 3,39 MB |
| Arranque hasta que el atajo responde | 0,69 s |
| Memoria en reposo | 29 MB |

## Qué lo diferencia

- **Consciente de la orientación.** En un monitor vertical los tercios se
  reparten como filas, no como columnas de 480 px.
- **Ciclado al repetir.** Pulsar `Ctrl`+`Alt`+`←` tres veces recorre ½ → ⅓ → ⅔.
- **Sin huecos.** Compensa los bordes invisibles que Windows añade desde Vista,
  que son la causa de que muchos gestores dejen 7 px de margen alrededor de cada
  ventana.
- **Coordenadas negativas.** Un monitor colocado a la izquierda del primario se
  maneja igual que cualquier otro.

## Atajos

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

Abre los ajustes desde la bandeja, **pulsa el atajo que quieras cambiar** y
teclea la combinación nueva. Se aplica al instante, sin reiniciar: la acción
responde a la combinación nueva y deja libre la anterior.

- `Esc` o perder el foco cancela la captura.
- Una combinación que ya use otra acción se rechaza, diciendo cuál.
- Hace falta al menos un modificador. Un atajo global de una tecla suelta se la
  tragaría en todas las aplicaciones del sistema.
- El botón `↺` devuelve una acción a su atajo de fábrica; abajo hay otro para
  restablecerlas todas.

Los cambios se guardan en `%APPDATA%\com.pancanal.windowtiler\config.json`, que
solo lleva lo que hayas tocado. También se puede editar a mano —el menú de la
bandeja lo abre—, pero en ese caso hay que reiniciar la aplicación. Un atajo mal
escrito se ignora y se mantiene el de fábrica.

## Con un panel de botones (MiDeck)

Las acciones se pueden disparar desde un panel de teclas en vez de con el
teclado. Para [MiDeck](https://github.com/ioseluiz/mi_deck) hay un script que
deja un sub-deck montado:

```sh
python scripts/anadir_a_mideck.py            # simulación, no escribe nada
python scripts/anadir_a_mideck.py --aplicar  # hace copia de seguridad y escribe
```

Crea una tecla **Ventanas** en la raíz que abre esta superficie, donde las nueve
celdas centrales reproducen la pantalla —pulsas donde quieres la ventana— más
maximizar, deshacer, los dos monitores y una carpeta de tercios.

Funciona sin modificar ninguna de las dos aplicaciones: MiDeck inyecta la
combinación con `SendInput`, y una pulsación sintetizada dispara igual un atajo
registrado con `RegisterHotKey`.

El detalle que no es evidente: al pulsar una tecla, el panel se lleva el primer
plano. WindowTiler lo descarta —no es colocable— y actúa sobre la última ventana
colocable que vio, que es justo la que tenías delante. Es lo que hace `vigia.rs`;
sin esa parte, las teclas no harían nada.

> Los perfiles de MiDeck sustituyen al deck raíz, así que mientras esté activo un
> perfil (VS Code, Herdr…) la tecla **Ventanas** no se ve. Para tenerla ahí hay
> que añadirla también a esos perfiles.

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

Con la aplicación en marcha, esta comprobación recorre las acciones sobre una
ventana real y mide el resultado al píxel:

```powershell
powershell -ExecutionPolicy Bypass -File scripts\verificar_acciones.ps1
```

Calcula lo esperado a partir del monitor donde caiga la ventana, así que vale
igual en la pantalla horizontal que en la vertical. No está en el CI porque
necesita escritorio interactivo.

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

## Decisiones de diseño

**Los bordes invisibles se miden en cada colocación.** Desde Vista,
`GetWindowRect` devuelve el marco incluyendo un borde de redimensionado
transparente, y `SetWindowPos` posiciona ese marco externo. Pasarle las
coordenadas del área de trabajo deja la ventana visiblemente metida hacia
dentro. La diferencia contra `DWMWA_EXTENDED_FRAME_BOUNDS` cambia de una
aplicación a otra —5 px en el Bloc de notas— así que no se cachea.

**Las fracciones se guardan como numerador y denominador, no como `f64`.** Con
coma flotante y redondeos independientes, tres tercios no suman el ancho de la
pantalla y queda una línea muerta entre ventanas. Dos franjas contiguas derivan
su borde compartido de la misma división entera y encajan al píxel.

**`Ctrl`+`Alt` en vez de apropiarse de `Win`+flechas.** Robarle esas
combinaciones al shell exigiría un hook de teclado de bajo nivel
(`WH_KEYBOARD_LL`), que es frágil y es justo el patrón que marca el antivirus
corporativo. Como efecto secundario, Snap sigue funcionando.

**Deshacer vuelve al inicio de la secuencia, no al paso anterior.** La secuencia
sigue viva mientras la ventana esté donde WindowTiler la dejó, aunque se cambie
de acción; encadenar tres atajos y deshacer devuelve al punto de partida.

**El ciclo de tamaños no caduca.** No hay temporizador: si vuelves a una ventana
diez minutos después sin haberla tocado, repetir el atajo sigue el ciclo. Un
plazo solo sorprendería.

**Un atajo necesita al menos un modificador.** Una tecla suelta registrada como
atajo global se la tragaría en todas las aplicaciones del sistema, y el usuario
se quedaría sin poder escribirla ni forma evidente de entender por qué.

**La captura usa `event.code` y no `event.key`.** `code` identifica la posición
física de la tecla, así que el atajo no se mueve de sitio al cambiar la
distribución del teclado.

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

MIT. Ver [LICENSE](LICENSE).
