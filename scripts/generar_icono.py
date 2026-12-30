"""Genera el icono base de WindowTiler.

Produce `src-tauri/icons/origen.png` a 1024x1024. A partir de ese archivo,
`cargo tauri icon src-tauri/icons/origen.png` deriva el .ico y todos los PNG
que pide el empaquetador.

El icono se dibuja en vez de guardarse como binario para que el diseno quede
versionado y se pueda retocar sin abrir un editor de imagenes.

    python scripts/generar_icono.py
"""

from pathlib import Path

from PIL import Image, ImageDraw

# Se dibuja 4x y se reduce al final: es la forma barata de conseguir bordes
# suavizados sin depender de un rasterizador vectorial.
ESCALA = 4
LADO = 1024

FONDO = (27, 32, 43, 255)  # gris azulado oscuro
PANEL = (236, 240, 247, 255)  # casi blanco
ACENTO = (90, 162, 240, 255)  # azul: el panel "activo"

DESTINO = Path(__file__).resolve().parents[1] / "src-tauri" / "icons" / "origen.png"


def rectangulo_redondeado(dibujo, caja, radio, color):
    dibujo.rounded_rectangle(caja, radius=radio, fill=color)


def generar() -> Image.Image:
    lado = LADO * ESCALA
    img = Image.new("RGBA", (lado, lado), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)

    # Fondo: cuadrado redondeado al estilo de los iconos de Windows 11.
    rectangulo_redondeado(d, (0, 0, lado - 1, lado - 1), radio=int(lado * 0.22), color=FONDO)

    # Area util donde viven los paneles, con margen generoso para que la figura
    # siga leyendose a 16 px en la bandeja.
    margen = int(lado * 0.18)
    hueco = int(lado * 0.045)
    radio = int(lado * 0.035)

    x0, y0 = margen, margen
    x1, y1 = lado - margen, lado - margen
    medio_x = (x0 + x1) // 2
    medio_y = (y0 + y1) // 2

    # El layout del icono es la accion estrella: mitad izquierda ocupada, y la
    # derecha repartida en dos. Describe lo que hace la aplicacion de un vistazo.
    rectangulo_redondeado(d, (x0, y0, medio_x - hueco, y1), radio, ACENTO)
    rectangulo_redondeado(d, (medio_x + hueco, y0, x1, medio_y - hueco), radio, PANEL)
    rectangulo_redondeado(d, (medio_x + hueco, medio_y + hueco, x1, y1), radio, PANEL)

    return img.resize((LADO, LADO), Image.LANCZOS)


def main() -> None:
    DESTINO.parent.mkdir(parents=True, exist_ok=True)
    generar().save(DESTINO, "PNG")
    print(f"Icono base escrito en {DESTINO}")


if __name__ == "__main__":
    main()
