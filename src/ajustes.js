// @ts-check
/**
 * Pantalla de ajustes.
 *
 * Muestra el catalogo de acciones con su atajo. La tabla la arma Rust: aqui no
 * hay una segunda lista de acciones que pudiera quedarse desfasada. La
 * reasignacion desde esta pantalla llega en una fase posterior: por ahora se
 * hace editando config.json desde el menu de la bandeja.
 */

import { invocar } from "./api.js";

/** @typedef {{ clave: string, etiqueta: string, atajo: string, reasignado: boolean }} Fila */
/** @typedef {{ version: string, autoarranque: boolean, ruta_config: string }} Estado */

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
    const nombre = crear("td", "", fila.etiqueta);
    if (fila.reasignado) {
      // Marca discreta: deja claro cual se ha tocado sin gritar.
      nombre.append(crear("span", "marca", "reasignado"));
    }
    tr.append(nombre, pintarAtajo(fila.atajo));
    tbody.append(tr);
  }

  tabla.append(thead, tbody);
  return tabla;
}

/**
 * @param {Estado} estado
 * @param {Fila[]} filas
 */
function pintar(estado, filas) {
  const nota = crear(
    "p",
    "sutil",
    "Repetir el atajo de una mitad recorre 1/2, 1/3 y 2/3. Para cambiar una tecla, usa “Editar atajos” en el menu de la bandeja.",
  );

  const pie = crear("div", "pie");
  pie.append(
    crear(
      "p",
      "dato",
      `Arranque con Windows: ${estado.autoarranque ? "activado" : "desactivado"}`,
    ),
    crear("p", "dato ruta", estado.ruta_config),
    crear("p", "version", `Version ${estado.version}`),
  );

  contenido.replaceChildren(nota, pintarTabla(filas), pie);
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
