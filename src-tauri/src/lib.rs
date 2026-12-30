//! WindowTiler: coloca la ventana activa en mitades, tercios, cuartos o pantalla
//! completa mediante atajos de teclado globales.
//!
//! El reparto de responsabilidades es deliberado: `geometria` calcula *donde* va
//! la ventana sin saber nada de Windows, y el resto de modulos se encargan de
//! hablar con Win32. Asi toda la aritmetica de reparto se puede probar con
//! `cargo test` sin abrir una sola ventana.

mod acciones;
mod atajos;
mod comandos;
mod geometria;
mod historial;
mod marco;
mod monitores;
mod ventanas;

use tauri::{Manager, WindowEvent};

/// Punto de entrada de la aplicacion.
pub fn run() {
    preparar_dpi();

    let mut app = tauri::Builder::default();

    // El plugin de instancia unica tiene que ir **primero**: si se registra
    // despues, el segundo proceso llega a arrancar su propia ventana antes de
    // que lo intercepten.
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    {
        app = app.plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            mostrar_ajustes(app);
        }));
    }

    app.plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            None,
        ))
        .invoke_handler(tauri::generate_handler![
            comandos::estado,
            comandos::catalogo
        ])
        .setup(|app| {
            atajos::registrar_en_arranque(app);
            Ok(())
        })
        .on_window_event(|ventana, evento| {
            // Cerrar la ventana de ajustes no cierra la aplicacion: los atajos
            // tienen que seguir funcionando. Se sale desde el menu de bandeja.
            if let WindowEvent::CloseRequested { api, .. } = evento {
                api.prevent_close();
                let _ = ventana.hide();
            }
        })
        .run(tauri::generate_context!())
        .expect("error al arrancar WindowTiler");
}

/// Muestra la ventana de ajustes y le da el foco.
fn mostrar_ajustes<R: tauri::Runtime>(app: &tauri::AppHandle<R>) {
    if let Some(ventana) = app.get_webview_window("main") {
        let _ = ventana.show();
        let _ = ventana.set_focus();
    }
}

/// Declara el proceso como Per-Monitor-Aware v2 antes de crear ninguna ventana.
///
/// Sin esto, en un escritorio con dos monitores de escalado distinto Windows
/// devuelve coordenadas virtualizadas: `GetMonitorInfoW` y `GetWindowRect`
/// mentirian en uno de los dos monitores y las ventanas quedarian desplazadas.
/// Tauri ya lo declara en su manifiesto, pero se refuerza aqui porque el
/// calculo de geometria depende por completo de ello.
fn preparar_dpi() {
    #[cfg(windows)]
    unsafe {
        use windows::Win32::UI::HiDpi::{
            DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext,
        };
        // Falla si el manifiesto ya fijo el modo, que es justamente lo que
        // queremos: en ese caso no hay nada que corregir.
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
}
