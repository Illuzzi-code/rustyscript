# RustyScript

**Lenguaje de scripting embebido en Rust para modificar GTA San Andreas 1.0 US en tiempo de ejecución.**

RustyScript es un plugin `.asi` (`rustymod.dll` → `rustymod.asi`) escrito en Rust `no_std`,
sin dependencias externas, que se engancha al bucle principal del juego y ejecuta scripts
`.rscript` escritos en un lenguaje propio, sencillo y seguro por defecto.

La idea es que cualquiera pueda modificar el juego con archivos de texto como este:

```rscript
# salud.rscript — restaura salud y armadura con F6/F7

on key F6 {
    player.health = player.max_health
    show_help("Salud restaurada")
}

on key F7 {
    player.armor = 100.0
    show_help("Armadura restaurada")
}
```

...sin tocar punteros, direcciones de memoria ni recompilar el mod.

---

## Dirección del proyecto: plugin-sdk, pero mejor en Rust

`BASE-PARA-PROGRAMAR/` es una copia de referencia de
[plugin-sdk](https://github.com/DK22Pac/plugin-sdk) (DK22Pac + comunidad). Se usa como
**fuente de verdad de ingeniería inversa**, no como código propio:

| Lo que se toma del SDK | Dónde |
|---|---|
| Direcciones, firmas y convenios de llamada | `plugin_sa/game_sa/*.h`, `shared/Events.h` |
| Layouts de structs del juego | `CRunningScript.h`, `CTheScripts.h`, `CPed.h`, `CPools.h`, `CRadar.h`… |
| Catálogo de **1475 opcodes** de GTA SA | `shared/extensions/scripting/ScriptCommandNames.h` |
| Estrategia de eventos con prioridades y encadenado | `shared/Events.h`, `shared/Patch.h`, `hooking/` |
| Ejemplo de puente a comandos SCM | `examples/ScriptCommands/ScriptCommands.cpp` |

Esa carpeta **no se versiona** (está en `.gitignore`): es material de consulta, no
código de RustyScript ni una dependencia en tiempo de compilación.

RustyScript no es una traducción del SDK a Rust: aprovecha su conocimiento pero
mejora el modelo:

- **Binario autocontenido**: `no_std` + `alloc`, sin C++, sin CRT, sin DLL de terceros.
- **Seguridad**: el script nunca recibe punteros ni direcciones; valores con clamp,
  presupuesto de 2 ms por frame y fallo aislado.
- **Lenguaje propio de alto nivel**: lexer / parser / compilador / VM en Rust, en vez
  de exponer la interfaz C++ del SDK o parchear el intérprete SCM.
- **Carga en caliente**: todos los `.rscript` se recargan con **F9**, sin reiniciar.
- **Traza propia**: `RustyMod.log` con firmas, bytes del parche y trazas de la VM.

**Puente SCM (nuevo)**: ya existe un núcleo estilo `Command<Commands::X>()` del SDK,
pero en Rust y *seguro*: `src/script/opcodes.rs` cataloga los 1475 comandos y
`src/script/scm.rs` empaqueta argumentos, ejecuta un comando con un `CRunningScript`
temporal y copia las salidas a variables Rust — sin exponer punteros al script.
Está validado con 13 tests unitarios del frente y del puente y documentado en
`docs/evidence/scm_bridge.md`;
sus VAs (`0x4648E0` / `0x469EB0`) ya se verificaron con firma contra el `gta_sa.exe`
instalado (29-11-2026, SHA-256 idéntico al objetivo). Pero **todavía no está cableado
a ninguna nativa ni se ha ejecutado en juego**: falta probar un opcode real antes de
migrar las nativas actuales. Es el salto que separa "25 nativas escritas a mano" de
"lenguaje completo". Ver `PROGRESS.md`.

---

## Qué incluye

| Componente | Descripción |
|---|---|
| **Hook del frame** | Parchea el único `CALL` a `CGame::Process` (`0x53E981` → `0x53BEE0`) y encadena cualquier hook previo (CLEO u otro ASI) leyendo el destino real en memoria. Confirmado de forma independiente por `plugin-sdk`: `Events::gameProcessEvent` usa la misma dirección. |
| **Lenguaje `.rscript`** | Lexer, parser, compilador a bytecode y VM de pila propios, todo en Rust `no_std` + `alloc`. |
| **Eventos** | `on start`, `on frame`, `on key <tecla>`, `on held <tecla>`. |
| **Nativas del juego** | 25 funciones activas: jugador, HUD, hora, clima, spawns por truco, blips, wanted y coronas; más 8 campos de `player`. Catálogo completo en `docs/natives.toml`. |
| **Puente SCM (Fase 3.6)** | 1475 opcodes catalogados + builder seguro (`opcodes.rs`/`scm.rs`) **cableado**: `spawn_vehicle`, `create_actor`, `delete_actor`, `give_weapon` y `scm_probe`. Handles opacos, sin punteros en el lenguaje. |
| **Aislamiento de fallos** | Presupuesto de 2 ms por frame, pausa/reanudación y desactivación del script tras 3 errores en 5 s. Sin cerrar el juego. |
| **Log** | `RustyMod.log` junto al `.asi`, con firmas, bytes del parche y trazas del intérprete. |
| **Evidencia** | `docs/evidence/` con firmas de bytes, xrefs, VAs corregidas y nivel de confianza. |

---

## Estado del proyecto: **Fase 8 (misiones básicas) cerrada · Fase 9 pendiente**

| Fase | Contenido | Estado |
|---|---|---|
| **Fase 0** | Verificación del ejecutable y análisis binario (`tools/`, `docs/evidence/`) | ✅ Completada |
| **Fase 1** | Hook estable en `CGame::Process` con encadenado de otros ASI | ✅ Completada y probada en juego |
| **Fase 2** | Acceso al jugador, HUD, teclas y log | ✅ Completada — salud y armadura confirmadas en juego (F6/F7) |
| **Fase 3** | Lenguaje RustyScript: lexer, parser, compilador, VM, loader y nativas | ✅ Implementada y ejecutándose en juego |
| **Fase 3.5** | Blips, nivel de búsqueda y coronas | ✅ **Implementadas y validadas en juego** (29-11-2026) |
| **Fase 3.6** | Puente SCM estilo plugin-sdk en Rust seguro | ✅ **Cerrada**: vehículos, actores, armas y borrado validados en juego |
| **Fase 4** | Configuración por archivo `.toml`, distribución y pulido | 🟡 **Iniciada**: `RustyScript.toml` cargado en tiempo de ejecución; 27 tests |
| **Fase 5** | Cinemáticas: cámara, fade, widescreen y cutscenes vía SCM | ✅ **Básica validada en juego** (NUM5..NUM0); comandos avanzados de cutscene pendientes |

Evidencia de la fase actual (log real de una partida, `RustyMod.log`):

```
RustyMod: hook instalado en 0x0053E981 -> 0x5D9B1000
RustyMod: primer frame - cargando scripts
ScriptEngine: loaded 'scripts\mundo.rscript' OK
ScriptEngine: loaded 'scripts\secuencia.rscript' OK
ScriptEngine: loaded 'scripts\vehiculos.rscript' OK
VM: CallNative(SetTime, argc=2)  -> RustyScript: set_time(0, 0)
VM: CallNative(SpawnRhino, argc=0) -> RustyScript: spawn @ 0x0043A4A0
VM: CallNative(AddBlip, argc=3) -> add_blip(x,y,z) -> 42
VM: CallNative(SetWanted, argc=1) -> set_wanted(3)
```

### Pendiente inmediato (detalle y porcentajes en `PROGRESS.md`)

- ✅ `show_message`, coronas, blips y `wait()` confirmados en juego (ver sección de validación).
- Activar `player.money` solo tras verificarlo en juego (hoy devuelve `0`).
- ✅ `cargo test` ya existe (27 tests: SCM, lexer, parser, compiler, config y cadenas SCM); ampliarlo a VM.
- ✅ VAs `0x4648E0` / `0x469EB0` verificadas con firma en el juego instalado; queda
  probar un opcode real en partida antes de cablear el puente a nativas
  (`docs/evidence/scm_bridge.md`).
- Implementar el límite de 16 scripts y los diagnósticos `W02` / `E12`.
- Corregir la asignación de slots de variables locales en bloques anidados.
- Sincronizar `docs/natives.md` con `docs/natives.toml` y con el código.
- Añadir un tipo `handle` opaco para exponer entidades sin punteros y migrar
  `create_actor`, `spawn_vehicle`, `give_weapon` y `show_message` al puente SCM.

---

## Validación en juego (29-11-2026)

Instalado como `rustymod.asi` en `D:\Grand Theft Auto San Andreas` (sha del exe idéntico
al objetivo). Resultados del primer arranque con `scripts/PRUEBA-RustyScript.rscript`:

| Prueba | Resultado |
|---|---|
| Hook en `0x53E981` con trampolino previo de CLEO | ✅ Funciona; cadena `game_idle → on_game_process → 0x7359E430 → tick` |
| `on start`, `show_help`, `show_message` | ✅ Se ejecutan y se registran en `RustyMod.log` |
| F6 salud / F7 armadura / F9 recarga | ✅ Confirmados en juego |
| F2 reloj + clima | ✅ `set_time(0,0)` / `set_weather(3)` trazados |
| F3 blips | ✅ Handle 131118 / 262189; sprite 41 (waypoint) visible tras cambiar el sprite 1 en blanco |
| F4 wanted / F5 clear | ✅ Tras corregir las VAs (`0x562470`, `0x561E70`, `0x609F10`): `set_wanted(3)`, `set_max_wanted(6)`, `clear_wanted()` sin crash |
| F8 spawn Rhino | ✅ Inmediato (no tiene `wait()`) |
| F10 / F12 `wait()` | ✅ `wait(ms) → pausado hasta N` y `wait cumplido → reanudando`, Hydra/Rhino aparecen **después** del segundo. `wait()` funciona por evento, no al inicio del script |
| Corona cada frame | ✅ Sin `warn[W01]`: se desactivó la traza de `DrawCorona` y los args de nativas (`config::TRACE_NATIVE_ARGS=false`) |
| `player.x/y/z` | ✅ **Corregido** con `CPlaceable::GetPosition()` de plugin-sdk (antes leía `+0x44` → `(0,0,0)`); F1 muestra el blip en la posición real |
| Fase 3.6 (`spawn_vehicle`/`create_actor`/`give_weapon`/`delete_actor`) | ✅ **Validada**: NUM1/NUM2 crean entidades en coordenadas dadas, NUM3 da arma, NUM4 borra sin recrear |
| Fase 5 (`camera_fixed`/`camera_point`/`camera_restore`/`fade_out`/`fade_in`/`widescreen`/`time_scale`) | ✅ **Validada**: NUM5 fija la cámara (015F + 0160 juntos cada frame), NUM6 apunta, NUM7 restaura, NUM8 fade, NUM9 widescreen, NUM0 ralentí |
| Fase 6 grupos 1-2 | ✅ **Validados**: `player_alive` corregido (flag de misión → `CPed::IsAlive`); el grupo 2 usa campos directos verificados porque los opcodes 0183/035E/055E/055F/0945 tenían empaquetado inconsistente (055F crasheaba) |

**Resultado: Fases 0-5 (básicas) cerradas y validadas en juego; Fase 4 en pulido.**
`docs/natives.toml` marca 57 entradas como `tested = true` y 84 como activas. El detalle de
la corrección de VAs, del puente, de la posición y de las cinemáticas está en
`docs/evidence/scm_bridge.md`, `docs/evidence/ped_position.md`, `docs/evidence/cinematics.md`,
`docs/evidence/player.md`, `docs/evidence/missions.md` y `PROGRESS.md`.

---

## Arquitectura

```
src/
├── lib.rs            DllMain + panic handler (no_std)
├── hook.rs           Hook del CALL a CGame::Process, tick por frame, ScriptEngine global
├── game.rs           Direcciones verificadas del binario (con ficha de evidencia)
├── player.rs         Lectura/escritura segura de CPed y CPlayerInfo
├── hud.rs            SetHelpMessage / AddMessageJumpQ
├── controls.rs       GetAsyncKeyState, teclas virtuales
├── config.rs         Teclas y presupuesto por frame (constantes)
├── allocator.rs      GlobalAlloc sobre HeapAlloc de Windows
├── log.rs            Log síncrono a RustyMod.log
└── script/
    ├── lexer.rs      Tokenizador
    ├── parser.rs     Parser recursivo descendente → AST
    ├── compiler.rs   AST → bytecode (Opcode) + chequeos semánticos
    ├── vm.rs         Máquina de pila, frames, wait(), presupuesto de tiempo
    ├── natives.rs    Implementación de cada función nativa
    ├── loader.rs     FindFirstFileA / CreateFileA / ReadFile
    ├── opcodes.rs    GENERADO: 1475 IDs SCM desde plugin-sdk + by_name()
    └── scm.rs        Puente seguro a CRunningScript::ProcessOneCommand + tests
```

`docs/rustyscript-spec.md` es la especificación del lenguaje v0.1; `docs/natives.md` y
`docs/natives.toml` el catálogo de nativas (el `.toml` es la fuente estructurada,
sincronizada con `src/script/compiler.rs`); `docs/evidence/` las fichas de cada dirección
(firma de bytes, xrefs y nivel de confianza); `PROGRESS.md` el estado y la hoja de ruta.

---

## Lenguaje (resumen)

```rscript
var avisado = false

fn curar(umbral: float) {
    if player.health < umbral {
        player.health = player.max_health
    }
}

on start {
    show_help("RustyScript cargado")
}

on frame {
    if not avisado and player.health < 25.0 {
        curar(50.0)
        let blip = add_blip(player.x, player.y, player.z)
        set_blip_colour(blip, 8)
        set_wanted(2)
        avisado = true
    }
}

on key F2 {
    spawn_rhino()
    wait(1000)          # cede el control y reanuda en el siguiente frame
    spawn_hydra()
}
```

- Tipos: `int`, `float`, `bool`, `string` (más `nil` interno).
- `var` (global del script), `let` (local), `fn` (máx. 32, sin recursión).
- Operadores: `+ - * / %`, comparación, `and or not`, `= += -= *= /=`.
- Control: `if / else if / else`, `while`, `break`, `continue`, `return`.
- Eventos: `on start`, `on frame`, `on key F1..F12 / NUM0..NUM9`, `on held`.
- `wait(ms)` es una extensión implementada del lenguaje (aún no reflejada en la spec v0.1).

### Nativas activas

| Grupo | Funciones |
|---|---|
| Jugador | `player.health` (r/w), `player.max_health` (r), `player.max_armor` (r/w), `player.armor` (r/w), `player.x/y/z` (r), `player.wanted_level` (r/w), `player.max_wanted` (r/w) |
| Jugador — estado/control (Fase 6) | `player_char()`, `player_playing()`, `player_alive()`, `player_dead()`, `player_control(on)`, `player_invincible(on)` |
| Misiones (Fase 8) | ✅ `sphere_add(x,y,z,r)`, `sphere_remove(h)` (validado con 00FE), `marker_add(x,y,z,colour)`, `marker_remove(h)`, `marker_clear_all()`, `player_in_area(...)`, `player_near(...)` |
| Armas del jugador (Fase 6) | ✅ `player_give_weapon(weapon, ammo)`, `player_ammo(n)`, `player_ammo_add(n)` (vía CHAR, validadas) |
| Dinero (Fase 6) | `player.money` (r/w), `player_money_add(v)`, `player_money_above(v)` (campo `CPlayerInfo+0xB8`) |
| Wanted completo (Fase 6) | `wanted_no_drop(n)`, `is_wanted(n)`, `store_wanted()`, `wanted_multiplier(v)`, `wanted_flashing()` |
| Jugador — salud/armadura (Fase 6) | `player_health_above(v)`, `player_armor_add(v)`, `player_max_health_up(v)`, `player_max_armor_up(v)`, `player_max_armor()` |
| Pantalla | `show_help(texto)`, `show_message(texto, ms)` |
| Mundo | `set_time(hora, minuto)`, `get_hour()`, `get_minute()`, `set_weather(id)` |
| Vehículos | `spawn_rhino()`, `spawn_hydra()`, `spawn_hunter()`, `spawn_monster()`, `spawn_hotring()`, `spawn_stretch()`, `spawn_caddy()` |
| Radar | `add_blip(x,y,z)`, `add_blip_sprite(x,y,z,sprite)`, `set_blip_colour(id,color)`, `set_blip_scale(id,size)`, `set_blip_sprite(id,sprite)`, `set_blip_display(id,mode)`, `remove_blip(id)` |
| Wanted | `set_wanted(n)`, `clear_wanted()`, `set_max_wanted(n)` |
| Efectos | `draw_corona(x,y,z,radius,r,g,b)` (llamar cada frame) |
| Control | `wait(ms)`, `scm_probe()` (opt-in, `config::SCM_PROBE_ENABLED`) |
| Entidades (puente SCM) | `spawn_vehicle(model, x, y, z) -> handle`, `create_actor(model, x, y, z) -> handle`, `delete_actor(handle)`, `give_weapon(handle, weapon, ammo)` |
| Cinemáticas (puente SCM) | `camera_fixed(x,y,z,tx,ty,tz)`, `camera_point(x,y,z,mode)`, `camera_restore()`, `camera_restore_jumpcut()`, `camera_behind_player()`, `camera_zoom(v)`, `fade_out(ms)`, `fade_in(ms)`, `fade_colour(r,g,b)`, `fade_status()`, `widescreen(on)`, `time_scale(v)`, `cutscene_load(name)`, `cutscene_start()`, `cutscene_finished()`, `cutscene_clear()`, `cutscene_offset(x,y,z)` |

Desactivada: `player.money` (confianza MEDIA, devuelve `0` hasta prueba en juego).

Investigadas y documentadas, **sin native todavía**: actores (crear/borrar/teletransportar),
blips para entidades y contactos, marcadores de icono, coronas de textura y nivel de
búsqueda completo (`wanted_no_drop`, `wanted_multiplier`, `is_wanted`). La API propuesta,
los opcodes SCM y la referencia a plugin-sdk están en `docs/evidence/` y `docs/natives.toml`.

---

## Compilar

Requisitos: Rust estable + target `i686-pc-windows-msvc` (GTA SA es 32 bits).

```powershell
rustup target add i686-pc-windows-msvc
cargo build --release --target i686-pc-windows-msvc
```

Resultado: `target\i686-pc-windows-msvc\release\rustymod.dll`
(134.656 bytes en la última compilación verificada).

Tests unitarios (no necesitan el juego; validan el empaquetado SCM y el layout):

```powershell
cargo test --target i686-pc-windows-msvc
# 27 passed; 0 failed
```

Instalación:

```powershell
Copy-Item "target\i686-pc-windows-msvc\release\rustymod.dll" `
          "<ruta del juego>\rustymod.asi" -Force
```

Coloca los `.rscript` en `<ruta del juego>\scripts\`. Al arrancar se cargan todos y se
recargan con **F9**. Se escribe `RustyMod.log` junto al `.asi`.

En `scripts/` hay ejemplos listos para copiar: `salud.rscript`, `mundo.rscript`,
`vehiculos.rscript` y `secuencia.rscript` (demostración de `wait()`).

Teclas del núcleo (independientes de los scripts): **F6** salud, **F7** armadura,
**F9** recargar scripts (configurables, ver abajo).

### Configuración (Fase 4)

Coloca un `RustyScript.toml` junto al `.asi` para cambiar valores sin recompilar:

```toml
frame_budget_us   = 3000      # presupuesto por frame en microsegundos
trace_native_args = false     # true = traza detallada de nativas en el log
scm_probe         = false     # true = habilita scm_probe()
key_health        = F6        # también acepta NUM0..NUM9 o VK (117 / 0x75)
key_armor         = F7
key_reload        = F9
```

Se lee una vez en el primer frame; si no existe, se usan los valores compilados.
Es un subconjunto mínimo de TOML (`clave = valor`, comentarios con `#`).

---

## Direcciones verificadas

Solo entran en `src/game.rs` con ficha en `docs/evidence/`. Objetivo: **GTA SA 1.0 US**,
SHA-256 `F01A00CE950FA40CA1ED59DF0E789848C6EDCF6405456274965885D0929343AC`,
ImageBase `0x00400000`, sin ASLR.

| Elemento | Dirección / offset | Confianza |
|---|---|---|
| `CGame::Process` | `0x53BEE0` | ALTA |
| Punto de hook (`CALL`) | `0x53E981` | ALTA — coincide con `plugin-sdk Events::gameProcessEvent` |
| `CHud::SetHelpMessage` | `0x588BE0` | ALTA |
| `CMessages::AddMessageJumpQ` | `0x69F1E0` | ALTA |
| `CPools::ms_pPedPool` | `0xB74490` (doble deref) | ALTA |
| `CWorld::Players` | `0xB7CD98`, stride `0x190` | ALTA |
| `CPed` health / max / armor | `+0x540` / `+0x544` / `+0x548` | ALTA |
| `CPed` posición x/y/z | `+0x44` / `+0x48` / `+0x4C` | ALTA |
| `CPed::m_pPlayerData` | `+0x480` | ALTA |
| `CPlayerData::m_pWanted` | `+0x00` (`CPlayerInfo+0x04`) | ALTA |
| `CWanted::m_nWantedLevel` | `+0x2C` | ALTA |
| `CWanted::SetWantedLevel` | `0x562470` (`__thiscall`, `RET 4`) | ALTA — firma `A0 71 91 96 00…` en file `0x161870` |
| `CWanted::SetWantedLevelNoDrop` | `0x562570` | ALTA |
| `SetMaximumWantedLevel` | `0x561E70` (`__cdecl`) | ALTA |
| `CPlayerPed::SetWantedLevel` | `0x609F10` — la usa `set_wanted()` | ALTA |
| `CPools::GetPed` / `GetPedRef` | `0x54FF90` / `0x54FF60` | ALTA |
| `CRadar::ms_RadarTrace` | `0xBA86F0`, 175 × `0x28` | ALTA |
| `CRadar::SetCoordBlip` | `0x583820` | ALTA |
| `CRadar::ChangeBlipColour / Scale / Display / Sprite` | `0x583AB0` / `0x583CC0` / `0x583D20` / `0x583D70` | ALTA |
| `CRadar::ClearBlip` | `0x587CE0` | ALTA |
| `CCoronas::RegisterCorona` | `0x6FC580` (tipo: `0x6FC580`, textura: `0x6FC180`) | ALTA |
| `CCoronas::aCoronas` | `0xC3E058`, 64 × `0x3C` | ALTA |
| `CClock` horas / minutos | `0xB70153` / `0xB70152` | ALTA |
| `CWeather` old / new | `0xC81320` / `0xC81324` | ALTA |
| Stubs de spawn por truco | `0x43A4A0` … `0x43A550` | ALTA |
| `CPlayerInfo::m_nMoney` | `+0xB8` | MEDIA (desactivado) |

---

## Herramientas de análisis

`tools/` contiene los scripts de Python usados para verificar el binario (secciones PE,
búsqueda de firmas, callers, xrefs y offsets) y `tools/verify_all.py` como verificación
exhaustiva del catálogo. `docs/REPRODUCIBLE.md` documenta los comandos exactos.

El ejecutable del juego **no** se distribuye en este repositorio: hay que usar una copia
propia de GTA San Andreas 1.0 US. `work/` está excluido por `.gitignore`.

---

## Estado legal

Proyecto no oficial, sin relación con Rockstar Games ni Take-Two. No incluye código,
assets ni binarios del juego. Requiere una copia legítima de GTA San Andreas 1.0 US.
Úsalo bajo tu responsabilidad y solo en modo un jugador.

`BASE-PARA-PROGRAMAR/` es material de referencia de un proyecto de terceros (plugin-sdk,
bajo su propia licencia en esa carpeta) y no forma parte de este repositorio.

