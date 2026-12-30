//! Descubrimiento de monitores y de su area util.
//!
//! Lo que interesa de un monitor no es su resolucion sino su `rcWork`: el
//! rectangulo que queda libre despues de descontar la barra de tareas y
//! cualquier otra barra acoplada. Colocar sobre `rcMonitor` taparia la barra.
//!
//! Todas las coordenadas son pixeles **fisicos** y pueden ser negativas: un
//! monitor a la izquierda del primario empieza en `x` negativa.

use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, HMONITOR, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow,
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
