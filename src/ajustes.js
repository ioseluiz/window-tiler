// @ts-check
/**
 * Pantalla de ajustes.
 *
 * De momento solo confirma que el puente con Rust responde. La tabla de
 * atajos reasignables llega en la fase 5; hasta entonces los atajos son los
 * valores por defecto que registra el backend al arrancar.
 */

import { invocar } from "./api.js";

const contenido = /** @type {HTMLElement} */ (document.getElementById("contenido"));

/** @param {string} mensaje */
function mostrarError(mensaje) {
  contenido.innerHTML = "";
  const p = document.createElement("p");
  p.className = "error";
  p.textContent = mensaje;
  contenido.append(p);
}

/** @param {{ version: string }} estado */
function pintar(estado) {
  contenido.innerHTML = "";

  const aviso = document.createElement("p");
  aviso.className = "sutil";
  aviso.textContent =
    "La reasignacion de atajos todavia no esta disponible. Por ahora se usan los valores por defecto.";

  const version = document.createElement("p");
  version.className = "version";
  version.textContent = `Version ${estado.version}`;

  contenido.append(aviso, version);
}

async function iniciar() {
  try {
    pintar(await invocar("estado"));
  } catch (e) {
    mostrarError(`No se pudo hablar con el backend: ${e}`);
  }
}

iniciar();
