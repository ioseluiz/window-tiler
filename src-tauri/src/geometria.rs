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

    /// Eje largo del rectangulo. En un monitor 1440x2560 es `Vertical`, y de
    /// ahi depende que los tercios salgan como filas en vez de como columnas
    /// de 480 px, que no sirven para nada.
    pub fn eje_principal(&self) -> Eje {
        if self.ancho >= self.alto {
            Eje::Horizontal
        } else {
            Eje::Vertical
        }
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

/// Las cuatro esquinas, en cuartos de pantalla.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Esquina {
    SupIzq,
    SupDer,
    InfIzq,
    InfDer,
}

/// Un cuarto de pantalla. No cicla: a diferencia de las mitades, no hay una
/// progresion de tamanos evidente que el usuario pueda anticipar.
pub fn esquina(area: Rect, cual: Esquina) -> Rect {
    let media = Fraccion::nueva(1, 2);
    let (fx, fy) = match cual {
        Esquina::SupIzq => ((Fraccion::CERO, media), (Fraccion::CERO, media)),
        Esquina::SupDer => ((media, Fraccion::UNO), (Fraccion::CERO, media)),
        Esquina::InfIzq => ((Fraccion::CERO, media), (media, Fraccion::UNO)),
        Esquina::InfDer => ((media, Fraccion::UNO), (media, Fraccion::UNO)),
    };

    // Se recorta primero en horizontal y despues en vertical sobre el
    // resultado, asi los bordes compartidos salen de la misma aritmetica que
    // las mitades y un cuarto encaja con la mitad de al lado.
    let columna = franja(area, Eje::Horizontal, fx.0, fx.1);
    franja(columna, Eje::Vertical, fy.0, fy.1)
}

/// Reparto en tercios sobre el eje largo del monitor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tercio {
    Primero,
    Central,
    Ultimo,
    DosPrimeros,
    DosUltimos,
}

/// Un tercio (o dos) proyectado sobre el **eje principal del monitor**.
///
/// En la pantalla horizontal salen columnas; en la vertical, filas. Es la
/// diferencia entre una franja util y una columna de 480 px donde no cabe nada.
pub fn tercio(area: Rect, cual: Tercio) -> Rect {
    let t = |n: i32| Fraccion::nueva(n, 3);
    let (desde, hasta) = match cual {
        Tercio::Primero => (Fraccion::CERO, t(1)),
        Tercio::Central => (t(1), t(2)),
        Tercio::Ultimo => (t(2), Fraccion::UNO),
        Tercio::DosPrimeros => (Fraccion::CERO, t(2)),
        Tercio::DosUltimos => (t(1), Fraccion::UNO),
    };
    franja(area, area.eje_principal(), desde, hasta)
}

/// Toda el area util.
pub fn maximizar(area: Rect) -> Rect {
    area
}

/// Proporcion de "casi maximizar" respecto al area util.
const CASI: Fraccion = Fraccion::nueva(9, 10);

/// Casi toda la pantalla, centrado.
///
/// Suena a capricho pero no lo es: deja ver el borde del escritorio y de la
/// ventana de detras, que es la pista visual de que hay algo mas abierto.
pub fn casi_maximizar(area: Rect) -> Rect {
    let ancho = (area.ancho as i64 * CASI.num as i64 / CASI.den as i64) as i32;
    let alto = (area.alto as i64 * CASI.num as i64 / CASI.den as i64) as i32;
    centrar_tamano(area, ancho, alto)
}

/// Estira la ventana de arriba abajo conservando su anchura.
///
/// La posicion horizontal se acota al area util: una ventana a caballo entre
/// dos monitores se asigna al que mas la contiene, y sin acotar acabaria
/// estirada a lo alto pero todavia medio fuera de esa pantalla.
pub fn maximizar_altura(actual: Rect, area: Rect) -> Rect {
    let ancho = actual.ancho.min(area.ancho);
    let x = actual.x.clamp(area.x, area.derecha() - ancho);
    Rect::nuevo(x, area.y, ancho, area.alto)
}

/// Centra la ventana conservando su tamano.
pub fn centrar(actual: Rect, area: Rect) -> Rect {
    centrar_tamano(area, actual.ancho, actual.alto)
}

/// Lleva una ventana de un monitor a otro conservando su posicion y tamano
/// **relativos** al area util.
///
/// Conservar los pixeles no sirve: una ventana que ocupa la mitad izquierda de
/// una pantalla de 1920 tiene que seguir ocupando la mitad izquierda al pasar
/// a una de 1440, no quedarse en 960 px sueltos. Lo que se traslada es la
/// proporcion.
///
/// El resultado se acota al area destino: con redondeos y ventanas que ya
/// asomaban por un borde, el calculo proporcional puede sobresalir un pixel.
pub fn trasladar(actual: Rect, origen: Rect, destino: Rect) -> Rect {
    let ancho = reescalar(actual.ancho, origen.ancho, destino.ancho).min(destino.ancho);
    let alto = reescalar(actual.alto, origen.alto, destino.alto).min(destino.alto);

    let x = destino.x + reescalar(actual.x - origen.x, origen.ancho, destino.ancho);
    let y = destino.y + reescalar(actual.y - origen.y, origen.alto, destino.alto);

    Rect::nuevo(
        x.clamp(destino.x, destino.derecha() - ancho),
        y.clamp(destino.y, destino.abajo() - alto),
        ancho,
        alto,
    )
}

/// Regla de tres en `i64`: `valor * hasta / desde`.
///
/// En `i32` el producto desborda con facilidad (2512 * 1920 ya son 4,8
/// millones, pero una ventana ancha en una pantalla 4K se acerca al limite).
fn reescalar(valor: i32, desde: i32, hasta: i32) -> i32 {
    if desde == 0 {
        return valor;
    }
    (valor as i64 * hasta as i64 / desde as i64) as i32
}

/// Centra un tamano dentro del area, recortandolo si no cabe.
fn centrar_tamano(area: Rect, ancho: i32, alto: i32) -> Rect {
    let ancho = ancho.min(area.ancho);
    let alto = alto.min(area.alto);
    Rect::nuevo(
        area.x + (area.ancho - ancho) / 2,
        area.y + (area.alto - alto) / 2,
        ancho,
        alto,
    )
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
    fn el_eje_principal_distingue_las_dos_pantallas() {
        assert_eq!(primario().eje_principal(), Eje::Horizontal);
        assert_eq!(vertical().eje_principal(), Eje::Vertical);
    }

    #[test]
    fn en_el_monitor_horizontal_los_tercios_son_columnas() {
        let area = primario();
        let primero = tercio(area, Tercio::Primero);
        let central = tercio(area, Tercio::Central);
        let ultimo = tercio(area, Tercio::Ultimo);

        // Columnas: alto completo, ancho repartido.
        assert_eq!(primero.alto, area.alto);
        assert_eq!(primero.ancho, 640);
        assert_eq!(central.x, 640);
        assert_eq!(ultimo.derecha(), area.derecha());
        assert_eq!(primero.ancho + central.ancho + ultimo.ancho, area.ancho);
    }

    #[test]
    fn en_el_monitor_vertical_los_tercios_son_filas() {
        let area = vertical();
        let primero = tercio(area, Tercio::Primero);
        let central = tercio(area, Tercio::Central);
        let ultimo = tercio(area, Tercio::Ultimo);

        // Esta es la razon de ser del reparto por orientacion: filas de 1440
        // de ancho, no columnas de 480.
        assert_eq!(primero.ancho, area.ancho);
        assert_eq!(primero.alto, 837);
        assert_eq!(central.y, primero.abajo());
        assert_eq!(ultimo.abajo(), area.abajo());
        assert_eq!(primero.alto + central.alto + ultimo.alto, area.alto);
    }

    #[test]
    fn dos_tercios_ocupan_lo_que_dos_tercios_contiguos() {
        for area in [primario(), vertical()] {
            let dos_primeros = tercio(area, Tercio::DosPrimeros);
            let ultimo = tercio(area, Tercio::Ultimo);
            let primero = tercio(area, Tercio::Primero);
            let dos_ultimos = tercio(area, Tercio::DosUltimos);

            match area.eje_principal() {
                Eje::Horizontal => {
                    assert_eq!(dos_primeros.ancho + ultimo.ancho, area.ancho);
                    assert_eq!(primero.ancho + dos_ultimos.ancho, area.ancho);
                    assert_eq!(dos_primeros.derecha(), ultimo.x);
                }
                Eje::Vertical => {
                    assert_eq!(dos_primeros.alto + ultimo.alto, area.alto);
                    assert_eq!(primero.alto + dos_ultimos.alto, area.alto);
                    assert_eq!(dos_primeros.abajo(), ultimo.y);
                }
            }
        }
    }

    #[test]
    fn las_cuatro_esquinas_cubren_la_pantalla_sin_huecos() {
        for area in [primario(), vertical()] {
            let si = esquina(area, Esquina::SupIzq);
            let sd = esquina(area, Esquina::SupDer);
            let ii = esquina(area, Esquina::InfIzq);
            let id = esquina(area, Esquina::InfDer);

            assert_eq!(si.x, area.x);
            assert_eq!(si.y, area.y);
            assert_eq!(id.derecha(), area.derecha());
            assert_eq!(id.abajo(), area.abajo());
            // Bordes compartidos al pixel, en las dos direcciones.
            assert_eq!(si.derecha(), sd.x);
            assert_eq!(si.abajo(), ii.y);
            assert_eq!(si.ancho + sd.ancho, area.ancho);
            assert_eq!(si.alto + ii.alto, area.alto);
            assert_eq!(id.x, sd.x);
        }
    }

    #[test]
    fn una_esquina_encaja_con_la_mitad_de_al_lado() {
        let area = primario();
        // El cuarto superior izquierdo tiene que compartir el borde vertical
        // con la mitad derecha: asi se pueden combinar sin solapes.
        assert_eq!(
            esquina(area, Esquina::SupIzq).derecha(),
            mitad(area, Mitad::Derecha, 0).x
        );
    }

    #[test]
    fn casi_maximizar_deja_un_margen_simetrico() {
        let area = primario();
        let r = casi_maximizar(area);

        assert_eq!(r.ancho, 1728); // 90 % de 1920
        assert_eq!(r.alto, 1036); // 90 % de 1152, truncado
        // Centrado: lo que sobra a un lado es lo que sobra al otro, +-1 px por
        // el redondeo de la division entera.
        let sobra_izq = r.x - area.x;
        let sobra_der = area.derecha() - r.derecha();
        assert!((sobra_izq - sobra_der).abs() <= 1);
    }

    #[test]
    fn maximizar_altura_no_toca_la_horizontal() {
        let area = primario();
        let actual = Rect::nuevo(300, 450, 800, 200);
        let r = maximizar_altura(actual, area);

        assert_eq!(r.x, 300);
        assert_eq!(r.ancho, 800);
        assert_eq!(r.y, area.y);
        assert_eq!(r.alto, area.alto);
    }

    #[test]
    fn maximizar_altura_mete_dentro_una_ventana_a_caballo_de_dos_monitores() {
        let area = vertical();
        // Ventana que asoma por el borde derecho del monitor vertical.
        let actual = Rect::nuevo(-200, 400, 600, 300);
        let r = maximizar_altura(actual, area);

        assert!(r.x >= area.x);
        assert!(r.derecha() <= area.derecha());
        assert_eq!(r.ancho, 600, "la anchura se conserva si cabe");
        assert_eq!(r.alto, area.alto);
    }

    #[test]
    fn maximizar_altura_recorta_una_ventana_mas_ancha_que_la_pantalla() {
        let area = vertical();
        let actual = Rect::nuevo(-1500, 0, 3000, 300);
        let r = maximizar_altura(actual, area);

        assert_eq!(r.x, area.x);
        assert_eq!(r.ancho, area.ancho);
    }

    #[test]
    fn centrar_conserva_el_tamano_tambien_en_x_negativa() {
        let area = vertical();
        let actual = Rect::nuevo(500, 500, 600, 400);
        let r = centrar(actual, area);

        assert_eq!(r.ancho, 600);
        assert_eq!(r.alto, 400);
        assert_eq!(r.x, -1440 + (1440 - 600) / 2);
        assert_eq!(r.y, (2512 - 400) / 2);
    }

    #[test]
    fn centrar_recorta_una_ventana_mas_grande_que_la_pantalla() {
        let area = primario();
        let gigante = Rect::nuevo(-500, -500, 4000, 3000);
        let r = centrar(gigante, area);

        assert_eq!(r, area, "no debe sobresalir del area util");
    }

    #[test]
    fn trasladar_conserva_la_mitad_izquierda_al_cambiar_de_monitor() {
        let origen = primario();
        let destino = vertical();
        let media = mitad(origen, Mitad::Izquierda, 0);

        let r = trasladar(media, origen, destino);

        // Sigue siendo la mitad izquierda, ahora de 1440 de ancho.
        assert_eq!(r.x, destino.x);
        assert_eq!(r.ancho, destino.ancho / 2);
        assert_eq!(r.y, destino.y);
        assert_eq!(r.alto, destino.alto);
    }

    #[test]
    fn trasladar_hacia_la_x_negativa_y_de_vuelta() {
        let a = primario();
        let b = vertical();
        let ventana = Rect::nuevo(480, 288, 960, 576); // un cuarto centrado

        let en_b = trasladar(ventana, a, b);
        assert!(en_b.x >= b.x && en_b.derecha() <= b.derecha());
        assert!(en_b.y >= b.y && en_b.abajo() <= b.abajo());

        // El viaje de vuelta no tiene por que ser exacto al pixel (hay dos
        // divisiones enteras por medio), pero si quedar muy cerca.
        let de_vuelta = trasladar(en_b, b, a);
        assert!((de_vuelta.x - ventana.x).abs() <= 2, "{de_vuelta:?}");
        assert!(
            (de_vuelta.ancho - ventana.ancho).abs() <= 2,
            "{de_vuelta:?}"
        );
    }

    #[test]
    fn trasladar_nunca_deja_la_ventana_fuera_del_destino() {
        let origen = primario();
        let destino = vertical();
        // Ventana que ya asomaba por el borde derecho del monitor de origen.
        let asomada = Rect::nuevo(1700, 1000, 600, 400);

        let r = trasladar(asomada, origen, destino);

        assert!(r.x >= destino.x);
        assert!(r.y >= destino.y);
        assert!(r.derecha() <= destino.derecha());
        assert!(r.abajo() <= destino.abajo());
    }

    #[test]
    fn trasladar_entre_monitores_identicos_no_cambia_el_tamano() {
        let a = Rect::nuevo(0, 0, 1920, 1152);
        let b = Rect::nuevo(1920, 0, 1920, 1152);
        let ventana = Rect::nuevo(300, 200, 800, 600);

        let r = trasladar(ventana, a, b);

        assert_eq!(r.ancho, 800);
        assert_eq!(r.alto, 600);
        assert_eq!(r.x, 1920 + 300);
        assert_eq!(r.y, 200);
    }

    #[test]
    fn maximizar_es_el_area_util_entera() {
        for area in [primario(), vertical()] {
            assert_eq!(maximizar(area), area);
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
