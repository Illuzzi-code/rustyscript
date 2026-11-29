// config.rs — Configuración de RustyScript (Fase 4).
//
// Los valores por defecto están compilados; `RustyScript.toml`, junto al .asi,
// puede cambiarlos en tiempo de ejecución. Se carga UNA vez en el primer frame.
// Se usa un subconjunto mínimo de TOML: `clave = valor`, comentarios con `#`.

use crate::controls::vk;

#[derive(Clone, Copy, Debug)]
pub struct Config {
    pub frame_budget_us:    u64,
    pub trace_native_args:  bool,
    pub scm_probe:          bool,
    pub key_health:         u8,
    pub key_armor:          u8,
    pub key_reload:         u8,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            frame_budget_us:   3000,
            trace_native_args: false,
            scm_probe:         false,
            key_health:        vk::F6,
            key_armor:         vk::F7,
            key_reload:        vk::F9,
        }
    }
}

static mut CONFIG: Config = Config {
    frame_budget_us:   3000,
    trace_native_args: false,
    scm_probe:         false,
    key_health:        vk::F6,
    key_armor:         vk::F7,
    key_reload:        vk::F9,
};

/// Acceso de solo lectura (el juego es monohilo).
#[inline]
pub fn get() -> &'static Config {
    unsafe { &CONFIG }
}

#[inline] pub fn frame_budget_us() -> u64 { get().frame_budget_us }
#[inline] pub fn trace_native_args() -> bool { get().trace_native_args }
#[inline] pub fn scm_probe() -> bool { get().scm_probe }
#[inline] pub fn key_health() -> u8 { get().key_health }
#[inline] pub fn key_armor() -> u8 { get().key_armor }
#[inline] pub fn key_reload() -> u8 { get().key_reload }

fn parse_u32(s: &str) -> Option<u32> {
    let s = s.trim();
    if s.is_empty() { return None; }
    let (radix, digits) = if let Some(rest) = s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
        (16u32, rest)
    } else {
        (10u32, s)
    };
    let mut acc = 0u32;
    for b in digits.bytes() {
        let d = match b {
            b'0'..=b'9' => (b - b'0') as u32,
            b'a'..=b'f' => (b - b'a' + 10) as u32,
            b'A'..=b'F' => (b - b'A' + 10) as u32,
            _ => return None,
        };
        if d >= radix { return None; }
        acc = acc.checked_mul(radix)?.checked_add(d)?;
    }
    Some(acc)
}

fn parse_bool(s: &str) -> Option<bool> {
    match s.trim() {
        "true" | "1" | "yes" => Some(true),
        "false" | "0" | "no" => Some(false),
        _ => None,
    }
}

fn parse_key(s: &str) -> Option<u8> {
    let s = s.trim();
    let named = match s {
        "F1" => Some(vk::F1), "F2" => Some(vk::F2), "F3" => Some(vk::F3),
        "F4" => Some(vk::F4), "F5" => Some(vk::F5), "F6" => Some(vk::F6),
        "F7" => Some(vk::F7), "F8" => Some(vk::F8), "F9" => Some(vk::F9),
        "F10" => Some(vk::F10), "F11" => Some(vk::F11), "F12" => Some(vk::F12),
        "NUM0" => Some(vk::NUM0), "NUM1" => Some(vk::NUM1), "NUM2" => Some(vk::NUM2),
        "NUM3" => Some(vk::NUM3), "NUM4" => Some(vk::NUM4), "NUM5" => Some(vk::NUM5),
        "NUM6" => Some(vk::NUM6), "NUM7" => Some(vk::NUM7), "NUM8" => Some(vk::NUM8),
        "NUM9" => Some(vk::NUM9),
        _ => None,
    };
    named.or_else(|| parse_u32(s).and_then(|v| if v <= 255 { Some(v as u8) } else { None }))
}

/// Parsea el contenido de un `RustyScript.toml`. Devuelve la config resultante.
pub fn parse(text: &str) -> Config {
    let mut cfg = Config::default();
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') { continue; }
        let Some((key, value_raw)) = line.split_once('=') else { continue; };
        let key = key.trim();
        let value = value_raw.split('#').next().unwrap_or("").trim();
        match key {
            "frame_budget_us"   => if let Some(v) = parse_u32(value) { cfg.frame_budget_us = v as u64; },
            "trace_native_args" => if let Some(v) = parse_bool(value) { cfg.trace_native_args = v; },
            "scm_probe"         => if let Some(v) = parse_bool(value) { cfg.scm_probe = v; },
            "key_health"        => if let Some(v) = parse_key(value) { cfg.key_health = v; },
            "key_armor"         => if let Some(v) = parse_key(value) { cfg.key_armor = v; },
            "key_reload"        => if let Some(v) = parse_key(value) { cfg.key_reload = v; },
            _ => {}
        }
    }
    cfg
}

/// Carga `RustyScript.toml` desde la carpeta del juego. Devuelve true si existía.
pub fn load(path: &str) -> bool {
    let Some(text) = crate::script::loader::read_file(path) else { return false; };
    let cfg = parse(&text);
    unsafe { CONFIG = cfg; }
    crate::log!(
        "RustyMod: config '{}' cargada (budget={}us trace={} scm_probe={} keys={}/{}/{})",
        path, cfg.frame_budget_us, cfg.trace_native_args, cfg.scm_probe,
        cfg.key_health, cfg.key_armor, cfg.key_reload
    );
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults() {
        let c = Config::default();
        assert_eq!(c.frame_budget_us, 3000);
        assert!(!c.trace_native_args && !c.scm_probe);
        assert_eq!(c.key_health, vk::F6);
    }

    #[test]
    fn parse_config_file() {
        let c = parse("# prueba\n\
                       frame_budget_us = 3500   # microsegundos\n\
                       trace_native_args = true\n\
                       scm_probe = false\n\
                       key_health = F5\n\
                       key_reload = 0x78\n\
                       clave_desconocida = 1\n");
        assert_eq!(c.frame_budget_us, 3500);
        assert!(c.trace_native_args);
        assert!(!c.scm_probe);
        assert_eq!(c.key_health, vk::F5);
        assert_eq!(c.key_reload, vk::F9);
    }
}
