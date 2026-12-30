//! Descubrimiento de monitores y de su area util.
//!
//! Lo que interesa de un monitor no es su resolucion sino su `rcWork`: el
//! rectangulo que queda libre despues de descontar la barra de tareas y
//! cualquier otra barra acoplada. Colocar sobre `rcMonitor` taparia la barra.
//!
//! Todas las coordenadas son pixeles **fisicos** y pueden ser negativas: un
//! monitor a la izquierda del primario empieza en `x` negativa.

use windows::Win32::Foundation::{BOOL, HWND, LPARAM, RECT, TRUE};
use windows::Win32::Graphics::Gdi::{
    EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITOR_DEFAULTTONEAREST, MONITORINFO,
    MonitorFromWindow,
};

use crate::geometria::Rect;
use crate::marco;

/// Monitor que contiene a una ventana, o el mas cercano si queda fuera de todos.
pub fn monitor_de(hwnd: HWND) -> HMONITOR {
    // SAFETY: la API acepta cualquier HWND y nunca desreferencia memoria nuestra.
    unsafe { MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST) }
}

/// Area util de un monitor: lo que queda tras descontar la barra de tareas.
pub fn area_trabajo(monitor: HMONITOR) -> Option<Rect> {
    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    // SAFETY: `cbSize` declara el tamano real de la estructura, que es lo unico
    // que la API necesita para rellenarla sin desbordar.
    let ok = unsafe { GetMonitorInfoW(monitor, &mut info) };
    if !ok.as_bool() {
        return None;
    }
    Some(marco::a_caja(info.rcWork))
}

/// Atajo para el caso habitual: area util del monitor donde vive la ventana.
pub fn area_trabajo_de(hwnd: HWND) -> Option<Rect> {
    area_trabajo(monitor_de(hwnd))
}

/// Areas utiles de todos los monitores, **ordenadas de izquierda a derecha**.
///
/// El orden importa porque es el que recorren "monitor siguiente" y "monitor
/// anterior", y tiene que coincidir con la disposicion fisica de las pantallas
/// sobre la mesa. Windows no garantiza ningun orden al enumerarlas.
pub fn todos() -> Vec<Rect> {
    let mut areas: Vec<Rect> = Vec::new();

    // SAFETY: se pasa un puntero a `areas`, que vive durante toda la llamada
    // porque `EnumDisplayMonitors` es sincrona: termina antes de retornar.
    unsafe {
        let _ = EnumDisplayMonitors(None, None, Some(acumular), LPARAM(&raw mut areas as isize));
    }

    // Por x y, en caso de empate (monitores apilados en vertical), por y.
    areas.sort_by_key(|a| (a.x, a.y));
    areas
}

/// Callback de `EnumDisplayMonitors`: anade el area util de cada monitor.
unsafe extern "system" fn acumular(
    monitor: HMONITOR,
    _dc: HDC,
    _rect: *mut RECT,
    datos: LPARAM,
) -> BOOL {
    // El `RECT` que entrega la API es el del monitor completo; hace falta el
    // area util, que solo da `GetMonitorInfoW`.
    if let Some(area) = area_trabajo(monitor) {
        // SAFETY: `datos` es el puntero que se paso en `todos`, y apunta a un
        // `Vec` vivo durante toda la enumeracion.
        let areas = unsafe { &mut *(datos.0 as *mut Vec<Rect>) };
        areas.push(area);
    }
    // TRUE para seguir enumerando el resto de monitores.
    TRUE
}

/// Indice del monitor cuya area util contiene a un punto de referencia.
///
/// Se busca por igualdad del area y no por coordenadas para evitar
/// ambiguedades: `area_trabajo_de` ya resolvio a que monitor pertenece la
/// ventana, y aqui solo hace falta situar ese area en la lista ordenada.
pub fn indice_de(areas: &[Rect], area: Rect) -> Option<usize> {
    areas.iter().position(|a| *a == area)
}
