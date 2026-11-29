// src/script/natives.rs — Implementation of every NativeFunc variant.
// Calls game functions via raw function pointers using verified addresses
// from crate::game.  All unsafe operations carry an inline safety comment.

extern crate alloc;
use alloc::string::String;
use alloc::vec::Vec;

use super::compiler::{NativeFunc, Value};
use super::opcodes;
use super::scm::ScmCall;
use super::vm::VmError;

// ── Public dispatch ──────────────────────────────────────────────────────────

pub fn call_native(func: &NativeFunc, args: &[Value]) -> Result<Value, VmError> {
    match func {
        NativeFunc::ShowHelp     => native_show_help(args),
        NativeFunc::ShowMessage  => native_show_message(args),
        NativeFunc::SetTime      => native_set_time(args),
        NativeFunc::GetHour      => native_get_hour(),
        NativeFunc::GetMinute    => native_get_minute(),
        NativeFunc::SetWeather   => native_set_weather(args),
        NativeFunc::SpawnRhino   => native_spawn(crate::game::CHEAT_SPAWN_RHINO),
        NativeFunc::SpawnHydra   => native_spawn(crate::game::CHEAT_SPAWN_HYDRA),
        NativeFunc::SpawnHunter  => native_spawn(crate::game::CHEAT_SPAWN_HUNTER),
        NativeFunc::SpawnMonster => native_spawn(crate::game::CHEAT_SPAWN_MONSTER),
        NativeFunc::SpawnHotring => native_spawn(crate::game::CHEAT_SPAWN_HOTRING),
        NativeFunc::SpawnStretch => native_spawn(crate::game::CHEAT_SPAWN_STRETCH),
        NativeFunc::SpawnCaddy   => native_spawn(crate::game::CHEAT_SPAWN_CADDY),
        // Blips
        NativeFunc::AddBlip        => native_add_blip(args),
        NativeFunc::AddBlipSprite  => native_add_blip_sprite(args),
        NativeFunc::SetBlipColour  => native_set_blip_colour(args),
        NativeFunc::SetBlipScale   => native_set_blip_scale(args),
        NativeFunc::SetBlipSprite  => native_set_blip_sprite(args),
        NativeFunc::SetBlipDisplay => native_set_blip_display(args),
        NativeFunc::RemoveBlip     => native_remove_blip(args),
        // Wanted
        NativeFunc::SetWanted    => native_set_wanted(args),
        NativeFunc::ClearWanted  => native_clear_wanted(),
        NativeFunc::SetMaxWanted => native_set_max_wanted(args),
        // Coronas
        NativeFunc::DrawCorona => native_draw_corona(args),
        // Puente SCM (Fase 3.6)
        NativeFunc::ScmProbe     => native_scm_probe(),
        NativeFunc::SpawnVehicle => native_spawn_vehicle(args),
        NativeFunc::CreateActor  => native_create_actor(args),
        NativeFunc::DeleteActor  => native_delete_actor(args),
        NativeFunc::GiveWeapon   => native_give_weapon(args),
        // Cinemáticas (Fase 5)
        NativeFunc::CameraFixed          => native_camera_fixed(args),
        NativeFunc::CameraPoint          => native_camera_point(args),
        NativeFunc::CameraRestore        => native_camera_restore(false),
        NativeFunc::CameraRestoreJumpcut => native_camera_restore(true),
        NativeFunc::CameraBehindPlayer   => native_camera_behind_player(),
        NativeFunc::CameraZoom           => native_camera_zoom(args),
        NativeFunc::FadeOut              => native_fade(args, 0),
        NativeFunc::FadeIn               => native_fade(args, 1),
        NativeFunc::FadeColour           => native_fade_colour(args),
        NativeFunc::FadeStatus           => native_fade_status(),
        NativeFunc::Widescreen           => native_widescreen(args),
        NativeFunc::TimeScale            => native_time_scale(args),
        NativeFunc::CutsceneLoad         => native_cutscene_load(args),
        NativeFunc::CutsceneStart        => scm_call0(opcodes::START_CUTSCENE, "START_CUTSCENE"),
        NativeFunc::CutsceneFinished     => native_cutscene_finished(),
        NativeFunc::CutsceneClear        => scm_call0(opcodes::CLEAR_CUTSCENE, "CLEAR_CUTSCENE"),
        NativeFunc::CutsceneOffset       => native_cutscene_offset(args),
        // Fase 6 grupo 1 — jugador principal
        NativeFunc::PlayerChar           => native_player_char(),
        NativeFunc::PlayerPlaying        => scm_cond(opcodes::IS_PLAYER_PLAYING, "IS_PLAYER_PLAYING"),
        NativeFunc::PlayerAlive          => native_player_alive(),
        NativeFunc::PlayerDead           => scm_cond(opcodes::IS_PLAYER_DEAD, "IS_PLAYER_DEAD"),
        NativeFunc::PlayerControl        => native_player_bool_cmd(opcodes::SET_PLAYER_CONTROL, "SET_PLAYER_CONTROL", args),
        NativeFunc::PlayerInvincible     => native_player_bool_cmd(opcodes::SET_PLAYER_INVINCIBLE, "SET_PLAYER_INVINCIBLE", args),
        // Fase 6 grupo 2
        NativeFunc::PlayerHealthAbove    => native_player_health_above(args),
        NativeFunc::PlayerArmorAdd       => native_player_float_cmd(opcodes::ADD_ARMOUR_TO_PLAYER, "ADD_ARMOUR_TO_PLAYER", args),
        NativeFunc::PlayerMaxHealthUp    => native_player_float_cmd(opcodes::INCREASE_PLAYER_MAX_HEALTH, "INCREASE_PLAYER_MAX_HEALTH", args),
        NativeFunc::PlayerMaxArmorUp     => native_player_float_cmd(opcodes::INCREASE_PLAYER_MAX_ARMOUR, "INCREASE_PLAYER_MAX_ARMOUR", args),
        NativeFunc::PlayerMaxArmor       => native_player_max_armor(),
        // Fase 6 grupo 3
        NativeFunc::WantedNoDrop         => native_wanted_no_drop(args),
        NativeFunc::IsWanted             => native_is_wanted(args),
        NativeFunc::StoreWanted          => native_store_wanted(),
        NativeFunc::WantedMultiplier     => native_wanted_multiplier(args),
        NativeFunc::WantedFlashing       => native_wanted_flashing(),
        NativeFunc::PlayerMoneyAdd       => native_money_add(args),
        NativeFunc::PlayerMoneyAbove     => native_money_above(args),
        NativeFunc::PlayerGiveWeapon     => native_player_give_weapon(args),
        NativeFunc::PlayerAmmo           => native_player_ammo(opcodes::SET_CHAR_AMMO, "SET_CHAR_AMMO", args),
        NativeFunc::PlayerAmmoAdd        => native_player_ammo(opcodes::ADD_AMMO_TO_CHAR, "ADD_AMMO_TO_CHAR", args),
        NativeFunc::SphereAdd            => native_sphere_add(args),
        NativeFunc::SphereRemove         => native_sphere_remove(args),
        NativeFunc::MarkerAdd            => native_marker_add(args),
        NativeFunc::MarkerRemove         => native_marker_remove(args),
        NativeFunc::MarkerClearAll       => native_marker_clear_all(),
        NativeFunc::PlayerInArea         => native_player_in_area(args),
        NativeFunc::PlayerNear           => native_player_near(args),
        // Wait is handled directly by the VM's Opcode::Wait, never reaches here.
        NativeFunc::Wait => Err(VmError {
            msg: String::from("wait() must be compiled to Opcode::Wait"),
            line: 0,
        }),
    }
}

// ── Argument coercions ───────────────────────────────────────────────────────

fn arg_str(args: &[Value], idx: usize) -> Result<&str, VmError> {
    match args.get(idx) {
        Some(Value::Str(s)) => Ok(s.as_str()),
        _ => Err(VmError { msg: String::from("expected string argument"), line: 0 }),
    }
}

fn arg_i32(args: &[Value], idx: usize) -> Result<i32, VmError> {
    match args.get(idx) {
        Some(Value::Int(v))   => Ok(*v),
        Some(Value::Float(v)) => Ok(*v as i32),
        _ => Err(VmError { msg: String::from("expected integer argument"), line: 0 }),
    }
}

fn arg_f32(args: &[Value], idx: usize) -> Result<f32, VmError> {
    match args.get(idx) {
        Some(Value::Float(v)) => Ok(*v),
        Some(Value::Int(v))   => Ok(*v as f32),
        _ => Err(VmError { msg: String::from("expected float argument"), line: 0 }),
    }
}

// ── String → null-terminated byte buffer ────────────────────────────────────
// GTA SA native functions expect a *const u8 pointing to a null-terminated C
// string encoded in Windows-1252.  For calls that copy the text (SetHelpMessage)
// a temporary Vec<u8> is enough.  Calls that keep the pointer (AddMessageJumpQ)
// must use the persistent arena further down.

fn to_cstring(s: &str, max_len: usize) -> Vec<u8> {
    let mut buf: Vec<u8> = Vec::with_capacity(max_len + 1);
    for c in s.chars() {
        if buf.len() >= max_len {
            break;
        }
        buf.push(cp1252_byte(c));
    }
    buf.push(0); // null terminator
    buf
}

/// GTA SA renders text with the Windows-1252 charset, not UTF-8.  Rust strings
/// are UTF-8, so "ñ" (C3 B1) would be drawn as two garbage glyphs.  Translate
/// the characters that matter and degrade anything else to '?'.  ASCII is
/// unchanged, which is the common case.
fn cp1252_byte(c: char) -> u8 {
    match c {
        '\u{0000}'..='\u{007F}' => c as u8,
        '\u{00A0}'..='\u{00FF}' => c as u8, // Latin-1 is identity in CP1252
        '\u{20AC}' => 0x80, // €
        '\u{201A}' => 0x82, // ‚
        '\u{0192}' => 0x83, // ƒ
        '\u{201E}' => 0x84, // „
        '\u{2026}' => 0x85, // …
        '\u{2020}' => 0x86, // †
        '\u{2021}' => 0x87, // ‡
        '\u{02C6}' => 0x88, // ˆ
        '\u{2030}' => 0x89, // ‰
        '\u{0160}' => 0x8A, // Š
        '\u{2039}' => 0x8B, // ‹
        '\u{0152}' => 0x8C, // Œ
        '\u{017D}' => 0x8E, // Ž
        '\u{2018}' => 0x91, // ‘
        '\u{2019}' => 0x92, // ’
        '\u{201C}' => 0x93, // “
        '\u{201D}' => 0x94, // ”
        '\u{2022}' => 0x95, // •
        '\u{2013}' => 0x96, // –
        '\u{2014}' => 0x97, // —
        '\u{02DC}' => 0x98, // ˜
        '\u{2122}' => 0x99, // ™
        '\u{0161}' => 0x9A, // š
        '\u{203A}' => 0x9B, // ›
        '\u{0153}' => 0x9C, // œ
        '\u{017E}' => 0x9E, // ž
        '\u{0178}' => 0x9F, // Ÿ
        _ => b'?',
    }
}

// ── show_help(text: string) ──────────────────────────────────────────────────

fn native_show_help(args: &[Value]) -> Result<Value, VmError> {
    if args.len() != 1 {
        return Err(VmError { msg: String::from("show_help expects 1 argument"), line: 0 });
    }
    let text = arg_str(args, 0)?;
    let buf  = to_cstring(text, 127);

    crate::log!("show_help: text='{}', calling SetHelpMessage @ 0x{:08X}", text, crate::game::SET_HELP_MESSAGE);
    // Safety: buf is valid for the duration of this call; SetHelpMessage is a
    // cdecl function at a verified address; we are on the game thread.
    unsafe {
        let fn_ptr: unsafe extern "C" fn(*const u8, u8, u8, u8) =
            core::mem::transmute(crate::game::SET_HELP_MESSAGE);
        fn_ptr(buf.as_ptr(), 1u8, 0u8, 0u8);
    }
    crate::log!("show_help: returned from SetHelpMessage");
    Ok(Value::Nil)
}

// ── show_message(text: string, time_ms: int) ─────────────────────────────────
//
// LIFETIME WARNING — verified with Ghidra (GTA SA 1.0 US):
//
//   FUN_0069F1E0 (CMessages::AddMessageJumpQ)
//     FUN_0069db70(&local_320, param_1, 400);  // bounded copy into a LOCAL buffer
//     FUN_0069e160(&local_320);                // processes ~...~ colour codes
//     ...
//     DAT_00C1A7F0 = param_1;                  // stores the CALLER's pointer
//
// The render path reads DAT_00C1A7F0 in later frames (28 xrefs in .text), so
// the text buffer MUST outlive the call.  Passing a temporary Vec<u8> here
// (as v0.1 did) left a dangling pointer and nothing was drawn on screen.
// We therefore keep the text in a static ring of slots.  The game itself only
// copies 400 bytes (including the NUL) in FUN_0069db70, so 400 is the slot
// size.  The message queue holds 8 entries (FUN_0069E360: `sVar4 < 8`) and the
// briefs history holds 20 (`FUN_0069DD50`: `0x13 < uVar3` break); both keep the
// raw pointer, so we keep 32 slots to cover both without overwriting text that
// is still reachable.
//
// Call convention (from the decompiled signature): the game calls it as
// `AddMessageJumpQ(resolved_text, time_ms:u32, flags:u16, add_to_briefs:bool)`
// with (text, ms, 1, 1), e.g. in FUN_005B1720.  Under cdecl every slot is 4
// bytes; the callee only reads the low 16 bits of `flags`.

const MSG_SLOTS:    usize = 32;
const MSG_SLOT_LEN: usize = 400;

static mut MSG_ARENA: [[u8; MSG_SLOT_LEN]; MSG_SLOTS] = [[0u8; MSG_SLOT_LEN]; MSG_SLOTS];
static mut MSG_NEXT:  usize = 0;

/// Copy `text` into the next static slot and return a pointer that stays valid
/// after this call returns (the game keeps it until the message expires).
unsafe fn store_message_text(text: &str) -> *const u8 {
    let slot = MSG_NEXT;
    MSG_NEXT = if slot + 1 == MSG_SLOTS { 0 } else { slot + 1 };

    let base = core::ptr::addr_of_mut!(MSG_ARENA) as *mut u8;
    let dst  = base.add(slot * MSG_SLOT_LEN);

    // Encode as CP1252 (the game's charset).  The slot keeps the NUL terminator
    // because the game walks the string one byte at a time in later frames.
    let mut len = 0;
    for c in text.chars() {
        if len >= MSG_SLOT_LEN - 1 {
            break;
        }
        dst.add(len).write(cp1252_byte(c));
        len += 1;
    }
    dst.add(len).write(0);
    dst as *const u8
}

fn native_show_message(args: &[Value]) -> Result<Value, VmError> {
    if args.len() != 2 {
        return Err(VmError { msg: String::from("show_message expects 2 arguments"), line: 0 });
    }
    let text       = arg_str(args, 0)?;
    let time_value = arg_i32(args, 1)?;
    if !(0..=u16::MAX as i32).contains(&time_value) {
        return Err(VmError { msg: String::from("show_message time_ms must be between 0 and 65535"), line: 0 });
    }

    // Safety: store_message_text returns a pointer into a static, writable
    // arena that lives for the whole process.  The game thread is the only
    // writer and the only reader.  AddMessageJumpQ is a __cdecl function at a
    // verified address (docs/evidence/add_message_jumpq.md).
    unsafe {
        let ptr = store_message_text(text);
        let fn_ptr: unsafe extern "C" fn(*const u8, u32, u32, u32) =
            core::mem::transmute(crate::game::ADD_MESSAGE_JUMPQ);
        fn_ptr(ptr, time_value as u32, 1, 1);
    }
    Ok(Value::Nil)
}

// ── set_time(hour: int, minute: int) ─────────────────────────────────────────

fn native_set_time(args: &[Value]) -> Result<Value, VmError> {
    let hour   = arg_i32(args, 0)?.clamp(0, 23) as u8;
    let minute = arg_i32(args, 1)?.clamp(0, 59) as u8;

    // Safety: CLOCK_HOURS and CLOCK_MINUTES are verified static global addresses
    // in the GTA SA binary with no ASLR; writing a u8 is atomic on x86.
    unsafe {
        (crate::game::CLOCK_HOURS   as *mut u8).write(hour);
        (crate::game::CLOCK_MINUTES as *mut u8).write(minute);
    }
    crate::log!("RustyScript: set_time({}, {})", hour, minute);
    Ok(Value::Nil)
}

// ── get_hour() -> int ────────────────────────────────────────────────────────

fn native_get_hour() -> Result<Value, VmError> {
    // Safety: CLOCK_HOURS is a verified static address; read-only u8 access.
    let h = unsafe { (crate::game::CLOCK_HOURS as *const u8).read() };
    Ok(Value::Int(h as i32))
}

// ── get_minute() -> int ──────────────────────────────────────────────────────

fn native_get_minute() -> Result<Value, VmError> {
    // Safety: CLOCK_MINUTES is a verified static address; read-only u8 access.
    let m = unsafe { (crate::game::CLOCK_MINUTES as *const u8).read() };
    Ok(Value::Int(m as i32))
}

// ── set_weather(id: int) ─────────────────────────────────────────────────────

fn native_set_weather(args: &[Value]) -> Result<Value, VmError> {
    let id = arg_i32(args, 0)? as u16;

    // Safety: WEATHER_OLD / WEATHER_NEW are verified static addresses; u16 write.
    unsafe {
        (crate::game::WEATHER_OLD as *mut u16).write(id);
        (crate::game::WEATHER_NEW as *mut u16).write(id);
    }
    crate::log!("RustyScript: set_weather({})", id);
    Ok(Value::Nil)
}

// ── spawn_* helpers ──────────────────────────────────────────────────────────

fn native_spawn(stub_addr: usize) -> Result<Value, VmError> {
    // Require a live player before spawning to avoid crashing on the main menu.
    // Safety: get_ped() reads through verified pointer chains; null check guards
    // the dereference.
    let ped = unsafe { crate::player::get_ped() };
    if ped.is_null() {
        return Err(VmError { msg: String::from("error[E13]: player not available"), line: 0 });
    }

    // Safety: stub_addr is a verified ALTA-confidence cheat stub at a fixed
    // address in the GTA SA binary (no ASLR).  The stub is a 12-byte cdecl
    // leaf function that takes no arguments and returns void.
    unsafe {
        let fn_ptr: unsafe extern "C" fn() = core::mem::transmute(stub_addr);
        fn_ptr();
    }
    crate::log!("RustyScript: spawn @ 0x{:08X}", stub_addr);
    Ok(Value::Nil)
}

// ════════════════════════════════════════════════════════════════════════════
// BLIPS DEL RADAR
// ════════════════════════════════════════════════════════════════════════════
//
// Todas las funciones del radar son __cdecl con el handle (i32) devuelto en EAX.
// El handle == 0xFFFFFFFF (-1 en i32) significa "sin slot libre"; en ese caso
// devolvemos Value::Int(-1) para que el script pueda comprobarlo.
//
// Firmas y layout del array verificados en Ghidra; ver docs/evidence/blips.md.

// add_blip(x: float, y: float, z: float) -> int
//
// Llama a CRadar::SetCoordBlip con tipo 4 (COORD/checkpoint), display 3 (ambos),
// y escala 3 (igual que el opcode SCM 0x018A).  Devuelve el handle del blip.
fn native_add_blip(args: &[Value]) -> Result<Value, VmError> {
    let x = arg_f32(args, 0)?;
    let y = arg_f32(args, 1)?;
    let z = arg_f32(args, 2)?;
    // Safety: SetCoordBlip es una función cdecl a dirección verificada.
    // Es segura en el hilo del juego con argumentos en rango; devuelve el handle.
    let handle = unsafe {
        type Fn = unsafe extern "C" fn(u8, f32, f32, f32, u32, u8, *const u8) -> i32;
        let f: Fn = core::mem::transmute(crate::game::RADAR_SET_COORD_BLIP);
        // type=4 (COORD), ignored=5, display=3, name=null
        let h = f(4, x, y, z, 5, 3, core::ptr::null());
        // Set scale 3 to match the standard SCM behaviour (0x018A).
        if h != -1 {
            type Fn2 = unsafe extern "C" fn(i32, u32);
            let f2: Fn2 = core::mem::transmute(crate::game::RADAR_CHANGE_BLIP_SCALE);
            f2(h, 3);
        }
        h
    };
    crate::log!("add_blip({},{},{}) -> {}", x, y, z, handle);
    Ok(Value::Int(handle))
}

// add_blip_sprite(x: float, y: float, z: float, sprite: int) -> int
//
// Equivalente al opcode SCM 0x02A8: SetCoordBlip(4,...) + SetBlipSprite.
// El sprite debe ser 1..63 (0 = sin icono).
fn native_add_blip_sprite(args: &[Value]) -> Result<Value, VmError> {
    let x      = arg_f32(args, 0)?;
    let y      = arg_f32(args, 1)?;
    let z      = arg_f32(args, 2)?;
    let sprite = arg_i32(args, 3)?.clamp(0, 63) as u8;
    let handle = unsafe {
        type Fn = unsafe extern "C" fn(u8, f32, f32, f32, u32, u8, *const u8) -> i32;
        let f: Fn = core::mem::transmute(crate::game::RADAR_SET_COORD_BLIP);
        let h = f(4, x, y, z, 5, 3, core::ptr::null());
        if h != -1 {
            type Fn2 = unsafe extern "C" fn(i32, u8);
            let f2: Fn2 = core::mem::transmute(crate::game::RADAR_SET_BLIP_SPRITE);
            f2(h, sprite);
        }
        h
    };
    crate::log!("add_blip_sprite({},{},{},s={}) -> {}", x, y, z, sprite, handle);
    Ok(Value::Int(handle))
}

// set_blip_colour(handle: int, colour: int)
//
// eBlipColour: 0 rojo · 1 verde · 2 azul · 3 blanco · 4 amarillo · 7 amenaza · 8 destino
fn native_set_blip_colour(args: &[Value]) -> Result<Value, VmError> {
    let handle  = arg_i32(args, 0)?;
    let colour  = arg_i32(args, 1)? as u32;
    if handle == -1 { return Ok(Value::Nil); }
    // Safety: ChangeBlipColour valida el handle internamente (no crashea con handle inválido).
    unsafe {
        type Fn = unsafe extern "C" fn(i32, u32);
        let f: Fn = core::mem::transmute(crate::game::RADAR_CHANGE_BLIP_COLOUR);
        f(handle, colour);
    }
    Ok(Value::Nil)
}

// set_blip_scale(handle: int, size: int)
fn native_set_blip_scale(args: &[Value]) -> Result<Value, VmError> {
    let handle = arg_i32(args, 0)?;
    let size   = arg_i32(args, 1)? as u32;
    if handle == -1 { return Ok(Value::Nil); }
    unsafe {
        type Fn = unsafe extern "C" fn(i32, u32);
        let f: Fn = core::mem::transmute(crate::game::RADAR_CHANGE_BLIP_SCALE);
        f(handle, size);
    }
    Ok(Value::Nil)
}

// set_blip_sprite(handle: int, sprite: int)
fn native_set_blip_sprite(args: &[Value]) -> Result<Value, VmError> {
    let handle = arg_i32(args, 0)?;
    let sprite = arg_i32(args, 1)?.clamp(0, 63) as u8;
    if handle == -1 { return Ok(Value::Nil); }
    unsafe {
        type Fn = unsafe extern "C" fn(i32, u8);
        let f: Fn = core::mem::transmute(crate::game::RADAR_SET_BLIP_SPRITE);
        f(handle, sprite);
    }
    Ok(Value::Nil)
}

// set_blip_display(handle: int, display: int)
// display: 0 ninguno · 1 solo marcador · 2 solo icono · 3 ambos
fn native_set_blip_display(args: &[Value]) -> Result<Value, VmError> {
    let handle  = arg_i32(args, 0)?;
    let display = arg_i32(args, 1)? as u32;
    if handle == -1 { return Ok(Value::Nil); }
    unsafe {
        type Fn = unsafe extern "C" fn(i32, u32);
        let f: Fn = core::mem::transmute(crate::game::RADAR_CHANGE_BLIP_DISPLAY);
        f(handle, display);
    }
    Ok(Value::Nil)
}

// remove_blip(handle: int)
fn native_remove_blip(args: &[Value]) -> Result<Value, VmError> {
    let handle = arg_i32(args, 0)?;
    if handle == -1 { return Ok(Value::Nil); }
    // Safety: ClearBlip valida el handle antes de escribir; no crashea con handle inválido.
    unsafe {
        type Fn = unsafe extern "C" fn(i32);
        let f: Fn = core::mem::transmute(crate::game::RADAR_CLEAR_BLIP);
        f(handle);
    }
    crate::log!("remove_blip({})", handle);
    Ok(Value::Nil)
}

// ════════════════════════════════════════════════════════════════════════════
// NIVEL DE BÚSQUEDA (WANTED)
// ════════════════════════════════════════════════════════════════════════════
//
// La cadena de punteros verificada es:
//   *(0xB7CD98 + 0x00) = m_pPed (CPed*)
//   *(m_pPed + 0x480)  = m_pPlayerData (CPlayerData*)
//   *(m_pPlayerData)   = m_pWanted (CWanted*)
//
// La escritura SIEMPRE pasa por CWanted::SetWantedLevel (0x562470, __thiscall)
// para que el motor actualice caos, delitos y el HUD correctamente.
// NUNCA escribir +0x2C directamente.
//
// Ver docs/evidence/wanted.md para la tabla completa de caos y trampas.

// set_wanted(level: int)
// Fija el nivel de búsqueda (0..6) pasando por CPlayerPed::SetWantedLevel (0x609F10),
// igual que hace plugin-sdk: el propio juego resuelve ped → CPlayerData → CWanted
// y mantiene sincronizados caos, delitos y HUD. Evita resolvers manuales de punteros.
fn native_set_wanted(args: &[Value]) -> Result<Value, VmError> {
    let level = arg_i32(args, 0)?.clamp(0, 6);
    // Safety: get_ped() valida la cadena CPools→CPed; CPed::SetWantedLevel es
    // __thiscall con ECX = CPed* y 1 argumento (RET 4, callee limpia la pila).
    unsafe {
        let ped = crate::player::get_ped();
        if ped.is_null() {
            return Err(VmError { msg: String::from("set_wanted: jugador no disponible"), line: 0 });
        }
        call_thiscall_1arg(crate::game::CPED_SET_WANTED_LEVEL, ped, level);
    }
    crate::log!("set_wanted({})", level);
    Ok(Value::Nil)
}

// clear_wanted()
fn native_clear_wanted() -> Result<Value, VmError> {
    native_set_wanted(&[Value::Int(0)])
}

// set_max_wanted(level: int)
// Fija el techo global de estrellas (0..6).  Llama a SetMaximumWantedLevel (cdecl).
fn native_set_max_wanted(args: &[Value]) -> Result<Value, VmError> {
    let level = arg_i32(args, 0)?.clamp(0, 6);
    // Safety: SetMaximumWantedLevel es __cdecl con 1 arg entero.
    // Valores > 6 se ignoran según el decompilado (jump-table sin rama > 6).
    unsafe {
        type Fn = unsafe extern "C" fn(i32);
        let f: Fn = core::mem::transmute(crate::game::SET_MAX_WANTED_LEVEL);
        f(level);
    }
    crate::log!("set_max_wanted({})", level);
    Ok(Value::Nil)
}

/// Llama a una función __thiscall(this, arg0: i32).
/// En MSVC 32-bit __thiscall: `this` va en ECX, args en la pila.
/// El CALLEE limpia la pila (RET n), igual que __stdcall.
/// Por eso NO se hace add esp,4 después del call.
#[inline(never)]
unsafe fn call_thiscall_1arg(addr: usize, this: *mut u8, arg: i32) {
    core::arch::asm!(
        "mov ecx, {this}",   // ECX = this
        "sub esp, 4",        // hueco para el argumento
        "mov [esp], {arg}",  // [esp] = arg
        "call {addr}",       // callee hace RET 4 → limpia los 4 bytes
        // NO add esp, 4 — el callee ya limpió la pila
        this = in(reg) this,
        arg  = in(reg) arg,
        addr = in(reg) addr,
        out("eax") _,
        out("ecx") _,
        out("edx") _,
    );
}

// ════════════════════════════════════════════════════════════════════════════
// CORONAS 3D
// ════════════════════════════════════════════════════════════════════════════
//
// CCoronas::RegisterCorona (variante "por tipo") = 0x6FC580.
// Firma decompilada (21 argumentos cdecl):
//   RegisterCorona(id, pTex, r, g, b, alpha, &pos, radius, farClip, type,
//                  flare, reflect, checkObstacles, unused, nearClip,
//                  unused2, fadeSpeed, unused3, unused4, unused5, unused6)
// La variante 0x6FC580 recibe tipo (u8) en lugar de pTex y lo convierte:
//   pTex = gpCoronaTexture[tipo]
// Tipos disponibles: 0 DEFAULT · 1 MOON · 2 REFLECTION · 3..N otros
//
// draw_corona se llama CADA FRAME para mantener la corona visible (igual que
// el opcode SCM 0x04D5 "draw corona").  El id se calcula a partir de un
// contador estático incremental; como el script solo crea coronas desde sitios
// de llamada fijos en el código, el id es estable por frame.
//
// Ver docs/evidence/markers.md §4 y §5 para los argumentos completos.

static mut CORONA_NEXT_ID: u32 = 0x1000; // base alejada de ids del SCM

// draw_corona(x: float, y: float, z: float, radius: float, r: int, g: int, b: int)
//
// Dibuja una corona blanca (tipo 0) en la posición dada con color RGB.
// Debe llamarse cada frame para que permanezca visible.
fn native_draw_corona(args: &[Value]) -> Result<Value, VmError> {
    let x      = arg_f32(args, 0)?;
    let y      = arg_f32(args, 1)?;
    let z      = arg_f32(args, 2)?;
    let radius = arg_f32(args, 3)?;
    let r      = arg_i32(args, 4)?.clamp(0, 255) as u8;
    let g      = arg_i32(args, 5)?.clamp(0, 255) as u8;
    let b      = arg_i32(args, 6)?.clamp(0, 255) as u8;

    // Safety: RegisterCorona (overload tipo) es __cdecl con 21 argumentos.
    // &pos es un puntero a un array [f32; 3] en la pila; la función solo lee
    // tres f32 consecutivos (x, y, z) durante la llamada, así que la vida
    // del array en la pila es suficiente.
    // El id estático es único por punto de llamada (el script solo llega aquí
    // desde un único call-site por frame), lo que garantiza que el motor
    // reutilice el slot de corona en lugar de crear uno nuevo cada frame.
    unsafe {
        let id = CORONA_NEXT_ID;
        // No incrementar: queremos el mismo id cada frame para reutilizar el slot.
        // Si el script necesita varias coronas simultáneas, debe hacerlo en frames
        // separados (el SCM tampoco tiene otro mecanismo).

        let pos: [f32; 3] = [x, y, z];

        // Firma efectiva de la variante "tipo":
        //   void RegisterCorona(u32 id, void* unused0, u8 r, u8 g, u8 b, u8 alpha,
        //                       const float* pos, f32 radius, f32 farClip, u8 tipo,
        //                       u8 flare, u8 reflect, u8 checkObs, u8 unused1,
        //                       f32 nearClip, u8 unused2, f32 fadeSpeed,
        //                       u8 unused3, f32 unused4, u8 unused5, u8 unused6)
        // Los tipos de args son los que el motor empuja a la pila; los `u8` se
        // expanden a u32 en cdecl (no se usa struct packing).
        type Fn = unsafe extern "C" fn(
            u32,          // id
            *const u8,    // pTex (ignorado en la variante tipo; motor lo reemplaza)
            u32, u32, u32, u32,   // r, g, b, alpha
            *const f32,   // &pos
            f32,          // radius
            f32,          // farClip
            u32,          // tipo corona (0 = DEFAULT)
            u32,          // flare (0 = ninguno)
            u32,          // reflejar en suelo (0)
            u32,          // comprobar obstáculos (0)
            u32,          // unused
            f32,          // nearClip
            u32,          // unused
            f32,          // fadeSpeed
            u32,          // unused
            f32,          // unused
            u32,          // unused
            u32,          // unused
        );
        let f: Fn = core::mem::transmute(crate::game::CORONAS_REGISTER_CORONA_TYPE);
        f(
            id,
            core::ptr::null(),              // pTex: ignorado (overload tipo)
            r as u32, g as u32, b as u32,
            0xFF,                           // alpha = opaco
            pos.as_ptr(),
            radius,
            450.0_f32,                      // farClip: distancia máxima de visión
            0_u32,                          // tipo 0 = DEFAULT
            0_u32,                          // sin flare
            0_u32, 0_u32, 0_u32,
            0.2_f32,                        // nearClip
            0_u32,
            1.5_f32,                        // fadeSpeed
            0_u32,
            15.0_f32,                       // unused fadeout range
            0_u32, 0_u32,
        );
    }
    Ok(Value::Nil)
}

// ════════════════════════════════════════════════════════════════════════════
// FASE 3.6 — NATIVAS A TRAVES DEL PUENTE SCM
// ════════════════════════════════════════════════════════════════════════════
//
// Los handles son i32 opacos (el propio SCM los devuelve como int). Se registran
// en una tabla interna para que delete_actor / give_weapon no acepten valores
// arbitrarios del script. Ningún puntero se expone al lenguaje.

const MAX_TRACKED: usize = 64;

#[derive(Clone, Copy)]
struct Tracked {
    scm: i32,
    generation: u16,
}
static mut TRACKED: [Tracked; MAX_TRACKED] = [Tracked { scm: -1, generation: 0 }; MAX_TRACKED];

/// Registra un handle SCM y devuelve un `Value::Handle` con generación.
unsafe fn track_handle(scm: i32) -> Value {
    if scm == -1 { return Value::Int(-1); }
    for (i, slot) in TRACKED.iter_mut().enumerate() {
        if slot.scm == -1 {
            slot.scm = scm;
            slot.generation = slot.generation.wrapping_add(1);
            return Value::Handle(((slot.generation as u32) << 16) | i as u32);
        }
    }
    Value::Int(-1)
}

/// Extrae el handle SCM validando índice y generación.
unsafe fn resolve_handle(v: &Value) -> Option<i32> {
    let packed = match v {
        Value::Handle(h) => *h,
        Value::Int(i) if *i >= 0 => *i as u32, // compatibilidad con scripts antiguos
        _ => return None,
    };
    let idx = (packed & 0xFFFF) as usize;
    let gen = (packed >> 16) as u16;
    if idx >= MAX_TRACKED { return None; }
    let slot = TRACKED[idx];
    if slot.scm == -1 || slot.generation != gen { return None; }
    Some(slot.scm)
}

unsafe fn untrack_handle(v: &Value) {
    if let Some(scm) = resolve_handle(v) {
        for slot in TRACKED.iter_mut() {
            if slot.scm == scm {
                slot.scm = -1; // la generación se incrementa al reutilizar el slot
                return;
            }
        }
    }
}

fn scm_err(e: super::scm::ScmError) -> VmError {
    VmError { msg: alloc::format!("error[E10]: SCM {:?}", e), line: 0 }
}

/// Prueba opt-in del puente: ejecuta WAIT 0 y devuelve true si el motor respondió.
fn native_scm_probe() -> Result<Value, VmError> {
    if !crate::config::scm_probe() {
        return Err(VmError { msg: String::from("scm_probe desactivado (RustyScript.toml: scm_probe)"), line: 0 });
    }
    let cond = ScmCall::new(opcodes::WAIT)
        .arg_i32(0)
        .call()
        .map_err(scm_err)?;
    crate::log!("SCM probe: WAIT 0 -> cond={}", cond);
    Ok(Value::Bool(cond))
}

/// Pide el modelo y comprueba si ya está cargado. Devuelve false la primera vez.
unsafe fn ensure_model_loaded(model: i32) -> Result<bool, VmError> {
    ScmCall::new(opcodes::REQUEST_MODEL)
        .arg_i32(model)
        .call()
        .map_err(scm_err)?;
    ScmCall::new(opcodes::HAS_MODEL_LOADED)
        .arg_i32(model)
        .call()
        .map_err(scm_err)
}

/// spawn_vehicle(model, x, y, z) -> handle. Usa CREATE_CAR (0x00A5) con las
/// coordenadas que elige el script. Si el modelo aún no cargó, devuelve -1
/// y el script debe repetir la llamada en el siguiente frame.
fn native_spawn_vehicle(args: &[Value]) -> Result<Value, VmError> {
    let model = arg_i32(args, 0)?;
    let x = arg_f32(args, 1)?;
    let y = arg_f32(args, 2)?;
    let z = arg_f32(args, 3)?;
    unsafe {
        if !ensure_model_loaded(model)? { return Ok(Value::Int(-1)); }
        let mut handle = -1i32;
        ScmCall::new(opcodes::CREATE_CAR)
            .arg_i32(model)
            .arg_f32(x).arg_f32(y).arg_f32(z)
            .out_i32(&mut handle)
            .call()
            .map_err(scm_err)?;
        let h = track_handle(handle);
        crate::log!("SCM CREATE_CAR(model={}, {:.1},{:.1},{:.1}) -> {:?}", model, x, y, z, h);
        Ok(h)
    }
}

/// create_actor(model, x, y, z) -> handle. Usa CREATE_CHAR (0x009A) con
/// pedType CIVMALE (4) y coordenadas elegidas por el script.
fn native_create_actor(args: &[Value]) -> Result<Value, VmError> {
    let model = arg_i32(args, 0)?;
    let x = arg_f32(args, 1)?;
    let y = arg_f32(args, 2)?;
    let z = arg_f32(args, 3)?;
    unsafe {
        if !ensure_model_loaded(model)? { return Ok(Value::Int(-1)); }
        let mut handle = -1i32;
        ScmCall::new(opcodes::CREATE_CHAR)
            .arg_i32(4)        // PED_TYPE_CIVMALE
            .arg_i32(model)
            .arg_f32(x).arg_f32(y).arg_f32(z)
            .out_i32(&mut handle)
            .call()
            .map_err(scm_err)?;
        let h = track_handle(handle);
        crate::log!("SCM CREATE_CHAR(model={}, {:.1},{:.1},{:.1}) -> {:?}", model, x, y, z, h);
        Ok(h)
    }
}

/// delete_actor(handle) — DELETE_CHAR (0x009B), solo handles registrados.
fn native_delete_actor(args: &[Value]) -> Result<Value, VmError> {
    unsafe {
        let scm = resolve_handle(&args[0]).ok_or_else(|| VmError {
            msg: String::from("error[E12]: handle desconocido o generación inválida"), line: 0,
        })?;
        ScmCall::new(opcodes::DELETE_CHAR).arg_i32(scm).call().map_err(scm_err)?;
        untrack_handle(&args[0]);
        crate::log!("SCM DELETE_CHAR({})", scm);
    }
    Ok(Value::Nil)
}

/// give_weapon(handle, weapon, ammo) — GIVE_WEAPON_TO_CHAR (0x01B2).
fn native_give_weapon(args: &[Value]) -> Result<Value, VmError> {
    let weapon = arg_i32(args, 1)?;
    let ammo   = arg_i32(args, 2)?;
    unsafe {
        let scm = resolve_handle(&args[0]).ok_or_else(|| VmError {
            msg: String::from("error[E12]: handle desconocido o generación inválida"), line: 0,
        })?;
        ScmCall::new(opcodes::GIVE_WEAPON_TO_CHAR)
            .arg_i32(scm).arg_i32(weapon).arg_i32(ammo)
            .call()
            .map_err(scm_err)?;
        crate::log!("SCM GIVE_WEAPON_TO_CHAR({}, weapon={}, ammo={})", scm, weapon, ammo);
    }
    Ok(Value::Nil)
}

// ════════════════════════════════════════════════════════════════════════════
// FASE 5 — CINEMÁTICAS (cámara, fade, widescreen y cutscenes)
// ════════════════════════════════════════════════════════════════════════════
//
// Fuente: plugin-sdk ScriptCommandNames.h (bloque GTA SA) y CCamera.h.
// Todas pasan por el puente SCM; el estado lo gestiona el propio motor.

fn scm_call0(id: u32, name: &str) -> Result<Value, VmError> {
    ScmCall::new(id).call().map_err(scm_err)?;
    crate::log!("SCM {}", name);
    Ok(Value::Nil)
}

fn arg_bool(args: &[Value], idx: usize) -> Result<bool, VmError> {
    match args.get(idx) {
        Some(Value::Bool(b)) => Ok(*b),
        Some(Value::Int(n))  => Ok(*n != 0),
        _ => Err(VmError { msg: String::from("expected bool"), line: 0 }),
    }
}

/// Estado de cámara "fija". El opcode 015F solo dura un frame: CLEO lo repite
/// en un bucle; RustyScript lo reaplica desde `tick_camera()` cada frame.
#[derive(Clone, Copy, Debug, PartialEq)]
struct CameraState {
    fixed:      bool,
    pos:        [f32; 3],
    target:     [f32; 3],
    point:      bool,
    point_mode: i32,
}

impl Default for CameraState {
    fn default() -> Self {
        Self { fixed: false, pos: [0.0; 3], target: [0.0; 3], point: false, point_mode: 2 }
    }
}

static mut CAMERA_STATE: CameraState = CameraState {
    fixed: false, pos: [0.0; 3], target: [0.0; 3], point: false, point_mode: 2,
};

unsafe fn read_camera_state() -> CameraState {
    core::ptr::addr_of!(CAMERA_STATE).read()
}

/// Se llama una vez por frame desde hook::tick(). Sin logs (evita llenar el archivo).
pub unsafe fn tick_camera() {
    let s = read_camera_state();
    if s.fixed {
        // 015F: posición de cámara + up-offset. El juego usa (0,0,0) en el up-offset;
        // el punto al que mirar va en 0160 (ver handler en evidence/cinematics.md).
        let mut c = ScmCall::new(opcodes::SET_FIXED_CAMERA_POSITION);
        for v in s.pos { c.arg_f32(v); }
        c.arg_f32(0.0).arg_f32(0.0).arg_f32(0.0);
        let _ = c.call();
    }
    if s.point {
        let mut c = ScmCall::new(opcodes::POINT_CAMERA_AT_POINT);
        for v in s.target { c.arg_f32(v); }
        c.arg_i32(s.point_mode);
        let _ = c.call();
    }
}

/// SET_FIXED_CAMERA_POSITION 0x015F — 6 floats. Activa el modo fijo persistente.
fn native_camera_fixed(args: &[Value]) -> Result<Value, VmError> {
    let mut pos = [0f32; 3];
    let mut target = [0f32; 3];
    for i in 0..3 {
        pos[i] = arg_f32(args, i)?;
        target[i] = arg_f32(args, i + 3)?;
    }
    unsafe {
        // 015F y 0160 DEBEN aplicarse juntos: 015F pone la posición (source) y
        // 0160 toma el control con el punto de mira (who=1, mode FIXED).
        CAMERA_STATE = CameraState { fixed: true, pos, target, point: true, point_mode: 2 };
        tick_camera();
    }
    crate::log!("SCM SET_FIXED_CAMERA_POSITION (persistente)");
    Ok(Value::Nil)
}

/// POINT_CAMERA_AT_POINT 0x0160 — 3 floats + modo (int).
fn native_camera_point(args: &[Value]) -> Result<Value, VmError> {
    let target = [arg_f32(args, 0)?, arg_f32(args, 1)?, arg_f32(args, 2)?];
    let mode = arg_i32(args, 3)?;
    unsafe {
        let mut s = read_camera_state();
        s.target = target;
        s.point_mode = mode;
        s.point = true;
        CAMERA_STATE = s;
        tick_camera();
    }
    Ok(Value::Nil)
}

/// Restaura la cámara del juego y desactiva el modo fijo/apuntar.
fn native_camera_restore(jumpcut: bool) -> Result<Value, VmError> {
    unsafe { CAMERA_STATE = CameraState::default(); }
    if jumpcut {
        scm_call0(opcodes::RESTORE_CAMERA_JUMPCUT, "RESTORE_CAMERA_JUMPCUT")
    } else {
        scm_call0(opcodes::RESTORE_CAMERA, "RESTORE_CAMERA")
    }
}

/// Vuelve a la cámara detrás del jugador y desactiva el modo fijo.
fn native_camera_behind_player() -> Result<Value, VmError> {
    unsafe { CAMERA_STATE = CameraState::default(); }
    scm_call0(opcodes::SET_CAMERA_BEHIND_PLAYER, "SET_CAMERA_BEHIND_PLAYER")
}

/// SET_CAMERA_ZOOM 0x032A — 1 float.
fn native_camera_zoom(args: &[Value]) -> Result<Value, VmError> {
    ScmCall::new(opcodes::SET_CAMERA_ZOOM).arg_f32(arg_f32(args, 0)?).call().map_err(scm_err)?;
    Ok(Value::Nil)
}

/// DO_FADE 0x016A — (ms: int, flag: 0=fade out, 1=fade in).
fn native_fade(args: &[Value], flag: i32) -> Result<Value, VmError> {
    let ms = arg_i32(args, 0)?.max(0);
    ScmCall::new(opcodes::DO_FADE).arg_i32(ms).arg_i32(flag).call().map_err(scm_err)?;
    crate::log!("SCM DO_FADE(ms={}, flag={})", ms, flag);
    Ok(Value::Nil)
}

/// SET_FADING_COLOUR 0x0169 — 3 ints (r,g,b).
fn native_fade_colour(args: &[Value]) -> Result<Value, VmError> {
    let mut c = ScmCall::new(opcodes::SET_FADING_COLOUR);
    for i in 0..3 { c.arg_i32(arg_i32(args, i)?.clamp(0, 255)); }
    c.call().map_err(scm_err)?;
    Ok(Value::Nil)
}

/// GET_FADING_STATUS 0x016B — resultado en variable local.
fn native_fade_status() -> Result<Value, VmError> {
    let mut status = 0i32;
    ScmCall::new(opcodes::GET_FADING_STATUS).out_i32(&mut status).call().map_err(scm_err)?;
    Ok(Value::Int(status))
}

/// SWITCH_WIDESCREEN 0x02A3 — 1 int (0/1).
fn native_widescreen(args: &[Value]) -> Result<Value, VmError> {
    let on = arg_bool(args, 0)?;
    ScmCall::new(opcodes::SWITCH_WIDESCREEN).arg_i32(if on { 1 } else { 0 }).call().map_err(scm_err)?;
    crate::log!("SCM SWITCH_WIDESCREEN({})", on);
    Ok(Value::Nil)
}

/// SET_TIME_SCALE 0x015D — 1 float.
fn native_time_scale(args: &[Value]) -> Result<Value, VmError> {
    let v = arg_f32(args, 0)?.max(0.0);
    ScmCall::new(opcodes::SET_TIME_SCALE).arg_f32(v).call().map_err(scm_err)?;
    Ok(Value::Nil)
}

/// LOAD_CUTSCENE 0x02E4 — nombre corto de 8 bytes (STATIC_SHORT_STRING).
fn native_cutscene_load(args: &[Value]) -> Result<Value, VmError> {
    let name = match args.get(0) {
        Some(Value::Str(s)) => s.as_str(),
        _ => return Err(VmError { msg: String::from("cutscene_load expects string"), line: 0 }),
    };
    ScmCall::new(opcodes::LOAD_CUTSCENE).arg_short_string(name).call().map_err(scm_err)?;
    crate::log!("SCM LOAD_CUTSCENE('{}')", name);
    Ok(Value::Nil)
}

/// HAS_CUTSCENE_FINISHED 0x02E9 — devuelve el bit de condición.
fn native_cutscene_finished() -> Result<Value, VmError> {
    let done = ScmCall::new(opcodes::HAS_CUTSCENE_FINISHED).call().map_err(scm_err)?;
    Ok(Value::Bool(done))
}

/// SET_CUTSCENE_OFFSET 0x0244 — 3 floats.
fn native_cutscene_offset(args: &[Value]) -> Result<Value, VmError> {
    let mut c = ScmCall::new(opcodes::SET_CUTSCENE_OFFSET);
    for i in 0..3 { c.arg_f32(arg_f32(args, i)?); }
    c.call().map_err(scm_err)?;
    Ok(Value::Nil)
}

// ════════════════════════════════════════════════════════════════════════════
// FASE 6 GRUPO 1 — JUGADOR PRINCIPAL (índice 0 implícito)
// ════════════════════════════════════════════════════════════════════════════

/// Comando condicional de jugador: un parámetro (índice 0) y devuelve m_bCondResult.
fn scm_cond(id: u32, name: &str) -> Result<Value, VmError> {
    let cond = ScmCall::new(id).arg_i32(0).call().map_err(scm_err)?;
    crate::log!("SCM {} -> {}", name, cond);
    Ok(Value::Bool(cond))
}

/// IS_PLAYER_STILL_ALIVE 0x0116 NO consulta la salud del ped: solo lee el flag
/// de misión en 0xBA67CC (función 0x56D220: `a0 cc 67 ba 00; test al; setne al`),
/// que está a 0 mientras no hay una misión que marque "jugador vivo". Por eso
/// devuelve false en partida normal. Usamos CPed::IsAlive (health > 0 vía el
/// handle del jugador) para dar el significado que el nombre promete.
fn native_player_alive() -> Result<Value, VmError> {
    let alive = unsafe { crate::player::is_alive() };
    crate::log!("SCM IS_PLAYER_STILL_ALIVE(real) -> {}", alive);
    Ok(Value::Bool(alive))
}

/// GET_PLAYER_CHAR 0x01F5 — (índice 0) → handle SCM del CPed del jugador.
/// No se registra en la tabla de entidades borrables: borrar al jugador sería
/// peligroso. Se usará en el grupo 2 para comandos `CHAR_*`.
fn native_player_char() -> Result<Value, VmError> {
    let mut handle = -1i32;
    ScmCall::new(opcodes::GET_PLAYER_CHAR)
        .arg_i32(0)
        .out_i32(&mut handle)
        .call()
        .map_err(scm_err)?;
    crate::log!("SCM GET_PLAYER_CHAR -> {}", handle);
    Ok(Value::Int(handle))
}

/// SET_PLAYER_CONTROL 0x01B4 / SET_PLAYER_INVINCIBLE 0x012D — (índice 0, bool).
fn native_player_bool_cmd(id: u32, name: &str, args: &[Value]) -> Result<Value, VmError> {
    let on = arg_bool(args, 0)?;
    ScmCall::new(id).arg_i32(0).arg_i32(if on { 1 } else { 0 }).call().map_err(scm_err)?;
    crate::log!("SCM {}(0, {})", name, on);
    Ok(Value::Nil)
}

/// Comparación directa de salud (CPed+0x540) — el opcode 0183 tiene
/// empaquetado ambiguo y devolvía false incluso con salud 100.
fn native_player_health_above(args: &[Value]) -> Result<Value, VmError> {
    let threshold = arg_f32(args, 0)?;
    let value = unsafe { crate::player::get_health() };
    let above = value > threshold;
    crate::log!("player.health {:.1} > {:.1} -> {}", value, threshold, above);
    Ok(Value::Bool(above))
}

/// Aritmética directa sobre campos verificados del jugador. Los opcodes
/// 035E/055E/055F tienen handlers con números de parámetros inconsistentes
/// (y 055F llegó a crashear); leer/escribir los campos es seguro y predictable.
fn native_player_float_cmd(id: u32, name: &str, args: &[Value]) -> Result<Value, VmError> {
    let v = arg_f32(args, 0)?.max(0.0);
    unsafe {
        if id == opcodes::ADD_ARMOUR_TO_PLAYER {
            let cur = crate::player::get_armor();
            crate::player::set_armor(cur + v);
        } else if id == opcodes::INCREASE_PLAYER_MAX_HEALTH {
            crate::player::add_max_health(v);
        } else if id == opcodes::INCREASE_PLAYER_MAX_ARMOUR {
            crate::player::add_max_armor(v);
        }
    }
    crate::log!("player {} += {:.1} (campo directo)", name, v);
    Ok(Value::Nil)
}

/// Máximo de armadura — leemos CPlayerInfo::m_nMaxArmour (+0x150) en vez del
/// opcode 0945: su handler (0x485037) solo consume 1 parámetro y escribe un
/// byte 0/1 en el slot, que interpretado como float daba ~1.4e-40.
fn native_player_max_armor() -> Result<Value, VmError> {
    let value = unsafe { crate::player::get_max_armor() };
    crate::log!("CPlayerInfo::m_nMaxArmour -> {}", value);
    Ok(Value::Float(value))
}


// ════════════════════════════════════════════════════════════════════════════
// FASE 6 GRUPO 3 — WANTED COMPLETO
// ════════════════════════════════════════════════════════════════════════════

/// CWanted* del jugador 0 (cadena ped → CPlayerData → m_pWanted).
unsafe fn wanted_ptr() -> *mut u8 {
    let ped = crate::player::get_ped();
    if ped.is_null() { return core::ptr::null_mut(); }
    let data = (ped.add(crate::game::PED_OFFSET_PLAYER_DATA) as *const usize).read();
    if data == 0 { return core::ptr::null_mut(); }
    (data as *const usize).read() as *mut u8
}

/// Nivel de búsqueda actual (CWanted+0x2C).
unsafe fn wanted_level() -> i32 {
    let w = wanted_ptr();
    if w.is_null() { return 0; }
    (w.add(crate::game::CWANTED_OFFSET_WANTED_LEVEL) as *const u32).read().min(6) as i32
}

/// ALTER_WANTED_LEVEL_NO_DROP 0x010E — CWanted::SetWantedLevelNoDrop (0x562570,
/// thiscall, ECX=CWanted*, RET 4). Solo sube el nivel.
fn native_wanted_no_drop(args: &[Value]) -> Result<Value, VmError> {
    let level = arg_i32(args, 0)?.clamp(0, 6);
    unsafe {
        let w = wanted_ptr();
        if w.is_null() { return Err(VmError { msg: String::from("wanted: jugador no disponible"), line: 0 }); }
        call_thiscall_1arg(crate::game::CWANTED_SET_WANTED_LEVEL_NO_DROP, w, level);
    }
    crate::log!("SCM ALTER_WANTED_LEVEL_NO_DROP({})", level);
    Ok(Value::Nil)
}

/// IS_WANTED_LEVEL_GREATER 0x010F — nivel actual > n.
fn native_is_wanted(args: &[Value]) -> Result<Value, VmError> {
    let n = arg_i32(args, 0)?.clamp(0, 6);
    let level = unsafe { wanted_level() };
    let r = level > n;
    crate::log!("wanted {} > {} -> {}", level, n, r);
    Ok(Value::Bool(r))
}

/// STORE_WANTED_LEVEL 0x01C0 — devuelve el nivel actual.
fn native_store_wanted() -> Result<Value, VmError> {
    let level = unsafe { wanted_level() };
    crate::log!("SCM STORE_WANTED_LEVEL -> {}", level);
    Ok(Value::Int(level))
}

/// SET_WANTED_MULTIPLIER 0x03C7 — CWanted::m_fMultiplier (+0x14).
fn native_wanted_multiplier(args: &[Value]) -> Result<Value, VmError> {
    let v = arg_f32(args, 0)?.max(0.0);
    unsafe {
        let w = wanted_ptr();
        if w.is_null() { return Err(VmError { msg: String::from("wanted: jugador no disponible"), line: 0 }); }
        (w.add(crate::game::CWANTED_OFFSET_MULTIPLIER) as *mut f32).write(v);
    }
    crate::log!("SCM SET_WANTED_MULTIPLIER({})", v);
    Ok(Value::Nil)
}

/// WANTED_STARS_ARE_FLASHING 0x057B — condición sin parámetros vía puente SCM.
fn native_wanted_flashing() -> Result<Value, VmError> {
    let cond = ScmCall::new(opcodes::WANTED_STARS_ARE_FLASHING).call().map_err(scm_err)?;
    crate::log!("SCM WANTED_STARS_ARE_FLASHING -> {}", cond);
    Ok(Value::Bool(cond))
}



// ════════════════════════════════════════════════════════════════════════════
// FASE 6 GRUPO 5 — ARMAS DEL JUGADOR
// ════════════════════════════════════════════════════════════════════════════

/// Armas del jugador: reutilizamos los opcodes de CHAR, ya validados en juego
/// con `give_weapon(handle, weapon, ammo)`, en vez de los opcodes de PLAYER
/// (01B1/017A/0113), cuyos handlers no responden al CRunningScript falso.
/// `GET_PLAYER_CHAR` devuelve el handle SCM del CPed del jugador.
fn player_char_handle() -> Result<i32, VmError> {
    let mut h = -1i32;
    ScmCall::new(opcodes::GET_PLAYER_CHAR)
        .arg_i32(0)
        .out_i32(&mut h)
        .call()
        .map_err(scm_err)?;
    if h == -1 { return Err(VmError { msg: String::from("player_char no disponible"), line: 0 }); }
    Ok(h)
}

fn native_player_give_weapon(args: &[Value]) -> Result<Value, VmError> {
    let weapon = arg_i32(args, 0)?;
    let ammo = arg_i32(args, 1)?;
    let h = player_char_handle()?;
    ScmCall::new(opcodes::GIVE_WEAPON_TO_CHAR)
        .arg_i32(h).arg_i32(weapon).arg_i32(ammo)
        .call().map_err(scm_err)?;
    crate::log!("SCM GIVE_WEAPON_TO_CHAR(jugador {}, {}, {})", h, weapon, ammo);
    Ok(Value::Nil)
}

fn native_player_ammo(id: u32, name: &str, args: &[Value]) -> Result<Value, VmError> {
    let n = arg_i32(args, 0)?.max(0);
    let h = player_char_handle()?;
    // SET_CHAR_AMMO 017B / ADD_AMMO_TO_CHAR 0114 — mismo empaquetado que
    // GIVE_WEAPON_TO_CHAR: handle, weapon, cantidad.
    ScmCall::new(id).arg_i32(h).arg_i32(22).arg_i32(n).call().map_err(scm_err)?;
    crate::log!("SCM {}(jugador {}, pistol, {})", name, h, n);
    Ok(Value::Nil)
}


// ════════════════════════════════════════════════════════════════════════════
// FASE 8 — MISIONES: esferas, marcadores y zonas
// ════════════════════════════════════════════════════════════════════════════

/// ADD_SPHERE 0x03BC — handler 0x47C598 con CollectParameters(4): x,y,z,radius.
fn native_sphere_add(args: &[Value]) -> Result<Value, VmError> {
    let x = arg_f32(args, 0)?; let y = arg_f32(args, 1)?;
    let z = arg_f32(args, 2)?; let r = arg_f32(args, 3)?.max(0.0);
    let mut slot = -1i32;
    ScmCall::new(opcodes::ADD_SPHERE)
        .arg_f32(x).arg_f32(y).arg_f32(z).arg_f32(r)
        .out_i32(&mut slot)
        .call().map_err(scm_err)?;
    let h = unsafe { track_handle(slot) };
    crate::log!("SCM ADD_SPHERE({:.1},{:.1},{:.1},{:.1}) -> {:?}", x, y, z, r, h);
    Ok(h)
}

/// REMOVE_SPHERE 0x03BD — CLEO: `destroy_sphere handle` (1 parámetro).
/// Handler no localizado de forma segura en la jump table; usa el formato
/// estándar de CLEO. Si falla, se puede cambiar a llamada directa al array.
fn native_sphere_remove(args: &[Value]) -> Result<Value, VmError> {
    unsafe {
        let scm = resolve_handle(&args[0]).ok_or_else(|| VmError {
            msg: String::from("error[E12]: handle de esfera inválido"), line: 0,
        })?;
        ScmCall::new(opcodes::REMOVE_SPHERE).arg_i32(scm).call().map_err(scm_err)?;
        untrack_handle(&args[0]);
        crate::log!("SCM REMOVE_SPHERE({})", scm);
    }
    Ok(Value::Nil)
}

/// C3dMarkers::User3dMarkerSet @0x720FD0 (cdecl) — 5 slots de misión.
fn native_marker_add(args: &[Value]) -> Result<Value, VmError> {
    let x = arg_f32(args, 0)?; let y = arg_f32(args, 1)?; let z = arg_f32(args, 2)?;
    let colour = arg_i32(args, 3)?.clamp(0, 255);
    unsafe {
        let f: unsafe extern "C" fn(f32, f32, f32, i32) -> i32 =
            core::mem::transmute(crate::game::USER_3D_MARKER_SET);
        let slot = f(x, y, z, colour);
        let h = unsafe { track_handle(slot) };
        crate::log!("C3dMarkers::User3dMarkerSet({:.1},{:.1},{:.1},{}) -> {:?}", x, y, z, colour, h);
        Ok(h)
    }
}

fn native_marker_remove(args: &[Value]) -> Result<Value, VmError> {
    unsafe {
        let slot = resolve_handle(&args[0]).ok_or_else(|| VmError {
            msg: String::from("error[E12]: handle de marcador inválido"), line: 0,
        })?;
        let f: unsafe extern "C" fn(i32) = core::mem::transmute(crate::game::USER_3D_MARKER_DELETE);
        f(slot);
        untrack_handle(&args[0]);
        crate::log!("C3dMarkers::User3dMarkerDelete({})", slot);
    }
    Ok(Value::Nil)
}

fn native_marker_clear_all() -> Result<Value, VmError> {
    unsafe {
        let f: unsafe extern "C" fn() = core::mem::transmute(crate::game::USER_3D_MARKER_DELETE_ALL);
        f();
    }
    crate::log!("C3dMarkers::User3dMarkerDeleteAll()");
    Ok(Value::Nil)
}

fn native_player_in_area(args: &[Value]) -> Result<Value, VmError> {
    let (x, y, z) = unsafe { crate::player::get_position() };
    let r = |i: usize| arg_f32(args, i).unwrap_or(0.0);
    let inside = x >= r(0) && x <= r(3) && y >= r(1) && y <= r(4) && z >= r(2) && z <= r(5);
    Ok(Value::Bool(inside))
}

fn native_player_near(args: &[Value]) -> Result<Value, VmError> {
    let (x, y, z) = unsafe { crate::player::get_position() };
    let dx = x - arg_f32(args, 0)?; let dy = y - arg_f32(args, 1)?; let dz = z - arg_f32(args, 2)?;
    let radius = arg_f32(args, 3)?.max(0.0);
    let near = (dx * dx + dy * dy + dz * dz) <= radius * radius;
    Ok(Value::Bool(near))
}

/// Dinero del jugador vía opcodes canónicos del juego (un solo parámetro):
/// ADD_SCORE 0109, IS_SCORE_GREATER 010A, STORE_SCORE 010B. Así el HUD se
/// actualiza igual que en CLEO y no escribimos memoria a ciegas.
pub fn money_add(v: i32) -> Result<Value, VmError> {
    // Handler 0x467C83: CollectParameters(1) para el DESTINO (variable local)
    // y CollectParameters(1) para el valor -> 2 parámetros en el bytecode.
    let mut ignored = 0i32;
    ScmCall::new(opcodes::ADD_SCORE)
        .out_i32(&mut ignored)
        .arg_i32(v)
        .call()
        .map_err(scm_err)?;
    crate::log!("SCM ADD_SCORE({})", v);
    Ok(Value::Nil)
}

fn native_money_add(args: &[Value]) -> Result<Value, VmError> {
    money_add(arg_i32(args, 0)?)
}

fn native_money_above(args: &[Value]) -> Result<Value, VmError> {
    let v = arg_i32(args, 0)?;
    // Handler 0x4672F1: CollectParameters(2) -> índice de jugador (0) + umbral.
    let r = ScmCall::new(opcodes::IS_SCORE_GREATER)
        .arg_i32(0)
        .arg_i32(v)
        .call()
        .map_err(scm_err)?;
    crate::log!("SCM IS_SCORE_GREATER({}) -> {}", v, r);
    Ok(Value::Bool(r))
}

/// Asignación: ADD_SCORE con la diferencia, para no escribir campos directos.
pub fn money_set(v: i32) -> Result<(), VmError> {
    let cur = money_get_value()?;
    money_add(v - cur)?;
    Ok(())
}

/// Lectura del dinero real con STORE_SCORE (variable local de salida).
pub fn money_get_value() -> Result<i32, VmError> {
    let mut out = 0i32;
    // STORE_SCORE usa 2 parámetros como ADD_SCORE/IS_SCORE_GREATER:
    // destino (variable local) + índice de jugador (0). Sin el segundo,
    // devolvía 0 y `player.money = 0` calculaba un delta de 0.
    ScmCall::new(opcodes::STORE_SCORE)
        .out_i32(&mut out)
        .arg_i32(0)
        .call()
        .map_err(scm_err)?;
    Ok(out)
}

#[cfg(test)]
mod handle_tests {
    use super::*;
    use crate::script::compiler::Value;

    #[test]
    fn handle_codifica_slot_y_generacion() {
        // El slot 3 con generación 2 se empaqueta como (2 << 16) | 3.
        let h = Value::Handle((2u32 << 16) | 3);
        match h {
            Value::Handle(p) => {
                assert_eq!(p & 0xFFFF, 3);
                assert_eq!(p >> 16, 2);
            }
            _ => panic!("debe ser Handle"),
        }
    }

    #[test]
    fn handle_invalido_no_resuelve() {
        unsafe {
            // Tabla vacía en tests: ningún handle puede resolverse.
            assert!(resolve_handle(&Value::Handle(0x00010000)).is_none());
            assert!(resolve_handle(&Value::Int(1)).is_none());
        }
    }
}

#[cfg(test)]
mod camera_tests {
    use super::*;

    #[test]
    fn estado_de_camara_por_defecto_esta_inactivo() {
        let s = CameraState::default();
        assert!(!s.fixed && !s.point);
        assert_eq!(s.point_mode, 2);
    }

    #[test]
    fn estado_de_camara_guarda_posicion_y_objetivo() {
        let s = CameraState {
            fixed: true,
            pos: [10.0, 20.0, 30.0],
            target: [1.0, 2.0, 3.0],
            point: true,
            point_mode: 2,
        };
        assert!(s.fixed && s.point);
        assert_eq!(s.pos, [10.0, 20.0, 30.0]);
        assert_eq!(s.target, [1.0, 2.0, 3.0]);
    }
}
