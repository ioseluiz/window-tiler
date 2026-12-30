//! Superficie IPC: todo lo que el frontend puede pedirle al backend.
//!
//! Se mantiene deliberadamente estrecha. La logica vive en los modulos de
//! dominio; aqui solo se traduce entre ellos y el puente de Tauri.

use serde::Serialize;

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
