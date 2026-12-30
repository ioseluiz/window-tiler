// @ts-check
/**
 * Pantalla de ajustes.
 *
 * Muestra el catalogo de acciones con su atajo. La tabla la arma Rust: aqui no
 * hay una segunda lista de acciones que pudiera quedarse desfasada. La
 * reasignacion de teclas llega en una fase posterior.
 */

import { invocar } from "./api.js";

/** @typedef {{ clave: string, etiqueta: string, atajo: string }} Fila */

const contenido = /** @type {HTMLElement} */ (document.getElementById("contenido"));

/** @param {string} mensaje */
function mostrarError(mensaje) {
  contenido.replaceChildren(crear("p", "error", mensaje));
}

/**
 * @param {string} etiqueta
 * @param {string} clase
 * @param {string} [texto]
 */
function crear(etiqueta, clase, texto) {
  const el = document.createElement(etiqueta);
  if (clase) el.className = clase;
  if (texto !== undefined) el.textContent = texto;
  return el;
}

/** @param {string} atajo */
function pintarAtajo(atajo) {
  const celda = crear("td", "celda-atajo");
  // Cada tecla va en su propio <kbd>: se lee mucho mejor que una cadena suelta.
  atajo.split("+").forEach((tecla, i) => {
    if (i > 0) celda.append(crear("span", "mas", "+"));
    celda.append(crear("kbd", "", tecla));
  });
  return celda;
}

/** @param {Fila[]} filas */
function pintarTabla(filas) {
  const tabla = crear("table", "atajos");

  const thead = document.createElement("thead");
  const encabezado = document.createElement("tr");
  encabezado.append(crear("th", "", "Accion"), crear("th", "", "Atajo"));
  thead.append(encabezado);

  const tbody = document.createElement("tbody");
  for (const fila of filas) {
    const tr = document.createElement("tr");
    tr.append(crear("td", "", fila.etiqueta), pintarAtajo(fila.atajo));
    tbody.append(tr);
  }

  tabla.append(thead, tbody);
  return tabla;
}

/**
 * @param {{ version: string }} estado
 * @param {Fila[]} filas
 */
function pintar(estado, filas) {
  const nota = crear(
    "p",
    "sutil",
    "Repetir el atajo de una mitad recorre 1/2, 1/3 y 2/3. Las teclas todavia no se pueden reasignar.",
  );
  contenido.replaceChildren(
    nota,
    pintarTabla(filas),
    crear("p", "version", `Version ${estado.version}`),
  );
}

async function iniciar() {
  try {
    const [estado, filas] = await Promise.all([invocar("estado"), invocar("catalogo")]);
    pintar(estado, filas);
  } catch (e) {
    mostrarError(`No se pudo hablar con el backend: ${e}`);
  }
}

iniciar();
