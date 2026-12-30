// @ts-check
/**
 * Captura de una combinacion de teclas.
 *
 * El formato que se devuelve es el que entiende el analizador de atajos de
 * Rust: modificadores en ingles separados por `+` y, al final, el `code` del
 * evento tal cual (`KeyM`, `ArrowLeft`, `Enter`).
 *
 * Se usa `code` y no `key` a proposito: `code` identifica la **posicion fisica**
 * de la tecla, asi que el atajo sigue siendo el mismo aunque cambie la
 * distribucion del teclado. Con `key`, la tecla que en un teclado espanol
 * escribe una cosa escribe otra en uno ingles, y el atajo se movería de sitio.
 */

/** Teclas que solo son modificadores: por si solas no completan un atajo. */
const SOLO_MODIFICADORES = new Set([
  "ControlLeft",
  "ControlRight",
  "AltLeft",
  "AltRight",
  "ShiftLeft",
  "ShiftRight",
  "MetaLeft",
  "MetaRight",
]);

/** Nombres de `key` que ya coinciden con el `code` correspondiente. */
const NOMBRES_DIRECTOS = new Set([
  "ArrowLeft",
  "ArrowRight",
  "ArrowUp",
  "ArrowDown",
  "Enter",
  "Backspace",
  "Delete",
  "Home",
  "End",
  "PageUp",
  "PageDown",
  "Insert",
  "Tab",
]);

/**
 * Nombre de tecla a partir del evento.
 *
 * Se prefiere `code`, pero no siempre viene: la entrada sintetizada (lo que
 * usan las pruebas automatizadas y algunas herramientas de accesibilidad)
 * llega sin scan code, y entonces el motor deja `code` vacio. En ese caso se
 * deduce de `key`, que describe el caracter en vez de la posicion fisica.
 *
 * @param {KeyboardEvent} evento
 * @returns {string | null}
 */
function nombreDeTecla(evento) {
  if (evento.code) return evento.code;

  const key = evento.key;
  if (!key) return null;

  if (/^[a-zA-Z]$/.test(key)) return `Key${key.toUpperCase()}`;
  if (/^[0-9]$/.test(key)) return `Digit${key}`;
  if (key === " ") return "Space";
  if (/^F([1-9]|1[0-9]|2[0-4])$/.test(key)) return key;
  if (NOMBRES_DIRECTOS.has(key)) return key;

  return null;
}

/**
 * Traduce un evento de teclado al formato de atajo, o `null` si todavia no
 * hay una combinacion completa.
 *
 * @param {KeyboardEvent} evento
 * @returns {string | null}
 */
export function combinacionDe(evento) {
  if (SOLO_MODIFICADORES.has(evento.code)) return null;

  const partes = [];
  if (evento.ctrlKey) partes.push("Ctrl");
  if (evento.altKey) partes.push("Alt");
  if (evento.shiftKey) partes.push("Shift");
  if (evento.metaKey) partes.push("Super");

  // Sin modificador no se acepta: un atajo global de una sola tecla se la
  // tragaria en todas las aplicaciones del sistema. Rust lo rechaza igualmente,
  // pero avisar aqui evita el viaje de ida y vuelta.
  if (partes.length === 0) return null;

  const tecla = nombreDeTecla(evento);
  // Sin tecla no se devuelve nada. Antes se componia igualmente y salia
  // "Ctrl+", que viajaba hasta Rust solo para que lo rechazara con un mensaje
  // desconcertante.
  if (!tecla) return null;

  partes.push(tecla);
  return partes.join("+");
}

/**
 * Escucha una sola combinacion y la devuelve.
 *
 * Se cancela con Escape o al perder el foco, para que no quede la interfaz
 * esperando indefinidamente una tecla que nadie va a pulsar.
 *
 * @param {(estado: "esperando" | "parcial", texto: string) => void} alCambiar
 * @returns {Promise<string | null>} la combinacion, o `null` si se cancelo
 */
export function capturarUna(alCambiar) {
  return new Promise((resolver) => {
    /** @param {KeyboardEvent} e */
    function alPulsar(e) {
      // Se come la pulsacion: si no, Alt abriria el menu del sistema y Tab
      // movería el foco mientras se esta capturando.
      e.preventDefault();
      e.stopPropagation();

      if (e.code === "Escape") {
        terminar(null);
        return;
      }

      const combinacion = combinacionDe(e);
      if (combinacion) {
        terminar(combinacion);
      } else {
        alCambiar("parcial", "Anade una tecla…");
      }
    }

    function alPerderFoco() {
      terminar(null);
    }

    /** @param {string | null} resultado */
    function terminar(resultado) {
      window.removeEventListener("keydown", alPulsar, true);
      window.removeEventListener("blur", alPerderFoco);
      resolver(resultado);
    }

    alCambiar("esperando", "Pulsa la combinacion…");
    // En fase de captura, para llegar antes que cualquier otro manejador.
    window.addEventListener("keydown", alPulsar, true);
    window.addEventListener("blur", alPerderFoco);
  });
}
