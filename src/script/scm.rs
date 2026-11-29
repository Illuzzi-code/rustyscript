// src/script/scm.rs — Puente a los comandos nativos del motor SCM de GTA SA.
//
// Inspirado en plugin-sdk:
//   shared/extensions/ScriptCommands.{h,cpp}  (ScriptCode + CallCommandById)
//   plugin_sa/game_sa/CRunningScript.{h,cpp}   (layout, Init, ProcessOneCommand)
//
// DIFERENCIA CON EL SDK: aquí no se exponen punteros al lenguaje. El builder
// empaqueta los argumentos, ejecuta UN comando con un CRunningScript temporal y
// copia los resultados (variables locales) de vuelta a variables Rust seguras.

use alloc::vec::Vec;

use super::opcodes;
use crate::game;

// ── Tipos de parámetro SCM (eScriptParameterType de plugin-sdk) ──────────────

pub const PARAM_END: u8 = 0;
pub const PARAM_INT32: u8 = 1;
pub const PARAM_GLOBAL_VAR: u8 = 2;
pub const PARAM_LOCAL_VAR: u8 = 3;
pub const PARAM_INT8: u8 = 4;
pub const PARAM_INT16: u8 = 5;
pub const PARAM_FLOAT: u8 = 6;
// eScriptParameterType de CRunningScript.h: 9 = STATIC_SHORT_STRING (8 bytes),
// 14 = STATIC_PASCAL_STRING. (El valor 15 es LONG_STRING, no Pascal.)
pub const PARAM_SHORT_STRING: u8 = 9;
pub const PARAM_PASCAL_STRING: u8 = 14;

/// Máximo índice de variable local en GTA SA (32 slots: 0..31).
pub const MAX_LVAR: u16 = 31;

// ── Layout exacto de CRunningScript (GTA SA 1.0 US, tamaño 0xE0) ─────────────

#[repr(C)]
pub struct RunningScript {
    pub next:              *mut RunningScript, // 0x00
    pub prev:              *mut RunningScript, // 0x04
    pub name:              [u8; 8],            // 0x08
    pub base_ip:           *mut u8,             // 0x10
    pub current_ip:        *mut u8,             // 0x14
    pub stack:             [*mut u8; 8],        // 0x18
    pub sp:                u16,                 // 0x38
    _pad3a:                [u8; 2],             // 0x3A
    pub local_vars:        [u32; 32],           // 0x3C
    pub timers:            [i32; 2],            // 0xBC
    pub is_active:         bool,                // 0xC4
    pub cond_result:       bool,                // 0xC5
    pub use_mission_cleanup: bool,              // 0xC6
    pub is_external:       bool,                // 0xC7
    pub text_block_override: bool,              // 0xC8
    _padc9:                [u8; 3],             // 0xC9
    pub wake_time:         i32,                 // 0xCC
    pub logical_op:        u16,                 // 0xD0
    pub not_flag:          bool,                // 0xD2
    pub wasted_busted_check: bool,              // 0xD3
    pub wasted_or_busted:  bool,                // 0xD4
    _padd5:                [u8; 3],             // 0xD5
    pub scene_skip_ip:     *mut u8,             // 0xD8
    pub is_mission:        bool,                // 0xDC
    _paddd:                [u8; 3],             // 0xDD
}

const _: () = assert!(core::mem::size_of::<RunningScript>() == 0xE0);
const _: () = assert!(core::mem::offset_of!(RunningScript, name) == 0x08);
const _: () = assert!(core::mem::offset_of!(RunningScript, base_ip) == 0x10);
const _: () = assert!(core::mem::offset_of!(RunningScript, local_vars) == 0x3C);
const _: () = assert!(core::mem::offset_of!(RunningScript, cond_result) == 0xC5);
const _: () = assert!(core::mem::offset_of!(RunningScript, not_flag) == 0xD2);

// ── Errores ─────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScmError {
    /// Se agotaron los 32 slots de variables locales del script falso.
    LocalVarOverflow,
    /// La cadena Pascal supera los 255 bytes.
    StringTooLong,
    /// El buffer de bytecode superó el límite de seguridad (1 KiB).
    CodeTooLarge,
}

// ── Builder ─────────────────────────────────────────────────────────────────

enum OutRef<'a> {
    I32(&'a mut i32),
    F32(&'a mut f32),
}

/// Un comando SCM listo para ejecutar. No es `Send`: debe usarse en el hilo del juego.
pub struct ScmCall<'a> {
    id: u32,
    code: Vec<u8>,
    outs: Vec<OutRef<'a>>,
    next_lvar: u16,
    error: Option<ScmError>,
    limit: usize,
}

impl<'a> ScmCall<'a> {
    /// Crea un comando por su ID "virtual" del SDK (0x10000 + opcode).
    pub fn new(id: u32) -> Self {
        let mut code = Vec::with_capacity(64);
        code.extend_from_slice(&opcodes::wire_id(id).to_le_bytes());
        Self { id, code, outs: Vec::new(), next_lvar: 0, error: None, limit: 1024 }
    }

    /// Crea un comando resolviendo el nombre del SDK (`by_name`).
    pub fn by_name(name: &str) -> Option<Self> {
        opcodes::by_name(name).map(Self::new)
    }

    pub fn id(&self) -> u32 { self.id }

    /// Error de validación acumulado al empaquetar (sin ejecutar nada).
    pub fn validation_error(&self) -> Option<ScmError> { self.error }

    /// Bytecode ya empaquetado (sin el terminador de argumentos; el juego conoce
    /// el número de parámetros de cada opcode). Útil para tests y diagnóstico.
    pub fn code(&self) -> &[u8] { &self.code }

    fn push(&mut self, bytes: &[u8]) {
        if self.code.len() + bytes.len() > self.limit {
            self.error = Some(ScmError::CodeTooLarge);
            return;
        }
        self.code.extend_from_slice(bytes);
    }

    fn take_lvar(&mut self) -> Option<u16> {
        if self.next_lvar > MAX_LVAR {
            self.error = Some(ScmError::LocalVarOverflow);
            return None;
        }
        let idx = self.next_lvar;
        self.next_lvar += 1;
        Some(idx)
    }

    pub fn arg_i8(&mut self, v: i8) -> &mut Self {
        self.push(&[PARAM_INT8, v as u8]); self
    }
    pub fn arg_u8(&mut self, v: u8) -> &mut Self {
        self.push(&[PARAM_INT8, v]); self
    }
    pub fn arg_i16(&mut self, v: i16) -> &mut Self {
        self.push(&[PARAM_INT16]); self.push(&v.to_le_bytes()); self
    }
    pub fn arg_u16(&mut self, v: u16) -> &mut Self {
        self.push(&[PARAM_INT16]); self.push(&v.to_le_bytes()); self
    }
    pub fn arg_i32(&mut self, v: i32) -> &mut Self {
        self.push(&[PARAM_INT32]); self.push(&v.to_le_bytes()); self
    }
    pub fn arg_u32(&mut self, v: u32) -> &mut Self {
        self.push(&[PARAM_INT32]); self.push(&v.to_le_bytes()); self
    }
    pub fn arg_f32(&mut self, v: f32) -> &mut Self {
        self.push(&[PARAM_FLOAT]); self.push(&v.to_le_bytes()); self
    }

    /// Cadena Pascal de GTA SA: tipo 15, longitud (1 byte) y bytes.
    pub fn arg_str(&mut self, s: &str) -> &mut Self {
        let bytes = s.as_bytes();
        if bytes.len() > 255 {
            self.error = Some(ScmError::StringTooLong);
            return self;
        }
        self.push(&[PARAM_PASCAL_STRING, bytes.len() as u8]);
        self.push(bytes);
        self
    }

    /// Cadena corta de GTA SA (tipo 9): 8 bytes fijos, rellenos con 0.
    /// La usan comandos como LOAD_CUTSCENE (nombre de 8 caracteres).
    pub fn arg_short_string(&mut self, s: &str) -> &mut Self {
        let mut buf = [0u8; 8];
        for (dst, src) in buf.iter_mut().zip(s.bytes()).take(7) {
            *dst = src;
        }
        self.push(&[PARAM_SHORT_STRING]);
        self.push(&buf);
        self
    }

    /// Parámetro de salida numérico: el juego escribe en `m_aLocalVars[idx]`
    /// y nosotros copiamos el valor de vuelta después de `ProcessOneCommand`.
    pub fn out_i32(&mut self, out: &'a mut i32) -> &mut Self {
        if let Some(idx) = self.take_lvar() {
            self.push(&[PARAM_LOCAL_VAR]);
            self.push(&idx.to_le_bytes());
            self.outs.push(OutRef::I32(out));
        }
        self
    }

    pub fn out_f32(&mut self, out: &'a mut f32) -> &mut Self {
        if let Some(idx) = self.take_lvar() {
            self.push(&[PARAM_LOCAL_VAR]);
            self.push(&idx.to_le_bytes());
            self.outs.push(OutRef::F32(out));
        }
        self
    }

    /// Ejecuta el comando. Devuelve el bit de condición (`m_bCondResult`).
    /// Debe llamarse desde el hilo principal del juego, con GTA SA ya iniciado.
    pub fn call(&mut self) -> Result<bool, ScmError> {
        if let Some(e) = self.error { return Err(e); }

        // Safety: GTA SA 1.0 US no tiene ASLR y estas dos VAs proceden de
        // plugin-sdk (CRunningScript.cpp). Solo se llama desde el hilo del juego.
        unsafe {
            let mut script: RunningScript = core::mem::zeroed();
            let this = &mut script as *mut RunningScript as *mut u8;

            // Equivale a script.Init() del SDK.
            thiscall_0(game::CRUNNING_SCRIPT_INIT, this);

            // m_szName[8] = "plg-sdk" (misma convención que el SDK).
            core::ptr::copy_nonoverlapping(b"plg-sdk\0".as_ptr(), this.add(0x08), 8);

            let ip = self.code.as_mut_ptr();
            script.base_ip = ip;
            script.current_ip = ip;
            script.not_flag = (opcodes::wire_id(self.id) >> 15) & 1 != 0;
            script.use_mission_cleanup = false;
            script.is_mission = false;

            // Un solo comando, igual que CallCommandById en plugin-sdk.
            thiscall_0(game::CRUNNING_SCRIPT_PROCESS_ONE_COMMAND, this);

            // Copiar resultados de m_aLocalVars a las variables Rust prestadas.
            let base = this.add(core::mem::offset_of!(RunningScript, local_vars));
            for (n, out) in self.outs.iter_mut().enumerate() {
                let raw = (base as *const u32).add(n).read();
                match out {
                    OutRef::I32(v) => **v = raw as i32,
                    OutRef::F32(v) => **v = f32::from_bits(raw),
                }
            }

            Ok(script.cond_result)
        }
    }
}

/// Atajo para comandos sin parámetros de salida.
pub fn command(id: u32) -> ScmCall<'static> { ScmCall::new(id) }

/// Llama a un comando simple (sin salidas) y devuelve su condición.
pub fn call_bool(id: u32) -> Result<bool, ScmError> { command(id).call() }

/// `__thiscall this()` — `this` va en ECX; el callee no toma argumentos.
#[inline(never)]
unsafe fn thiscall_0(addr: usize, this: *mut u8) {
    core::arch::asm!(
        "mov ecx, {this}",
        "call {addr}",
        this = in(reg) this,
        addr = in(reg) addr,
        out("eax") _,
        out("ecx") _,
        out("edx") _,
    );
}

// ── Tests (no necesitan el juego: solo empaquetado y layout) ────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalogo_y_wire_id() {
        assert_eq!(opcodes::COUNT, 1475);
        assert_eq!(opcodes::by_name("CREATE_CHAR"), Some(opcodes::CREATE_CHAR));
        assert_eq!(opcodes::by_name("NO_EXISTE"), None);
        assert_eq!(opcodes::wire_id(opcodes::CREATE_CHAR), 0x009A);
        assert_eq!(opcodes::wire_id(opcodes::WAIT), 0x0001);
    }

    #[test]
    fn id_se_escribe_en_dos_bytes() {
        let c = ScmCall::new(opcodes::CREATE_CHAR);
        assert_eq!(c.code(), &[0x9A, 0x00]);
        let c = ScmCall::new(opcodes::SET_PLAYER_HEALTH);
        assert_eq!(c.code(), &[0x22, 0x02]);
    }

    #[test]
    fn empaquetado_de_tipos() {
        let mut c = ScmCall::new(opcodes::CREATE_CHAR);
        c.arg_u8(5)          // 04 05
         .arg_i16(-2)        // 05 FE FF
         .arg_i32(1001)      // 01 E9 03 00 00
         .arg_f32(1.0);      // 06 00 00 80 3F
        assert_eq!(c.code(), &[
            0x9A, 0x00,
            PARAM_INT8, 5,
            PARAM_INT16, 0xFE, 0xFF,
            PARAM_INT32, 0xE9, 0x03, 0x00, 0x00,
            PARAM_FLOAT, 0x00, 0x00, 0x80, 0x3F,
        ]);
    }

    #[test]
    fn cadena_pascal() {
        let mut c = ScmCall::new(opcodes::PRINT_HELP);
        c.arg_str("HOLA");
        assert_eq!(&c.code()[2..], &[PARAM_PASCAL_STRING, 4, b'H', b'O', b'L', b'A']);
    }

    #[test]
    fn cadena_corta_para_cutscene() {
        let mut c = ScmCall::new(opcodes::LOAD_CUTSCENE);
        c.arg_short_string("INTRO");
        assert_eq!(&c.code()[2..], &[
            PARAM_SHORT_STRING, b'I', b'N', b'T', b'R', b'O', 0, 0, 0,
        ]);
    }

    #[test]
    fn variables_locales_son_indices_secuenciales() {
        let mut a = 0i32;
        let mut b = 0f32;
        let mut c = ScmCall::new(opcodes::GET_CHAR_COORDINATES);
        c.arg_i32(42).out_i32(&mut a).out_f32(&mut b);
        assert_eq!(&c.code()[2..], &[
            PARAM_INT32, 42, 0, 0, 0,
            PARAM_LOCAL_VAR, 0, 0,
            PARAM_LOCAL_VAR, 1, 0,
        ]);
    }

    #[test]
    fn limite_de_variables_locales() {
        let mut outs = [0i32; 33];
        let mut c = ScmCall::new(opcodes::NOP);
        for out in outs.iter_mut() { c.out_i32(out); }
        assert_eq!(c.validation_error(), Some(ScmError::LocalVarOverflow));
    }

    #[test]
    fn comandos_de_la_fase_36() {
        let mut out = -1i32;
        let mut c = ScmCall::new(opcodes::CREATE_CAR);
        c.arg_i32(411).arg_f32(1.0).arg_f32(2.0).arg_f32(3.0).out_i32(&mut out);
        assert_eq!(&c.code()[..2], &[0xA5, 0x00]); // CREATE_CAR
        assert_eq!(c.code().len(), 2 + 5 + 5 + 5 + 5 + 3);
        assert_eq!(c.validation_error(), None);

        // CREATE_CHAR: pedType(i32) + model(i32) + x/y/z(f32) + out var
        let mut out = -1i32;
        let mut c = ScmCall::new(opcodes::CREATE_CHAR);
        c.arg_i32(4).arg_i32(26).arg_f32(10.0).arg_f32(20.0).arg_f32(30.0).out_i32(&mut out);
        assert_eq!(&c.code()[..2], &[0x9A, 0x00]);
        assert_eq!(c.code().len(), 2 + 5 + 5 + 5 + 5 + 5 + 3);

        let mut c = ScmCall::new(opcodes::GIVE_WEAPON_TO_CHAR);
        c.arg_i32(7).arg_i32(22).arg_i32(90);
        assert_eq!(&c.code()[..2], &[0xB2, 0x01]); // 0x01B2 little-endian
        assert_eq!(c.code().len(), 2 + 5 + 5 + 5);
    }

    #[test]
    fn camara_fija_envia_up_offset_en_cero() {
        let mut c = ScmCall::new(opcodes::SET_FIXED_CAMERA_POSITION);
        c.arg_f32(1.0).arg_f32(2.0).arg_f32(3.0)
         .arg_f32(0.0).arg_f32(0.0).arg_f32(0.0);
        assert_eq!(&c.code()[..2], &[0x5F, 0x01]); // 0x015F
        assert_eq!(c.code().len(), 2 + 6 * 5);      // tipo + 4 bytes por float
    }

    #[test]
    fn get_player_char_codifica_indice_y_salida() {
        let mut out = -1i32;
        let mut c = ScmCall::new(opcodes::GET_PLAYER_CHAR);
        c.arg_i32(0).out_i32(&mut out);
        assert_eq!(&c.code()[..2], &[0xF5, 0x01]); // 0x01F5
        assert_eq!(&c.code()[2..], &[PARAM_INT32, 0, 0, 0, 0, PARAM_LOCAL_VAR, 0, 0]);
    }

    #[test]
    fn comandos_grupo2_health_armour() {
        let mut c = ScmCall::new(opcodes::IS_PLAYER_HEALTH_GREATER);
        c.arg_i32(0).arg_f32(50.0);
        assert_eq!(&c.code()[..2], &[0x83, 0x01]); // 0x0183
        assert_eq!(c.code().len(), 2 + 5 + 5);

        let mut c = ScmCall::new(opcodes::ADD_ARMOUR_TO_PLAYER);
        c.arg_i32(0).arg_f32(25.0);
        assert_eq!(&c.code()[..2], &[0x5E, 0x03]); // 0x035E

        let mut value = 0f32;
        let mut c = ScmCall::new(opcodes::GET_PLAYER_MAX_ARMOUR);
        c.arg_i32(0).out_f32(&mut value);
        assert_eq!(&c.code()[..2], &[0x45, 0x09]); // 0x0945 (catalogado, no usado)
        assert_eq!(&c.code()[2..], &[PARAM_INT32, 0, 0, 0, 0, PARAM_LOCAL_VAR, 0, 0]);
    }

    #[test]
    fn comandos_grupo3_wanted() {
        let mut c = ScmCall::new(opcodes::IS_WANTED_LEVEL_GREATER);
        c.arg_i32(0).arg_i32(2);
        assert_eq!(&c.code()[..2], &[0x0F, 0x01]); // 0x010F
        assert_eq!(c.code().len(), 2 + 5 + 5);

        let mut level = 0i32;
        let mut c = ScmCall::new(opcodes::STORE_WANTED_LEVEL);
        c.arg_i32(0).out_i32(&mut level);
        assert_eq!(&c.code()[..2], &[0xC0, 0x01]); // 0x01C0
        assert_eq!(&c.code()[2..], &[PARAM_INT32, 0, 0, 0, 0, PARAM_LOCAL_VAR, 0, 0]);
    }

    #[test]
    fn add_sphere_codifica_cuatro_floats_y_salida() {
        let mut out = -1i32;
        let mut c = ScmCall::new(opcodes::ADD_SPHERE);
        c.arg_f32(1.0).arg_f32(2.0).arg_f32(3.0).arg_f32(4.0).out_i32(&mut out);
        assert_eq!(&c.code()[..2], &[0xBC, 0x03]); // 0x03BC
        assert_eq!(c.code().len(), 2 + 4 * 5 + 3);
    }

    #[test]
    fn layout_de_running_script() {
        assert_eq!(core::mem::size_of::<RunningScript>(), 0xE0);
        assert_eq!(core::mem::offset_of!(RunningScript, stack), 0x18);
        assert_eq!(core::mem::offset_of!(RunningScript, timers), 0xBC);
        assert_eq!(core::mem::offset_of!(RunningScript, scene_skip_ip), 0xD8);
        assert_eq!(core::mem::offset_of!(RunningScript, is_mission), 0xDC);
    }
}
