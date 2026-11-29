# PROGRESS.md — Estado y hoja de ruta de RustyScript

> Última actualización: **2026-11-29** · Repo: `main` @ `ac5e6ed` + Fase 3.6 (puente SCM)
> Este archivo es la **fuente de verdad del estado del proyecto**. `README.md` resume;
> `docs/natives.toml` es el catálogo estructurado; `docs/evidence/` es la evidencia binaria.
>
> **Principio rector**: basarnos al 100 % en plugin-sdk como *conocimiento* (direcciones,
> structs, opcodes, eventos), pero implementarlo **mejor en Rust**: `no_std`, seguro por
> defecto, con VM propia y sin arrastrar C++/CRT. El SDK está en `BASE-PARA-PROGRAMAR/`
> como referencia no versionada (`.gitignore`), no como dependencia ni código propio.

---

## 1. Resumen ejecutivo

| Métrica | Valor |
|---|---|
| Compilación release `i686-pc-windows-msvc` | ✅ OK — `rustymod.dll`, 138.240 bytes |
| Tests automatizados (`cargo test --target i686-pc-windows-msvc`) | ✅ **27 tests, 0 fallos** (SCM, layout, lexer/parser/compiler, config y cadenas) |
| Nativas activas | **47 funciones + 8 campos de `player`** (55 entradas en `natives.toml`) |
| Entradas planificadas / desactivadas | 20 (19 documentadas + `player.money`) |
| Opcodes GTA SA en plugin-sdk (referencia) | **1.475** (`ScriptCommandNames.h`) |
| Opcodes portados a Rust (`src/script/opcodes.rs`) | ✅ **1.475** constantes + `by_name()` |
| Cobertura de opcodes *usables desde `.rscript`* | **~3,2 %** (47/1475) — 22 nativas pasan por `ScmCall` |
| Eventos del juego con hook | 1 (`on frame`) vs ~30 en `plugin-sdk Events.h` |
| Versiones de juego soportadas | 1 (GTA SA 1.0 US, VAs fijas) |
| Validación en juego | ✅ Fases 0-5 básicas (posiciones, entidades y cinemáticas confirmadas) |
| Catálogo con `tested = true` | **51 de 97 entradas** |
| Configuración en runtime | ✅ `RustyScript.toml` (budget, trazas, `scm_probe`, 3 teclas) |
| Avance global estimado vs CLEO/Sanny Builder completo | **≈36 % completado · ≈64 % restante** |
| Avance estimado vs "lenguaje útil para mods comunes" | **≈78 % completado · ≈22 % restante** |

---

## 2. Cómo se calcula el porcentaje

Ponderación de areas (juicio técnico, no una medida automática):

| Área | Peso | Avance | Aportación |
|---|---:|---:|---:|
| Núcleo del lenguaje (lexer / parser / compiler / VM) | 20 % | 75 % | 15,0 % |
| Superficie nativa / opcodes | 30 % | 3 % | 0,9 % |
| Hooking y eventos (incluye puente SCM **cableado**) | 15 % | 50 % | 7,5 % |
| Compatibilidad con ecosistema CLEO (`.cs`, `0Axx`) | 15 % | 7 % | 1,1 % |
| Multi-versión / multi-juego | 5 % | 0 % | 0,0 % |
| Documentación y evidencia | 5 % | 95 % | 4,8 % |
| Tooling / tests / CLI | 10 % | 65 % | 6,5 % |
| **Total** | **100 %** | — | **≈36 %** |

Interpretación: el núcleo del lenguaje, el hook y la evidencia son sólidos, y ahora
también lo está el **mecanismo** para hablar con el intérprete SCM del juego (1475 IDs
portados + builder testado). Lo que falta no es ya "saber cómo", sino **conectarlo y
validarlo**: el puente no se llama desde ninguna nativa, las VAs ya se contrastaron con
firma en el `gta_sa.exe` instalado (2026-11-29) pero **ningún opcode se ha ejecutado
todavía en juego**, y solo existe un evento de entrada. Por eso el porcentaje
sube a ≈36 % con el puente validado, la configuración en runtime y las cinemáticas,
pero sigue lejos del 100 %: solo 47 de 1475 opcodes son invocables y queda un solo
evento de entrada.

---

## 3. Estado por fases

| Fase | Contenido | Estado |
|---|---|---|
| 0 | Verificación del ejecutable y análisis binario | ✅ Completada |
| 1 | Hook en `CGame::Process` (`0x53E981`) con encadenado de ASI previos | ✅ Completada y probada en juego |
| 2 | Jugador, HUD, teclas y log | ✅ Completada — F6/F7 confirmados |
| 3 | Lexer, parser, compilador, VM, loader y nativas base | ✅ Implementada y ejecutándose |
| 3.5 | Blips, wanted y coronas | ✅ **Completada y validada en juego** (sprite 41, wanted sin crash, corona sin W01) |
| 3.6 | Puente a comandos SCM (estilo `Command<Commands::X>()`) | ✅ **Cerrada**: create/spawn/give/delete validados en juego, 13 tests |
| 4 | Config `.toml`, CLI, distribución y pulido | 🟡 **Iniciada**: `RustyScript.toml` en runtime, 20 tests; CLI pendiente |
| 5 | Cinemáticas (cámara / fade / cutscenes) | ✅ **Básica validada**: NUM5..NUM0 confirmados; comandos avanzados de cutscene pendientes |
| 7 | Handles con generación | 🟡 `Value::Handle` + tabla con generación implementados y testados |
| 8 | Misiones (marcadores/esferas/zonas) | ✅ **Cerrada**: 6 nativas validadas en juego; HUD no expuesto (handlers 014E/0150 inseguros) |
| 6 | Player avanzado (estado, control, wanted completo, dinero, armas) | ✅ **Cerrada**: 25 nativas validadas en juego (grupos 1-5) |

---

## 4. Lo que ya está hecho ✅

- **Hook robusto**: parchea `CALL 0x53E981 → CGame::Process 0x53BEE0`, lee el destino real
  para encadenar CLEO/u otros ASI. Coincide con `Events::gameProcessEvent` del SDK.
- **Lenguaje completo en miniatura**: `var`/`let`/`fn`, `if/else`, `while`, `break/continue`,
  `return`, `wait()`, operadores aritméticos/lógicos, 4 tipos, 4 eventos, max 32 funciones.
- **VM con presupuesto**: 2 ms/frame, pausa/reanudación, 3 errores en 5 s → desactivar script.
- **Nativas activas**: HUD, reloj, clima, 7 spawns, 7 blips, 3 wanted, 1 corona.
- **Corrección crítica de VAs (29-11-2026)**: el commit `5e9644d` bajó `0xC00` las VAs
  de wanted (`0x561870`, `0x561970`, `0x561270`, `0x609310`) al tomar como VA lo que era
  un file offset. La firma `A0 71 91 96 00…` está en file `0x161870` → **VA `0x562470`**;
  las correctas son `0x562470` / `0x562570` / `0x561E70` / `0x609F10`. Esto causaba el
  access violation al pulsar F4. `set_wanted()` ahora entra por `CPlayerPed::SetWantedLevel`
  (`0x609F10`, igual que plugin-sdk), que resuelve la cadena internamente.
- **Validación en juego (Fase 3.5 ✅)**: hook con trampolino de CLEO, F6/F7/F9,
  `show_help`, `show_message`, reloj/clima, blips (sprite 41), F4/F5 wanted sin crash,
  spawns y `wait()` (F10/F12: `pausado hasta N` → `reanudando` → spawn posterior).
  27 entradas del catálogo marcadas `tested`.
- **Posición del jugador corregida**: `player.x/y/z` usaban `ped+0x44` (campo de
  CEntity) y devolvían `(0,0,0)`. Ahora siguen `CPlaceable::GetPosition()` de plugin-sdk
  (`m_matrix->pos` en `+0x30`, o `m_placement.m_vPosn` en `+0x04`). Ficha actualizada en
  `docs/evidence/ped_position.md`; **F1 confirmado en juego** (blip en posición real).
- **Puente SCM (Fase 3.6)**: `src/script/opcodes.rs` con 1475 IDs y `by_name()`,
  `src/script/scm.rs` con `ScmCall` (builder de argumentos, `CRunningScript` `#[repr(C)]`
  de 0xE0 bytes, `Init` + `ProcessOneCommand` por `__thiscall`, copia segura de salidas).
  VAs: `0x4648E0` / `0x469EB0` según plugin-sdk. Ficha: `docs/evidence/scm_bridge.md`.
- **Fase 3.6 cableada**: 5 nativas nuevas pasan por `ScmCall` (WAIT, REQUEST_MODEL,
  HAS_MODEL_LOADED, CREATE_CAR, CREATE_CHAR, DELETE_CHAR, GIVE_WEAPON_TO_CHAR) con
  handles opacos validados por tabla interna. `spawn_vehicle(model,x,y,z)` y
  `create_actor(model,x,y,z)` usan **coordenadas elegidas por el script** (firmas
  verificadas contra plugin-sdk: `CREATE_CAR` = int+float×3+var, `CREATE_CHAR` =
  int pedType+int model+float×3+var). `player.x/y/z` se lee al momento de la llamada
  para los blips/coronas. `delete_actor` solo borra; la recreación era del flag
  `pedir_actor` en el script de prueba, ya corregido.
- **Fase 3.6 validada en juego (✅ cerrada)**: NUM1/NUM2 crean vehículo/actor en las
  coordenadas dadas, NUM3 da arma, NUM4 borra sin recrear; `give_weapon`/`delete_actor`
  confirmados por el usuario.
- **Fase 4 iniciada**: `src/config.rs` parsea un subconjunto mínimo de TOML y
  `RustyScript.toml` (junto al `.asi`) permite cambiar budget, trazas, `scm_probe` y las
  tres teclas del núcleo sin recompilar. Se carga una vez en el primer frame.
- **Fase 5 validada (cinemáticas básicas)**: NUM5..NUM0 confirmados en juego tras aplicar
  `015F` + `0160` juntos cada frame (`camera_fixed` activa `point:true`). Investigación en
  `docs/evidence/cinematics.md`
  (`CCamera.h` + opcodes SA 015A/015D/015F/0160/0169/016A/016B/02A3/02E4-02EA/02EB/0244/032A/0373).
  17 nativas nuevas por `ScmCall`: cámara fija/apuntar/restaurar/zoom/behind player,
  fade (out/in/colour/status), widescreen, time scale y cutscenes (load/start/finished/clear/offset).
  Corregido el tipo de cadena SCM: `STATIC_SHORT_STRING=9`, `STATIC_PASCAL_STRING=14`.
- **Tests**: 24 tests unitarios en `cargo test --target i686-pc-windows-msvc`
  (IDs, empaquetado de tipos, cadenas Pascal, índices de variables locales, límites,
  comandos CREATE_CAR/GIVE_WEAPON_TO_CHAR y layout).
  El harness de tests ya no entra en conflicto con el panic handler ni el allocator del `.asi`.
- **Evidencia**: 15 fichas en `docs/evidence/` (14 anteriores + `scm_bridge.md`) con firmas, xrefs y confianza; tools Python
  de verificación (`tools/verify_all.py`).
- **Documentación sincronizada en esta sesión**: `README.md`, `docs/natives.toml`,
  `docs/evidence/scm_bridge.md`, `docs/evidence/ped_position.md` y este `PROGRESS.md`;
  catálogo validado con `tomllib` (58 entradas).

---

## 4b. Investigación de Player (2026-11-29)

`docs/evidence/player.md` cataloga **262 comandos SCM con `PLAYER`** y 51 comandos de
`WANTED/HEALTH/ARMOUR/SCORE/MONEY/INVINCIBLE`, además de los offsets de `CPlayerInfo`,
`CPed`, `CPlayerData` y `CWanted` confirmados en plugin-sdk. RustyScript cubre hoy ~10.
La propuesta prioriza identidad/control → salud/armadura por opcode → wanted completo →
dinero (tras validar `STORE_SCORE 0x010B`) → armas → zonas, siempre con verificación
del número de parámetros del handler antes de activar cada nativa.

## 5. Lo que falta, por prioridad

### P0 — Puente SCM seguro 🟡 CABLEADO, VALIDACIÓN EN JUEGO PENDIENTE

Inspirado en `BASE-PARA-PROGRAMAR/shared/extensions/ScriptCommands.h` y
`examples/ScriptCommands/ScriptCommands.cpp`, pero adaptado a Rust y al modelo seguro:

1. ✅ Portar el layout de `CRunningScript` (`plugin_sa/game_sa/CRunningScript.h`) a una
   struct `#[repr(C)]` de `0xE0` bytes con 32 slots de variables locales, stack de 8,
   timers, `m_bCondResult`, `m_bNotFlag`, `m_pBaseIP` y `m_pCurrentIP`
   (assertions de tamaño/offset en `scm.rs`).
2. ✅ Portar el enum de 1.475 IDs de `ScriptCommandNames.h` a `src/script/opcodes.rs`
   con `wire_id()` y `by_name()`, sin duplicados.
3. ✅ Implementar `ScmCall::call()`: empaqueta el bytecode, llama `Init` y
   `ProcessOneCommand` con `__thiscall`, copia `m_aLocalVars` a variables Rust (`out_i32`,
   `out_f32`) y devuelve `m_bCondResult`. Límites: 32 LVars, 255 bytes de cadena, 1 KiB
   de bytecode. **13 tests** unitarios del empaquetado, layout y comandos SA (9 SCM + 4 frente).
4. ✅ Exponerlo al lenguaje como una familia controlada, **sin punteros crudos**:
   `spawn_vehicle`, `create_actor`, `delete_actor`, `give_weapon` y `scm_probe` devuelven
   handles `i32` opacos registrados en una tabla interna de 64 slots; las funciones que
   consumen handles rechazan los que no creó el puente. Falta el tipo `handle` con
   generación en la propia gramática (hoy son `int`).
5. ⬜ Migrar las 25 nativas actuales al puente cuando el equivalente SCM exista,
   manteniendo las llamadas directas solo donde el opcode no cubra (ej. precisión de VAs).
   No se migró `show_message` para no romper lo ya validado.

**Bloqueo actual (por decisión, no por error)**: las VAs `0x4648E0` / `0x469EB0`
✅ **ya están verificadas** contra `D:\Grand Theft Auto San Andreas\gta_sa.exe`
(SHA-256 `F01A00CE…343AC`, el objetivo exacto): `Init` entra por un trampolino de 5 bytes
a su implementación real en HOODLUM (`0x15626B0`) y `ProcessOneCommand` lee el opcode
desde `[ECX+0x14]`. Detalle en `docs/evidence/scm_bridge.md`. Falta probar en partida
los opcodes de las 5 nativas nuevas con `scripts/PRUEBA-FASE3-6.rscript` (NUM1..NUM4).

**Entregable pendiente**: `create_actor`, `delete_actor`, `spawn_vehicle(model,x,y,z)`,
`give_weapon` y `show_message` funcionando vía opcode. El entregable ya completado es
el builder + catálogo + tests + ficha `docs/evidence/scm_bridge.md`.

### P1 — Calidad y confiabilidad

- Ampliar `cargo test` de 7 tests (puente SCM) a lexer, parser, compilador y VM.
- Corregir slots de variables locales en bloques anidados.
- Límite real de 16 scripts y diagnósticos `W02` (variable no usada) / `E12` (rango).
- Revisar los 27 warnings de compilación, en especial `static_mut_refs` en `hook.rs` y
  `script/mod.rs` (usar `&raw mut`).
- ✅ `show_message` y `draw_corona` se ejecutan; se eliminó la traza por frame que causaba
  `warn[W01]` (15 ms) y se añadió `config::TRACE_NATIVE_ARGS` (false por defecto).
- ✅ `wait()` (F10/F12) y `set_wanted`/`set_max_wanted`/`clear_wanted` confirmados en juego.
- ✅ VAs de wanted sincronizadas en `README.md`, `natives.toml`, `natives.md` y
  `evidence/wanted.md` (`0x562470` / `0x562570` / `0x561E70` / `0x609F10`).
- ⬜ `docs/natives.md` sigue siendo la explicación legible; `natives.toml` manda si difieren.

### P2 — Eventos y plataforma

- Ampliar de `on frame` a `on draw`, `on draw_hud`, `on ped_create`, `on ped_destroy`,
  `on vehicle_create`, `on init_script`, copiando la estrategia de prioridades y
  `AddressListMulti` de `shared/Events.h`.
- Sustituir VAs fijas por búsqueda de firmas byte-pattern (`hooking/Hooking.Patterns.cpp`)
  para soportar SA 1.1 / Steam y, a largo plazo, GTA III/VC.

### P3 — Lenguaje y ecosistema

- Arrays y strings dinámicas/interpolación; tipos `handle` y `vector3` First-class.
- Compatibilidad de lectura con scripts `.cs` de CLEO/Sanny Builder (al menos el subconjunto
  sin compilador externo) y registro de opcodes propios `0Axx` estilo CLEO SDK.
- CLI para compilar/validar `.rscript` fuera del juego.

---

## 6. Qué nos hace "mejores" que el SDK (decisiones a conservar)

| plugin-sdk (C++) | RustyScript (Rust) |
|---|---|
| C++ con CRT, plantillas y `AddressListMulti` en cabeceras | `no_std` + `alloc`, binario de ~135 KB, sin dependencias |
| El plugin puede tocar cualquier puntero | El script solo ve valores y handles opacos, con clamp |
| Eventos se registran con macros en tiempo de construcción | VM con presupuesto de tiempo y aislamiento de fallos por script |
| Cada nativa se escribe en C++ y se recompila | Scripts `.rscript` se recargan en caliente con F9 |
| `ScriptCode` escribe bytes sin límite y expone `CPed**` | `ScmCall` valida longitudes, índices y copia salidas a `i32`/`f32` |
| Documentación dispersa en wiki y headers | `docs/evidence/` + `natives.toml` + `PROGRESS.md` versionados |

**No copiar**: el modelo de exposición directa de punteros, la dependencia de MSVC/CRT,
ni la multiplicidad de targets C++ cuando un target 32-bit basta.

---

## 7. Definición de "lenguaje real estilo CLEO" (done criteria)

Se considerará equivalente a CLEO cuando RustyScript pueda:

1. Ejecutar scripts con hilos propios, `wait`, etiquetas y bucles estilo `thread … end`.
2. Llamar **al menos el 80 %** de los 1.475 opcodes SA a través del puente SCM.
3. Crear/borrar actores, vehículos y objetos con modelos arbitrarios.
4. Leer/escribir variables del espacio de scripts del juego y usar handles de entidades.
5. Registrar opcodes propios (`0Axx`) y/o cargar `.cs` existentes.
6. Soportar más de una versión del juego mediante firmas, no VAs quemadas.
7. Tener suite de tests, CLI y diagnósticos con número de línea.

Hoy se cumple parcialmente el punto 1 (sin hilos etiquetados) y el punto 2 tiene el
**mecanismo** (1475 IDs + builder testado) pero aún **0 % de comandos invocables desde
`.rscript`**; los puntos 3-7 siguen sin cumplirse. Por eso el estimado global ronda
el 28 %, no el 100 %.

---

## 8. Verificación reproducible

```powershell
# Catálogo de nativas (debe imprimir 53 entradas)
python -c "import tomllib; print(len(tomllib.load(open('docs/natives.toml','rb'))['native']))"

# Compilación
rustup target add i686-pc-windows-msvc
cargo build --release --target i686-pc-windows-msvc

# Tests unitarios (7 pruebas del puente SCM, sin necesidad del juego)
cargo test --target i686-pc-windows-msvc

# Instalación en el juego
Copy-Item "target\i686-pc-windows-msvc\release\rustymod.dll" `
          "<ruta del juego>\rustymod.asi" -Force
```

---

## 9. Registro de cambios del documento

| Fecha | Cambio |
|---|---|
| 2026-11-29 | Creación de `PROGRESS.md`; sincronización de `README.md` y `docs/natives.toml` con el código (`5e9644d`); `BASE-PARA-PROGRAMAR/` excluido de Git. |
| 2026-11-29 | Fase 3.6: `src/script/opcodes.rs` (1475 IDs), `src/script/scm.rs` (builder + layout + 7 tests), `docs/evidence/scm_bridge.md`; `cargo test` habilitado en `no_std`; porcentaje revisado a ≈28 %. |
| 2026-11-29 | Verificación en `D:\Grand Theft Auto San Andreas\gta_sa.exe`: SHA-256 idéntico al objetivo; `Init` (trampolino → `0x15626B0`) y `ProcessOneCommand` confirmados por bytes y xrefs. Despliegue de `rustymod.asi` y scripts `PRUEBA-RustyScript.rscript` / `LEEME-PRUEBAS.txt` en esa instalación. |
| 2026-11-29 | Primer arranque real: hook y F6/F7/F9/F2/F3/F8 OK; F4 crash por VAs de wanted bajadas `0xC00` → corregidas a `0x562470`/`0x562570`/`0x561E70`/`0x609F10` y `set_wanted` vía `CPlayerPed::SetWantedLevel`. Sprite de blip 41. Log de `DrawCorona` desactivado por defecto. Añadido `PRUEBA-WAIT.rscript` (F12) y trazas wait/resume. |
| 2026-11-29 | **Validación completa en juego**: F4/F5 sin crash, F10/F12 con pause→resume→spawn posterior, coronas sin `warn[W01]`, mensajes visibles. 23 entradas de `natives.toml` marcadas `tested=true`. Fase 3.5 ✅; porcentaje revisado a ≈29 % (útil para mods ≈68 %). |
| 2026-11-29 | Fase 3.6 cableada: `scm_probe`, `spawn_vehicle`, `create_actor`, `delete_actor`, `give_weapon` vía `ScmCall`; handles opacos con tabla; 9 tests. Corregido `player.x/y/z` con `CPlaceable::GetPosition()` de plugin-sdk (antes `(0,0,0)`). Catálogo 58 entradas, ≈32 % global. |
| 2026-11-29 | Validado en juego: vehículo y actor aparecen, F1 muestra blip en la posición real. `spawn_vehicle`/`create_actor` ahora aceptan `x,y,z` explícitos (antes solo modelo, siempre en el jugador). Corregido el script de prueba: `NUM4` apaga `pedir_actor` para que `on frame` no vuelva a crear el actor. |
| 2026-11-29 | **Cierre Fase 3.6**: usuario confirma `give_weapon`/`delete_actor`; 27 entradas `tested`, 13 tests del frente+puente. **Inicio Fase 4**: `RustyScript.toml` en runtime (budget/trazas/scm_probe/teclas) + 2 tests de config = 15 tests; ≈33 % global, ≈75 % útil. |
| 2026-11-29 | **Inicio Fase 5 (cinemáticas)**: 17 nativas nuevas vía SCM, `arg_short_string` (tipo 9) y corrección de Pascal a tipo 14, ficha `evidence/cinematics.md`, scripts `PRUEBA-CINEMATICA.rscript` y `CUTSCENES-EJEMPLO.txt`; 20 tests; catálogo 75 entradas; ≈36 % global. |
| 2026-11-29 | Fix parser: parse_arg_list ignora Newline dentro de argumentos (llamadas multilínea como camera_fixed(...)); nuevo test; 20 tests. |
| 2026-11-29 | Fix cámara fija: `015F` solo dura un frame; `CameraState` + `tick_camera()` reaplican 015F/0160 cada frame hasta restore; 2 tests de estado (19 total). |
| 2026-11-29 | Investigación 015F+0160 en el binario: 015F = SetCamPositionForFixedMode(pos, upOffset=0,0,0) + TakeControl(switch=2, who=1); 0160 = TakeControl(punto, switch, who=1). RustyScript envía up-offset en 0 y aplica ambos cada frame; 20 tests. |
| 2026-11-29 | Fix final cámara: `camera_fixed` activa también `point: true`; `tick_camera` aplica 015F **y** 0160 cada frame. Antes solo se aplicaba 015F y el jugador recuperaba el control. |
| 2026-11-29 | **Fase 5 básica ✅**: usuario confirma NUM5..NUM0; `camera_fixed` activa `point:true` para aplicar 015F+0160 juntos. 34 entradas `tested`, 20 tests. Catálogo/documentación actualizados. |
| 2026-11-29 | **Investigación de Player completada**: `evidence/player.md` (262 comandos PLAYER, offsets y plan por fases). Sin nativas nuevas todavía. |
| 2026-11-29 | **Fase 6 grupo 1 ✅ implementado**: `player_char/playing/alive/dead/control/invincible` vía SCM (índice 0), handle no borrable; test de codificación GET_PLAYER_CHAR; `PRUEBA-PLAYER.rscript`; catálogo 81 entradas, 21 tests. |
| 2026-11-29 | Primera prueba Player: control/invincible/char/playing/dead OK; `player_alive()` false en `on start` (ped aún no activo). Script de prueba re-comprueba tras wait. |
| 2026-11-29 | Investigación `player_alive`: opcode 0116 = flag de misión `0xBA67CC` (función `0x56D220`), no vida real. Nativa cambiada a `CPed::IsAlive`; documentado en `evidence/player.md`. |
| 2026-11-29 | **Fase 6 grupo 2 implementado**: health_above/armor_add/max_health_up/max_armor_up/max_armor vía SCM; `GET_PLAYER_MAX_ARMOUR 0945` añadido al catálogo; test de empaquetado (22); catálogo 86 entradas. |
| 2026-11-29 | Fix grupo 2 tras primera prueba: handler `0945` escribe byte 0/1 (leído como float dio ~1.4e-40) → `player_max_armor` lee `CPlayerInfo+0x150`; `055F` consume 1 parámetro; prueba movida a F2..F5 dentro de partida con armadura a 0. |
| 2026-11-29 | Fix final grupo 2: todos los opcodes del grupo 2 sustituidos por campos directos (los handlers tenían parámetros inconsistentes y 055F crasheaba). Base CPlayerInfo corregida a `CWorld::Players 0xB7CD98`. Budget de frame subido a 3000us por las 2 llamadas SCM de la cámara fija. |
| 2026-11-29 | **Grupo 2 validado ✅**: F2 true, F3 max=100, F4 armor 0→30, F5 tope 100→110→120 sin crash. Añadido campo `player.max_armor` (r/w) para `player.armor = player.max_armor`. F5 parece bajar la barra porque el tope crece. |
| 2026-11-29 | **Fase 6 grupo 3 implementado**: wanted_no_drop (thiscall 0x562570 verificado), is_wanted/store_wanted (CWanted+0x2C), wanted_multiplier (+0x14), wanted_flashing (SCM 057B). 23 tests, catálogo 92 entradas. |
| 2026-11-29 | **Grupos 3-4 validados/implementados**: wanted completo OK en juego (store=3, is_wanted=true, no-drop=5, multiplier=2, clear=0). Dinero activado leyendo `CPlayerInfo+0xB8/+0xBC`; script `PRUEBA-DINERO.rscript` con teclas M/N/B. Catálogo 94 entradas. |
| 2026-11-29 | Fix dinero: `CWorld::Players 0xB7CD98` contiene un puntero a CPlayerInfo[0]; usar la VA directa daba 350 y las escrituras no persistían. Ahora `player.money = 5000` y `+= 250` funcionan; log con el valor real. |
| 2026-11-29 | Fix dinero 2: se abandonan los campos directos (valores aleatorios) y se usan opcodes canónicos ADD_SCORE 0109 / IS_SCORE_GREATER 010A / STORE_SCORE 010B, de un parámetro, con HUD sincronizado. |
| 2026-11-29 | Fix dinero 3: handlers reales localizados (IS_SCORE_GREATER @0x4672F1 consume 2 parámetros; ADD_SCORE @0x467C83 consume destino+valor). Corregido empaquetado de los 3 opcodes de dinero. |
| 2026-11-29 | Fix dinero 4: `NativeField::Money` en `vm.rs::store_field` era todavía el stub que ignoraba escrituras; por eso M/B no emitían nada. Ahora usa `money_set()` (ADD_SCORE con delta). |
| 2026-11-29 | Fix dinero 5: `STORE_SCORE` también consume 2 parámetros (destino + jugador); sin el índice devolvía 0 y B no ponía el dinero a 0. Dinero validado M/N/B. |
| 2026-11-29 | **Fase 6 grupo 5 parcial**: give_weapon/ammo/ammo_add vía SCM con parámetros verificados en handlers (3/2/2). 01B8 y 02D7 quedan pendientes por jump table insegura. Catálogo 97 entradas. |
| 2026-11-29 | Fix armas: los opcodes de PLAYER no responden; se usa GET_PLAYER_CHAR + GIVE_WEAPON_TO_CHAR / SET_CHAR_AMMO / ADD_AMMO_TO_CHAR, ya validados con actores. |
| 2026-11-29 | **Fase 6 cerrada ✅**: armas validadas (G/H/J vía CHAR). 51 entradas tested. Inicia Fase 7: handles con generación en la gramática. |
| 2026-11-30 | **Investigación de misiones completada**: `evidence/missions.md` documenta C3dMarkers (tUser3dMarker 0x1C, 5 slots, User3dMarkerSet @0x720FD0, Delete @0x721090, globals @0xC80258/@0xC7DD58) y opcodes 03A1/03BC/03BD, 0A40-0A42, 00A3/00A4/00FE, 014E/0150/03C3/03C4. Plan Fase 8/9. |
| 2026-11-30 | **Fase 8 iniciada**: 6 nativas (sphere_add con 4 floats verificados en handler 0x47C598; marker_add/remove/clear_all vía C3dMarkers VAs; player_in_area/near con cálculo directo). Script PRUEBA-MISION.rscript, 26 tests. |
| 2026-11-30 | **Fase 8 cerrada ✅**: M/N/B/G validados en juego; handles con generación visibles (65536, 65537…). HUD de misión no se expone: handlers 014E/0150 dieron targets inválidos. Siguiente: Fase 9 (eventos de misión). |
| 2026-12-01 | Añadido `sphere_remove` (REMOVE_SPHERE 03BD) y ejemplo `PRUEBA-00FE.rscript`: esfera fija + `player_near` (equivalente a 00FE) + borrado al acercarse. Handler de 03BD no verificado; documentado con precaución. |
| 2026-12-01 | Fix VM: comparación Handle↔Int en `values_eq`/`values_lt` para permitir `if handle >= 0` en scripts de misiones. |
| 2026-12-01 | **Ejemplo 00FE validado ✅**: `sphere_add` + `player_near` + `sphere_remove` borran la esfera al acercarse; generación de handles confirmada. Documentación final actualizada. |
| 2026-11-29 | **Fase 7 iniciada**: `Value::Handle(u32)` con generación; create_actor/spawn_vehicle devuelven handle tipado; delete/give validan índice+generación; 2 tests nuevos. |

