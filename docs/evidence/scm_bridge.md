# Ficha de evidencia — Puente al intérprete SCM (`CRunningScript`)

**Fecha:** 2026-11-29 · **Estado:** núcleo implementado en `src/script/scm.rs`,
**no cableado todavía a ninguna nativa del lenguaje**.

Esta ficha documenta el origen de las direcciones y del formato de bytecode usados por
el puente que permite a RustyScript ejecutar comandos nativos del motor de GTA SA
(equivalente a `Command<Commands::X>()` en plugin-sdk, pero en Rust y sin exponer punteros).

---

## 1. Origen de los datos

Todo procede de la copia de referencia `BASE-PARA-PROGRAMAR/` (plugin-sdk, **no versionada**):

| Dato | Archivo del SDK | Valor |
|---|---|---|
| `CRunningScript::Init()` | `plugin_sa/game_sa/CRunningScript.cpp:118` | `0x4648E0` |
| `CRunningScript::ProcessOneCommand()` | `plugin_sa/game_sa/CRunningScript.cpp:391` | `0x469EB0` |
| `CommandHandlerTable` | `CRunningScript.cpp:11` | `0x8A6168` |
| Layout y offsets | `plugin_sa/game_sa/CRunningScript.h:193-214` | tamaño `0xE0` |
| Tipos de parámetro | `CRunningScript.h:14-39` (`eScriptParameterType`) | 0..18 |
| Empaquetado de argumentos | `shared/extensions/ScriptCommands.cpp:27-141` | `ScriptCode` |
| Estrategia de llamada | `shared/extensions/ScriptCommands.h:132-157` | `CallCommandById` |
| Catálogo de comandos | `shared/extensions/scripting/ScriptCommandNames.h` | 1475 comandos SA |

Convención: `__thiscall` (`this` en ECX), sin argumentos para `Init` y
`ProcessOneCommand`. El SDK declara estas VAs como `SUPPORTED_10US`, es decir,
válidas para GTA SA 1.0 US — el mismo target que RustyScript.

**Confianza:** ALTA — contrastada el 2026-11-29 contra
`D:\Grand Theft Auto San Andreas\gta_sa.exe`, cuyo SHA-256 es
`F01A00CE950FA40CA1ED59DF0E789848C6EDCF6405456274965885D0929343AC`, exactamente el
objetivo del proyecto. Verificación con el script `verify_scm.py` (temporal):

| VA | File offset* | Bytes encontrados | Conclusión |
|---:|---:|---|---|
| `0x4648E0` (`Init`) | `0x63CE0` | `E9 CB DD 0F 01 …` | Trampolino de 5 bytes → `0x15626B0` (sección HOODLUM), donde está la implementación real: `8B D1 8B 0D 44 9D 85 00 …` copia `"plg-sdk"`-style name y pone a 0 `m_pNext/m_pPrev/m_pBaseIP/m_pCurrentIP`. Hay 3 xrefs `CALL` al trampolino (`0x468D82`, `0x156A2CA`, `0x156E274`). Llamar a `0x4648E0` ejecuta `Init` correctamente. |
| `0x469EB0` (`ProcessOneCommand`) | `0x692B0` | `66 FF 05 F4 47 A4 00 8B 51 14 33 C0 66 8B 02 83 C2 02 89 51 14 …` | Código real: lee el opcode en 16 bits desde `[ECX+0x14]` (`m_pCurrentIP`), avanza el puntero 2 bytes y extrae el bit NOT — coincide con la descripción del SDK. |

\* File offset = VA − `0x400000` (ImageBase) − `0x1000` (RVA de `.text`) + `0x400`
(PointerToRawData de `.text`) = **VA − `0xC00`**. El punto de hook `0x53E981` → `0x53DD81` del README sigue esta misma fórmula.

**Lección de conversión VA ↔ file offset** (aplicada también a `wanted`): en este exe,
`.text` tiene RVA `0x1000` y PointerToRawData `0x400`, luego
`file_offset = VA − 0x400000 − 0x1000 + 0x400 = VA − 0xC00`. El commit `5e9644d` tomó
los file offsets `0x161870`/`0x161970`/`0x161270`/`0x209310` como si fueran VAs y bajó
`0xC00` las direcciones reales (`0x562470`, `0x562570`, `0x561E70`, `0x609F10`), lo que
provocó el access violation al pulsar F4. Siempre verificar la firma en el binario.

**Nota:** el trampolino en `0x4648E0` procede de la sección HOODLUM del ejecutable (crack
no-CD incluido en esta instalación), no de RustyScript. El puente lo llama igual que el
juego, por lo que es seguro en esta instalación. En otra copia de SA 1.0 US con hash
distinto habría que repetir la verificación.

A pesar de la verificación, el puente **sigue sin cablearse** a ninguna nativa: la
ejecución en juego de un opcode todavía no se ha probado.

---

## 2. Layout de `CRunningScript` (0xE0 bytes)

| Offset | Campo | Tipo | Uso en el puente |
|---:|---|---|---|
| `0x00` | `m_pNext` | ptr | 0 (`Init`) |
| `0x04` | `m_pPrev` | ptr | 0 (`Init`) |
| `0x08` | `m_szName[8]` | bytes | `"plg-sdk\0"` |
| `0x10` | `m_pBaseIP` | ptr | bytecode del comando |
| `0x14` | `m_pCurrentIP` | ptr | bytecode del comando |
| `0x18` | `m_apStack[8]` | 8 ptr | 0 (`Init`) |
| `0x38` | `m_nSP` | u16 + pad2 | 0 |
| `0x3C` | `m_aLocalVars[32]` | 32 × u32 | resultados de salida |
| `0xBC` | `m_anTimers[2]` | 2 × i32 | 0 |
| `0xC4` | `m_bIsActive` | bool | `Init` |
| `0xC5` | `m_bCondResult` | bool | **resultado devuelto** |
| `0xC6` | `m_bUseMissionCleanup` | bool | `false` |
| `0xC7` | `m_bIsExternal` | bool | 0 |
| `0xC8` | `m_bTextBlockOverride` | bool | 0 |
| `0xCC` | `m_nWakeTime` | i32 | 0 |
| `0xD0` | `m_nLogicalOp` | u16 | 0 |
| `0xD2` | `m_bNotFlag` | bool | `(opcode >> 15) & 1` |
| `0xD3` | `m_bWastedBustedCheck` | bool | 0 |
| `0xD4` | `m_bWastedOrBusted` | bool | 0 |
| `0xD8` | `m_pSceneSkipIP` | ptr | 0 |
| `0xDC` | `m_bIsMission` | bool | `false` |
| `0xE0` | — | — | tamaño total |

El layout está assertions en tiempo de compilación (`offset_of!` + `size_of!`) en
`src/script/scm.rs`, así que un cambio accidental rompe el build.

---

## 3. Formato del bytecode de un comando

Idéntico al `ScriptCode` del SDK:

```
[ opcode: u16 LE ][ tipo: u8 ][ valor ... ] ... [ tipo: u8 ][ valor ... ]
```

- El ID "virtual" del enum (`0x10000 + opcode`) se recorta a 16 bits:
  `CREATE_CHAR = 0x1009A` → bytes `9A 00`.
- Tipos usados por el puente:

| Constante | Valor | Payload |
|---|---:|---|
| `PARAM_END` | 0 | — |
| `PARAM_INT32` | 1 | 4 bytes LE |
| `PARAM_LOCAL_VAR` | 3 | índice u16 LE (0..31) |
| `PARAM_INT8` | 4 | 1 byte |
| `PARAM_INT16` | 5 | 2 bytes LE |
| `PARAM_FLOAT` | 6 | 4 bytes LE IEEE-754 |
| `PARAM_PASCAL_STRING` | 15 | longitud u8 + bytes |

- **No se escribe `PARAM_END`**: el juego conoce el número de parámetros de cada opcode
  y los consume desde `m_pCurrentIP` según su tabla interna (comportamiento copiado de
  `CallCommandById` en el SDK). Por eso el número y tipo de argumentos debe coincidir
  exactamente con el opcode.
- Un parámetro de salida se codifica como `PARAM_LOCAL_VAR` + índice; el juego escribe
  en `m_aLocalVars[índice]` y RustyScript copia el valor de vuelta a la variable prestada
  después de `ProcessOneCommand`. Es el equivalente seguro de `SaveResultVariables`.

Ejemplo verificado por test (`CREATE_CHAR`, 5 parámetros):

```
9A 00             CREATE_CHAR
01 05 00 00 00    pedType = 5 (int32)
01 E9 03 00 00    model = 1001 (int32)
06 00 00 80 3F    x = 1.0
06 00 00 00 40    y = 2.0
06 00 00 40 40    z = 3.0
```

---

## 4. Diferencias de seguridad frente al SDK

| plugin-sdk | RustyScript |
|---|---|
| `CRunningScript` y `CPed**` visibles en la API | builder con `i32`/`f32`/`&str`; salidas copiadas a variables Rust |
| El plugin decide libremente el opcode y los bytes | catálogo cerrado de 1475 IDs generado desde el SDK |
| Sin límite de variables locales | máximo 32 slots, error `LocalVarOverflow` |
| Sin límite de bytecode | límite de 1 KiB, error `CodeTooLarge` |
| Cadenas C sin comprobar | longitud ≤ 255, error `StringTooLong` |

---

## 5. Validación disponible

`cargo test --target i686-pc-windows-msvc` → **7 tests, 0 fallos**:

1. `catalogo_y_wire_id` — 1475 comandos, resolución por nombre, recorte a 16 bits.
2. `id_se_escribe_en_dos_bytes` — `CREATE_CHAR`, `SET_PLAYER_HEALTH`.
3. `empaquetado_de_tipos` — i8/i16/i32/f32 con sus bytes de tipo.
4. `cadena_pascal` — tipo 15 + longitud + bytes.
5. `variables_locales_son_indices_secuenciales` — índices 0 y 1.
6. `limite_de_variables_locales` — error al superar 32 slots.
7. `layout_de_running_script` — tamaño `0xE0` y offsets críticos.

Estos tests validan el **empaquetado y el layout**, no la ejecución en el juego.

---

## 6. Pendiente para activar el puente

1. ✅ **Verificado** el 2026-11-29 contra el `gta_sa.exe` instalado (hash idéntico):
   VAs, bytes y xrefs documentados en la sección 1.
2. ⬜ Comprobar en partida un comando simple sin salida (p. ej. `WAIT`) y uno con
   salida (`GET_PLAYER_CHAR`) antes de migrar nativas. Requiere exponer un nativo
   experimental de prueba o un test en el arranque.
3. ⬜ Añadir un `handle` opaco en `.rscript` para entidades (ped/vehicle/object/blip).
4. ⬜ Migrar `show_message`, `spawn_vehicle`, `create_actor`, `delete_actor` y
   `give_weapon` al puente, manteniendo las VAs directas como fallback.

**Riesgo actual:** las VAs ya están confirmadas en esta instalación, pero el puente
todavía no se ejecuta en juego; hasta probar un opcode real no se puede descartar un
problema de ABI, de longitud de parámetros o de estado del `CRunningScript` falso.
Por eso no hay ninguna nativa que lo invoque en esta versión.
