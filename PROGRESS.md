# PROGRESS.md — Estado y hoja de ruta de RustyScript

> Última actualización: **2026-11-29** · Repo: `main` @ `5e9644d`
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
| Compilación release `i686-pc-windows-msvc` | ✅ OK — `rustymod.dll`, 134.656 bytes |
| Tests automatizados (`cargo test`) | ❌ 0 tests |
| Nativas activas | **25 funciones + 8 campos de `player`** (33 entradas en `natives.toml`) |
| Entradas planificadas / desactivadas | 20 (19 documentadas + `player.money`) |
| Opcodes GTA SA en plugin-sdk (referencia) | **1.475** (`ScriptCommandNames.h`) |
| Cobertura de opcodes frente al SDK | **~1,7 %** (25/1475) |
| Eventos del juego con hook | 1 (`on frame`) vs ~30 en `plugin-sdk Events.h` |
| Versiones de juego soportadas | 1 (GTA SA 1.0 US, VAs fijas) |
| Avance global estimado vs CLEO/Sanny Builder completo | **≈25 % completado · ≈75 % restante** |
| Avance estimado vs "lenguaje útil para mods comunes" | **≈60-65 % completado · ≈35-40 % restante** |

---

## 2. Cómo se calcula el porcentaje

Ponderación de areas (juicio técnico, no una medida automática):

| Área | Peso | Avance | Aportación |
|---|---:|---:|---:|
| Núcleo del lenguaje (lexer / parser / compiler / VM) | 20 % | 75 % | 15,0 % |
| Superficie nativa / opcodes | 30 % | 2 % | 0,6 % |
| Hooking y eventos | 15 % | 15 % | 2,3 % |
| Compatibilidad con ecosistema CLEO (`.cs`, `0Axx`) | 15 % | 5 % | 0,8 % |
| Multi-versión / multi-juego | 5 % | 0 % | 0,0 % |
| Documentación y evidencia | 5 % | 85 % | 4,3 % |
| Tooling / tests / CLI | 10 % | 20 % | 2,0 % |
| **Total** | **100 %** | — | **≈25 %** |

Interpretación: lo que ya funciona **no es un prototipo** — el intérprete, el hook y la
evidencia binaria son sólidos. Lo que falta es **superficie del juego**: hoy hay 25 nativas
escritas a mano contra 1.475 opcodes que el juego ya sabe ejecutar, y un solo evento de
entrada. El salto de calidad está en el **puente SCM estilo plugin-sdk**, no en escribir
más lexer.

---

## 3. Estado por fases

| Fase | Contenido | Estado |
|---|---|---|
| 0 | Verificación del ejecutable y análisis binario | ✅ Completada |
| 1 | Hook en `CGame::Process` (`0x53E981`) con encadenado de ASI previos | ✅ Completada y probada en juego |
| 2 | Jugador, HUD, teclas y log | ✅ Completada — F6/F7 confirmados |
| 3 | Lexer, parser, compilador, VM, loader y nativas base | ✅ Implementada y ejecutándose |
| 3.5 | Blips, wanted y coronas | 🟡 Código completo; **validación visual pendiente** |
| 3.6 | Puente a comandos SCM (estilo `Command<Commands::X>()`) | ⬜ No iniciada — **prioridad máxima** |
| 4 | Config `.toml`, CLI, distribución y pulido | ⬜ No iniciada |

---

## 4. Lo que ya está hecho ✅

- **Hook robusto**: parchea `CALL 0x53E981 → CGame::Process 0x53BEE0`, lee el destino real
  para encadenar CLEO/u otros ASI. Coincide con `Events::gameProcessEvent` del SDK.
- **Lenguaje completo en miniatura**: `var`/`let`/`fn`, `if/else`, `while`, `break/continue`,
  `return`, `wait()`, operadores aritméticos/lógicos, 4 tipos, 4 eventos, max 32 funciones.
- **VM con presupuesto**: 2 ms/frame, pausa/reanudación, 3 errores en 5 s → desactivar script.
- **Nativas activas**: HUD, reloj, clima, 7 spawns, 7 blips, 3 wanted, 1 corona.
- **Correcciones recientes** (commit `5e9644d`): VAs de wanted (`0x561870`, `0x561970`,
  `0x561270`, `0x609310`) y ABI `__thiscall` con `RET 4` sin `add esp,4` extra.
- **Evidencia**: 16 fichas en `docs/evidence/` con firmas, xrefs y confianza; tools Python
  de verificación (`tools/verify_all.py`).
- **Documentación sincronizada en esta sesión**: `README.md`, `docs/natives.toml` y este
  `PROGRESS.md`; catálogo validado con `tomllib` (53 entradas).

---

## 5. Lo que falta, por prioridad

### P0 — Puente SCM seguro (el cambio que multiplica la superficie)

Inspirado en `BASE-PARA-PROGRAMAR/shared/extensions/ScriptCommands.h` y
`examples/ScriptCommands/ScriptCommands.cpp`, pero adaptado a Rust y al modelo seguro:

1. Portar el layout de `CRunningScript` (`plugin_sa/game_sa/CRunningScript.h`) a una
   struct `#[repr(C)]` con los 32 slots de variables locales, stack de 8, timers,
   `m_bCondResult`, `m_bNotFlag`, `m_pBaseIP` y `m_pCurrentIP`.
2. Portar el enum de 1.475 IDs de `ScriptCommandNames.h` (GTA SA, rango `0x10000+`).
3. Implementar `call_command(id, &[Arg]) -> Result<Cond, VmError>`: construir el bytecode
   del comando en un buffer, inicializar un `CRunningScript` falso, llamar
   `ProcessOneCommand` y leer los resultados de vuelta.
4. Exponerlo al lenguaje como una familia controlada (`native_call!`/nativas derivadas),
   **sin punteros crudos**: handles opacos con tabla de validación y generación.
5. Migrar las 25 nativas actuales al puente cuando el equivalente SCM exista, manteniendo
   las llamadas directas solo donde el opcode no cubra (ej. precisión de VAs).

**Entregable**: `create_actor`, `delete_actor`, `spawn_vehicle(model,x,y,z)`,
`give_weapon` y `show_message` funcionando vía opcode, con tests unitarios del empaquetado
de argumentos.

### P1 — Calidad y confiabilidad

- `cargo test`: lexer, parser, compilador, VM (hoy 0 tests).
- Corregir slots de variables locales en bloques anidados.
- Límite real de 16 scripts y diagnósticos `W02` (variable no usada) / `E12` (rango).
- Revisar los 27 warnings de compilación, en especial `static_mut_refs` en `hook.rs` y
  `script/mod.rs` (usar `&raw mut`).
- Confirmar en juego: `show_message`, blips, `draw_corona`, `wait()` tras presupuesto.
- Sincronizar `docs/natives.md` y las secciones obsoletas de `docs/evidence/wanted.md`
  (algunos encabezados siguen citando `0x562470`; la VA correcta es `0x561870`).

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

Hoy se cumplen parcialmente el punto 1 (sin hilos etiquetados) y ninguno del 2-7;
por eso el estimado global ronda el 25 %.

---

## 8. Verificación reproducible

```powershell
# Catálogo de nativas (debe imprimir 53 entradas)
python -c "import tomllib; print(len(tomllib.load(open('docs/natives.toml','rb'))['native']))"

# Compilación
rustup target add i686-pc-windows-msvc
cargo build --release --target i686-pc-windows-msvc

# Instalación en el juego
Copy-Item "target\i686-pc-windows-msvc\release\rustymod.dll" `
          "<ruta del juego>\rustymod.asi" -Force
```

---

## 9. Registro de cambios del documento

| Fecha | Cambio |
|---|---|
| 2026-11-29 | Creación de `PROGRESS.md`; sincronización de `README.md` y `docs/natives.toml` con el código (`5e9644d`); `BASE-PARA-PROGRAMAR/` excluido de Git. |
