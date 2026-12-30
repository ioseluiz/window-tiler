//! Configuracion persistente, en `%APPDATA%\com.pancanal.windowtiler\config.json`.
//!
//! Solo guarda lo que el usuario cambia respecto a los valores por defecto. Un
//! archivo que repitiera los veinte atajos aunque ninguno se haya tocado
//! obligaria a migrarlo cada vez que se anade una accion; asi, lo que no
//! aparece se resuelve con el valor por defecto del codigo.

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, Runtime};

/// Version del formato. Existe para poder migrar sin adivinar: si algun dia
/// cambia la forma del archivo, este numero dice como leer el que hay en disco.
const VERSION_ACTUAL: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    #[serde(default = "version_por_defecto")]
    pub version: u32,

    /// Atajos reasignados, de clave de accion a combinacion de teclas
    /// (por ejemplo `"mitad_izquierda": "Ctrl+Alt+ArrowLeft"`).
    ///
    /// Es un `BTreeMap` y no un `HashMap` para que el JSON salga siempre en el
    /// mismo orden: el archivo se puede editar a mano y conviene que no baile.
    #[serde(default)]
    pub atajos: BTreeMap<String, String>,
}

fn version_por_defecto() -> u32 {
    VERSION_ACTUAL
}

impl Default for Config {
    fn default() -> Self {
        Self {
            version: VERSION_ACTUAL,
            atajos: BTreeMap::new(),
        }
    }
}

/// Ruta del archivo de configuracion.
pub fn ruta<R: Runtime>(app: &AppHandle<R>) -> Option<PathBuf> {
    app.path()
        .app_config_dir()
        .ok()
        .map(|dir| dir.join("config.json"))
}

/// Lee la configuracion del disco.
///
/// Cualquier problema (no existe, esta corrupto, no hay permisos) se resuelve
/// con los valores por defecto. Negarse a arrancar por un archivo ilegible
/// dejaria al usuario sin atajos y sin forma evidente de arreglarlo.
pub fn cargar<R: Runtime>(app: &AppHandle<R>) -> Config {
    let Some(ruta) = ruta(app) else {
        return Config::default();
    };

    let texto = match fs::read_to_string(&ruta) {
        Ok(t) => t,
        // Lo normal en el primer arranque: todavia no hay archivo.
        Err(_) => return Config::default(),
    };

    match serde_json::from_str(sin_bom(&texto)) {
        Ok(config) => config,
        Err(e) => {
            eprintln!("config.json ilegible ({e}); se usan los valores por defecto");
            Config::default()
        }
    }
}

/// Descarta la marca de orden de bytes si el archivo la trae.
///
/// No es un detalle teorico: el Bloc de notas y `Out-File -Encoding utf8` de
/// PowerShell escriben BOM por defecto, y `serde_json` rechaza el archivo
/// entero por esos tres bytes. Como config.json esta pensado para editarse a
/// mano en Windows, encontrarselo es lo normal, no la excepcion.
fn sin_bom(texto: &str) -> &str {
    texto.strip_prefix('\u{feff}').unwrap_or(texto)
}

/// Escribe la configuracion, creando el directorio si hace falta.
pub fn guardar<R: Runtime>(app: &AppHandle<R>, config: &Config) -> Result<(), String> {
    let ruta = ruta(app).ok_or("no se pudo determinar la carpeta de configuracion")?;

    if let Some(dir) = ruta.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("no se pudo crear {}: {e}", dir.display()))?;
    }

    // Con sangria: el archivo esta pensado para poder editarse a mano mientras
    // la interfaz de reasignacion no exista.
    let texto = serde_json::to_string_pretty(config)
        .map_err(|e| format!("no se pudo serializar la configuracion: {e}"))?;

    fs::write(&ruta, texto).map_err(|e| format!("no se pudo escribir {}: {e}", ruta.display()))
}

/// Devuelve la ruta del archivo, creandolo con los valores por defecto si no
/// existe todavia.
///
/// Hace falta porque el archivo se edita a mano: abrir una ruta inexistente
/// con el editor del sistema no ensena nada, y menos aun la forma que tiene
/// que tener el contenido.
pub fn asegurar_existe<R: Runtime>(app: &AppHandle<R>) -> Result<PathBuf, String> {
    let ruta = ruta(app).ok_or("no se pudo determinar la carpeta de configuracion")?;
    if !ruta.exists() {
        guardar(app, &Config::default())?;
    }
    Ok(ruta)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn un_archivo_vacio_da_los_valores_por_defecto() {
        let config: Config = serde_json::from_str("{}").expect("un objeto vacio es valido");
        assert_eq!(config.version, VERSION_ACTUAL);
        assert!(config.atajos.is_empty());
    }

    #[test]
    fn se_leen_los_atajos_reasignados() {
        let json = r#"{"version":1,"atajos":{"maximizar":"Ctrl+Alt+M"}}"#;
        let config: Config = serde_json::from_str(json).expect("json valido");
        assert_eq!(
            config.atajos.get("maximizar").map(String::as_str),
            Some("Ctrl+Alt+M")
        );
    }

    #[test]
    fn un_archivo_con_bom_se_lee_igual() {
        // Lo que deja el Bloc de notas de Windows al guardar como UTF-8.
        let json = "\u{feff}{\"version\":1,\"atajos\":{\"centrar\":\"Ctrl+Alt+C\"}}";

        assert!(
            serde_json::from_str::<Config>(json).is_err(),
            "si serde empieza a tolerar el BOM, esta defensa sobra"
        );

        let config: Config = serde_json::from_str(sin_bom(json)).expect("sin BOM si se lee");
        assert_eq!(
            config.atajos.get("centrar").map(String::as_str),
            Some("Ctrl+Alt+C")
        );
    }

    #[test]
    fn sin_bom_no_toca_un_texto_normal() {
        assert_eq!(sin_bom("{}"), "{}");
    }

    #[test]
    fn lo_escrito_se_vuelve_a_leer_igual() {
        let mut config = Config::default();
        config
            .atajos
            .insert("centrar".into(), "Ctrl+Alt+Numpad5".into());

        let texto = serde_json::to_string_pretty(&config).expect("serializa");
        let leido: Config = serde_json::from_str(&texto).expect("deserializa");

        assert_eq!(leido.version, config.version);
        assert_eq!(leido.atajos, config.atajos);
    }
}
