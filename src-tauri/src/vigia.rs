//! Vigia del primer plano: recuerda cual fue la ultima ventana colocable.
//!
//! Sin esto, un atajo lanzado desde algo que roba el foco no hace nada. Pasa
//! con cualquier panel de botones, con una paleta flotante o con el propio
//! escritorio: para cuando llega la pulsacion, la ventana que el usuario tenia
//! delante ya no es la del primer plano, y lo que hay no se puede colocar.
//!
//! Medido con MiDeck: su panel tiene `WS_CAPTION` pero no `WS_THICKFRAME`, asi
//! que al pulsar una tecla se lleva el foco y el atajo se quedaba sin efecto.
//!
//! La solucion es la misma que usa MiDeck para seguir el foco: un gancho de
//! eventos del sistema que anota cada cambio de primer plano.

use std::sync::atomic::{AtomicIsize, Ordering};

use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook};
use windows::Win32::UI::WindowsAndMessaging::{
    CHILDID_SELF, EVENT_SYSTEM_FOREGROUND, OBJID_WINDOW, WINEVENT_OUTOFCONTEXT,
    WINEVENT_SKIPOWNPROCESS,
};

use crate::ventanas;

/// Handle de la ultima ventana colocable que estuvo en primer plano.
///
/// Se guarda como entero porque `HWND` no es `Send` y esto es un `static`.
/// Cero significa "todavia ninguna". Antes de usarlo siempre se revalida.
static ULTIMA: AtomicIsize = AtomicIsize::new(0);

/// Instala el gancho de cambios de primer plano.
///
/// Tiene que llamarse desde el hilo principal: `WINEVENT_OUTOFCONTEXT` entrega
/// los eventos por la cola de mensajes de ese hilo, y es el unico que la
/// bombea. Si falla, no es motivo para abortar: se pierde el respaldo, pero
/// los atajos siguen funcionando contra el primer plano.
pub fn iniciar() {
    // SAFETY: se pasa una funcion `extern "system"` con la firma que la API
    // espera, y ningun puntero propio.
    let gancho = unsafe {
        SetWinEventHook(
            EVENT_SYSTEM_FOREGROUND,
            EVENT_SYSTEM_FOREGROUND,
            None,
            Some(al_cambiar_el_primer_plano),
            0,
            0,
            // SKIPOWNPROCESS: la ventana de ajustes de WindowTiler tambien es
            // colocable, y sin esto abrirla la convertiria en el respaldo.
            WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
        )
    };

    if gancho.is_invalid() {
        eprintln!(
            "No se pudo vigilar el primer plano; los atajos solo actuaran sobre la ventana activa."
        );
    }
    // El gancho se deja instalado toda la vida del proceso y Windows lo libera
    // al terminar, asi que no hace falta guardar el handle para desengancharlo.
}

unsafe extern "system" fn al_cambiar_el_primer_plano(
    _gancho: HWINEVENTHOOK,
    evento: u32,
    hwnd: HWND,
    id_objeto: i32,
    id_hijo: i32,
    _hilo: u32,
    _marca_de_tiempo: u32,
) {
    // El mismo evento llega tambien para controles hijos; solo interesa la
    // ventana en si.
    if evento != EVENT_SYSTEM_FOREGROUND
        || id_objeto != OBJID_WINDOW.0
        || id_hijo != CHILDID_SELF as i32
    {
        return;
    }

    if ventanas::es_manejable(hwnd) {
        ULTIMA.store(ventanas::a_entero(hwnd), Ordering::Relaxed);
    }
}

/// Ultima ventana colocable conocida, si sigue existiendo y siendo colocable.
///
/// Se revalida en vez de confiar en lo guardado: entre que se anoto y ahora,
/// la ventana puede haberse cerrado, minimizado o perdido el marco.
pub fn ultima_manejable() -> Option<HWND> {
    let guardada = ULTIMA.load(Ordering::Relaxed);
    if guardada == 0 {
        return None;
    }

    let hwnd = ventanas::a_handle(guardada);
    if ventanas::sigue_viva(guardada) && ventanas::es_manejable(hwnd) {
        Some(hwnd)
    } else {
        None
    }
}
