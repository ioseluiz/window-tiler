// @ts-check
/**
 * Pantalla de ajustes: la tabla de acciones y la reasignacion de teclas.
 *
 * El catalogo lo arma Rust. Aqui no hay una segunda lista de acciones que
 * pudiera quedarse desfasada: el dia que se anada una, aparece sola.
 */

import { invocar } from "./api.js";
import { capturarUna } from "./captura.js";

/** @typedef {{ clave: string, etiqueta: string, atajo: string, reasignado: boolean }} Fila */
/** @typedef {{ version: string, autoarranque: boolean, ruta_config: string }} Estado */

const contenido = /** @type {HTMLElement} */ (document.getElementById("contenido"));

/** Ultimo estado conocido, para repintar sin volver a preguntarlo todo. */
let estadoActual = /** @type {Estado | null} */ (null);
/** Evita que dos filas entren en captura a la vez. */
let capturando = false;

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

/** @param {string} mensaje */
function mostrarError(mensaje) {
  contenido.replaceChildren(crear("p", "error", mensaje));
}

/**
 * Franja de aviso sobre la tabla, para colisiones y combinaciones invalidas.
 *
 * @param {string} mensaje cadena vacia para quitarlo
 */
function avisar(mensaje) {
  const previo = document.getElementById("aviso");
  if (previo) previo.remove();
  if (!mensaje) return;

  const aviso = crear("p", "aviso", mensaje);
  aviso.id = "aviso";
  contenido.prepend(aviso);
}

/** @param {string} atajo */
function teclasDe(atajo) {
  const trozos = [];
  atajo.split("+").forEach((tecla, i) => {
    if (i > 0) trozos.push(crear("span", "mas", "+"));
    trozos.push(crear("kbd", "", tecla));
  });
  return trozos;
}

/**
 * Celda del atajo: un boton que al pulsarse entra en modo captura.
 *
 * @param {Fila} fila
 */
function celdaAtajo(fila) {
  const celda = crear("td", "celda-atajo");
  const boton = /** @type {HTMLButtonElement} */ (crear("button", "boton-atajo"));
  boton.type = "button";
  boton.title = "Pulsa para asignar otra combinacion";
  boton.replaceChildren(...teclasDe(fila.atajo));

  boton.addEventListener("click", async () => {
    if (capturando) return;
    capturando = true;
    avisar("");

    boton.classList.add("capturando");
    const combinacion = await capturarUna((_estado, texto) => {
      boton.replaceChildren(crear("span", "pista", texto));
    });
    boton.classList.remove("capturando");
    capturando = false;

    if (!combinacion) {
      // Cancelado con Escape o al perder el foco: la tabla se queda igual.
      boton.replaceChildren(...teclasDe(fila.atajo));
      return;
    }

    try {
      const filas = await invocar("asignar_atajo", {
        clave: fila.clave,
        atajo: combinacion,
      });
      pintar(filas);
    } catch (e) {
      boton.replaceChildren(...teclasDe(fila.atajo));
      avisar(String(e));
    }
  });

  celda.append(boton);

  if (fila.reasignado) {
    const volver = /** @type {HTMLButtonElement} */ (crear("button", "boton-volver", "↺"));
    volver.type = "button";
    volver.title = "Volver al atajo de fabrica";
    volver.addEventListener("click", async () => {
      try {
        pintar(await invocar("restablecer_atajo", { clave: fila.clave }));
      } catch (e) {
        avisar(String(e));
      }
    });
    celda.append(volver);
  }

  return celda;
}

/** @param {Fila[]} filas */
function tablaDe(filas) {
  const tabla = crear("table", "atajos");

  const thead = document.createElement("thead");
  const encabezado = document.createElement("tr");
  encabezado.append(crear("th", "", "Accion"), crear("th", "", "Atajo"));
  thead.append(encabezado);

  const tbody = document.createElement("tbody");
  for (const fila of filas) {
    const tr = document.createElement("tr");
    if (fila.reasignado) tr.classList.add("fila-reasignada");
    tr.append(crear("td", "", fila.etiqueta), celdaAtajo(fila));
    tbody.append(tr);
  }

  tabla.append(thead, tbody);
  return tabla;
}

/** @param {Fila[]} filas */
function pieDe(filas) {
  const pie = crear("div", "pie");

  if (filas.some((f) => f.reasignado)) {
    const todo = /** @type {HTMLButtonElement} */ (
      crear("button", "boton-restablecer", "Restablecer todos los atajos")
    );
    todo.type = "button";
    todo.addEventListener("click", async () => {
      try {
        pintar(await invocar("restablecer_todo"));
      } catch (e) {
        avisar(String(e));
      }
    });
    pie.append(todo);
  }

  if (estadoActual) {
    pie.append(
      crear(
        "p",
        "dato",
        `Arranque con Windows: ${estadoActual.autoarranque ? "activado" : "desactivado"}`,
      ),
      crear("p", "dato ruta", estadoActual.ruta_config),
      crear("p", "version", `Version ${estadoActual.version}`),
    );
  }

  return pie;
}

/** @param {Fila[]} filas */
function pintar(filas) {
  const nota = crear(
    "p",
    "sutil",
    "Pulsa un atajo para cambiarlo. Repetir el de una mitad recorre 1/2, 1/3 y 2/3.",
  );
  contenido.replaceChildren(nota, tablaDe(filas), pieDe(filas));
}

async function iniciar() {
  try {
    const [estado, filas] = await Promise.all([invocar("estado"), invocar("catalogo")]);
    estadoActual = estado;
    pintar(filas);
  } catch (e) {
    mostrarError(`No se pudo hablar con el backend: ${e}`);
  }
}

iniciar();
