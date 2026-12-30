//! Catalogo de acciones y despacho.
//!
//! Une las tres piezas: `ventanas` dice sobre que se actua, `monitores` dice
//! cuanto espacio hay, y `geometria` decide el rectangulo. Aqui solo vive la
//! memoria del ciclo, que es lo unico con estado de todo el recorrido.

use std::sync::Mutex;

use crate::geometria::{Mitad, Rect, mitad};
use crate::{monitores, ventanas};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Accion {
    Izquierda,
    Derecha,
    Superior,
    Inferior,
}

impl Accion {
    fn como_mitad(self) -> Mitad {
        match self {
            Accion::Izquierda => Mitad::Izquierda,
            Accion::Derecha => Mitad::Derecha,
            Accion::Superior => Mitad::Superior,
            Accion::Inferior => Mitad::Inferior,
        }
    }

    /// Identificador estable que usa la configuracion para referirse a la
    /// accion sin depender del orden del enum.
    pub fn clave(self) -> &'static str {
        match self {
            Accion::Izquierda => "mitad_izquierda",
            Accion::Derecha => "mitad_derecha",
            Accion::Superior => "mitad_superior",
            Accion::Inferior => "mitad_inferior",
        }
    }
}

/// Lo ultimo que se hizo, para saber si el siguiente atajo continua un ciclo.
struct Ultima {
    /// Se guarda el handle como entero porque `HWND` no es `Send` y esto vive
    /// en un `static`. Solo se usa para comparar identidad, nunca para llamar.
    ventana: isize,
    accion: Accion,
    aplicado: Rect,
    paso: usize,
}

static ULTIMA: Mutex<Option<Ultima>> = Mutex::new(None);

/// Ejecuta una accion sobre la ventana en primer plano.
pub fn ejecutar(accion: Accion) -> Result<(), ventanas::Error> {
    let hwnd = ventanas::activa()?;
    let area = monitores::area_trabajo_de(hwnd).ok_or(ventanas::Error::SinMonitor)?;

    let paso = paso_del_ciclo(hwnd.0 as isize, accion);
    let destino = mitad(area, accion.como_mitad(), paso);

    ventanas::colocar(hwnd, destino)?;
    recordar(hwnd.0 as isize, accion, destino, paso);
    Ok(())
}

/// Decide si este atajo continua el ciclo anterior o lo reinicia.
///
/// La condicion es que sea la misma ventana, la misma accion, y que la ventana
/// **siga donde la dejamos**. No hay ventana temporal a proposito: si el
/// usuario vuelve a una ventana diez minutos despues y no la ha tocado, seguir
/// el ciclo es lo que espera. Un temporizador solo sorprenderia.
fn paso_del_ciclo(ventana: isize, accion: Accion) -> usize {
    let guarda = ULTIMA.lock().expect("el mutex del ciclo esta envenenado");
    let Some(ultima) = guarda.as_ref() else {
        return 0;
    };

    if ultima.ventana != ventana || ultima.accion != accion {
        return 0;
    }

    // Si alguien movio la ventana por su cuenta, el ciclo ya no tiene sentido.
    match ventana_sigue_en(ventana, ultima.aplicado) {
        true => ultima.paso + 1,
        false => 0,
    }
}

fn ventana_sigue_en(ventana: isize, esperado: Rect) -> bool {
    use windows::Win32::Foundation::HWND;

    let hwnd = HWND(ventana as *mut core::ffi::c_void);
    let Some(actual) = crate::marco::rect_visible(hwnd).map(crate::marco::a_caja) else {
        return false;
    };

    const TOLERANCIA: i32 = 2;
    (actual.x - esperado.x).abs() <= TOLERANCIA
        && (actual.y - esperado.y).abs() <= TOLERANCIA
        && (actual.ancho - esperado.ancho).abs() <= TOLERANCIA
        && (actual.alto - esperado.alto).abs() <= TOLERANCIA
}

fn recordar(ventana: isize, accion: Accion, aplicado: Rect, paso: usize) {
    let mut guarda = ULTIMA.lock().expect("el mutex del ciclo esta envenenado");
    *guarda = Some(Ultima {
        ventana,
        accion,
        aplicado,
        paso,
    });
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn cada_accion_tiene_una_clave_distinta() {
        let acciones = [
            Accion::Izquierda,
            Accion::Derecha,
            Accion::Superior,
            Accion::Inferior,
        ];
        let mut claves: Vec<&str> = acciones.iter().map(|a| a.clave()).collect();
        claves.sort_unstable();
        let total = claves.len();
        claves.dedup();
        assert_eq!(claves.len(), total, "hay dos acciones con la misma clave");
    }
}
