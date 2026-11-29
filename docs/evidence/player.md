# El jugador principal en GTA SA — investigación desde plugin-sdk

**Fecha:** 2026-11-29 · **Estado:** investigación completada; implementación pendiente.

Fuentes:
- `BASE-PARA-PROGRAMAR/plugin_sa/game_sa/enums/eScriptCommands.h`
- `BASE-PARA-PROGRAMAR/shared/extensions/scripting/ScriptCommandNames.h` (bloque GTA SA)
- `CPlayerInfo.h`, `CPlayerPed.h`, `CPed.h`, `CWanted.h`, `CPlayerData.h`, `CWorld.h`, `CPools.h`

## 1. Magnitud

En el enum de comandos SCM de GTA SA hay:

- **262 comandos** cuyo nombre contiene `PLAYER`.
- **51 comandos** adicionales de `WANTED`, `HEALTH`, `ARMOUR`, `SCORE`, `MONEY` e
  `INVINCIBLE` (muchos también llevan `PLAYER`).
- La mayoría toman un **índice de jugador** (`0` = CJ, `1` = jugador 2) en vez de un
  handle. RustyScript hoy solo expone el jugador 0, igual que los opcode `GET_PLAYER_CHAR`
  y compañía.

RustyScript cubre hoy **~10 de esos 262**: salud, armadura, posición, wanted y dinero
(este último como stub desactivado).

## 2. Lo ya implementado (y por qué)

| Nativa actual | Mecanismo | Equivalente SCM | Estado |
|---|---|---|---|
| `player.health` (r/w) | `CPed+0x540` directo | `GET_PLAYER_HEALTH 0x0225`, `SET_PLAYER_HEALTH 0x0222` | ✅ validado F6 |
| `player.max_health` (r) | `CPed+0x544` | `INCREASE_PLAYER_MAX_HEALTH 0x055E` | ✅ |
| `player.armor` (r/w) | `CPed+0x548` | `ADD_ARMOUR_TO_PLAYER 0x035E`, `GET_CHAR_ARMOUR 0x04DD` | ✅ validado F7 |
| `player.x/y/z` (r) | `CPlaceable::GetPosition()` | `GET_PLAYER_COORDINATES 0x0054`, `GET_CHAR_COORDINATES 0x00A0` | ✅ validado F1 |
| `player.wanted_level` (r/w) | `CPlayerPed::SetWantedLevel 0x609F10` | `ALTER_WANTED_LEVEL 0x010D` | ✅ validado F4/F5 |
| `player.max_wanted` (r/w) | `0x8CDEE4` + `SetMaximumWantedLevel 0x561E70` | `SET_MAX_WANTED_LEVEL 0x01F0`, `GET_MAX_WANTED_LEVEL 0x050F` | ✅ validado |
| `player.money` | stub (devuelve 0) | `ADD_SCORE 0x0109`, `STORE_SCORE 0x010B` | ⚠️ desactivado, confianza MEDIA |

## 3. Estructuras del jugador (offsets confirmados por plugin-sdk)

`CWorld::Players`/`CPools` → `CPlayerInfo[0]` → `m_pPed` (`+0x00`) → `CPed`.

| Struct | Campo | Offset |
|---|---|---:|
| `CPlayerInfo` | `m_pPed` | `0x00` |
| `CPlayerInfo` | `m_PlayerData` | `0x04` |
| `CPlayerInfo` | `m_pRemoteVehicle` | `0xB0` |
| `CPlayerInfo` | `m_pSpecCar` | `0xB4` |
| `CPlayerInfo` | `m_nMoney` | `0xB8` |
| `CPlayerInfo` | `m_nDisplayMoney` | `0xBC` |
| `CPlayerInfo` | `m_nCollectablesPickedUp` | `0xC0` |
| `CPlayerInfo` | `m_bTaxiTimerScore` | `0xD4` |
| `CPlayerInfo` | `m_nPlayerState` | `0xDC` (`ePlayerState`) |
| `CPlayerInfo` | `m_nTimeOfLastEnergyLost` | `0xE4` |
| `CPlayerInfo` | `m_nTimeOfLastArmourLost` | `0xE8` |
| `CPlayerInfo` | `m_nHavocCaused` | `0x140` |
| `CPed` | `m_pPlayerData` | `0x480` |
| `CPed` | `m_fHealth / m_fMaxHealth / m_fArmour` | `0x540 / 0x544 / 0x548` |
| `CPlayerData` | `m_pWanted` | `0x00` |
| `CWanted` | `m_nWantedLevel` | `0x2C` |
| `CWanted` | `m_fMultiplier` | `0x14` |

`CPlayerPed` ofrece además `GetWanted()`, `SetWantedLevel`, `SetWantedLevelNoDrop`,
`CheatWantedLevel`, `Busted()`, `GetPlayerInfoForThisPlayerPed()`, `ClearAdrenaline()`,
`ResetSprintEnergy()`, `AnnoyPlayerPed()` y control de grupos.

## 4. Comandos SCM de jugador agrupados (opciones para nativas nuevas)

### 4.1 Identidad, estado y control (bajo riesgo)

| Opcode | Comando | Uso sugerido |
|---:|---|---|
| `0x01F5` | `GET_PLAYER_CHAR` | `player_char() -> handle` — abre todos los comandos `CHAR_*` |
| `0x0256` | `IS_PLAYER_PLAYING` | `player_playing() -> bool` |
| `0x0116` | `IS_PLAYER_STILL_ALIVE` | ⚠️ En desuso: solo lee flag de misión `0xBA67CC`; `player_alive()` usa `CPed::IsAlive` |
| `0x0117` | `IS_PLAYER_DEAD` | `player_dead() -> bool` |
| `0x0130` | `HAS_PLAYER_BEEN_ARRESTED` | `player_arrested() -> bool` |
| `0x029F` | `IS_PLAYER_STOPPED` | `player_stopped() -> bool` |
| `0x01B4` | `SET_PLAYER_CONTROL` | `player_control(on: bool)` |
| `0x09E7` | `IS_PLAYER_CONTROL_ON` | `player_control_on() -> bool` |
| `0x012D` | `SET_PLAYER_INVINCIBLE` | `player_invincible(on: bool)` |
| `0x0330` | `SET_PLAYER_NEVER_GETS_TIRED` | `player_never_tired(on: bool)` |
| `0x0292` | `SET_PLAYER_HEED_THREATS` | `player_heed_threats(on: bool)` |
| `0x01F7` | `SET_POLICE_IGNORE_PLAYER` | `police_ignore_player(on: bool)` |

### 4.2 Salud, armadura y atributos (bajo riesgo)

| Opcode | Comando | Uso sugerido |
|---:|---|---|
| `0x0225` | `GET_PLAYER_HEALTH` | `player_health()` vía opcode (hoy es directo) |
| `0x0183` | `IS_PLAYER_HEALTH_GREATER` | `player_health_above(v: float)` |
| `0x055E` | `INCREASE_PLAYER_MAX_HEALTH` | `player_max_health_up(v: float)` |
| `0x035E` | `ADD_ARMOUR_TO_PLAYER` | `player_armor_add(v: float)` |
| `0x055F` | `INCREASE_PLAYER_MAX_ARMOUR` | `player_max_armor_up(v: float)` |
| `0x0945` | `GET_PLAYER_MAX_ARMOUR` | `player_max_armor()` |
| `0x04DD` | `GET_CHAR_ARMOUR` | `char_armor(handle)` |
| `0x04DE` | `SET_CHAR_ARMOUR` | `char_armor_set(handle, v)` |

### 4.3 Wanted (ya parcial; ampliaciones)

| Opcode | Comando | Uso sugerido |
|---:|---|---|
| `0x010D` | `ALTER_WANTED_LEVEL` | ya cubierto por `set_wanted` |
| `0x010E` | `ALTER_WANTED_LEVEL_NO_DROP` | `wanted_no_drop(n)` |
| `0x010F` | `IS_WANTED_LEVEL_GREATER` | `is_wanted(n)` |
| `0x0110` | `CLEAR_WANTED_LEVEL` | ya cubierto por `clear_wanted` |
| `0x01C0` | `STORE_WANTED_LEVEL` | `store_wanted() -> int` |
| `0x01F0` | `SET_MAX_WANTED_LEVEL` | ya cubierto |
| `0x050F` | `GET_MAX_WANTED_LEVEL` | `player.max_wanted` (lectura vía opcode) |
| `0x03C7` | `SET_WANTED_MULTIPLIER` | `wanted_multiplier(v: float)` |
| `0x057B` | `WANTED_STARS_ARE_FLASHING` | `wanted_flashing() -> bool` |
| `0x09B6` | `SET_CHAR_WANTED_BY_POLICE` | `char_wanted(handle)` |

### 4.4 Dinero / puntuación (media confianza — validar antes de activar)

| Opcode | Comando | Uso sugerido |
|---:|---|---|
| `0x0109` | `ADD_SCORE` | `player_money_add(n: int)` |
| `0x010A` | `IS_SCORE_GREATER` | `player_money_above(n: int)` |
| `0x010B` | `STORE_SCORE` | `player.money` lectura real |
| `0x03FE` | `SET_CHAR_MONEY` | `char_money(handle, n)` |
| `0x03FF` | `INCREASE_CHAR_MONEY` | `char_money_add(handle, n)` |

`CPlayerInfo::m_nMoney` está en `+0xB8`; el directo sigue desactivado porque no
hemos validado en juego que ese campo sea el dinero mostrado (hay `m_nDisplayMoney`).

### 4.5 Armas del jugador (requiere handles / índice de slot)

| Opcode | Comando | Uso sugerido |
|---:|---|---|
| `0x01B1` | `GIVE_WEAPON_TO_PLAYER` | `player_give_weapon(weapon, ammo)` |
| `0x01B8` | `SET_CURRENT_PLAYER_WEAPON` | `player_weapon(weapon)` |
| `0x02D7` | `IS_CURRENT_PLAYER_WEAPON` | `player_has_weapon(weapon)` |
| `0x017A` | `SET_PLAYER_AMMO` | `player_ammo(n)` |
| `0x0113` | `ADD_AMMO_TO_PLAYER` | `player_ammo_add(n)` |
| `0x01B2` | `GIVE_WEAPON_TO_CHAR` | ya implementado como `give_weapon(handle,...)` |

### 4.6 Posición, orientación y zonas (medianamente riesgoso)

| Opcode | Comando |
|---:|---|
| `0x0054 / 0x0055` | `GET/SET_PLAYER_COORDINATES` |
| `0x0170 / 0x0171` | `GET/SET_PLAYER_HEADING` |
| `0x0056 / 0x0057` | `IS_PLAYER_IN_AREA_2D / 3D` |
| `0x0120 / 0x0121` | `IS_PLAYER_IN_GANGZONE / IN_ZONE` |
| `0x0178` | `IS_PLAYER_TOUCHING_OBJECT` |
| `0x00DC / 0x00E0` | `IS_PLAYER_IN_CAR / IN_ANY_CAR` |
| `0x00DA` | `STORE_CAR_PLAYER_IS_IN` |
| `0x030C` | `PLAYER_MADE_PROGRESS` |

### 4.7 Otros (informativo, no prioridad)

`SET_PLAYER_GRAPHIC_TYPE 0x012F`, `SET_PLAYER_AS_LEADER 0x01DF`,
`SET_ANIM_GROUP_FOR_PLAYER 0x0246`, `LOCATE_PLAYER_*` (~30 variantes 2D/3D),
`SET_CHAR_OBJ_KILL_PLAYER_*`, `EXPLODE_PLAYER_HEAD 0x0322`,
`PLAYER_PUT_ON_GOGGLES 0x09EA`, `IS_PLAYER_USING_JETPACK 0x0A0C`,
`IS_PLAYER_CLIMBING 0x0A29`, `SET_PLAYER_GROUP_TO_FOLLOW_*`, etc.

## 5. Recomendación de implementación (siguiente fase)

Orden de menor a mayor riesgo, reutilizando `ScmCall`:

1. ✅ **Grupo 1 implementado** (2026-11-29): `player_char()`, `player_playing()`,
   `player_alive()`, `player_dead()`, `player_control(on)`, `player_invincible(on)`.
   Todos pasan por `ScmCall` con índice 0 implícito; el handle de `player_char()` no se
   registra como borrable. Prueba: `scripts/PRUEBA-PLAYER.rscript`.
   **Nota**: `player_alive()` puede devolver `false` si se llama en `on start`, porque
   el CPed del jugador aún no está activo; la prueba vuelve a comprobarlo tras los
   `wait()` ya dentro de partida.
2. ✅ **Grupo 2 implementado** (2026-11-29): `player_health_above()` (`0183`),
   `player_armor_add()` (`035E`), `player_max_health_up()` (`055E`),
   `player_max_armor_up()` (`055F`) y `player_max_armor()` (`0945`).
   `player.max_health` ya existía como campo directo (`CPed+0x544`); **no existía**
   `player.max_armor`. Prueba: `PRUEBA-PLAYER2.rscript` (F2..F5, dentro de partida).

   **Investigación de los handlers (29-11)**:
   - `ADD_ARMOUR_TO_PLAYER 035E` → handler `0x47C127`, `CollectParameters(2)` (índice + float).
   - `INCREASE_PLAYER_MAX_ARMOUR 055F` → handler `0x47F1DC`, `CollectParameters(1)`
     (solo el float, sin índice). Nuestro envío de 2 parámetros dejaba el segundo sin consumir.
   - `GET_PLAYER_MAX_ARMOUR 0945` → handler `0x485037`, `CollectParameters(1)` y escribe
     un **byte 0/1** en el slot; al leerlo como float daba `~1.4e-40`. No es un float.
   Por eso **todas las nativas del grupo 2 usan campos directos verificados**, no
   opcodes: `health_above` compara `CPed+0x540`, `armor_add` suma sobre `CPed+0x548`,
   `max_health_up` escribe `CPed+0x544`, `max_armor_up` escribe `CPlayerInfo+0x150`,
   y `max_armor` lee `CPlayerInfo+0x150`. La base correcta de `CPlayerInfo[0]` es
   `CWorld::Players` (`0xB7CD98`, array inline) — usar `0xB74490` (pool de peds)
   devolvía 0. Los opcodes siguen catalogados pero no se invocan. `CPlayerInfo.h` confirma
   `m_nMaxHealth +0x14F` y `m_nMaxArmour +0x150`.
   - `IS_PLAYER_HEALTH_GREATER` devuelve `false` en `on start` porque el ped del jugador
     aún no está activo; probar con F2 ya dentro de partida.
3. ✅ **Grupo 3 implementado**: `wanted_no_drop()` vía `CWanted::SetWantedLevelNoDrop`
   (`0x562570`, thiscall verificado por firma), `is_wanted()` y `store_wanted()` leen
   `CWanted+0x2C`, `wanted_multiplier()` escribe `CWanted+0x14` (ambos offsets
   confirmados en `CWanted.h`), y `wanted_flashing()` usa el opcode SCM `0x057B`
   (sin parámetros).
4. ✅ **Grupo 4 con opcodes canónicos**: `ADD_SCORE 0x0109`,
   `IS_SCORE_GREATER 0x010A` y `STORE_SCORE 0x010B`. Investigación en el binario:
   handler `0x4672F1` de `IS_SCORE_GREATER` hace `CollectParameters(2)` (índice de
   jugador + umbral) y el de `ADD_SCORE` (`0x467C83`) hace dos `CollectParameters(1)`
   (destino + valor). Enviar solo 1 parámetro hacía que el juego leyera basura y no
   cambiara nada. Es la vía que usa CLEO y la que
   mantiene el HUD sincronizado. Los intentos de escribir `CPlayerInfo+0xB8/+0xBC`
   daban valores aleatorios (506, 9999999, 393849) porque el juego sincroniza el
   dinero desde otro sitio; **se abandonó el acceso directo para dinero**.
   `player.money = X` se implementa como `ADD_SCORE(X - STORE_SCORE())`. El brazo
   `NativeField::Money` de `store_field` en `vm.rs` era un stub que ignoraba la
   escritura (era el origen de que M y B no hicieran nada); corregido 29-11-2026.
   `STORE_SCORE` también consume 2 parámetros (destino + índice de jugador): sin el
   índice devolvía 0 y B calculaba `0 - 0 = 0`. Corregido en la misma fecha.
   Validado: M pone 5000, N suma 250 y `IS_SCORE_GREATER(1000) -> true`.

   Semántica de la prueba: **M** = `player.money = 5000` (asignar), **N** =
   `player_money_add(250)` (sumar) y `player_money_above(1000)` (¿money > 1000?
   → bool), **B** = asignar 0. El `show_help` es texto fijo; el valor real se lee
   en `RustyMod.log` (`player.money = 5000`, `player.money += 250 -> 5250`).
5. ✅ **Grupo 5 parcial — vía CHAR**: los opcodes de PLAYER (`01B1`, `017A`, `0113`)
   se ejecutaban pero no cambiaban nada en el `CRunningScript` falso. Se reutilizan
   los opcodes de CHAR ya validados con actores: `GET_PLAYER_CHAR 01F5` obtiene el
   handle del jugador y luego `GIVE_WEAPON_TO_CHAR 01B2`, `SET_CHAR_AMMO 017B` y
   `ADD_AMMO_TO_CHAR 0114` (handle + arma + cantidad).
   **Pendientes**: `SET_CURRENT_PLAYER_WEAPON 01B8` e `IS_CURRENT_PLAYER_WEAPON 02D7`
   (sus entradas en la jump table del switch no se resolvieron de forma segura;
   no se exponen para evitar crashes). Prueba: `PRUEBA-ARMAS.rscript` (G/H/J).
6. **Tipo `handle` con generación** en la gramática para que `player_char()` y
   `create_actor()` no sean simples `int`.

Antes de activar cada nativa hay que confirmar el **número y tipo de parámetros** del
handler (como se hizo con `015F`/`0160`), porque el enum del SDK solo da el nombre y
el opcode. El patrón repetible está en `docs/evidence/scm_bridge.md` y
`docs/evidence/cinematics.md`.

## 6. Riesgos conocidos

- `GET_PLAYER_CHAR 0x01F5` devuelve un handle SCM, no un puntero: pasarlo a
  `delete_actor` debe pasar por la tabla de handles registrados.
- `SET_PLAYER_CONTROL 0x01B4` puede dejar al jugador inmóvil si no se restaura;
  documentar `player_control(true)` obligatorio tras usarlo.
- Mezclar escrituras directas (`CPed+0x540`) con opcodes (`SET_PLAYER_HEALTH`) en el
  mismo frame puede producir valores distintos; elegir una vía por campo.
- Los comandos `LOCATE_PLAYER_*` son condiciones con parámetros variables; requieren
  verificación individual antes de exponerse.

## 7. Handles con generación (Fase 7, en curso)

Los handles SCM son `i32` simples: si borras un actor y el juego reutiliza su slot,
un handle viejo seguiría siendo válido y apuntaría a otra entidad. RustyScript añade
`Value::Handle(u32)` con el formato `(generación << 16) | índice`:

- `create_actor()` / `spawn_vehicle()` devuelven `Value::Handle` (no `Int`).
- `delete_actor()` / `give_weapon()` validan índice **y** generación antes de usar el
  handle SCM real; al borrar, el slot se libera y la generación sube al reutilizarlo.
- Los scripts antiguos que guardaban el handle en una variable `int` siguen funcionando
  por compatibilidad (`Value::Int` se acepta como handle legacy).
- Test: `handle_codifica_slot_y_generacion` y `handle_invalido_no_resuelve`.

## 8. Comparación de handles (2026-12-01)

`player_near`/`sphere_add`: `objetivo = sphere_add(...)` devuelve `Value::Handle`,
pero `if objetivo >= 0` comparaba contra `Value::Int` y la VM devolvía
`error[E10]: type error: comparison of incompatible types`. Corregido: `values_eq`
y `values_lt` comparan handles con enteros usando el valor empaquetado
`(generación << 16) | slot` (y `0` = inválido). También se comparan Handle↔Handle.

## 9. Validación final del ejemplo 00FE (2026-12-01)

`PRUEBA-00FE.rscript` validado en juego: NUM1 crea la esfera, NUM2 comprueba
`player_near` (equivalente a `LOCATE_CHAR_ANY_MEANS_3D 00FE`) y llama a
`sphere_remove`; el log confirma `SCM REMOVE_SPHERE(...)` y la esfera desaparece.
Tras borrar, el siguiente `sphere_add` obtiene una generación nueva (`Handle(131072)`),
lo que confirma que el handle con generación evita reutilizaciones peligrosas.
