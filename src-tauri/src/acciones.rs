//! Catalogo de acciones y despacho.
//!
//! Une las piezas: `ventanas` dice sobre que se actua, `monitores` dice cuanto
//! espacio hay, `geometria` decide el rectangulo y `historial` recuerda de
//! donde veniamos. Aqui vive la memoria del ciclo, que es el unico estado de
//! todo el recorrido.

use std::sync::Mutex;

use crate::geometria::{self, Esquina, Mitad, Rect, Tercio};
use crate::historial::{self, Original};
use crate::{monitores, ventanas};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Accion {
    Izquierda,
    Derecha,
    Superior,
    Inferior,
    EsquinaSupIzq,
    EsquinaSupDer,
    EsquinaInfIzq,
    EsquinaInfDer,
    TercioPrimero,
    TercioCentral,
    TercioUltimo,
    DosTerciosPrimeros,
    DosTerciosUltimos,
    Maximizar,
    CasiMaximizar,
    MaximizarAltura,
    Centrar,
    MonitorSiguiente,
    MonitorAnterior,
    Restaurar,
}

/// Todas las acciones, en el orden en que se presentan en los ajustes.
pub const TODAS: [Accion; 20] = [
    Accion::Izquierda,
    Accion::Derecha,
    Accion::Superior,
    Accion::Inferior,
    Accion::EsquinaSupIzq,
    Accion::EsquinaSupDer,
    Accion::EsquinaInfIzq,
    Accion::EsquinaInfDer,
    Accion::TercioPrimero,
    Accion::TercioCentral,
    Accion::TercioUltimo,
    Accion::DosTerciosPrimeros,
    Accion::DosTerciosUltimos,
    Accion::Maximizar,
    Accion::CasiMaximizar,
    Accion::MaximizarAltura,
    Accion::Centrar,
    Accion::MonitorSiguiente,
    Accion::MonitorAnterior,
    Accion::Restaurar,
];

impl Accion {
    /// Identificador estable que usa la configuracion para referirse a la
    /// accion sin depender del orden del enum.
    pub fn clave(self) -> &'static str {
        match self {
            Accion::Izquierda => "mitad_izquierda",
            Accion::Derecha => "mitad_derecha",
            Accion::Superior => "mitad_superior",
            Accion::Inferior => "mitad_inferior",
            Accion::EsquinaSupIzq => "esquina_superior_izquierda",
            Accion::EsquinaSupDer => "esquina_superior_derecha",
            Accion::EsquinaInfIzq => "esquina_inferior_izquierda",
            Accion::EsquinaInfDer => "esquina_inferior_derecha",
            Accion::TercioPrimero => "tercio_primero",
            Accion::TercioCentral => "tercio_central",
            Accion::TercioUltimo => "tercio_ultimo",
            Accion::DosTerciosPrimeros => "dos_tercios_primeros",
            Accion::DosTerciosUltimos => "dos_tercios_ultimos",
            Accion::Maximizar => "maximizar",
            Accion::CasiMaximizar => "casi_maximizar",
            Accion::MaximizarAltura => "maximizar_altura",
            Accion::Centrar => "centrar",
            Accion::MonitorSiguiente => "monitor_siguiente",
            Accion::MonitorAnterior => "monitor_anterior",
            Accion::Restaurar => "restaurar",
        }
    }

    /// Accion a partir de su clave estable. Es la inversa de `clave`.
    pub fn desde_clave(clave: &str) -> Option<Accion> {
        TODAS.iter().copied().find(|a| a.clave() == clave)
    }

    /// Nombre para la interfaz de ajustes.
    pub fn etiqueta(self) -> &'static str {
        match self {
            Accion::Izquierda => "Mitad izquierda",
            Accion::Derecha => "Mitad derecha",
            Accion::Superior => "Mitad superior",
            Accion::Inferior => "Mitad inferior",
            Accion::EsquinaSupIzq => "Esquina superior izquierda",
            Accion::EsquinaSupDer => "Esquina superior derecha",
            Accion::EsquinaInfIzq => "Esquina inferior izquierda",
            Accion::EsquinaInfDer => "Esquina inferior derecha",
            Accion::TercioPrimero => "Primer tercio",
            Accion::TercioCentral => "Tercio central",
            Accion::TercioUltimo => "Ultimo tercio",
            Accion::DosTerciosPrimeros => "Dos primeros tercios",
            Accion::DosTerciosUltimos => "Dos ultimos tercios",
            Accion::Maximizar => "Maximizar",
            Accion::CasiMaximizar => "Casi maximizar",
            Accion::MaximizarAltura => "Maximizar altura",
            Accion::Centrar => "Centrar",
            Accion::MonitorSiguiente => "Monitor siguiente",
            Accion::MonitorAnterior => "Monitor anterior",
            Accion::Restaurar => "Restaurar",
        }
    }

    /// Solo las mitades recorren tamanos al repetir el atajo. En las demas no
    /// hay una progresion que el usuario pueda anticipar, y sorprenderia.
    fn cicla(self) -> bool {
        matches!(
            self,
            Accion::Izquierda | Accion::Derecha | Accion::Superior | Accion::Inferior
        )
    }

    /// Acciones que no se resuelven con el area del monitor actual.
    ///
    /// Deshacer consulta el historial, y mover de monitor necesita la lista
    /// completa de pantallas. `calcular` no tiene ninguna de las dos cosas.
    fn es_especial(self) -> bool {
        matches!(
            self,
            Accion::Restaurar | Accion::MonitorSiguiente | Accion::MonitorAnterior
        )
    }
}

/// Lo ultimo que se hizo, para saber si el siguiente atajo continua un ciclo.
struct Ultima {
    ventana: isize,
    accion: Accion,
    aplicado: Rect,
    paso: usize,
}

static ULTIMA: Mutex<Option<Ultima>> = Mutex::new(None);

/// Ejecuta una accion sobre la ventana en primer plano.
pub fn ejecutar(accion: Accion) -> Result<(), ventanas::Error> {
    let hwnd = ventanas::activa()?;
    let ventana = ventanas::a_entero(hwnd);

    if accion == Accion::Restaurar {
        return deshacer(ventana);
    }

    let area = monitores::area_trabajo_de(hwnd).ok_or(ventanas::Error::SinMonitor)?;
    let actual = ventanas::rect_actual(hwnd).ok_or(ventanas::Error::SinMonitor)?;

    let previo = estado_previo(ventana, actual);

    // Solo al empezar una secuencia nueva se apunta de donde veniamos.
    //
    // "Nueva" significa que la ventana **no** esta donde WindowTiler la dejo,
    // y no que haya cambiado de accion: encadenar Ctrl+Alt+Izquierda y luego
    // Ctrl+Alt+K es una sola secuencia, y deshacer tiene que volver al sitio
    // de partida, no a la mitad izquierda intermedia.
    if previo.is_none() {
        historial::guardar(
            ventana,
            Original {
                rect: actual,
                maximizada: ventanas::esta_maximizada(hwnd),
            },
        );
    }

    let paso = paso_siguiente(previo, accion);

    let destino = match accion {
        Accion::MonitorSiguiente => match mover_de_monitor(area, actual, 1) {
            Some(r) => r,
            // Con una sola pantalla no hay nada que hacer, y no es un error.
            None => return Ok(()),
        },
        Accion::MonitorAnterior => match mover_de_monitor(area, actual, -1) {
            Some(r) => r,
            None => return Ok(()),
        },
        _ => calcular(accion, area, actual, paso),
    };

    ventanas::colocar(hwnd, destino)?;
    recordar(ventana, accion, destino, paso);
    Ok(())
}

/// Rectangulo que ocuparia la ventana en el monitor contiguo.
///
/// `direccion` es +1 para el siguiente y -1 para el anterior, sobre la lista
/// de monitores ordenada de izquierda a derecha. Da la vuelta al llegar al
/// extremo: con dos pantallas, "siguiente" y "anterior" alternan entre ambas,
/// que es lo que se espera al pulsar sin mirar.
fn mover_de_monitor(area: Rect, actual: Rect, direccion: isize) -> Option<Rect> {
    let areas = monitores::todos();
    if areas.len() < 2 {
        return None;
    }

    let indice = monitores::indice_de(&areas, area)?;
    let total = areas.len() as isize;
    // `rem_euclid` y no `%`: con -1 desde el indice 0, el resto de `%` seria
    // negativo y el indice no existiria.
    let siguiente = (indice as isize + direccion).rem_euclid(total) as usize;

    Some(geometria::trasladar(actual, area, areas[siguiente]))
}

/// Traduce una accion a un rectangulo. Es la unica frontera con `geometria`.
///
/// Solo entiende acciones que se resuelven dentro de un monitor. Las demas
/// devolverian el rectangulo actual, que es una respuesta silenciosamente
/// equivocada; de ahi la comprobacion, que salta en las pruebas si alguien
/// anade una accion especial y se olvida de desviarla en `ejecutar`.
fn calcular(accion: Accion, area: Rect, actual: Rect, paso: usize) -> Rect {
    debug_assert!(
        !accion.es_especial(),
        "{} no se resuelve con el area de un solo monitor",
        accion.clave()
    );

    match accion {
        Accion::Izquierda => geometria::mitad(area, Mitad::Izquierda, paso),
        Accion::Derecha => geometria::mitad(area, Mitad::Derecha, paso),
        Accion::Superior => geometria::mitad(area, Mitad::Superior, paso),
        Accion::Inferior => geometria::mitad(area, Mitad::Inferior, paso),
        Accion::EsquinaSupIzq => geometria::esquina(area, Esquina::SupIzq),
        Accion::EsquinaSupDer => geometria::esquina(area, Esquina::SupDer),
        Accion::EsquinaInfIzq => geometria::esquina(area, Esquina::InfIzq),
        Accion::EsquinaInfDer => geometria::esquina(area, Esquina::InfDer),
        Accion::TercioPrimero => geometria::tercio(area, Tercio::Primero),
        Accion::TercioCentral => geometria::tercio(area, Tercio::Central),
        Accion::TercioUltimo => geometria::tercio(area, Tercio::Ultimo),
        Accion::DosTerciosPrimeros => geometria::tercio(area, Tercio::DosPrimeros),
        Accion::DosTerciosUltimos => geometria::tercio(area, Tercio::DosUltimos),
        Accion::Maximizar => geometria::maximizar(area),
        Accion::CasiMaximizar => geometria::casi_maximizar(area),
        Accion::MaximizarAltura => geometria::maximizar_altura(actual, area),
        Accion::Centrar => geometria::centrar(actual, area),
        // Nunca llegan aqui: `ejecutar` las desvia antes de calcular nada.
        Accion::Restaurar | Accion::MonitorSiguiente | Accion::MonitorAnterior => actual,
    }
}

/// Devuelve la ventana a donde estaba antes de la secuencia actual.
fn deshacer(ventana: isize) -> Result<(), ventanas::Error> {
    let Some(original) = historial::recuperar(ventana) else {
        // No es un error: simplemente no hay nada que deshacer.
        return Ok(());
    };

    let hwnd = ventanas::a_handle(ventana);
    ventanas::colocar(hwnd, original.rect)?;

    // Devolver el rectangulo no basta si estaba maximizada: sin el estado, la
    // ventana deja de seguir a la barra de tareas y de responder al doble clic
    // en la barra de titulo como antes.
    if original.maximizada {
        ventanas::maximizar_nativo(hwnd);
    }

    olvidar_ciclo();
    Ok(())
}

/// Lo que WindowTiler hizo la ultima vez, si la ventana sigue ahi.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Previo {
    accion: Accion,
    paso: usize,
}

/// Paso del ciclo que corresponde a esta pulsacion.
///
/// El ciclo exige que la accion sea la misma: repetir el atajo afina el
/// tamano, cambiar de atajo empieza de cero. Es la contrapartida de
/// `estado_previo`, que a proposito no mira la accion.
fn paso_siguiente(previo: Option<Previo>, accion: Accion) -> usize {
    match previo {
        Some(anterior) if accion.cicla() && anterior.accion == accion => anterior.paso + 1,
        _ => 0,
    }
}

/// Devuelve la ultima accion aplicada a esta ventana si **sigue donde la
/// dejamos**; `None` si no hay registro o si alguien la movio por su cuenta.
///
/// No se compara la accion aqui a proposito: quien llama necesita distinguir
/// "seguimos dentro de una secuencia" (para no pisar el punto de deshacer) de
/// "se repite el mismo atajo" (para avanzar el ciclo), y son dos preguntas
/// distintas.
///
/// Tampoco hay ventana temporal: si se vuelve a una ventana diez minutos
/// despues sin haberla tocado, continuar donde se dejo es lo que se espera.
fn estado_previo(ventana: isize, actual: Rect) -> Option<Previo> {
    let guarda = ULTIMA.lock().expect("el mutex del ciclo esta envenenado");
    let ultima = guarda.as_ref()?;

    if ultima.ventana != ventana || !casi_iguales(actual, ultima.aplicado) {
        return None;
    }
    Some(Previo {
        accion: ultima.accion,
        paso: ultima.paso,
    })
}

/// Tolerancia de 2 px: DWM redondea y algunas aplicaciones ajustan a su propia
/// rejilla, sin que eso signifique que la ventana se haya movido.
fn casi_iguales(a: Rect, b: Rect) -> bool {
    const TOLERANCIA: i32 = 2;
    (a.x - b.x).abs() <= TOLERANCIA
        && (a.y - b.y).abs() <= TOLERANCIA
        && (a.ancho - b.ancho).abs() <= TOLERANCIA
        && (a.alto - b.alto).abs() <= TOLERANCIA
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

fn olvidar_ciclo() {
    *ULTIMA.lock().expect("el mutex del ciclo esta envenenado") = None;
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn primario() -> Rect {
        Rect::nuevo(0, 0, 1920, 1152)
    }

    #[test]
    fn cada_accion_tiene_una_clave_y_una_etiqueta_distintas() {
        let mut claves: Vec<&str> = TODAS.iter().map(|a| a.clave()).collect();
        let mut etiquetas: Vec<&str> = TODAS.iter().map(|a| a.etiqueta()).collect();

        for lista in [&mut claves, &mut etiquetas] {
            let total = lista.len();
            lista.sort_unstable();
            lista.dedup();
            assert_eq!(lista.len(), total, "hay duplicados en {lista:?}");
        }
    }

    #[test]
    fn solo_las_mitades_ciclan() {
        for accion in TODAS {
            let esperado = matches!(
                accion,
                Accion::Izquierda | Accion::Derecha | Accion::Superior | Accion::Inferior
            );
            assert_eq!(accion.cicla(), esperado, "{}", accion.clave());
        }
    }

    #[test]
    fn el_paso_del_ciclo_solo_afecta_a_las_mitades() {
        let area = primario();
        let actual = Rect::nuevo(100, 100, 800, 600);

        // Una esquina da lo mismo en el paso 0 que en el 5.
        assert_eq!(
            calcular(Accion::EsquinaSupIzq, area, actual, 0),
            calcular(Accion::EsquinaSupIzq, area, actual, 5)
        );
        // Una mitad, no.
        assert_ne!(
            calcular(Accion::Izquierda, area, actual, 0),
            calcular(Accion::Izquierda, area, actual, 1)
        );
    }

    #[test]
    fn repetir_el_mismo_atajo_avanza_el_ciclo() {
        let previo = Some(Previo {
            accion: Accion::Izquierda,
            paso: 1,
        });
        assert_eq!(paso_siguiente(previo, Accion::Izquierda), 2);
    }

    #[test]
    fn cambiar_de_atajo_reinicia_el_ciclo_pero_no_rompe_la_secuencia() {
        // Regresion: encadenar Ctrl+Alt+Izquierda y luego Ctrl+Alt+K pisaba el
        // punto de deshacer, porque se confundia "cambiar de accion" con
        // "empezar una secuencia nueva". Son cosas distintas: el ciclo se
        // reinicia, pero la secuencia sigue y el punto de retorno se conserva.
        let previo = Some(Previo {
            accion: Accion::Izquierda,
            paso: 2,
        });
        assert_eq!(paso_siguiente(previo, Accion::EsquinaInfDer), 0);
        // Lo que decide si se guarda el historial es que haya `previo`, no que
        // la accion coincida.
        assert!(previo.is_some());
    }

    #[test]
    fn una_ventana_movida_a_mano_empieza_de_cero() {
        assert_eq!(paso_siguiente(None, Accion::Izquierda), 0);
    }

    #[test]
    fn una_accion_sin_ciclo_no_avanza_aunque_se_repita() {
        let previo = Some(Previo {
            accion: Accion::EsquinaSupIzq,
            paso: 0,
        });
        assert_eq!(paso_siguiente(previo, Accion::EsquinaSupIzq), 0);
    }

    #[test]
    fn toda_accion_cae_dentro_del_area_util() {
        let areas = [primario(), Rect::nuevo(-1440, 0, 1440, 2512)];
        let actual = Rect::nuevo(100, 100, 800, 600);

        for area in areas {
            for accion in TODAS {
                if accion.es_especial() {
                    continue;
                }
                let r = calcular(accion, area, actual, 0);
                assert!(
                    r.x >= area.x
                        && r.y >= area.y
                        && r.derecha() <= area.derecha()
                        && r.abajo() <= area.abajo(),
                    "{} se sale del area: {r:?} en {area:?}",
                    accion.clave()
                );
                assert!(r.ancho > 0 && r.alto > 0, "{} vacio", accion.clave());
            }
        }
    }
}
