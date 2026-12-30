//! Compensacion de los bordes invisibles que Windows anade a las ventanas.
//!
//! Desde Vista, `GetWindowRect` devuelve el marco **incluyendo** un borde de
//! redimensionado transparente de unos 7 px a izquierda, derecha y abajo, y
//! `SetWindowPos` posiciona ese mismo marco externo. Si se le pasan las
//! coordenadas exactas del area de trabajo, lo que el usuario ve queda metido
//! hacia dentro y aparece un hueco alrededor de la ventana.
//!
//! `DwmGetWindowAttribute(DWMWA_EXTENDED_FRAME_BOUNDS)` devuelve en cambio el
//! rectangulo visible. La diferencia entre ambos es el margen a compensar.
//!
//! El margen no se cachea: cambia de una aplicacion a otra y tambien segun el
//! estado de la ventana, asi que se vuelve a medir en cada colocacion.

use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Dwm::{DWMWA_EXTENDED_FRAME_BOUNDS, DwmGetWindowAttribute};
use windows::Win32::UI::WindowsAndMessaging::GetWindowRect;

use crate::geometria::Rect as Caja;

/// Grosor del borde invisible en cada lado, en pixeles fisicos.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Margen {
    pub izquierda: i32,
    pub arriba: i32,
    pub derecha: i32,
    pub abajo: i32,
}

impl Margen {
    /// Expande un rectangulo *visible* deseado hasta el rectangulo *externo*
    /// que hay que pasarle a `SetWindowPos` para conseguirlo.
    pub fn expandir(&self, visible: Caja) -> Caja {
        Caja::nuevo(
            visible.x - self.izquierda,
            visible.y - self.arriba,
            visible.ancho + self.izquierda + self.derecha,
            visible.alto + self.arriba + self.abajo,
        )
    }
}

/// Mide el borde invisible de una ventana concreta.
///
/// Si DWM no responde (ventanas sin composicion, o un fallo del servicio) se
/// devuelve un margen de cero: la ventana quedara 7 px adentro, que es feo pero
/// correcto, en vez de desplazada por una correccion inventada.
pub fn medir(hwnd: HWND) -> Margen {
    let externo = match rect_externo(hwnd) {
        Some(r) => r,
        None => return Margen::default(),
    };
    let visible = match rect_visible(hwnd) {
        Some(r) => r,
        None => return Margen::default(),
    };

    Margen {
        izquierda: visible.left - externo.left,
        arriba: visible.top - externo.top,
        derecha: externo.right - visible.right,
        abajo: externo.bottom - visible.bottom,
    }
}

/// Marco externo, bordes invisibles incluidos.
pub fn rect_externo(hwnd: HWND) -> Option<RECT> {
    let mut r = RECT::default();
    // SAFETY: `hwnd` lo valida quien llama con `IsWindow` antes de llegar aqui,
    // y `r` es una pila propia del tamano que espera la API.
    unsafe { GetWindowRect(hwnd, &mut r) }.ok()?;
    Some(r)
}

/// Marco visible segun DWM, que es lo que el usuario percibe como la ventana.
pub fn rect_visible(hwnd: HWND) -> Option<RECT> {
    let mut r = RECT::default();
    // SAFETY: se pasa el tamano exacto del RECT que la API va a rellenar.
    let resultado = unsafe {
        DwmGetWindowAttribute(
            hwnd,
            DWMWA_EXTENDED_FRAME_BOUNDS,
            (&raw mut r).cast(),
            size_of::<RECT>() as u32,
        )
    };
    resultado.ok()?;
    Some(r)
}

/// Convierte un `RECT` de Win32 (bordes) al `Rect` del dominio (origen y tamano).
pub fn a_caja(r: RECT) -> Caja {
    Caja::nuevo(r.left, r.top, r.right - r.left, r.bottom - r.top)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn expandir_devuelve_el_marco_externo_que_deja_lo_visible_en_su_sitio() {
        // El caso tipico de Windows 10/11: 7 px a los lados y abajo, 0 arriba.
        let margen = Margen {
            izquierda: 7,
            arriba: 0,
            derecha: 7,
            abajo: 7,
        };
        let visible = Caja::nuevo(0, 0, 960, 1152);
        let externo = margen.expandir(visible);

        assert_eq!(externo.x, -7);
        assert_eq!(externo.y, 0);
        assert_eq!(externo.ancho, 974);
        assert_eq!(externo.alto, 1159);

        // Lo que importa: al descontar el margen se recupera lo pedido.
        assert_eq!(externo.x + margen.izquierda, visible.x);
        assert_eq!(externo.derecha() - margen.derecha, visible.derecha());
        assert_eq!(externo.abajo() - margen.abajo, visible.abajo());
    }

    #[test]
    fn un_margen_cero_deja_el_rectangulo_intacto() {
        let visible = Caja::nuevo(-1440, 0, 1440, 2512);
        assert_eq!(Margen::default().expandir(visible), visible);
    }
}
