"""Anade a MiDeck un sub-deck para controlar WindowTiler.

    python scripts/anadir_a_mideck.py            # simulacion
    python scripts/anadir_a_mideck.py --aplicar  # escribe de verdad


Crea dos superficies -- "Ventanas" (mitades, esquinas, maximizar, deshacer y
monitores) y "Tercios" -- y una tecla de carpeta en la raiz que lleva a la
primera. Las teclas envian las combinaciones de WindowTiler con la accion
`hotkey` de MiDeck, asi que no hace falta tocar ninguna de las dos aplicaciones.

Hace copia de seguridad antes de escribir y es idempotente: si ya se habia
anadido, reemplaza lo suyo en vez de duplicarlo.

Por que funciona sin tocar ninguna de las dos aplicaciones: MiDeck inyecta la
combinacion con SendInput, y una pulsacion sintetizada dispara igual un atajo
global registrado con RegisterHotKey.

El detalle que no es evidente: al pulsar una tecla, el panel de MiDeck se lleva
el primer plano. WindowTiler lo descarta -no es colocable- y actua sobre la
ultima ventana colocable que vio, que es justo la que el usuario tenia delante.
Sin esa parte (ver `vigia.rs`) las teclas no harian nada.

MiDeck recarga el archivo con F5, o al reiniciarlo.
"""

import json
import shutil
import sys
from datetime import datetime
from pathlib import Path

CONFIG = Path.home() / "AppData" / "Roaming" / "MiDeck" / "deck.json"

SUP_VENTANAS = "s-wt-ventanas"
SUP_TERCIOS = "s-wt-tercios"
PREFIJO = "b-wt-"


def emoji(char):
    return {"type": "emoji", "char": char, "fit": "contain", "label_style": "below"}


def builtin(nombre):
    return {"type": "builtin", "name": nombre, "fit": "contain", "label_style": "below"}


def tecla(sufijo, pos, etiqueta, icono, teclas):
    """Una tecla que envia una combinacion."""
    return {
        "id": PREFIJO + sufijo,
        "position": pos,
        "label": etiqueta,
        "icon": icono,
        "action": {"type": "hotkey", "keys": teclas},
    }


def carpeta(sufijo, pos, etiqueta, icono, superficie):
    return {
        "id": PREFIJO + sufijo,
        "position": pos,
        "label": etiqueta,
        "icon": icono,
        "action": {"type": "folder", "surface": superficie},
    }


# La rejilla es 5x3 y la celda 0 de una superficie no raiz la ocupa "Volver",
# que MiDeck inyecta al pintar. Quedan las celdas 1-14.
#
#   [Volver] [  ^\  ] [  ^   ] [  /^  ] [ Maximizar ]
#   [Deshac.] [ <-- ] [Centro] [ -->  ] [ Mon. sig. ]
#   [Mon.ant] [  v/ ] [  v   ] [  \v  ] [  Tercios  ]
#
# Las nueve celdas centrales reproducen la pantalla: donde pulsas es donde va
# la ventana. El resto se reparte por los bordes.
VENTANAS = [
    tecla("sup-izq", 1, "Sup. izq.", emoji("↖"), "Ctrl+Alt+U"),
    tecla("arriba", 2, "Mitad sup.", emoji("↑"), "Ctrl+Alt+Arriba"),
    tecla("sup-der", 3, "Sup. der.", emoji("↗"), "Ctrl+Alt+I"),
    tecla("maximizar", 4, "Maximizar", emoji("⛶"), "Ctrl+Alt+Intro"),
    tecla("deshacer", 5, "Deshacer", emoji("↺"), "Ctrl+Alt+Retroceso"),
    tecla("izquierda", 6, "Mitad izq.", emoji("←"), "Ctrl+Alt+Izquierda"),
    tecla("centrar", 7, "Centrar", emoji("▣"), "Ctrl+Alt+C"),
    tecla("derecha", 8, "Mitad der.", emoji("→"), "Ctrl+Alt+Derecha"),
    tecla("mon-sig", 9, "Monitor sig.", builtin("monitor"), "Ctrl+Alt+Mayus+Derecha"),
    tecla("mon-ant", 10, "Monitor ant.", builtin("monitor"), "Ctrl+Alt+Mayus+Izquierda"),
    tecla("inf-izq", 11, "Inf. izq.", emoji("↙"), "Ctrl+Alt+J"),
    tecla("abajo", 12, "Mitad inf.", emoji("↓"), "Ctrl+Alt+Abajo"),
    tecla("inf-der", 13, "Inf. der.", emoji("↘"), "Ctrl+Alt+K"),
    carpeta("tercios", 14, "Tercios", emoji("▤"), SUP_TERCIOS),
]

TERCIOS = [
    tecla("t1", 1, "1.er tercio", emoji("▏"), "Ctrl+Alt+D"),
    tecla("t2", 2, "Tercio centro", emoji("▕"), "Ctrl+Alt+F"),
    tecla("t3", 3, "3.er tercio", emoji("▃"), "Ctrl+Alt+G"),
    tecla("t12", 6, "Dos primeros", emoji("◧"), "Ctrl+Alt+E"),
    tecla("t23", 8, "Dos ultimos", emoji("◨"), "Ctrl+Alt+T"),
    tecla("casi-max", 11, "Casi maximizar", emoji("⬚"), "Ctrl+Alt+Mayus+Intro"),
    tecla("alto-max", 13, "Alto maximo", emoji("↕"), "Ctrl+Alt+Mayus+Arriba"),
]


def main(aplicar: bool) -> int:
    if not CONFIG.exists():
        print(f"No existe {CONFIG}")
        return 1

    datos = json.loads(CONFIG.read_text(encoding="utf-8"))
    superficies = datos["surfaces"]
    raiz = superficies[datos["root"]]

    # Idempotente: se borra lo que este script hubiera dejado antes.
    for sid in (SUP_VENTANAS, SUP_TERCIOS):
        superficies.pop(sid, None)
    for pagina in raiz["pages"]:
        pagina["buttons"] = [
            b for b in pagina["buttons"] if not b.get("id", "").startswith(PREFIJO)
        ]

    superficies[SUP_VENTANAS] = {"name": "Ventanas", "pages": [{"buttons": VENTANAS}]}
    superficies[SUP_TERCIOS] = {"name": "Tercios", "pages": [{"buttons": TERCIOS}]}

    # Primer hueco libre en la raiz, respetando las paginas que ya existen.
    cols = datos["settings"]["grid"]["cols"]
    filas = datos["settings"]["grid"]["rows"]
    capacidad = cols * filas

    destino = None
    for indice, pagina in enumerate(raiz["pages"]):
        ocupadas = {b["position"] for b in pagina["buttons"]}
        libre = next((p for p in range(capacidad) if p not in ocupadas), None)
        if libre is not None:
            destino = (indice, libre)
            break
    if destino is None:
        raiz["pages"].append({"buttons": []})
        destino = (len(raiz["pages"]) - 1, 0)

    pagina, posicion = destino
    raiz["pages"][pagina]["buttons"].append(
        carpeta("raiz", posicion, "Ventanas", builtin("ventanas"), SUP_VENTANAS)
    )

    print(f"Superficies anadidas: {SUP_VENTANAS} ({len(VENTANAS)} teclas), "
          f"{SUP_TERCIOS} ({len(TERCIOS)} teclas)")
    print(f"Tecla de carpeta en la raiz: pagina {pagina + 1}, celda {posicion}")

    if not aplicar:
        print("\n(simulacion: no se ha escrito nada; pasa --aplicar para guardar)")
        return 0

    marca = datetime.now().strftime("%Y%m%d-%H%M%S")
    copia = CONFIG.with_name(f"deck.{marca}.bak.json")
    shutil.copy2(CONFIG, copia)
    print(f"Copia de seguridad: {copia}")

    CONFIG.write_text(
        json.dumps(datos, ensure_ascii=False, indent=2) + "\n", encoding="utf-8"
    )
    print(f"Escrito {CONFIG}")
    return 0


if __name__ == "__main__":
    sys.exit(main("--aplicar" in sys.argv))
