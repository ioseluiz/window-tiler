//! Superficie IPC: todo lo que el frontend puede pedirle al backend.
//!
//! Se mantiene deliberadamente estrecha. La logica vive en los modulos de
//! dominio; aqui solo se traduce entre ellos y el puente de Tauri.

use serde::Serialize;
use tauri::{AppHandle, Runtime};
use tauri_plugin_autostart::ManagerExt;

use crate::acciones::{Accion, TODAS};
use crate::{atajos, config};

/// Lo que la pantalla de ajustes necesita saber al abrirse.
#[derive(Debug, Serialize)]
pub struct Estado {
    pub version: String,
    pub autoarranque: bool,
    /// Ruta del archivo de configuracion, para poder abrirlo y editarlo a mano
    /// mientras la reasignacion desde la interfaz no exista.
    pub ruta_config: String,
}

#[tauri::command]
pub fn estado<R: Runtime>(app: AppHandle<R>) -> Estado {
    Estado {
        // Se lee del manifiesto en vez de escribirla a mano, para que no pueda
        // quedar desincronizada con la version que se publica.
        version: env!("CARGO_PKG_VERSION").to_string(),
        autoarranque: app.autolaunch().is_enabled().unwrap_or(false),
        ruta_config: config::ruta(&app)
            .map(|r| r.display().to_string())
            .unwrap_or_default(),
    }
}

/// Una fila de la tabla de atajos.
#[derive(Debug, Serialize)]
pub struct Fila {
    pub clave: &'static str,
    pub etiqueta: &'static str,
    pub atajo: String,
    /// Si el atajo viene del archivo de configuracion y no de fabrica.
    pub reasignado: bool,
}

/// Catalogo completo de acciones con su atajo en vigor.
///
/// La tabla se arma en Rust y no en JavaScript para que no haya dos listas de
/// acciones que mantener en paralelo: el dia que se anada una, aparece sola.
#[tauri::command]
pub fn catalogo<R: Runtime>(app: AppHandle<R>) -> Vec<Fila> {
    catalogo_de(&config::cargar(&app))
}

/// Construye el catalogo a partir de una configuracion ya cargada.
fn catalogo_de(ajustes: &config::Config) -> Vec<Fila> {
    let vigentes = atajos::tabla_de(ajustes);

    TODAS
        .iter()
        .map(|accion| Fila {
            clave: accion.clave(),
            etiqueta: accion.etiqueta(),
            atajo: vigentes
                .iter()
                .find(|(a, _)| a == accion)
                .map(|(_, atajo)| atajos::describir(atajo))
                .unwrap_or_else(|| "sin asignar".to_string()),
            reasignado: ajustes.atajos.contains_key(accion.clave()),
        })
        .collect()
}

/// Asigna una combinacion nueva a una accion.
///
/// Devuelve el catalogo ya actualizado para que la interfaz se repinte de una
/// sola vez, sin tener que volver a preguntar.
#[tauri::command]
pub fn asignar_atajo<R: Runtime>(
    app: AppHandle<R>,
    clave: String,
    atajo: String,
) -> Result<Vec<Fila>, String> {
    let accion =
        Accion::desde_clave(&clave).ok_or_else(|| format!("accion desconocida: {clave}"))?;
    let combinacion = atajos::validar(&atajo)?;

    let mut ajustes = config::cargar(&app);
    if let Some(otra) = atajos::colision(&ajustes, &combinacion, accion) {
        return Err(format!(
            "Esa combinacion ya la usa \"{}\".",
            otra.etiqueta()
        ));
    }

    ajustes.atajos.insert(clave, atajo);
    aplicar(&app, ajustes)
}

/// Devuelve una accion a su atajo de fabrica.
#[tauri::command]
pub fn restablecer_atajo<R: Runtime>(
    app: AppHandle<R>,
    clave: String,
) -> Result<Vec<Fila>, String> {
    let mut ajustes = config::cargar(&app);
    ajustes.atajos.remove(&clave);
    aplicar(&app, ajustes)
}

/// Devuelve todas las acciones a sus atajos de fabrica.
#[tauri::command]
pub fn restablecer_todo<R: Runtime>(app: AppHandle<R>) -> Result<Vec<Fila>, String> {
    let mut ajustes = config::cargar(&app);
    ajustes.atajos.clear();
    aplicar(&app, ajustes)
}

/// Guarda, vuelve a registrar los atajos y devuelve el catalogo resultante.
///
/// El orden importa: primero se registran y solo despues se escribe el
/// archivo. Si el registro falla, el disco no se queda con una configuracion
/// que la aplicacion no esta usando.
fn aplicar<R: Runtime>(app: &AppHandle<R>, ajustes: config::Config) -> Result<Vec<Fila>, String> {
    atajos::reaplicar(app, &ajustes)?;
    config::guardar(app, &ajustes)?;
    Ok(catalogo_de(&ajustes))
}
