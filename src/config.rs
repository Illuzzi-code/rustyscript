// config.rs — Configuración estática del mod.
// En esta fase las opciones son constantes en tiempo de compilación.
// La Fase 4 añadirá lectura desde archivo .toml.

use crate::controls::vk;

/// Tecla para restaurar salud
pub const KEY_RESTORE_HEALTH: u8 = vk::F6;

/// Tecla para restaurar armadura  
pub const KEY_RESTORE_ARMOR: u8 = vk::F7;

/// Tecla para recargar scripts (Fase 4)
pub const KEY_RELOAD_SCRIPTS: u8 = vk::F9;

/// Tiempo máximo de CPU por frame para el intérprete de scripts (microsegundos)
pub const SCRIPT_FRAME_BUDGET_US: u64 = 2000;

/// Traza detallada de argumentos/resultados de cada nativa en RustyMod.log.
/// Desactivada por defecto: `draw_corona()` se llama cada frame y escribir
/// tres líneas por llamada llenaba el log y disparaba warn[W01] (15 ms/frame).
/// Ponla a `true` solo para diagnosticar un nativo concreto.
pub const TRACE_NATIVE_ARGS: bool = false;

/// Habilita la nativa de prueba `scm_probe()` (Fase 3.6). Requiere llamarla
/// desde un .rscript; por defecto desactivada para no ejecutar opcodes en juego
/// sin querer. Ponla a true solo para validar el puente SCM.
pub const SCM_PROBE_ENABLED: bool = false;
