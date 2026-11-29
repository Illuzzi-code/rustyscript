// player.rs — Acceso seguro al jugador (CPed + CPlayerInfo).
//
// CWorld::Players @ 0xB74490 es un array de CPlayerInfo.
// CPlayerInfo[0] contiene en offset 0x0 un puntero a CPed (el ped del jugador).
// Los offsets del ped están en game.rs.

use crate::game::{
    CWORLD_PLAYERS,
    PED_OFFSET_HEALTH, PED_OFFSET_MAX_HEALTH, PED_OFFSET_ARMOR,
    PLAYERINFO_OFFSET_MONEY,
    PLACEABLE_OFFSET_MATRIX, PLACEABLE_OFFSET_POS, MATRIX_OFFSET_POS,
    PLAYERINFO_OFFSET_MAX_HEALTH, PLAYERINFO_OFFSET_MAX_ARMOR, CWORLD_PLAYERS_NEW,
};
use crate::log;

/// Devuelve el puntero al CPed del jugador 0, o null si no está disponible.
///
/// Cadena de punteros confirmada en binario (función 0x439B20):
///   MOV EBP, [0xB74490]       → EBP = *(0xB74490)       = CPlayerInfo base
///   MOV EDI, [EBP+0x00]       → EDI = *(CPlayerInfo+0)  = puntero al CPed
///   MOV ECX, EDI; CALL ...    → usa EDI como this-ptr del CPed
/// Dos dereferencias necesarias.
#[inline]
pub unsafe fn get_ped() -> *mut u8 {
    // 1ª deref: 0xB74490 contiene la dirección base de CPlayerInfo[0]
    let player_info_base = (CWORLD_PLAYERS as *const usize).read();
    if player_info_base == 0 { return core::ptr::null_mut(); }
    // 2ª deref: CPlayerInfo[0]+0x00 contiene el puntero al CPed
    let ped_ptr = (player_info_base as *const usize).read();
    ped_ptr as *mut u8
}

/// CWorld::Players @ 0xB7CD98 contiene un PUNTERO a CPlayerInfo[0]
/// (game.rs: "El jugador 0 está en *(0xB7CD98 + 0x00)"). Usar la dirección
/// directa leía campos equivocados (dinero 350 en vez del real).
#[inline]
unsafe fn player_info_base() -> *mut u8 {
    let p = (CWORLD_PLAYERS_NEW as *const usize).read();
    if p == 0 || p < 0x10000 || p > 0xF0000000 { return core::ptr::null_mut(); }
    p as *mut u8
}

/// Máximo de armadura del jugador (u8 de CPlayerInfo+0x150).
#[inline]
pub unsafe fn get_max_armor() -> f32 {
    let b = player_info_base();
    if b.is_null() { return 100.0; }
    (b.add(PLAYERINFO_OFFSET_MAX_ARMOR) as *const u8).read() as f32
}

/// Máximo de salud del jugador (u8 de CPlayerInfo+0x14F).
#[inline]
pub unsafe fn get_max_health_stat() -> f32 {
    (player_info_base().add(PLAYERINFO_OFFSET_MAX_HEALTH) as *const u8).read() as f32
}

/// Aumenta m_fMaxHealth del CPed (offset 0x544) y re-clampa la salud actual.
#[inline]
pub unsafe fn add_max_health(v: f32) {
    let ped = get_ped();
    if ped.is_null() { return; }
    let cur = read_float(ped, PED_OFFSET_MAX_HEALTH);
    let next = (cur + v).max(1.0).min(1000.0);
    write_float(ped, PED_OFFSET_MAX_HEALTH, next);
    let hp = read_float(ped, PED_OFFSET_HEALTH);
    if hp > next { write_float(ped, PED_OFFSET_HEALTH, next); }
}

/// Fija m_nMaxArmour de CPlayerInfo (u8, offset 0x150).
#[inline]
pub unsafe fn set_max_armor(v: f32) {
    let b = player_info_base();
    if b.is_null() { return; }
    b.add(PLAYERINFO_OFFSET_MAX_ARMOR).write(v.max(0.0).min(255.0) as u8);
}

/// Aumenta m_nMaxArmour de CPlayerInfo (u8, offset 0x150).
#[inline]
pub unsafe fn add_max_armor(v: f32) {
    let b = player_info_base();
    if b.is_null() { return; }
    let p = b.add(PLAYERINFO_OFFSET_MAX_ARMOR);
    let cur = p.read() as f32;
    let next = (cur + v).max(0.0).min(255.0) as u8;
    p.write(next);
}

/// Posición real del ped siguiendo `CPlaceable::GetPosition()` de plugin-sdk:
/// si `m_matrix` (ped+0x14) no es null, usar `m_matrix->pos` (+0x30);
/// si es null, usar `m_placement.m_vPosn` (ped+0x04).
/// Devuelve (0,0,0) si no hay jugador o el puntero de matriz no es plausible.
#[inline]
pub unsafe fn get_position() -> (f32, f32, f32) {
    let ped = get_ped();
    if ped.is_null() { return (0.0, 0.0, 0.0); }

    let matrix = (ped.add(PLACEABLE_OFFSET_MATRIX) as *const usize).read();
    let (base, off) = if matrix >= 0x10000 && matrix <= 0xF0000000 {
        (matrix as *mut u8, MATRIX_OFFSET_POS)
    } else {
        (ped, PLACEABLE_OFFSET_POS)
    };

    (
        read_float(base, off),
        read_float(base, off + 4),
        read_float(base, off + 8),
    )
}

/// Devuelve true si el jugador está disponible (ped != null, salud > 0).
pub unsafe fn is_alive() -> bool {
    let ped = get_ped();
    if ped.is_null() { return false; }
    // Sanity check: la dirección del ped debe estar en el heap del juego
    // (aproximadamente 0x10000000 – 0xE0000000 para Win32)
    let addr = ped as usize;
    if addr < 0x10000 || addr > 0xF0000000 { return false; }
    let health = read_float(ped, PED_OFFSET_HEALTH);
    // Salud válida: positiva y finita (no NaN, no inf, no -0)
    health.is_finite() && health > 0.0
}

#[inline]
unsafe fn read_float(base: *mut u8, offset: usize) -> f32 {
    let ptr = base.add(offset) as *const f32;
    ptr.read()
}

#[inline]
unsafe fn write_float(base: *mut u8, offset: usize, val: f32) {
    let ptr = base.add(offset) as *mut f32;
    ptr.write(val);
}

/// Lee la salud del jugador.
pub unsafe fn get_health() -> f32 {
    let ped = get_ped();
    if ped.is_null() { return 0.0; }
    read_float(ped, PED_OFFSET_HEALTH)
}

/// Lee la salud máxima del jugador.
pub unsafe fn get_max_health() -> f32 {
    let ped = get_ped();
    if ped.is_null() { return 100.0; }
    read_float(ped, PED_OFFSET_MAX_HEALTH)
}

/// Lee la armadura del jugador.
pub unsafe fn get_armor() -> f32 {
    let ped = get_ped();
    if ped.is_null() { return 0.0; }
    read_float(ped, PED_OFFSET_ARMOR)
}

/// Establece la salud del jugador.  No puede superar max_health por seguridad.
pub unsafe fn set_health(val: f32) {
    let ped = get_ped();
    if ped.is_null() { return; }
    let max = read_float(ped, PED_OFFSET_MAX_HEALTH);
    let clamped = val.min(max).max(0.0);
    let old = read_float(ped, PED_OFFSET_HEALTH);
    write_float(ped, PED_OFFSET_HEALTH, clamped);
    log!("RustyMod: health {:.1} → {:.1}", old, clamped);
}

/// Establece la salud al máximo.
pub unsafe fn restore_health() {
    let ped = get_ped();
    if ped.is_null() { return; }
    let max = read_float(ped, PED_OFFSET_MAX_HEALTH);
    let old = read_float(ped, PED_OFFSET_HEALTH);
    write_float(ped, PED_OFFSET_HEALTH, max);
    log!("RustyMod: health {:.1} → {:.1} (max)", old, max);
}

/// Establece la armadura del jugador (0.0 – 100.0).
pub unsafe fn set_armor(val: f32) {
    let ped = get_ped();
    if ped.is_null() { return; }
    let clamped = val.min(100.0).max(0.0);
    let old = read_float(ped, PED_OFFSET_ARMOR);
    write_float(ped, PED_OFFSET_ARMOR, clamped);
    log!("RustyMod: armor {:.1} → {:.1}", old, clamped);
}

/// Establece la armadura al máximo (100).
pub unsafe fn restore_armor() {
    set_armor(100.0);
}

/// Lee el dinero del jugador — CPlayerInfo+0xB8 (i32), base 0xB7CD98.
#[inline]
pub unsafe fn get_money() -> i32 {
    let b = player_info_base();
    if b.is_null() { return 0; }
    (b.add(PLAYERINFO_OFFSET_MONEY) as *const i32).read()
}

/// Fija dinero real y mostrado (+0xB8 y +0xBC) para que el HUD se actualice.
#[inline]
pub unsafe fn set_money(v: i32) {
    let b = player_info_base();
    if b.is_null() { return; }
    let v = v.max(0).min(9_999_999);
    (b.add(PLAYERINFO_OFFSET_MONEY) as *mut i32).write(v);
    (b.add(0xBC) as *mut i32).write(v);
}

/// Suma dinero al jugador.
#[inline]
pub unsafe fn add_money(v: i32) { set_money(get_money() + v); }

/// Actualización por frame: detectar jugador disponible y manejar teclas de prueba.
pub unsafe fn update() {
    use crate::controls::just_pressed;
    use crate::hud;
    use crate::config;

    // F6: restaurar salud
    if just_pressed(config::key_health()) {
        if is_alive() {
            restore_health();
            // Texto de ayuda con la salud actual
            static MSG_HEALTH: &[u8] = b"Salud restaurada\0";
            hud::show_help(MSG_HEALTH.as_ptr(), true, true);
            log!("RustyMod: F6 -> salud restaurada");
        } else {
            log!("RustyMod: F6 -> sin jugador");
        }
    }

    // F7: restaurar armadura
    if just_pressed(config::key_armor()) {
        if is_alive() {
            restore_armor();
            static MSG_ARMOR: &[u8] = b"Armadura restaurada\0";
            hud::show_help(MSG_ARMOR.as_ptr(), true, false);
            log!("RustyMod: F7 -> armadura restaurada");
        } else {
            log!("RustyMod: F7 -> sin jugador");
        }
    }

    // F9: log de estado del jugador (diagnóstico)
    if just_pressed(config::key_reload()) {
        if is_alive() {
            let hp  = get_health();
            let mhp = get_max_health();
            let arm = get_armor();
            log!("RustyMod: F9 diagnostico → health={:.1}/{:.1} armor={:.1}", hp, mhp, arm);
        } else {
            log!("RustyMod: F9 -> sin jugador activo");
        }
    }
}
