# Subsistema de misiones: marcadores, zonas y HUD en GTA SA

**Fecha:** 2026-11-30 · **Estado:** investigación completada desde plugin-sdk;
implementación pendiente (Fase 8).

Fuentes: `plugin_sa/game_sa/C3dMarkers.{h,cpp}`, `CRadar.h`, `CHud.h`,
`enums/eScriptCommands.h` y `shared/extensions/scripting/ScriptCommandNames.h`.

## 1. Los tres tipos de "marcador" de GTA SA

| Subsistema | Datos | Uso típico |
|---|---|---|
| **Blips del radar** | `CRadar::tRadarTrace` (175 slots × 0x28) | Iconos en radar/mapa (ya implementado en RustyScript) |
| **3D markers del motor** | `C3dMarkers::m_aMarkerArray @ 0xC7DD58` (32 slots) | Coronas/diamantes/cilindros del mundo (opcodes `02A8`, `04CE`, `04D5`) |
| **User 3D markers** | `C3dMarkers::ms_user3dMarkers @ 0xC80258` (5 slots × 0x1C) | Marcadores de misión creados por el script (`0A40`) |

`C3dMarkers::PlaceMarker` y `PlaceMarkerCone` son la vía C++ para los markers
del motor; `User3dMarkerSet` es la vía para los marcadores de misión.

## 2. Estructuras confirmadas

```cpp
struct tUser3dMarker {          // tamaño 0x1C
    bool    m_bIsUsed;          // +0x00
    CVector m_vecPosition;      // +0x04
    unsigned int m_nRed;        // +0x10
    unsigned int m_nGreen;      // +0x14
    unsigned int m_nBlue;       // +0x18
};

struct tDirectionArrow {        // tamaño 0x30
    bool    m_bIsUsed;          // +0x00
    CVector m_vecPosition;      // +0x04
    float   m_fSize;            // +0x10
    CVector m_vecDirection;     // +0x14
    unsigned int m_nRed;        // +0x20
    unsigned int m_nGreen;      // +0x24
    unsigned int m_nBlue;       // +0x28
    unsigned int m_nAlpha;      // +0x2C
};
```

Globals de `C3dMarkers.cpp`:

| Símbolo | Dirección |
|---|---:|
| `m_colDiamond` | `0x8D5D8B` |
| `ms_directionArrows` | `0xC802E8` |
| `m_user3dMarkerColor` | `0xC7C620` |
| `ms_user3dMarkers` | `0xC80258` |
| `IgnoreRenderLimit` | `0xC7C704` |
| `m_angleDiamond` | `0xC7C700` |
| `NumActiveMarkers` | `0xC7C6D8` |
| `m_aMarkerArray` | `0xC7DD58` |
| `m_pRpClumpArray` | `0xC7C6DC` |

Métodos (VA de SA 1.0 US):

| Método | VA |
|---|---:|
| `User3dMarkerSet(x,y,z,colour)` | `0x720FD0` |
| `User3dMarkerDelete(slot)` | `0x721090` |
| `User3dMarkerDeleteAll()` | `0x7210B0` |
| `User3dMarkerFindFirstFreeSlot()` | ver `C3dMarkers.cpp` |
| `DirectionArrowSet(...)` | `0x721140` |
| `DirectionArrowsDraw()` | `0x7211F0` |
| `DirectionArrowFindFirstFreeSlot()` | `0x721120` |
| `ForceRender(bool)` | `0x722870` |
| `Init() / Update() / Render() / Shutdown()` | `0x724E40 / 0x7227B0 / 0x725040 / 0x722710` |
| `PlaceMarker(...)` | `0x725120` |
| `PlaceMarkerCone(...)` | `0x726D40` |
| `PlaceMarkerSet(...)` | `0x725BA0` |

Límites: `MAX_NUM_3DMARKERS=32`, `MAX_NUM_USER_3DMARKERS=5`,
`MAX_NUM_DIRECTION_ARROWS=5`.

## 3. Opcodes SCM relevantes (bloque GTA SA)

### Marcadores / esferas

| Opcode | Comando | Uso |
|---:|---|---|
| `0x03A1` | `DRAW_SPHERE` | Dibuja una esfera temporal |
| `0x03BC` | `ADD_SPHERE` | Crea una esfera persistente (devuelve handle) |
| `0x03BD` | `REMOVE_SPHERE` | Borra la esfera |
| `0x0A40` | `CREATE_USER_3D_MARKER` | Marcador de misión (5 slots) |
| `0x0A41` | `REMOVE_USER_3D_MARKER` | Borra un marcador |
| `0x0A42` | `REMOVE_ALL_USER_3D_MARKERS` | Borra todos |
| `0x08A8` | `SET_ALWAYS_DRAW_3D_MARKERS` | Fuerza dibujar todos |
| `0x04CE` | blip SHORT_RANGE (icono de misión) | ya investigado en `markers.md` |
| `0x04D5` | `DRAW_CORONA` | ya implementado en RustyScript |

### Zonas / proximidad (el "corazón" de las misiones)

| Opcode | Comando |
|---:|---|
| `0x00A3` | `IS_CHAR_IN_AREA_2D` |
| `0x00A4` | `IS_CHAR_IN_AREA_3D` |
| `0x00A5` | `IS_CHAR_IN_AREA_ON_FOOT_2D` |
| `0x00EC` | `LOCATE_CHAR_ANY_MEANS_2D` |
| `0x00ED` | `LOCATE_CHAR_ON_FOOT_2D` |
| `0x00FE` | `LOCATE_CHAR_ANY_MEANS_3D` |
| `0x00FF` | `LOCATE_CHAR_ON_FOOT_3D` |
| `0x0100` | `LOCATE_CHAR_IN_CAR_3D` |
| `0x0104`–`0x0106` | variantes con CHAR de destino |
| `0x0202`–`0x0207` | variantes con CAR de destino |
| `0x0471`–`0x0476` | variantes con OBJECT de destino |
| `0x073D`/`0x073F` | `GET_RANDOM_CAR/CHAR_IN_SPHERE` |

`00FE` es una **condición**: devuelve `m_bCondResult` y toma
`handle, x, y, z, radius` (verificable en el handler, como siempre).

### HUD de misión

| Opcode | Comando |
|---:|---|
| `0x014E` | `DISPLAY_ONSCREEN_TIMER` |
| `0x0150` | `DISPLAY_ONSCREEN_COUNTER` |
| `0x03C3` | `DISPLAY_ONSCREEN_TIMER_WITH_STRING` |
| `0x03C4` | `DISPLAY_ONSCREEN_COUNTER_WITH_STRING` |
| `0x014F` | `CLEAR_ONSCREEN_TIMER` |
| `0x0151` | `CLEAR_ONSCREEN_COUNTER` |

`CHud` expone `SetHelpMessage` (ya usado) y los timers; `CText` gestiona las
cadenas GXT de 8 bytes (`STATIC_SHORT_STRING`, tipo 9 de `CRunningScript.h`).

## 4. Plan propuesto para "misiones" en RustyScript

Fase 8 — primitivas (bajo riesgo, mismo patrón que Fase 6):

1. `marker_add(x,y,z,colour) -> handle` — `CREATE_USER_3D_MARKER 0A40` o
   `C3dMarkers::User3dMarkerSet @0x720FD0` (5 slots, con generación).
2. `marker_remove(handle)` — `0A41` / `User3dMarkerDelete @0x721090`.
3. `marker_clear_all()` — `0A42` / `User3dMarkerDeleteAll @0x7210B0`.
4. `sphere_add(x,y,z,radius) -> handle` — `ADD_SPHERE 03BC`.
5. `sphere_remove(handle)` — `REMOVE_SPHERE 03BD`.
6. `player_in_area(x1,y1,z1,x2,y2,z2)` — `IS_CHAR_IN_AREA_3D 00A4`.
7. `player_near(x,y,z,radius)` — `LOCATE_CHAR_ANY_MEANS_3D 00FE`.
8. `mission_timer(ms)` / `mission_counter(v)` — `DISPLAY_ONSCREEN_TIMER 014E`,
   `DISPLAY_ONSCREEN_COUNTER 0150`.

Fase 9 —套筒 de misión de alto nivel:

- `on mission_start`, `on mission_fail`, `on mission_pass` (eventos nuevos).
- Estado de misión por script (activa / fallida / completada) con temporizador.
- Condiciones encadenables (`and`/`or`) sobre zonas, handles y contadores.

**Regla aprendida**: antes de exponer cada opcode, localizar su handler y contar
los `CollectParameters(N)` en el binario (como se hizo con `015F`, `0116`,
`0109`, `01B1`). Varios comandos aparentemente de 1 parámetro consumen 2 o 3.

## 5. Riesgos

- `C3dMarkers::ms_user3dMarkers` tiene solo 5 slots; el handle debe incluir
  generación para no reapuntar tras borrar (Fase 7 ya aporta `Value::Handle`).
- `ADD_SPHERE` y `DRAW_SPHERE` pueden persistir entre frames; hay que borrarlos
  explícitamente o al descargar el script.
- Los timers del HUD son globales al jugador; dos scripts que usen el mismo
  timer se pisan. Documentar un slot por script.

## 6. Resultado de la Fase 8 (2026-11-30)

Validado en juego con `PRUEBA-MISION.rscript`:
- `marker_add` devuelve `Handle(65536)`, `sphere_add` devuelve `Handle(65537)`…
  (generación `1 << 16 | slot`), confirmando que la generación de la Fase 7 funciona.
- `marker_clear_all()` se ejecuta sin crash.
- `player_in_area` / `player_near` responden sin errores.

**HUD de misión no expuesto**: los handlers de `DISPLAY_ONSCREEN_TIMER 014E` y
`DISPLAY_ONSCREEN_COUNTER 0150` resolvían a direcciones inválidas con la jump table
conocida (`0x466E13` es en realidad el handler de `ADD_AMMO_TO_PLAYER`). No se
publican nativas hasta verificar sus parámetros, igual que con `01B8`/`02D7`.

## 7. `sphere_remove` y ejemplo de 00FE (2026-12-01)

Añadida `sphere_remove(handle)` con `REMOVE_SPHERE 03BD` empaquetado como un solo
parámetro (handle), según la sintaxis CLEO `destroy_sphere 0@`. Su handler no se
localizó de forma segura en la jump table, así que está marcado con precaución en
el catálogo; si falla en juego se sustituirá por una llamada directa al array de
`C3dMarker`.

Ejemplo desplegado: `scripts/PRUEBA-00FE.rscript`. Crea una esfera con
`sphere_add(x,y,z,r)` y guarda sus coordenadas; con `player_near(x,y,z,r)`
(equivalente a `LOCATE_CHAR_ANY_MEANS_3D 00FE`) comprueba si el jugador está a
3 m del punto; si está cerca, llama a `sphere_remove(handle)` y limpia la variable.

### Resultado validado (2026-12-01)

Ejemplo `PRUEBA-00FE.rscript` **funcionando en juego**: creación de esfera con
`sphere_add`, comprobación de proximidad con `player_near` (00FE) y borrado con
`sphere_remove` (03BD). Los handles con generación se incrementan correctamente
tras cada borrado. `sphere_remove` queda marcado como `tested = true`.
