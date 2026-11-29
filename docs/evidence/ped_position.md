# Posición del jugador — `CPlaceable::GetPosition()`

**Corregido 2026-11-29 tras prueba en juego.** La ficha anterior afirmaba que
`player.x/y/z` estaban en `CPed+0x44/0x48/0x4C` basándose en un `LEA EAX,[ECX+0x44]`
de `0x404460`. En partida eso devolvía `~0` y los blips/coronas aparecían en
`(0,0,0)`. El `+0x44` pertenece a otro objeto (no a la posición del `CPed` del jugador).

## Fuente correcta: plugin-sdk

`plugin_sa/game_sa/CPlaceable.h`:

```cpp
CSimpleTransform m_placement;   // offset 0x04
CMatrixLink     *m_matrix;      // offset 0x14

inline const CVector& GetPosition() const {
    return m_matrix ? m_matrix->GetPosition() : m_placement.m_vPosn;
}
VALIDATE_OFFSET(CPlaceable, m_placement, 0x4);
VALIDATE_OFFSET(CPlaceable, m_matrix, 0x14);
```

`plugin_sa/game_sa/CMatrix.h`:

```cpp
VALIDATE_OFFSET(CMatrix, pos, 0x30);
```

`CPed` hereda `CPhysical → CEntity → CPlaceable`, así que el `CPlaceable` está en la
misma base del `CPed` devuelto por `player::get_ped()`.

| Campo | Offset | Uso |
|---|---:|---|
| `m_placement.m_vPosn` | `ped+0x04` | posición si **no** hay matriz |
| `m_matrix` | `ped+0x14` | `CMatrixLink*`; si no es null manda |
| `m_matrix->pos` | `*m_matrix + 0x30` | **posición real** (x, y, z contiguos) |

## Implementación en Rust (`src/player.rs`)

```rust
let matrix = (ped.add(0x14) as *const usize).read();
let (base, off) = if matrix es plausible {
    (matrix as *mut u8, 0x30)   // m_matrix->pos
} else {
    (ped, 0x04)                 // m_placement.m_vPosn
};
x = read_float(base, off);
y = read_float(base, off + 4);
z = read_float(base, off + 8);
```

Se valida que el puntero de matriz esté en el rango del heap del juego antes de
desreferenciarlo. `src/script/vm.rs` usa esta función para `player.x/y/z`, por lo que
`add_blip(player.x, player.y, player.z)` y `draw_corona` leen la posición **en el
momento de la llamada** (dentro del handler de la tecla), no al cargar el script.

## Verificación pendiente

Pulsar **F1** con `scripts/PRUEBA-FASE3-6.rscript`: `RustyMod.log` debe mostrar
`add_blip(x,y,z)` con coordenadas acordes a la posición del jugador (no `0,0,0`).
Una vez confirmado, marcar `player.x/y/z` como `tested = true` en `docs/natives.toml`.
