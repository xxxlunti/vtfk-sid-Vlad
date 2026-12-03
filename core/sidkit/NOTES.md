# sidkit — ночі 5 і 6

Варіант: N = 23 (23 % 4 = 3).

## Ніч 5 — `src/logscan.rs`
- `decode_fragment` — виправлена версія з ЛР5 (рівень 1): `process(&log)`, без `.clone()`.
- `pick_longer_coordinate<'a>(a: &'a str, b: &'a str) -> &'a str` — без `'a` компілятор дає `E0106`, бо вхідних посилань два і elision не працює. `'a` не подовжує життя, а лише каже, що результат живе не довше за обидва аргументи.
- `decode_all_old` (3 зайві `.clone()` + копія вектора при виклику) → `decode_all(&[String])` через `iter().map(...).collect()`, 0 `.clone()`.

Бенчмарк (`cargo run --release --example bench_decode`, 50 000 рядків, 20 повторів):

| | до | після |
|---|---|---|
| `.clone()` у функції | 3 | 0 |
| час на прохід | ≈ 6.0 ms | ≈ 1.5 ms |

Поведінка та сама — тест `decode_all_same_as_old`.

## Ніч 6 — `src/guard.rs`
- `NodeState { Idle, Alert(u8), Locked(String) }`, `GuardNode { id, state, sensor }`, `describe` — вичерпний `match` без `_ =>`.
- `escalate()`: `Idle → Alert(10)`, `Alert(l) → Alert((l + 20).min(100))` (`saturating_add`, щоб не переповнити `u8`), `Locked` лишається `Locked` — блокування знімається лише кодом, а не підвищенням тривоги.
- `lock(code)` — переводить у `Locked(code)` з будь-якого стану.
- Демо в `main`: старт `Alert(55)` → після `escalate()` рівень 75.
- Рівень 3: `SensorReading`, `Calibration`, поле `sensor: Option<SensorReading>`, `sensor_summary` з окремим `match` на кожен рівень `Option`, без `unwrap()`. Граничні випадки: немає сенсора, немає калібрування, рівно 90.0 (не критично), `NaN`/нескінченність, некоректний `offset`.

```
cargo test
cargo run
```
