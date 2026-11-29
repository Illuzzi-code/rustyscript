// game.rs — Todas las direcciones de memoria verificadas del binario.
//
// REGLA: ninguna dirección entra aquí sin ficha de evidencia en
// docs/evidence/<nombre>.md con firma de bytes, xrefs y nivel de confianza.
//
// Versión objetivo: GTA San Andreas 1.0 US
// SHA-256: F01A00CE950FA40CA1ED59DF0E789848C6EDCF6405456274965885D0929343AC
// Tamaño : 14 383 616 bytes   ImageBase: 0x00400000   Sin ASLR.

#![allow(dead_code)]

// ── Funciones del juego ─────────────────────────────────────────────────────

/// CGame::Process — bucle principal del juego.
/// Firma: 83 EC 0C 53 56 57 E8 E5 5E 00 00 B9 78 29 B7 00
/// Un único caller en HOOK_CALL_SITE.
/// Convención: __cdecl, sin argumentos.
/// Confianza: ALTA  Prueba: hook activo y funcionando
pub const CGAME_PROCESS: usize = 0x53BEE0;

/// CMessages::AddMessageJumpQ — mensaje en esquina inferior izquierda.
/// Firma: 81 EC 20 03 00 00 56 8B B4 24 28 03 00 00 68 90
/// Convención: __cdecl  args: (*const u8, u32 time_ms, u32 flags, u32 add_to_briefs)
/// AVISO: no copia el texto; guarda el puntero en DAT_00C1A7F0 (0xC1A7F0) y el
/// render lo usa en frames posteriores.  El buffer debe ser persistente.
/// Confianza: ALTA  Prueba: docs/evidence/add_message_jumpq.md
pub const ADD_MESSAGE_JUMPQ: usize = 0x69F1E0;

/// CHud::SetHelpMessage — caja amarilla de ayuda en pantalla.
/// Firma: A0 C0 AE BA 00 84 C0 0F 85 4F 01 00 00
/// Convención: __cdecl  args: (*const u8, quick: u8, permanent: u8, beep: u8)
/// Confianza: ALTA  Prueba: pendiente (texto visible)
pub const SET_HELP_MESSAGE: usize = 0x588BE0;

/// CCheat vehicle spawn — función core llamada por todos los stubs.
/// Todos los stubs 0x43A4A0–0x43A680 llaman a esta.
/// Convención: __cdecl  args: (model_id: i32)
/// Confianza: MEDIA — pendiente prueba en juego.
/// NO USAR hasta que el usuario confirme.
pub const VEHICLE_CHEAT_CORE: usize = 0x43A0B0;

// ── Stubs de spawn de cheats (funciones hoja de 12 bytes) ─────────────────
// Patrón: 68 <model> E8 <rel> 59 C3
// Confianza: ALTA para todos (en tabla de hashes de cheats en 0x8A5B9C)
// Prueba en juego: pendiente
pub const CHEAT_SPAWN_RHINO:    usize = 0x43A4A0;  // model 432
pub const CHEAT_SPAWN_HOTRING:  usize = 0x43A4D0;  // model 502
pub const CHEAT_SPAWN_HYDRA:    usize = 0x43A530;  // model 520
pub const CHEAT_SPAWN_HUNTER:   usize = 0x43A550;  // model 425
pub const CHEAT_SPAWN_MONSTER:  usize = 0x43A4F0;  // model 442
pub const CHEAT_SPAWN_STRETCH:  usize = 0x43A500;  // model 409
pub const CHEAT_SPAWN_CADDY:    usize = 0x43A520;  // model 457

// ── Variables globales del juego ───────────────────────────────────────────

/// CWorld::Players[0] — puntero a CPlayerInfo struct.
/// *(0xB74490) = dirección base de CPlayerInfo.
/// *(CPlayerInfo + 0x00) = puntero al CPed del jugador.
/// Confianza: ALTA  Xrefs: 376  Prueba: in-game confirmada
pub const CWORLD_PLAYERS: usize = 0xB74490;

/// CClock::ms_nGameClockHours — hora del día (u8, 0–23).
/// Escritura directa. Confianza: ALTA  Xrefs: 5
pub const CLOCK_HOURS: usize = 0xB70153;

/// CClock::ms_nGameClockMinutes — minuto del día (u8, 0–59).
/// Escritura directa. Confianza: ALTA  Xrefs: 5
pub const CLOCK_MINUTES: usize = 0xB70152;

/// CWeather::ms_OldWeatherType (u16). Confianza: ALTA  Xrefs: 5
pub const WEATHER_OLD: usize = 0xC81320;

/// CWeather::ms_NewWeatherType (u16). Confianza: ALTA  Xrefs: 5
/// Escribir el mismo valor a OLD y NEW fuerza el cambio inmediato.
pub const WEATHER_NEW: usize = 0xC81324;

// ── Offsets dentro de CPed ─────────────────────────────────────────────────

/// CPlayerInfo::m_nMaxHealth / m_nMaxArmour (u8) — plugin-sdk CPlayerInfo.h:
/// VALIDATE_OFFSET m_nMaxHealth 0x14F, m_nMaxArmour 0x150.
/// El opcode 0945 (GET_PLAYER_MAX_ARMOUR) escribe un byte 0/1, no un float;
/// la vía fiable es leer estos campos desde CPlayerInfo[0].
pub const PLAYERINFO_OFFSET_MAX_HEALTH: usize = 0x14F;
pub const PLAYERINFO_OFFSET_MAX_ARMOR:  usize = 0x150;

/// CPed::m_fHealth (f32) — confirmado in-game: 23.6→100.1
pub const PED_OFFSET_HEALTH:     usize = 0x540;

/// CPed::m_fMaxHealth (f32) — confirmado in-game: 100.1
pub const PED_OFFSET_MAX_HEALTH: usize = 0x544;

/// CPed::m_fArmor (f32) — confirmado in-game: 0.0→100.0
pub const PED_OFFSET_ARMOR:      usize = 0x548;

/// CPlaceable::m_placement.m_vPosn — posición cuando NO hay matriz asignada.
/// Fuente: plugin_sa/game_sa/CPlaceable.h (VALIDATE_OFFSET m_placement 0x4).
pub const PLACEABLE_OFFSET_POS: usize = 0x04;

/// CPlaceable::m_matrix (CMatrixLink*) — si no es null, la posición real está
/// en `m_matrix->pos` (CMatrix.h: VALIDATE_OFFSET pos 0x30), no en m_placement.
/// plugin-sdk: `GetPosition() { return m_matrix ? m_matrix->GetPosition() : m_placement.m_vPosn; }`
pub const PLACEABLE_OFFSET_MATRIX: usize = 0x14;
pub const MATRIX_OFFSET_POS: usize = 0x30;

/// CPlayerPed::m_pPlayerData — puntero a CPlayerData (u32 ptr).
/// Solo válido en peds de jugador.  Deref: [ped+0x480] = CPlayerData*.
/// Confianza: ALTA  Xrefs: 7  Prueba: docs/evidence/wanted.md
pub const PED_OFFSET_PLAYER_DATA: usize = 0x480;

// ── Wanted level ───────────────────────────────────────────────────────────

/// CWanted::SetWantedLevel — fija nivel (0..6) calculando caos.
/// Convención: __thiscall (ECX = CWanted*), 1 argumento (level: i32)
/// El callee limpia 4 bytes de pila (RET 4). No usar add esp,4 después del call.
/// Firma A0 71 91 96 00 … localizada en file offset 0x161870 → VA 0x562470.
/// CORRECCIÓN 2026-11-29: el commit 5e9644d bajó estas VAs 0xC00 al confundir
/// file offset con VA; eso provocaba un access violation al pulsar F4.
pub const CWANTED_SET_WANTED_LEVEL: usize = 0x562470;

/// CWanted::SetWantedLevelNoDrop — solo sube el nivel (RET 4, callee limpia).
/// Firma 56 8B F1 8B 46 30 39 46 2C → VA 0x562570.
pub const CWANTED_SET_WANTED_LEVEL_NO_DROP: usize = 0x562570;

/// SetMaximumWantedLevel — fija el techo global (0..6).
/// Convención: __cdecl, RET (caller limpia), 1 argumento (level: i32)
/// Firma 8B 44 24 04 83 F8 06 0F 87 … → VA 0x561E70.
pub const SET_MAX_WANTED_LEVEL: usize = 0x561E70;

/// CPlayerPed::SetWantedLevel — __thiscall con ECX = CPed del jugador.
/// Hace internamente la cadena ped+0x480 → CPlayerData → m_pWanted → CWanted::SetWantedLevel.
/// Firma 8B 81 80 04 00 00 85 C0 74 09 8B 00 8B C8 E9 → VA 0x609F10.
pub const CPED_SET_WANTED_LEVEL: usize = 0x609F10;

/// CWorld::Players — array de CPlayerInfo (stride 0x190).
/// El jugador 0 está en *(0xB7CD98 + 0x00).
/// Confianza: ALTA  Xrefs: 376  Prueba: in-game confirmada
pub const CWORLD_PLAYERS_NEW: usize = 0xB7CD98;

/// CWorld::PlayerInFocus — índice del jugador activo (u8).
pub const CWORLD_PLAYER_IN_FOCUS: usize = 0xB7CD74;

/// Offset de m_nWantedLevel en CWanted (u32, 0..6).
pub const CWANTED_OFFSET_WANTED_LEVEL: usize = 0x2C;
/// CWanted::m_fMultiplier (f32) — plugin-sdk CWanted.h VALIDATE_OFFSET 0x14.
pub const CWANTED_OFFSET_MULTIPLIER: usize = 0x14;

/// Offset de m_pWanted en CPlayerData (CWanted*).
pub const CPLAYERDATA_OFFSET_PWANTED: usize = 0x00;

// ── Blips del radar ────────────────────────────────────────────────────────

/// CRadar::SetCoordBlip — crea un blip en coordenadas; devuelve handle (i32).
/// Convención: __cdecl  args: (type:u8, x:f32, y:f32, z:f32, ignored:u32, display:u8)
/// Confianza: ALTA  Xrefs: 8  Prueba: docs/evidence/blips.md §10
pub const RADAR_SET_COORD_BLIP: usize = 0x583820;

/// CRadar::SetShortRangeCoordBlip — igual + marca m_bShortRange.
/// Confianza: ALTA  Xrefs: 2
pub const RADAR_SET_SHORT_RANGE_COORD_BLIP: usize = 0x583920;

/// CRadar::ChangeBlipColour — cambia color del blip.
/// Convención: __cdecl  args: (handle:i32, colour:u32)
/// Confianza: ALTA  Xrefs: 6
pub const RADAR_CHANGE_BLIP_COLOUR: usize = 0x583AB0;

/// CRadar::ChangeBlipScale — cambia escala del blip.
/// Convención: __cdecl  args: (handle:i32, size:u32)
/// Confianza: ALTA  Xrefs: 11
pub const RADAR_CHANGE_BLIP_SCALE: usize = 0x583CC0;

/// CRadar::ChangeBlipDisplay — cambia modo de display (0..3).
/// Convención: __cdecl  args: (handle:i32, display:u32)
/// Confianza: ALTA  Xrefs: 3
pub const RADAR_CHANGE_BLIP_DISPLAY: usize = 0x583D20;

/// CRadar::SetBlipSprite — asigna sprite de icono (1..63; 0 = ninguno).
/// Convención: __cdecl  args: (handle:i32, sprite:u8)
/// Confianza: ALTA  Xrefs: 5
pub const RADAR_SET_BLIP_SPRITE: usize = 0x583D70;

/// CRadar::ClearBlip — elimina un blip por handle.
/// Convención: __cdecl  args: (handle:i32)
/// Confianza: ALTA  Xrefs: 5
pub const RADAR_CLEAR_BLIP: usize = 0x587CE0;

// ── Coronas 3D ─────────────────────────────────────────────────────────────

/// CCoronas::RegisterCorona — variante "textura explícita".
/// Convención: __cdecl  21 argumentos; ver docs/evidence/markers.md §4.
/// Firma real del thunk (sobrearga de tipo): 0x6FC580 reemplaza arg 8 por
/// gpCoronaTexture[tipo] y salta aquí.
/// Confianza: ALTA  Xrefs: múltiples
pub const CORONAS_REGISTER_CORONA: usize = 0x6FC180;

/// CCoronas::RegisterCorona overload "por tipo" (0x6FC580):
/// arg 8 = tipo (u8) → gpCoronaTexture[tipo] (RwTexture*).
pub const CORONAS_REGISTER_CORONA_TYPE: usize = 0x6FC580;

/// gpCoronaTexture — array de RwTexture* (un puntero por tipo).
pub const GP_CORONA_TEXTURE: usize = 0xC3E000;

/// aCoronas — array de 64 slots, stride 0x3C.
pub const A_CORONAS: usize = 0xC3E058;

/// NumCoronas — contador de coronas activas (u32).
pub const NUM_CORONAS: usize = 0xC3E038;

// ── Offsets dentro de CPlayerInfo ─────────────────────────────────────────

/// CPlayerInfo::m_nMoney (i32) — offset desde base de CPlayerInfo.
/// En tiempo real: *(*(0xB74490) + 0xB8)  — Confianza: MEDIA
pub const PLAYERINFO_OFFSET_MONEY: usize = 0xB8;

// ── Intérprete SCM (CRunningScript) ────────────────────────────────────────
// Procedente de plugin-sdk plugin_sa/game_sa/CRunningScript.cpp (SUPPORTED_10US).
// __thiscall: this se pasa en ECX. Verificado contra el SDK, pendiente de firma
// local con nuestro ejecutable (docs/evidence/scm_bridge.md).

/// CRunningScript::Init() — inicializa el script falso antes de ejecutar un comando.
pub const CRUNNING_SCRIPT_INIT: usize = 0x4648E0;

/// CRunningScript::ProcessOneCommand() — ejecuta exactamente un opcode SCM.
pub const CRUNNING_SCRIPT_PROCESS_ONE_COMMAND: usize = 0x469EB0;

/// Tabla de handlers de comandos (CRunningScript::CommandHandlerTable).
/// Referencia del SDK; no se usa directamente en el puente.
pub const COMMAND_HANDLER_TABLE: usize = 0x8A6168;

// ── Punto de hook ──────────────────────────────────────────────────────────

/// El E8 (CALL rel32) en 0x53E981 es el único call a CGame::Process.
/// El hook parcheó este E8. File offset: 0x13DD81.
pub const HOOK_CALL_SITE: usize = 0x53E981;

// ── IDs de clima ───────────────────────────────────────────────────────────
pub mod weather {
    pub const EXTRA_SUNNY: u16 = 0;
    pub const SUNNY:       u16 = 1;
    pub const CLOUDY:      u16 = 2;
    pub const RAINY:       u16 = 3;
    pub const STORMY:      u16 = 4;
    pub const FOGGY:       u16 = 9;
    pub const OVERCAST:    u16 = 10;
    pub const DESERT:      u16 = 11;
}

// ── C3dMarkers (plugin-sdk C3dMarkers.cpp) ─────────────────────────────────
/// cdecl int User3dMarkerSet(float x, float y, float z, int colour) -> slot
pub const USER_3D_MARKER_SET: usize = 0x720FD0;
/// cdecl void User3dMarkerDelete(int slot)
pub const USER_3D_MARKER_DELETE: usize = 0x721090;
/// cdecl void User3dMarkerDeleteAll()
pub const USER_3D_MARKER_DELETE_ALL: usize = 0x7210B0;
/// tUser3dMarker[] — 5 slots de 0x1C
pub const USER_3D_MARKERS: usize = 0xC80258;
