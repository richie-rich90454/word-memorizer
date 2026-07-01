# SM-2 SRS Engine

`word-memorizer` schedules card reviews with an SM-2 spaced-repetition engine. The strategy interface `SrsEngine` lives in `core` so plugins can swap schedulers at runtime via `Box<dyn SrsEngine>`; the default implementation `Sm2Engine` lives in `engine` and is the canonical scheduler wired by `ContainerBuilder`.

Source: [`core/src/traits/srs_engine.rs`](https://github.com/your-org/word-memorizer/blob/main/core/src/traits/srs_engine.rs) (trait), [`engine/src/srs/sm2.rs`](https://github.com/your-org/word-memorizer/blob/main/engine/src/srs/sm2.rs) (implementation).

## `SrsEngine` trait

The strategy interface every scheduling algorithm implements. Implementations must be `Send+Sync` so they can live behind a `Box<dyn SrsEngine>` inside the shared `ServiceContainer`. `review` returns a fresh `SkillProgress` rather than mutating in place, keeping the method side-effect free from the caller's view and trivially mockable.

```rust
pub trait SrsEngine: Send+Sync{
    fn review(&self, progress: &SkillProgress, grade: Grade, context: &ReviewContext) -> Result<SkillProgress, CoreError>;
    fn initial_interval(&self) -> chrono::Duration;
}
```

### `Grade` enum

The review quality reported by the user, mapped to a numeric SM-2 quality via `grade_to_quality`. Variants serialise as lowercase strings so they round-trip through Tauri IPC and JSON storage.

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all="lowercase")]
pub enum Grade{
    Forgot,
    Hard,
    Good,
    Easy,
    Perfect,
}
```

| Variant | Quality |
|---------|---------|
| `Forgot` | 0.0 |
| `Hard` | 2.0 |
| `Good` | 4.0 |
| `Easy` | 5.0 |
| `Perfect` | 6.0 |

### `ReviewContext`

Contextual signals influencing a single review decision.

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReviewContext{
    pub card_frequency: Option<f64>,
    pub user_proficiency_level: f64,
}
```

### `grade_to_quality`

Maps a discrete `Grade` to the numeric SM-2 quality scalar. Callers needing half-step grades (e.g. `3.5`) can interpolate between adjacent variants before invoking an engine.

```rust
pub fn grade_to_quality(g: Grade) -> f32{
    match g{
        Grade::Forgot=>0.0,
        Grade::Hard=>2.0,
        Grade::Good=>4.0,
        Grade::Easy=>5.0,
        Grade::Perfect=>6.0,
    }
}
```

## `Sm2Engine` implementation

`Sm2Engine` is a stateless SM-2 scheduler with a ±10% fuzzy-scheduling jitter and a post-lapse ease boost. It holds no state; every `review` call returns a fresh `SkillProgress` derived from the input plus the SM-2 quality mapping.

### Constants

```rust
const EASE_FLOOR: f64=1.3;
const EASE_CAP: f64=2.5;
const SECOND_INTERVAL: i32=6;
const LAPSE_BOOST: f64=1.3;
const LAPSE_EASE_DELTA: f64=-0.8;
const JITTER_LO: f64=0.9;
const JITTER_HI: f64=1.1;
const LAPSE_THRESHOLD: f32=3.0;
```

### Lapse branch (quality < 3.0)

When the grade maps to a quality below `LAPSE_THRESHOLD` (`Forgot` and `Hard` both lapse because their qualities 0.0 and 2.0 are < 3.0):

1. `repetitions` → `0`.
2. `interval_days` → `1`.
3. `ease_factor` = `(ease - 0.8)` floored at `EASE_FLOOR`, then multiplied by `LAPSE_BOOST` (1.3), then capped at `EASE_CAP` (2.5).

The post-lapse boost multiplies the (floored) ease by 1.3 so a freshly-lapsed card recovers scheduling speed faster than plain SM-2. The cap prevents the boosted ease from exceeding the default 2.5 ceiling.

```rust
if quality<LAPSE_THRESHOLD{
    next.repetitions=0;
    next.interval_days=1;
    let mut ease=progress.ease_factor+LAPSE_EASE_DELTA;
    if ease<EASE_FLOOR{
        ease=EASE_FLOOR;
    }
    ease*=LAPSE_BOOST;
    if ease>EASE_CAP{
        ease=EASE_CAP;
    }
    next.ease_factor=ease;
}
```

### Success branch (quality ≥ 3.0)

When the grade maps to a quality at or above `LAPSE_THRESHOLD` (`Good`, `Easy`, `Perfect`):

1. `repetitions` → `progress.repetitions + 1`.
2. `interval_days` computed by `compute_success_interval`:
   - `reps == 0` → `1`.
   - `reps == 1` → `SECOND_INTERVAL` (6).
   - `reps ≥ 2` → `round(prev_interval × ease × jitter)`, floored at 1.
3. `ease_factor` updated with the standard SM-2 delta `0.1 - (5 - q) * (0.08 + (5 - q) * 0.02)`, floored at `EASE_FLOOR` (1.3).

```rust
else{
    next.repetitions=progress.repetitions+1;
    next.interval_days=self.compute_success_interval(progress, rng);
    let q=quality as f64;
    let ease_delta=0.1-(5.0-q)*(0.08+(5.0-q)*0.02);
    let mut ease=progress.ease_factor+ease_delta;
    if ease<EASE_FLOOR{
        ease=EASE_FLOOR;
    }
    next.ease_factor=ease;
}
```

### Jitter (±10%)

For `reps ≥ 2`, the success interval is multiplied by a uniform jitter in `[0.9, 1.1)` so cards scheduled at the same time don't all surface on the exact same day. The result is rounded and floored at 1 day.

```rust
fn compute_success_interval<R: Rng>(&self, progress: &SkillProgress, rng: &mut R) -> i32{
    if progress.repetitions==0{
        1
    }
    else if progress.repetitions==1{
        SECOND_INTERVAL
    }
    else{
        let jitter=rng.gen_range(JITTER_LO..JITTER_HI);
        let raw=progress.interval_days as f64*progress.ease_factor*jitter;
        let rounded=raw.round() as i32;
        if rounded<1{
            1
        }
        else{
            rounded
        }
    }
}
```

### Worked example

Starting from `ease=2.5, interval=6, reps=2`, grading `Good` (q=4):

- `reps` → `3`.
- `interval` = `round(6 × 2.5 × jitter)` with `jitter ∈ [0.9, 1.1)` → `round(13.5..=16.5)` → `14..=16`.
- `ease_delta` = `0.1 - 1 × (0.08 + 0.02)` = `0.0`, so ease stays `2.5`.

Grading `Forgot` from `ease=2.5, interval=30, reps=3`:

- `reps` → `0`, `interval` → `1`.
- `ease` = `(2.5 - 0.8)` floored (no-op) → `1.7`, then `× 1.3` → `2.21`.

## Test strategy

`Sm2Engine` is covered by inline unit tests and `proptest` property tests in `engine/src/srs/sm2.rs`, plus an end-to-end integration suite in `engine/tests/srs_tests.rs`. See the [testing strategy](../testing/strategy.md) page for the full methodology.

- **Unit tests**: `forgot_resets_repetitions`, `first_review_good`, `second_review_good`, `third_review_good_uses_ease`, `ease_factor_floor`, `initial_interval_returns_one_day`, `hard_grade_lowers_ease`, `lapse_caps_ease_at_max`, `success_reps2_interval_floor_at_one`.
- **Property tests** (`proptest`):
  - `jitter_bounds` — for any `ease ∈ [1.3, 2.8]`, `reps ∈ [0, 10]`, `interval ∈ [1, 365]`, the resulting interval respects the ±10% jitter band (with a ±1 rounding tolerance).
  - `interval_progression_monotonic` — over four consecutive `Good` reviews, the interval never shrinks below `prev × 0.9`.
  - `ease_factor_never_below_1_3` — over a random sequence of grades, the ease factor never drops below `EASE_FLOOR` (1.3).
- **Integration tests**: `container_wires_sm2_and_mock_tts`, `multi_card_review_progression`, `lapse_then_recovery`.

## Usage example

```rust
use word_memorizer_core::traits::srs_engine::{Grade, ReviewContext, SrsEngine};
use word_memorizer_engine::srs::Sm2Engine;
let engine=Sm2Engine::new();
let progress=SkillProgress{
    ease_factor: 2.5,
    interval_days: 6,
    repetitions: 2,
    // ...
};
let context=ReviewContext{ card_frequency: None, user_proficiency_level: 0.5 };
let next=engine.review(&progress, Grade::Good, &context).expect("review ok");
assert_eq!(next.repetitions, 3);
assert!(next.interval_days >= 14 && next.interval_days <= 16);
```

The engine is wired into the `ServiceContainer` by `ContainerBuilder` at startup — see the [DI container](../architecture/di-container.md) docs. The trait is also the extension point for plugin-supplied schedulers: a plugin implementing `SrsEngine` can replace `Sm2Engine` via the [plugin system](../architecture/plugin-system.md).

## Cross-links

- [Architecture Overview](../architecture/overview.md) — where `Sm2Engine` sits in the crate graph.
- [DI Container](../architecture/di-container.md) — `Sm2Engine` is the canonical `srs_engine` slot.
- [Testing Strategy](../testing/strategy.md) — proptest methodology for the SM-2 algorithm.
