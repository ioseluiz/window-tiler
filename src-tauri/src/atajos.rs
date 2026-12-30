//! Registro de los atajos globales.
//!
//! Se usa `Ctrl`+`Alt` como modificador, igual que Rectangle usa `Control`+
//! `Option` en macOS. La alternativa, apropiarse de `Win`+flechas, exigiria un
//! hook de teclado de bajo nivel (`WH_KEYBOARD_LL`) porque el shell no cede
//! esas combinaciones a `RegisterHotKey`; se descarto por fragil y porque un
//! hook global de teclado es justo el patron que marca el antivirus corporativo.
//!
//! Tambien se evita `Ctrl`+`Win`+flechas, que Windows usa para cambiar de
//! escritorio virtual.

use std::str::FromStr;

use tauri::{AppHandle, Manager, Runtime};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

use crate::acciones::Accion;
use crate::config::Config;

/// Atajos en vigor: los de fabrica, con las reasignaciones del usuario encima.
///
/// Un atajo del archivo que no se entienda se ignora y se deja el de fabrica.
/// Es preferible a quedarse sin esa accion: el archivo se edita a mano y una
/// errata no deberia desactivar nada en silencio.
pub fn tabla_de(config: &Config) -> Vec<(Accion, Shortcut)> {
    tabla()
        .into_iter()
        .map(|(accion, por_defecto)| {
            let elegido = config
                .atajos
                .get(accion.clave())
                .and_then(|texto| match Shortcut::from_str(texto) {
                    Ok(atajo) => Some(atajo),
                    Err(e) => {
                        eprintln!(
                            "El atajo \"{texto}\" de {} no se entiende ({e}); se usa el de fabrica.",
                            accion.clave()
                        );
                        None
                    }
                })
                .unwrap_or(por_defecto);
            (accion, elegido)
        })
        .collect()
}

/// Atajos de fabrica, emparejados con su accion.
pub fn tabla() -> Vec<(Accion, Shortcut)> {
    let ctrl_alt = Modifiers::CONTROL | Modifiers::ALT;
    let ctrl_alt_shift = Modifiers::CONTROL | Modifiers::ALT | Modifiers::SHIFT;

    let a = |m, c| Shortcut::new(Some(m), c);

    vec![
        // Mitades. Repetir el atajo recorre 1/2, 1/3 y 2/3.
        (Accion::Izquierda, a(ctrl_alt, Code::ArrowLeft)),
        (Accion::Derecha, a(ctrl_alt, Code::ArrowRight)),
        (Accion::Superior, a(ctrl_alt, Code::ArrowUp)),
        (Accion::Inferior, a(ctrl_alt, Code::ArrowDown)),
        // Esquinas en U-I-J-K: forman un cuadrado en el teclado que se
        // corresponde con las cuatro esquinas de la pantalla.
        (Accion::EsquinaSupIzq, a(ctrl_alt, Code::KeyU)),
        (Accion::EsquinaSupDer, a(ctrl_alt, Code::KeyI)),
        (Accion::EsquinaInfIzq, a(ctrl_alt, Code::KeyJ)),
        (Accion::EsquinaInfDer, a(ctrl_alt, Code::KeyK)),
        // Tercios en D-F-G, tres teclas contiguas de la fila central.
        (Accion::TercioPrimero, a(ctrl_alt, Code::KeyD)),
        (Accion::TercioCentral, a(ctrl_alt, Code::KeyF)),
        (Accion::TercioUltimo, a(ctrl_alt, Code::KeyG)),
        (Accion::DosTerciosPrimeros, a(ctrl_alt, Code::KeyE)),
        (Accion::DosTerciosUltimos, a(ctrl_alt, Code::KeyT)),
        // Pantalla completa y variantes.
        (Accion::Maximizar, a(ctrl_alt, Code::Enter)),
        (Accion::CasiMaximizar, a(ctrl_alt_shift, Code::Enter)),
        (Accion::MaximizarAltura, a(ctrl_alt_shift, Code::ArrowUp)),
        (Accion::Centrar, a(ctrl_alt, Code::KeyC)),
        // Mover de pantalla: las mismas flechas que las mitades, con Mayus.
        // Se descarto Ctrl+Win+flechas, que Windows usa para los escritorios
        // virtuales, y Ctrl+Alt+Win+flechas, que no hay dedos para eso.
        (
            Accion::MonitorSiguiente,
            a(ctrl_alt_shift, Code::ArrowRight),
        ),
        (Accion::MonitorAnterior, a(ctrl_alt_shift, Code::ArrowLeft)),
        (Accion::Restaurar, a(ctrl_alt, Code::Backspace)),
    ]
}

/// Describe un atajo tal y como se lee en el teclado.
///
/// No se usa el `Display` de `Shortcut` porque devuelve nombres de codigo
/// (`ArrowLeft`, `KeyU`), que no es lo que nadie espera ver en una tabla.
pub fn describir(atajo: &Shortcut) -> String {
    let mut partes: Vec<&str> = Vec::with_capacity(4);
    if atajo.mods.contains(Modifiers::CONTROL) {
        partes.push("Ctrl");
    }
    if atajo.mods.contains(Modifiers::ALT) {
        partes.push("Alt");
    }
    if atajo.mods.contains(Modifiers::SHIFT) {
        partes.push("Mayus");
    }
    if atajo.mods.contains(Modifiers::META) {
        partes.push("Win");
    }

    let tecla = nombre_de_tecla(atajo.key);
    partes.push(&tecla);
    partes.join("+")
}

fn nombre_de_tecla(code: Code) -> String {
    match code {
        Code::ArrowLeft => "Izquierda".into(),
        Code::ArrowRight => "Derecha".into(),
        Code::ArrowUp => "Arriba".into(),
        Code::ArrowDown => "Abajo".into(),
        Code::Enter => "Entrar".into(),
        Code::Backspace => "Retroceso".into(),
        Code::Space => "Espacio".into(),
        // El resto son teclas de letra o numero: `KeyU` se lee como `U`.
        otra => {
            let texto = format!("{otra:?}");
            texto
                .strip_prefix("Key")
                .or_else(|| texto.strip_prefix("Digit"))
                .unwrap_or(&texto)
                .to_string()
        }
    }
}

/// Registra todos los atajos por defecto.
///
/// Un atajo que Windows ya tiene tomado falla al registrarse. No se aborta el
/// arranque por eso: se deja constancia y los demas siguen funcionando, que es
/// preferible a una aplicacion que no arranca por un conflicto de teclas.
pub fn registrar<R: Runtime>(app: &AppHandle<R>, config: &Config) {
    for (accion, atajo) in tabla_de(config) {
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
pub fn registrar_en_arranque<R: Runtime>(app: &tauri::App<R>, config: &Config) {
    registrar(app.app_handle(), config);
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::acciones::TODAS;

    #[test]
    fn toda_accion_tiene_atajo_y_ninguno_se_repite() {
        let tabla = tabla();
        assert_eq!(tabla.len(), TODAS.len(), "hay acciones sin atajo");

        for accion in TODAS {
            assert!(
                tabla.iter().any(|(a, _)| *a == accion),
                "{} no tiene atajo",
                accion.clave()
            );
        }

        // Dos acciones con el mismo atajo serian un conflicto silencioso: la
        // segunda no se registraria y nadie se enteraria.
        for (i, (accion_i, atajo_i)) in tabla.iter().enumerate() {
            for (accion_j, atajo_j) in tabla.iter().skip(i + 1) {
                assert_ne!(
                    atajo_i,
                    atajo_j,
                    "{} y {} comparten atajo",
                    accion_i.clave(),
                    accion_j.clave()
                );
            }
        }
    }
}
