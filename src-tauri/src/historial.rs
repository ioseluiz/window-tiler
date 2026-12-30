//! Memoria para deshacer.
//!
//! Guarda donde estaba una ventana **antes** de que WindowTiler la tocara por
//! primera vez, para poder devolverla ahi con un atajo.
//!
//! El punto sutil es cuando se guarda. No en cada accion: si fuera asi,
//! deshacer despues de encadenar tres atajos devolveria al penultimo sitio, no
//! al original. Se guarda solo cuando la ventana **no** esta donde la dejamos,
//! es decir, cuando empieza una secuencia nueva.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

use crate::geometria::Rect;
use crate::ventanas;

/// Estado de una ventana antes de la primera colocacion de una secuencia.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Original {
    pub rect: Rect,
    /// Si estaba maximizada, deshacer tiene que volver a maximizarla: dejarla
    /// con el rectangulo que ocupaba no es lo mismo, porque pierde el estado y
    /// deja de seguir a la barra de tareas.
    pub maximizada: bool,
}

/// A partir de cuantas entradas se barren las ventanas que ya no existen.
///
/// Un HWND de una ventana cerrada no se notifica: sin esta poda, el mapa
/// crecería durante toda la sesion.
const UMBRAL_DE_PODA: usize = 64;

static HISTORIAL: LazyLock<Mutex<HashMap<isize, Original>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

/// Registra el estado original de una ventana, pisando el anterior.
pub fn guardar(ventana: isize, original: Original) {
    let mut mapa = HISTORIAL
        .lock()
        .expect("el mutex del historial esta envenenado");
    if mapa.len() >= UMBRAL_DE_PODA {
        mapa.retain(|&handle, _| ventanas::sigue_viva(handle));
    }
    mapa.insert(ventana, original);
}

/// Recupera y consume el estado original de una ventana.
///
/// Se consume a proposito: deshacer dos veces seguidas no tiene un segundo
/// sitio al que volver, y dejar la entrada invitaria a creer que si.
pub fn recuperar(ventana: isize) -> Option<Original> {
    HISTORIAL
        .lock()
        .expect("el mutex del historial esta envenenado")
        .remove(&ventana)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn lo_guardado_se_recupera_una_sola_vez() {
        // Un handle que no existe: aqui solo se ejercita el mapa, nunca Win32.
        let ventana = 0x5EC0_1A5E;
        let original = Original {
            rect: Rect::nuevo(-1200, 300, 900, 700),
            maximizada: false,
        };

        guardar(ventana, original);
        assert_eq!(recuperar(ventana), Some(original));
        assert_eq!(
            recuperar(ventana),
            None,
            "deshacer dos veces no debe repetir el mismo salto"
        );
    }

    #[test]
    fn guardar_dos_veces_deja_solo_lo_ultimo() {
        let ventana = 0x0BAD_C0DE;
        let viejo = Original {
            rect: Rect::nuevo(0, 0, 100, 100),
            maximizada: true,
        };
        let nuevo = Original {
            rect: Rect::nuevo(50, 50, 200, 200),
            maximizada: false,
        };

        guardar(ventana, viejo);
        guardar(ventana, nuevo);
        assert_eq!(recuperar(ventana), Some(nuevo));
    }
}
