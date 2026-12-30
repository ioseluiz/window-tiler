// @ts-check
/**
 * Unico punto de contacto con Tauri.
 *
 * Todo el resto del frontend importa de aqui y nunca toca `window.__TAURI__`
 * directamente. Asi, el dia que cambie la API del runtime o se quiera probar la
 * interfaz en un navegador normal, solo hay un archivo que tocar.
 */

/** @returns {any} */
function runtime() {
  // @ts-ignore - lo inyecta Tauri con withGlobalTauri.
  const t = window.__TAURI__;
  if (!t) {
    throw new Error("El frontend se esta ejecutando fuera de Tauri");
  }
  return t;
}

/**
 * Llama a un comando del backend.
 *
 * @param {string} comando
 * @param {Record<string, unknown>} [argumentos]
 * @returns {Promise<any>}
 */
export function invocar(comando, argumentos) {
  return runtime().core.invoke(comando, argumentos);
}

/**
 * Se suscribe a un evento emitido desde Rust.
 *
 * @param {string} evento
 * @param {(carga: any) => void} manejador
 * @returns {Promise<() => void>} funcion para cancelar la suscripcion
 */
export function escuchar(evento, manejador) {
  return runtime().event.listen(evento, (/** @type {any} */ e) => manejador(e.payload));
}

/** Oculta la ventana de ajustes. La aplicacion sigue viva en la bandeja. */
export function ocultarVentana() {
  return runtime().window.getCurrentWindow().hide();
}
