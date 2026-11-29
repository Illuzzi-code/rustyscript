# Cinemáticas en GTA SA — investigación desde plugin-sdk

**Fecha:** 2026-11-29 · **Estado:** Fase 5 iniciada; comandos básicos implementados
y pendientes de validación en juego.

Fuente: `BASE-PARA-PROGRAMAR/plugin_sa/game_sa/CCamera.h`,
`CCutsceneMgr.h` y `shared/extensions/scripting/ScriptCommandNames.h` (bloque GTA SA).

## 1. Cómo lo-modela plugin-sdk

`CCamera` es un singleton del juego. Los estados relevantes para cinemáticas:

| Miembro / método (CCamera.h) | Offset / uso |
|---|---|
| `m_bCameraJustRestored` | `0x1C` |
| `m_bRestoreByJumpCut` | `0x30` |
| `m_bWantsToSwitchWidescreenOff` | `0x3C` |
| `m_vecCutSceneOffset` | `0x884` |
| `m_fFadeAlpha / m_fFadeDuration / m_nFadeInOutFlag` | `0xBFC / 0xC04 / 0xC30` |
| `m_nFadeStartTime` | `0xC40` |
| `void Fade(float duration, short flag)` | `CCamera.cpp` |
| `void SetFadeColour(u8,u8,u8)` | `CCamera.cpp` |
| `signed int GetScreenFadeStatus()` | `CCamera.cpp` |
| `void Restore()` / `RestoreWithJumpCut()` | `CCamera.cpp` |
| `void SetCamPositionForFixedMode(CVector const*, CVector const*)` | `CCamera.cpp` |
| `void SetCamCutSceneOffSet(CVector const*)` | `CCamera.cpp` |
| `void DrawBordersForWideScreen()` | `CCamera.cpp` |
| `void ProcessScriptedCommands()` / `ProcessShake()` | `CCamera.cpp` |

RustyScript **no llama estos métodos directamente**: usa el intérprete SCM del juego
(`ScmCall`), igual que CLEO. Así evitamos gestionar a mano el ciclo de fade, shake,
restauración y prioridad de cámaras.

## 2. Opcodes SCM de cinemática (bloque GTA SA)

| Opcode | Nombre SDK | Parámetros | Nativa RustyScript |
|---:|---|---|---|
| `015A` | `RESTORE_CAMERA` | — | `camera_restore()` |
| `015D` | `SET_TIME_SCALE` | float | `time_scale(v)` |
| `015F` | `SET_FIXED_CAMERA_POSITION` | x,y,z, tx,ty,tz (float×6) | `camera_fixed(...)` |
| `0160` | `POINT_CAMERA_AT_POINT` | x,y,z (float×3) + mode (int) | `camera_point(...)` |
| `0169` | `SET_FADING_COLOUR` | r,g,b (int×3) | `fade_colour(r,g,b)` |
| `016A` | `DO_FADE` | ms (int) + flag (0 out, 1 in) | `fade_out(ms)` / `fade_in(ms)` |
| `016B` | `GET_FADING_STATUS` | → int (var) | `fade_status()` |
| `02A3` | `SWITCH_WIDESCREEN` | on/off (int) | `widescreen(bool)` |
| `02E4` | `LOAD_CUTSCENE` | nombre corto 8 bytes | `cutscene_load(name)` |
| `02E7` | `START_CUTSCENE` | — | `cutscene_start()` |
| `02E9` | `HAS_CUTSCENE_FINISHED` | → condición | `cutscene_finished()` |
| `02EA` | `CLEAR_CUTSCENE` | — | `cutscene_clear()` |
| `02EB` | `RESTORE_CAMERA_JUMPCUT` | — | `camera_restore_jumpcut()` |
| `0244` | `SET_CUTSCENE_OFFSET` | x,y,z (float×3) | `cutscene_offset(...)` |
| `032A` | `SET_CAMERA_ZOOM` | float | `camera_zoom(v)` |
| `0373` | `SET_CAMERA_BEHIND_PLAYER` | — | `camera_behind_player()` |

**Nota de codificación**: `LOAD_CUTSCENE` usa `STATIC_SHORT_STRING` (tipo **9**,
8 bytes fijos), no Pascal (tipo **14**). Ambos tipos están implementados en `ScmCall`
(`arg_short_string` / `arg_str`) y cubiertos por tests.

## 3. Comandos aún no expuestos (investigados)

| Opcode | Nombre | Por qué no se activó aún |
|---:|---|---|
| `02E5` | `CREATE_CUTSCENE_OBJECT` | necesita modelo cargado y handle de objeto |
| `02E6` | `SET_CUTSCENE_ANIM` | requiere animación por nombre (otra cadena corta) |
| `02F4` | `CREATE_CUTSCENE_HEAD` | requiere ped y textura de cabeza |
| `10920` | `CAMERA_SET_VECTOR_TRACK` | parámetros de spline + rotación, alto riesgo |
| `10921` | `CAMERA_SET_SHAKE_SIMULATION` | Better probar antes con `CCamera::AddShakeSimple` |
| `10936` | `CAMERA_SET_VECTOR_MOVE` | interpolar posición/rotación/tiempo |
| `10925` | `CAMERA_RESET_NEW_SCRIPTABLES` | no está en el bloque SA del enum del SDK |

Estos son el siguiente paso una vez validados los básicos.

## 4. Seguridad

- Todas las llamadas van por `ScmCall` con el `CRunningScript` falso ya verificado
  (`docs/evidence/scm_bridge.md`).
- `camera_fixed` / `camera_point` deben ir seguidos de `camera_restore()` o
  `camera_restore_jumpcut()`; si no, la cámara queda fija hasta recargar.
- `fade_out` + `wait()` + `fade_in` ya está probado que funciona con la VM.
- `time_scale` se clampa a `>= 0`.
- `widescreen` acepta `bool` o `int` (`0`/`1`).

## 5. Por qué `015F` y `0160` deben ir juntos (verificado en el binario)

Buscando las llamadas a `CCamera::SetCamPositionForFixedMode` (`0x50BEC0`) y
`CCamera::TakeControlNoEntity` (`0x50C8B0`) en `gta_sa.exe`:

- El handler de **`015F`** (cerca de `0x4403BB`) construye dos vectores con los 6
  floats del comando, llama a `SetCamPositionForFixedMode(posicion, upOffset)` y
  después a `TakeControlNoEntity(vector, switch=2, who=1)` (`6A 01 6A 02 …`).
- El handler de **`0160`** (cerca de `0x47C601`) lee 4 parámetros `(x,y,z,switch)`
  y llama a `TakeControlNoEntity(punto, switch_del_script, who=1)`.

Conclusión: `015F` **no debe recibir el punto de mira en los últimos 3 floats**;
ésos son el *up-offset* y el juego los usa en `0,0,0`. El punto real se pasa con
`0160`. Ambos comandos tienen que ejecutarse en el mismo frame (y repetirse cada
frame) para que el modo `MODE_FIXED` (`0xF`, `enums/eCamMode.h`) se mantenga y el
jugador no recupere el control de la cámara.

RustyScript lo hace así en `tick_camera()`:
```
015F → x, y, z, 0.0, 0.0, 0.0
0160 → tx, ty, tz, mode (2 por defecto)
```

## 6. `SET_FIXED_CAMERA_POSITION` necesita reaplicarse

`015F` solo fija la cámara **durante un frame**; un script CLEO normalmente lo llama
dentro de un bucle `while true`. RustyScript mantiene un `CameraState` en
`src/script/natives.rs` y `tick_camera()` (llamado desde `hook::tick`) reaplica
`015F` y `0160` cada frame mientras el modo esté activo. `camera_restore()`,
`camera_restore_jumpcut()` y `camera_behind_player()` desactivan ese estado antes
de restaurar la cámara del juego. Sin este mecanismo, NUM5 parecía no hacer nada.

Script de prueba: `scripts/PRUEBA-CINEMATICA.rscript` (NUM5..NUM0).
Ejemplo de cutscene no enlazado: `scripts/CUTSCENES-EJEMPLO.txt`.
