//! Manipulacion de ventanas ajenas: encontrarlas, descartar las que no procede
//! tocar, y colocarlas donde dice `geometria`.

use std::fmt;

use windows::Win32::Foundation::{ERROR_ACCESS_DENIED, HWND};
use windows::Win32::Graphics::Dwm::{DWMWA_CLOAKED, DwmGetWindowAttribute};
use windows::Win32::System::Threading::GetCurrentProcessId;
use windows::Win32::UI::WindowsAndMessaging::{
    GWL_EXSTYLE, GWL_STYLE, GetForegroundWindow, GetWindowLongPtrW, GetWindowPlacement,
    GetWindowThreadProcessId, IsWindow, IsWindowVisible, IsZoomed, SET_WINDOW_POS_FLAGS,
    SW_MAXIMIZE, SW_RESTORE, SW_SHOWMAXIMIZED, SW_SHOWMINIMIZED, SWP_ASYNCWINDOWPOS,
    SWP_NOACTIVATE, SWP_NOZORDER, SetWindowPos, ShowWindow, WINDOWPLACEMENT, WS_CAPTION,
    WS_EX_TOOLWINDOW, WS_THICKFRAME,
};

use crate::geometria::Rect;
use crate::marco;

/// Tolerancia al comparar lo pedido con lo conseguido.
///
/// No se exige igualdad exacta porque el redondeo de DWM y el ajuste al paso de
/// rejilla de algunas aplicaciones desvian el resultado un pixel sin que haya
/// nada que corregir.
const TOLERANCIA_PX: i32 = 2;

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    /// No habia ninguna ventana en primer plano.
    SinVentanaActiva,
    /// La ventana existe pero no es de las que se colocan: el escritorio, una
    /// barra de herramientas flotante, una ventana sin marco redimensionable.
    NoManejable,
    /// Windows denego la operacion. Pasa cuando la ventana pertenece a un
    /// proceso elevado y WindowTiler no lo esta: es UIPI, no un fallo.
    Elevada,
    /// La ventana no esta en ningun monitor conocido. Solo pasa si la
    /// pantalla se desconecta entre que se lee la ventana y se mide el area.
    SinMonitor,
    /// Cualquier otro fallo de Win32, con su codigo.
    Win32(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::SinVentanaActiva => write!(f, "no hay ninguna ventana activa"),
            Error::NoManejable => write!(f, "esta ventana no se puede colocar"),
            Error::Elevada => write!(
                f,
                "la ventana pertenece a un programa ejecutado como administrador"
            ),
            Error::SinMonitor => write!(f, "no se pudo determinar el monitor de la ventana"),
            Error::Win32(codigo) => write!(f, "Windows rechazo la operacion: {codigo}"),
        }
    }
}

/// Convierte un handle a entero, para poder guardarlo en un `static`.
///
/// `HWND` no es `Send`, y lo unico que se necesita de el entre llamadas es su
/// identidad. El entero no se usa nunca como puntero sin volver a pasar por
/// `a_handle`, y toda ventana se revalida con `sigue_viva` antes de tocarla.
pub fn a_entero(hwnd: HWND) -> isize {
    hwnd.0 as isize
}

pub fn a_handle(ventana: isize) -> HWND {
    HWND(ventana as *mut core::ffi::c_void)
}

/// Comprueba que un handle guardado sigue correspondiendo a una ventana real.
pub fn sigue_viva(ventana: isize) -> bool {
    // SAFETY: `IsWindow` esta hecha precisamente para validar handles dudosos;
    // acepta cualquier valor y devuelve falso si no es una ventana.
    unsafe { IsWindow(a_handle(ventana)) }.as_bool()
}

/// Rectangulo visible actual de una ventana.
pub fn rect_actual(hwnd: HWND) -> Option<Rect> {
    marco::rect_visible(hwnd).map(marco::a_caja)
}

/// Si la ventana esta maximizada ahora mismo.
pub fn esta_maximizada(hwnd: HWND) -> bool {
    // SAFETY: solo lee el estado de presentacion de la ventana.
    unsafe { IsZoomed(hwnd) }.as_bool()
}

/// Devuelve una ventana al estado maximizado.
pub fn maximizar_nativo(hwnd: HWND) {
    // SAFETY: solo cambia el estado de presentacion de la ventana.
    let _ = unsafe { ShowWindow(hwnd, SW_MAXIMIZE) };
}

/// Ventana sobre la que debe actuar el siguiente atajo.
///
/// Normalmente es la del primer plano. Cuando esa no sirve —el panel de un
/// lanzador que acaba de robar el foco, una paleta flotante, el escritorio— se
/// recurre a la ultima colocable que vio el vigia. Sin ese respaldo, pulsar
/// una tecla desde cualquier panel de botones no haria nada.
pub fn activa() -> Result<HWND, Error> {
    // SAFETY: no recibe punteros; devuelve un handle que se valida a renglon
    // seguido.
    let hwnd = unsafe { GetForegroundWindow() };

    if !hwnd.is_invalid() && es_manejable(hwnd) {
        return Ok(hwnd);
    }

    crate::vigia::ultima_manejable().ok_or(if hwnd.is_invalid() {
        Error::SinVentanaActiva
    } else {
        Error::NoManejable
    })
}

/// Decide si una ventana es candidata a colocarse.
///
/// Los descartes no son arbitrarios: una ventana oculta por DWM (`cloaked`) es
/// tipicamente una aplicacion UWP suspendida o una ventana de **otro escritorio
/// virtual**, y moverla la sacaria de donde el usuario cree que esta. Una
/// ventana sin `WS_THICKFRAME` no se puede redimensionar, y una `WS_EX_TOOLWINDOW`
/// es una paleta flotante, no un documento.
pub fn es_manejable(hwnd: HWND) -> bool {
    // SAFETY: todas estas funciones solo leen estado del gestor de ventanas.
    unsafe {
        if !IsWindow(hwnd).as_bool() || !IsWindowVisible(hwnd).as_bool() {
            return false;
        }

        let estilo = GetWindowLongPtrW(hwnd, GWL_STYLE) as u32;
        if estilo & WS_CAPTION.0 == 0 || estilo & WS_THICKFRAME.0 == 0 {
            return false;
        }

        let estilo_ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32;
        if estilo_ex & WS_EX_TOOLWINDOW.0 != 0 {
            return false;
        }
    }

    if es_nuestra(hwnd) {
        return false;
    }

    !esta_oculta_por_dwm(hwnd)
}

/// Si la ventana pertenece al propio WindowTiler.
///
/// La ventana de ajustes tiene marco y es redimensionable, asi que pasaria
/// todos los filtros anteriores: sin esta comprobacion, un atajo pulsado con
/// los ajustes delante colocaria los ajustes.
fn es_nuestra(hwnd: HWND) -> bool {
    let mut pid = 0u32;
    // SAFETY: `pid` es una pila propia del tamano que la API espera.
    unsafe { GetWindowThreadProcessId(hwnd, Some(&raw mut pid)) };
    // SAFETY: no recibe punteros.
    pid == unsafe { GetCurrentProcessId() }
}

fn esta_oculta_por_dwm(hwnd: HWND) -> bool {
    let mut oculta: u32 = 0;
    // SAFETY: se declara el tamano exacto del u32 que la API va a escribir.
    let resultado = unsafe {
        DwmGetWindowAttribute(
            hwnd,
            DWMWA_CLOAKED,
            (&raw mut oculta).cast(),
            size_of::<u32>() as u32,
        )
    };
    // Si DWM no sabe responder, se da por visible: es mejor intentar colocarla
    // que ignorar en silencio una ventana legitima.
    resultado.is_ok() && oculta != 0
}

/// Coloca la ventana de forma que su marco **visible** ocupe `destino`.
pub fn colocar(hwnd: HWND, destino: Rect) -> Result<(), Error> {
    restaurar_si_hace_falta(hwnd)?;
    aplicar(hwnd, destino)?;

    // Las aplicaciones Electron y Qt redimensionan de forma asincrona, y el
    // primer intento se mide contra un marco que todavia era el viejo. Un
    // segundo intento con el margen recien medido suele cuadrarlo.
    if !encaja(hwnd, destino) {
        aplicar(hwnd, destino)?;
    }

    // Si sigue sin encajar se acepta: la aplicacion tiene un tamano minimo o un
    // paso de rejilla propio y no va a ceder. Insistir seria un bucle.
    Ok(())
}

/// Una ventana maximizada o minimizada ignora `SetWindowPos` o queda en un
/// estado incoherente, asi que primero se la devuelve a tamano normal.
fn restaurar_si_hace_falta(hwnd: HWND) -> Result<(), Error> {
    let mut colocacion = WINDOWPLACEMENT {
        length: size_of::<WINDOWPLACEMENT>() as u32,
        ..Default::default()
    };
    // SAFETY: `length` declara el tamano real de la estructura.
    if unsafe { GetWindowPlacement(hwnd, &mut colocacion) }.is_err() {
        return Ok(());
    }

    if colocacion.showCmd == SW_SHOWMAXIMIZED.0 as u32
        || colocacion.showCmd == SW_SHOWMINIMIZED.0 as u32
    {
        // SAFETY: solo cambia el estado de presentacion de la ventana.
        let _ = unsafe { ShowWindow(hwnd, SW_RESTORE) };
    }
    Ok(())
}

fn aplicar(hwnd: HWND, destino: Rect) -> Result<(), Error> {
    let externo = marco::medir(hwnd).expandir(destino);

    // SWP_NOZORDER para no traer la ventana al frente ni enviarla atras,
    // SWP_NOACTIVATE para no robarle el foco a nadie, y SWP_ASYNCWINDOWPOS
    // para no quedarse colgado si la ventana destino no bombea mensajes.
    let banderas: SET_WINDOW_POS_FLAGS = SWP_NOZORDER | SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS;

    // SAFETY: no se pasan punteros; `None` como ventana de referencia es valido
    // porque SWP_NOZORDER hace que se ignore.
    let resultado = unsafe {
        SetWindowPos(
            hwnd,
            None,
            externo.x,
            externo.y,
            externo.ancho,
            externo.alto,
            banderas,
        )
    };

    resultado.map_err(|e| {
        if e.code() == ERROR_ACCESS_DENIED.to_hresult() {
            Error::Elevada
        } else {
            Error::Win32(e.code().0.to_string())
        }
    })
}

/// Comprueba si el marco visible acabo donde se pidio.
fn encaja(hwnd: HWND, destino: Rect) -> bool {
    let Some(visible) = marco::rect_visible(hwnd).map(marco::a_caja) else {
        // Sin medida fiable no se reintenta: repetir a ciegas puede empeorarlo.
        return true;
    };

    // Se comparan los cuatro bordes y no el origen mas el tamano: lo que delata
    // un fallo de colocacion es que un lado no llegue al borde de la pantalla,
    // y asi se ve directamente.
    (visible.x - destino.x).abs() <= TOLERANCIA_PX
        && (visible.y - destino.y).abs() <= TOLERANCIA_PX
        && (visible.derecha() - destino.derecha()).abs() <= TOLERANCIA_PX
        && (visible.abajo() - destino.abajo()).abs() <= TOLERANCIA_PX
}
