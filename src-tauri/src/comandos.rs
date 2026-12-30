//! Superficie IPC: todo lo que el frontend puede pedirle al backend.
//!
//! Se mantiene deliberadamente estrecha. La logica vive en los modulos de
//! dominio; aqui solo se traduce entre ellos y el puente de Tauri.

use serde::Serialize;

use crate::acciones::TODAS;
use crate::atajos;

/// Lo que la pantalla de ajustes necesita saber al abrirse.
#[derive(Debug, Serialize)]
pub struct Estado {
    pub version: String,
}

#[tauri::command]
pub fn estado() -> Estado {
    Estado {
        // Se lee del manifiesto en vez de escribirla a mano, para que no pueda
        // quedar desincronizada con la version que se publica.
        version: env!("CARGO_PKG_VERSION").to_string(),
    }
}

/// Una fila de la tabla de atajos.
#[derive(Debug, Serialize)]
pub struct Fila {
    pub clave: &'static str,
    pub etiqueta: &'static str,
    pub atajo: String,
}

/// Catalogo completo de acciones con su atajo actual.
///
/// La tabla se arma en Rust y no en JavaScript para que no haya dos listas de
/// acciones que mantener en paralelo: el dia que se anada una, aparece sola.
#[tauri::command]
pub fn catalogo() -> Vec<Fila> {
    let tabla = atajos::tabla();

    TODAS
        .iter()
        .map(|accion| Fila {
            clave: accion.clave(),
            etiqueta: accion.etiqueta(),
            atajo: tabla
                .iter()
                .find(|(a, _)| a == accion)
                .map(|(_, atajo)| atajos::describir(atajo))
                .unwrap_or_else(|| "sin asignar".to_string()),
        })
        .collect()
}
