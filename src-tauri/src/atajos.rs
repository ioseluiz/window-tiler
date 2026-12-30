//! Registro de los atajos globales.
//!
//! Se usa `Ctrl`+`Alt` como modificador, igual que Rectangle usa `Control`+
//! `Option` en macOS. La alternativa, apropiarse de `Win`+flechas, exigiria un
//! hook de teclado de bajo nivel (`WH_KEYBOARD_LL`) porque el shell no cede
//! esas combinaciones a `RegisterHotKey`; se descarto por fragil y porque un
//! hook global de teclado es justo el patron que marca el antivirus corporativo.

use tauri::{AppHandle, Manager, Runtime};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

use crate::acciones::Accion;

/// Atajos por defecto. La reasignacion desde la interfaz llega en una fase
/// posterior; de momento esta tabla es la unica fuente.
fn tabla() -> Vec<(Accion, Shortcut)> {
    let ctrl_alt = Modifiers::CONTROL | Modifiers::ALT;
    vec![
        (
            Accion::Izquierda,
            Shortcut::new(Some(ctrl_alt), Code::ArrowLeft),
        ),
        (
            Accion::Derecha,
            Shortcut::new(Some(ctrl_alt), Code::ArrowRight),
        ),
        (
            Accion::Superior,
            Shortcut::new(Some(ctrl_alt), Code::ArrowUp),
        ),
        (
            Accion::Inferior,
            Shortcut::new(Some(ctrl_alt), Code::ArrowDown),
        ),
    ]
}

/// Registra todos los atajos por defecto.
///
/// Un atajo que Windows ya tiene tomado falla al registrarse. No se aborta el
/// arranque por eso: se deja constancia y los demas siguen funcionando, que es
/// preferible a una aplicacion que no arranca por un conflicto de teclas.
pub fn registrar<R: Runtime>(app: &AppHandle<R>) {
    for (accion, atajo) in tabla() {
        let resultado = app
            .global_shortcut()
            .on_shortcut(atajo, move |_app, _, evento| {
                // Solo al pulsar: sin esto la accion se ejecutaria dos veces, una
                // al bajar la tecla y otra al soltarla.
                if evento.state() != ShortcutState::Pressed {
                    return;
                }
                if let Err(e) = crate::acciones::ejecutar(accion) {
                    // Todavia no hay bandeja donde avisar; por ahora queda en el
                    // log, que es visible con `cargo tauri dev`.
                    eprintln!("[{}] {e}", accion.clave());
                }
            });

        if let Err(e) = resultado {
            eprintln!(
                "No se pudo registrar el atajo de {}: {e}. Probablemente Windows ya lo tiene asignado.",
                accion.clave()
            );
        }
    }
}

/// Conveniencia para el arranque: registra desde el `setup` de Tauri.
pub fn registrar_en_arranque<R: Runtime>(app: &tauri::App<R>) {
    registrar(app.app_handle());
}
