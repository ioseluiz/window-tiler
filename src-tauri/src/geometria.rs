//! Calculo puro de rectangulos. **Este modulo no conoce Win32.**
//!
//! Recibe un area de trabajo y una accion, y devuelve el rectangulo destino.
//! Mantenerlo libre de llamadas al sistema es lo que permite probar con
//! `cargo test` todo el reparto de mitades y tercios, incluido el monitor
//! vertical y las coordenadas negativas, sin abrir una ventana.

/// Rectangulo en pixeles **fisicos** de pantalla.
///
/// Las coordenadas son `i32` con signo y no es un descuido: un monitor
/// secundario colocado a la izquierda del primario vive en `x` negativa.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub ancho: i32,
    pub alto: i32,
}

impl Rect {
    pub fn nuevo(x: i32, y: i32, ancho: i32, alto: i32) -> Self {
        Self { x, y, ancho, alto }
    }

    pub fn derecha(&self) -> i32 {
        self.x + self.ancho
    }

    pub fn abajo(&self) -> i32 {
        self.y + self.alto
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Eje {
    Horizontal,
    Vertical,
}

/// Fraccion exacta del area de trabajo, como par numerador/denominador.
///
/// Se guarda sin reducir a coma flotante a proposito: dos franjas contiguas
/// tienen que compartir el borde al pixel. Con `f64` y redondeos
/// independientes, 1/3 + 1/3 + 1/3 deja huecos de un pixel segun la anchura.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fraccion {
    pub num: i32,
    pub den: i32,
}

impl Fraccion {
    pub const fn nueva(num: i32, den: i32) -> Self {
        Self { num, den }
    }

    pub const CERO: Fraccion = Fraccion::nueva(0, 1);
    pub const UNO: Fraccion = Fraccion::nueva(1, 1);

    /// Posicion absoluta de esta fraccion dentro de un tramo.
    ///
    /// Se calcula en `i64` porque `longitud * num` desborda `i32` en pantallas
    /// grandes con denominadores altos.
    fn borde(&self, origen: i32, longitud: i32) -> i32 {
        let desplazamiento = (longitud as i64 * self.num as i64) / self.den as i64;
        origen + desplazamiento as i32
    }
}

/// Recorta una franja del area entre dos fracciones del eje indicado.
///
/// Como el borde de cada franja se deriva de la misma funcion, dos franjas
/// contiguas encajan exactamente: no quedan huecos ni solapes de un pixel.
pub fn franja(area: Rect, eje: Eje, desde: Fraccion, hasta: Fraccion) -> Rect {
    match eje {
        Eje::Horizontal => {
            let inicio = desde.borde(area.x, area.ancho);
            let fin = hasta.borde(area.x, area.ancho);
            Rect::nuevo(inicio, area.y, fin - inicio, area.alto)
        }
        Eje::Vertical => {
            let inicio = desde.borde(area.y, area.alto);
            let fin = hasta.borde(area.y, area.alto);
            Rect::nuevo(area.x, inicio, area.ancho, fin - inicio)
        }
    }
}

/// Las cuatro mitades direccionales. Siempre literales: "izquierda" es
/// izquierda en cualquier monitor, tambien en el vertical.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mitad {
    Izquierda,
    Derecha,
    Superior,
    Inferior,
}

/// Tamanos por los que cicla una mitad al repetir el atajo: 1/2 -> 1/3 -> 2/3.
///
/// Es el comportamiento de Rectangle: el primer golpe da la mitad, y seguir
/// pulsando afina sin tener que recordar otro atajo.
const CICLO_MITAD: [Fraccion; 3] = [
    Fraccion::nueva(1, 2),
    Fraccion::nueva(1, 3),
    Fraccion::nueva(2, 3),
];

/// Rectangulo destino de una mitad, dado el paso del ciclo.
///
/// `paso` se toma modulo la longitud del ciclo, asi que el llamante puede
/// limitarse a incrementar un contador sin preocuparse de desbordarlo.
pub fn mitad(area: Rect, cual: Mitad, paso: usize) -> Rect {
    let f = CICLO_MITAD[paso % CICLO_MITAD.len()];
    // La fraccion complementaria se escribe como (den-num)/den para que el
    // borde compartido salga del mismo denominador y encaje al pixel.
    let complemento = Fraccion::nueva(f.den - f.num, f.den);

    match cual {
        Mitad::Izquierda => franja(area, Eje::Horizontal, Fraccion::CERO, f),
        Mitad::Derecha => franja(area, Eje::Horizontal, complemento, Fraccion::UNO),
        Mitad::Superior => franja(area, Eje::Vertical, Fraccion::CERO, f),
        Mitad::Inferior => franja(area, Eje::Vertical, complemento, Fraccion::UNO),
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// Area de trabajo real del monitor primario: 1920x1200 menos la barra de
    /// tareas. Se usa la geometria de la maquina de desarrollo a proposito,
    /// para que los casos limite que importan esten cubiertos de verdad.
    fn primario() -> Rect {
        Rect::nuevo(0, 0, 1920, 1152)
    }

    /// Monitor secundario: vertical **y en coordenada x negativa**.
    fn vertical() -> Rect {
        Rect::nuevo(-1440, 0, 1440, 2512)
    }

    #[test]
    fn las_dos_mitades_cubren_el_area_sin_huecos_ni_solapes() {
        for area in [primario(), vertical()] {
            let izq = mitad(area, Mitad::Izquierda, 0);
            let der = mitad(area, Mitad::Derecha, 0);

            assert_eq!(izq.x, area.x);
            assert_eq!(der.derecha(), area.derecha());
            // El borde compartido es el mismo pixel: ni franja muerta ni solape.
            assert_eq!(izq.derecha(), der.x);
            assert_eq!(izq.ancho + der.ancho, area.ancho);
        }
    }

    #[test]
    fn la_mitad_izquierda_respeta_la_coordenada_negativa() {
        let izq = mitad(vertical(), Mitad::Izquierda, 0);
        assert_eq!(izq.x, -1440);
        assert_eq!(izq.ancho, 720);

        let der = mitad(vertical(), Mitad::Derecha, 0);
        assert_eq!(der.x, -720);
        assert_eq!(der.derecha(), 0);
    }

    #[test]
    fn un_ancho_impar_no_pierde_el_pixel_sobrante() {
        let area = Rect::nuevo(-7, 0, 1921, 1081);

        let izq = mitad(area, Mitad::Izquierda, 0);
        let der = mitad(area, Mitad::Derecha, 0);
        assert_eq!(izq.ancho + der.ancho, 1921);
        assert_eq!(izq.derecha(), der.x);

        let sup = mitad(area, Mitad::Superior, 0);
        let inf = mitad(area, Mitad::Inferior, 0);
        assert_eq!(sup.alto + inf.alto, 1081);
        assert_eq!(sup.abajo(), inf.y);
    }

    #[test]
    fn el_ciclo_de_una_mitad_recorre_un_medio_un_tercio_y_dos_tercios() {
        let area = primario();
        assert_eq!(mitad(area, Mitad::Izquierda, 0).ancho, 960);
        assert_eq!(mitad(area, Mitad::Izquierda, 1).ancho, 640);
        assert_eq!(mitad(area, Mitad::Izquierda, 2).ancho, 1280);
        // El paso 3 vuelve al principio: el contador puede crecer sin limite.
        assert_eq!(mitad(area, Mitad::Izquierda, 3).ancho, 960);
    }

    #[test]
    fn la_mitad_derecha_queda_pegada_al_borde_en_todo_el_ciclo() {
        let area = primario();
        for paso in 0..6 {
            let der = mitad(area, Mitad::Derecha, paso);
            assert_eq!(der.derecha(), area.derecha(), "paso {paso}");
        }
    }

    #[test]
    fn las_franjas_contiguas_de_tercios_encajan() {
        let area = vertical();
        let t = |n: i32| Fraccion::nueva(n, 3);
        let a = franja(area, Eje::Vertical, Fraccion::CERO, t(1));
        let b = franja(area, Eje::Vertical, t(1), t(2));
        let c = franja(area, Eje::Vertical, t(2), Fraccion::UNO);

        assert_eq!(a.abajo(), b.y);
        assert_eq!(b.abajo(), c.y);
        assert_eq!(a.alto + b.alto + c.alto, area.alto);
        assert_eq!(c.abajo(), area.abajo());
    }
}
