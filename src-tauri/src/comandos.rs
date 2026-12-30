//! Superficie IPC: todo lo que el frontend puede pedirle al backend.
//!
//! Se mantiene deliberadamente estrecha. La logica vive en los modulos de
//! dominio; aqui solo se traduce entre ellos y el puente de Tauri.

use serde::Serialize;
use tauri::{AppHandle, Runtime};
use tauri_plugin_autostart::ManagerExt;

use crate::acciones::TODAS;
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
    let ajustes = config::cargar(&app);
    let vigentes = atajos::tabla_de(&ajustes);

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
