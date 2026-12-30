Primera versión de WindowTiler: coloca la ventana activa con atajos de teclado,
al estilo de Rectangle en macOS.

**Instalación.** Descarga `WindowTiler_0.1.0_x64-setup.exe` y ejecútalo. Se
instala en `%LOCALAPPDATA%\WindowTiler` sin pedir permisos de administrador.
Requiere el WebView2 Runtime, presente de serie en Windows 11.

Al arrancar no abre ninguna ventana: deja su icono en la bandeja, y desde ahí se
abren los ajustes y se activa el arranque con Windows.

### Qué hace

- **Mitades** con `Ctrl+Alt`+flechas. Repetir el atajo recorre ½ → ⅓ → ⅔.
- **Esquinas** en `Ctrl+Alt`+`U`/`I`/`J`/`K`, que forman un cuadrado en el teclado.
- **Tercios** en `Ctrl+Alt`+`D`/`F`/`G` y dos tercios en `E`/`T`.
- **Maximizar**, casi maximizar al 90 %, maximizar altura y centrar.
- **Deshacer** con `Ctrl+Alt+Retroceso`, que vuelve al punto de partida.
- **Mover entre pantallas** con `Ctrl+Alt+Mayús`+`→`/`←`.
- Los atajos se **reasignan desde la ventana de ajustes** y se aplican al
  instante, sin reiniciar.

### Dos detalles que marcan la diferencia

**Sin huecos.** Desde Vista, Windows añade a las ventanas un borde de
redimensionado invisible, y colocarlas con las coordenadas de la pantalla las
deja metidas hacia dentro. WindowTiler lo mide en cada colocación, así que los
bordes quedan pegados.

**Consciente de la orientación.** En un monitor vertical los tercios se reparten
como filas y no como columnas estrechas. Los monitores en coordenada negativa
—a la izquierda del primario— se manejan igual que cualquier otro.

### Medido

Instalador de 1,20 MB, 29 MB de memoria en reposo y 0,69 s desde que arranca
hasta que el primer atajo responde. Funciona en local, sin tocar la red.
