//! Icono de bandeja y su menu.
//!
//! La bandeja es la unica presencia permanente de la aplicacion: la ventana de
//! ajustes se abre y se cierra, pero los atajos siguen vivos mientras el icono
//! este ahi. Es tambien el unico sitio desde el que se sale de verdad.

use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, Runtime};
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_opener::OpenerExt;

use crate::config;

const ID_AJUSTES: &str = "ajustes";
const ID_EDITAR_CONFIG: &str = "editar_config";
const ID_AUTOARRANQUE: &str = "autoarranque";
const ID_SALIR: &str = "salir";

/// Crea el icono de bandeja con su menu.
pub fn crear<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<()> {
    let ajustes = MenuItem::with_id(app, ID_AJUSTES, "Ajustes", true, None::<&str>)?;

    // El estado real lo guarda el registro de Windows, no un archivo nuestro:
    // se consulta al plugin para que la marca no pueda mentir si alguien quita
    // la entrada de arranque por fuera.
    let autoarranque = CheckMenuItem::with_id(
        app,
        ID_AUTOARRANQUE,
        "Arrancar con Windows",
        true,
        app.autolaunch().is_enabled().unwrap_or(false),
        None::<&str>,
    )?;

    // Mientras no exista la reasignacion desde la interfaz, este es el camino
    // para cambiar una tecla: abre config.json en el editor del sistema.
    let editar = MenuItem::with_id(
        app,
        ID_EDITAR_CONFIG,
        "Editar atajos (config.json)",
        true,
        None::<&str>,
    )?;

    let salir = MenuItem::with_id(app, ID_SALIR, "Salir", true, None::<&str>)?;

    let menu = Menu::with_items(
        app,
        &[
            &ajustes,
            &editar,
            &PredefinedMenuItem::separator(app)?,
            &autoarranque,
            &PredefinedMenuItem::separator(app)?,
            &salir,
        ],
    )?;

    TrayIconBuilder::with_id("principal")
        .icon(
            app.default_window_icon()
                .expect("el icono va embebido en el binario")
                .clone(),
        )
        .tooltip("WindowTiler")
        .menu(&menu)
        // En Windows el clic izquierdo abre la ventana y el derecho el menu,
        // que es lo que hace el resto de iconos de la bandeja.
        .show_menu_on_left_click(false)
        .on_menu_event(move |app, evento| match evento.id().as_ref() {
            ID_AJUSTES => mostrar_ajustes(app),
            ID_EDITAR_CONFIG => abrir_config(app),
            ID_AUTOARRANQUE => alternar_autoarranque(app, &autoarranque),
            ID_SALIR => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|icono, evento| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = evento
            {
                mostrar_ajustes(icono.app_handle());
            }
        })
        .build(app)?;

    Ok(())
}

/// Muestra la ventana de ajustes y le da el foco.
pub fn mostrar_ajustes<R: Runtime>(app: &AppHandle<R>) {
    if let Some(ventana) = app.get_webview_window("main") {
        let _ = ventana.show();
        let _ = ventana.unminimize();
        let _ = ventana.set_focus();
    }
}

/// Abre `config.json` con el editor predeterminado, creandolo si hace falta.
fn abrir_config<R: Runtime>(app: &AppHandle<R>) {
    match config::asegurar_existe(app) {
        Ok(ruta) => {
            if let Err(e) = app.opener().open_path(ruta.to_string_lossy(), None::<&str>) {
                eprintln!("No se pudo abrir config.json: {e}");
            }
        }
        Err(e) => eprintln!("No se pudo preparar config.json: {e}"),
    }
}

/// Activa o desactiva el arranque con Windows.
///
/// La marca del menu se ajusta a lo que diga el registro **despues** de
/// intentar el cambio, no a lo que se pretendia: si la politica del equipo
/// impide escribir la clave, la casilla tiene que reflejarlo.
fn alternar_autoarranque<R: Runtime>(app: &AppHandle<R>, casilla: &CheckMenuItem<R>) {
    let gestor = app.autolaunch();
    let activo = gestor.is_enabled().unwrap_or(false);

    let resultado = if activo {
        gestor.disable()
    } else {
        gestor.enable()
    };

    if let Err(e) = resultado {
        eprintln!("No se pudo cambiar el arranque automatico: {e}");
    }

    let _ = casilla.set_checked(gestor.is_enabled().unwrap_or(false));
}
