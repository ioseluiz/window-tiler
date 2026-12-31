Corrige un caso en el que los atajos no hacían nada: cuando se lanzan desde un
panel de botones en vez de con el teclado.

**Actualiza si usas WindowTiler desde un lanzador.** Con la v0.1.0 esas teclas
no funcionan. Si solo usas el teclado, la v0.1.0 ya te servía.

### Qué cambia

**Los atajos ya funcionan desde un panel de botones.** Al pulsar una tecla de un
panel —MiDeck, un Stream Deck, cualquier lanzador— ese panel se lleva el primer
plano, y para cuando llegaba la pulsación la ventana que tenías delante ya no era
la activa. WindowTiler se quedaba sin nada sobre lo que actuar y no pasaba nada.

Ahora recuerda cuál fue la última ventana colocable que estuvo en primer plano y
actúa sobre ella cuando lo que hay delante no sirve. También arregla el caso de
una paleta flotante o el escritorio.

**WindowTiler ya no se coloca a sí mismo.** La ventana de ajustes tiene marco y
es redimensionable, así que pasaba todos los filtros: un atajo pulsado con los
ajustes delante los colocaba a ellos.

### Para usarlo desde MiDeck

El repositorio trae un script que deja montado un sub-deck con las acciones:

```
python scripts/anadir_a_mideck.py --aplicar
```

Hace copia de seguridad antes de escribir y se puede volver a ejecutar sin
duplicar nada.

### Instalación

Descarga `WindowTiler_0.1.1_x64-setup.exe` y ejecútalo. Se instala en
`%LOCALAPPDATA%\WindowTiler` sin pedir permisos de administrador. Requiere el
WebView2 Runtime, presente de serie en Windows 11.
