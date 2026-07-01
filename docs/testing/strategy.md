# Testing Strategy

`word-memorizer` holds itself to the SQLite standard from [AGENTS.md §8](../../AGENTS.md): 100% line coverage and 100% branch coverage for all Rust code, 100% type-safety in TypeScript, and a test-first (TDD) workflow on every change. Tests are inseparable from the code — no production code lands without a corresponding unit, integration, or E2E test, and the test file often grows faster than the implementation.

## Coverage requirement

- **100% line coverage and 100% branch coverage** required for all Rust code.
- **100% type-safety** in TypeScript; `strict: true` in `tsconfig.json`; no `any` unless absolutely justified and commented inline.
- Every commit must pass `cargo test`, `cargo clippy` (with `clippy::all`, `clippy::pedantic`, `clippy::nursery`), `tsc`, and linting. No broken builds land on `main`.

## TDD methodology

Every new feature starts with a failing test, then the implementation, then a refactor pass:

1. **Write the failing test** — define the behaviour contract before any production code exists.
2. **Implement** — write the minimum code to make the test pass.
3. **Refactor** — clean up while keeping the test green.

This is why Group F (the `Sm2Engine`) shipped its `proptest` + unit test suite in one commit (Task 35) before the implementation landed in the next (Task 36).

## Unit tests

Unit tests live inline as `#[cfg(test)]` modules in every `.rs` file, next to the code they exercise. There is no separate `tests/` directory for unit tests — keeping them inline makes the contract visible at the point of definition and keeps the test file growing alongside the implementation.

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
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn grade_to_quality_table(){
        assert_eq!(grade_to_quality(Grade::Forgot), 0.0);
        assert_eq!(grade_to_quality(Grade::Hard), 2.0);
        assert_eq!(grade_to_quality(Grade::Good), 4.0);
        assert_eq!(grade_to_quality(Grade::Easy), 5.0);
        assert_eq!(grade_to_quality(Grade::Perfect), 6.0);
    }
}
```

Trait objects are asserted object-safe with a compile-time `_assert_object_safe` helper, and dummy implementations (`DummySrsEngine`, `DummyPlugin`, etc.) keep unit tests free of cross-crate dependencies.

## Property-based testing

Algorithmic code uses [`proptest`](https://docs.rs/proptest) for property-based testing rather than hand-picked examples. The `Sm2Engine` ships three property tests in `engine/src/srs/sm2.rs`:

- **`jitter_bounds`** — for any `ease ∈ [1.3, 2.8]`, `reps ∈ [0, 10]`, `interval ∈ [1, 365]`, the resulting interval respects the ±10% jitter band (with a ±1 rounding tolerance). Asserts the fixed steps (`1` for `reps==0`, `6` for `reps==1`) and the jittered `round(prev × ease × jitter)` for `reps≥2`.

```rust
proptest!{
    #[test]
    fn jitter_bounds(
        ease in 1.3f64..2.8,
        reps in 0i32..10,
        interval in 1i32..365,
    ){
        let engine=Sm2Engine::new();
        let progress=make_progress(ease, interval, reps);
        let result=engine.review(&progress, Grade::Good, &context()).expect("review ok");
        if reps==0{
            prop_assert_eq!(result.interval_days, 1);
        }
        else if reps==1{
            prop_assert_eq!(result.interval_days, 6);
        }
        else{
            let raw=interval as f64 * ease;
            prop_assert!((result.interval_days as f64) >= raw * 0.9 - 1.0);
            prop_assert!((result.interval_days as f64) <= raw * 1.1 + 1.0);
        }
    }
}
```

- **`interval_progression_monotonic`** — over four consecutive `Good` reviews, the interval never shrinks below `prev × 0.9` (jitter lower bound).
- **`ease_factor_never_below_1_3`** — over a random sequence of grades, the ease factor never drops below `EASE_FLOOR` (1.3), exercising both the lapse floor and the success-branch floor.

Parsers (import formats: Anki, CSV, JSON) will receive the same treatment when they land.

## Integration tests

Integration tests live in the `tests/` folder of the relevant crate. The SM-2 engine has `engine/tests/srs_tests.rs` exercising the real `Sm2Engine` and `MockTtsEngine` both directly and through the `ServiceContainer` built via `ContainerBuilder`:

- `container_wires_sm2_and_mock_tts` — end-to-end DI wiring through the container.
- `multi_card_review_progression` — three cards each reviewed three times, asserting the `1 → 6 → round(6×2.5×jitter)` step sequence.
- `lapse_then_recovery` — a `Forgot` followed by three `Good` reviews, asserting the post-lapse ease boost (`(2.5-0.8)×1.3 = 2.21`) and the recovery interval band.

```rust
#[test]
fn container_wires_sm2_and_mock_tts(){
    let container=build_container();
    assert_eq!(container.srs_engine().initial_interval(), chrono::Duration::days(1));
    assert_eq!(container.tts_engine().id(), "mock-tts");
    let progress=make_progress(1, 2.5, 0, 0);
    let result=container.srs_engine().review(&progress, Grade::Good, &review_context()).expect("review ok");
    assert_eq!(result.interval_days, 1);
    assert_eq!(result.repetitions, 1);
}
```

## Mocking external services

External services are mocked rather than hit in tests:

- **TTS** — `MockTtsEngine` (`engine/src/tts/mock.rs`) implements `TtsEngine` returning canned `SynthesisResult`s so the DI container can be wired without a Piper daemon.
- **Dictionary** — `StubDictionaryService` / `EmptyDictionaryService` return empty results, satisfying the mandatory `dictionary_service` slot.
- **Database** — a mock/fake will be added in a future phase alongside the SQLx repository layer.

`Dummy*` trait implementations in `core`'s inline test modules keep unit tests inside `core` free of `engine` dependencies (core must not depend on engine).

## Fuzz testing

All parsers (import/export formats) will be fuzz-tested and the harnesses added to CI in a future phase. The fuzz targets will exercise the parser entry points with arbitrary byte input to catch panics and unhandled `Result`s.

## Mutation testing

[`cargo-mutants`](https://github.com/sourcefrog/cargo-mutants) is run weekly with the aim of **0 surviving mutants**. A surviving mutant indicates a test gap — either a missing assertion or an uncovered branch — and must be closed before the next weekly run. The proptest suite on `Sm2Engine` is the primary defence against mutants in the scheduler.

## Benchmarks

[`criterion`](https://docs.rs/criterion) benchmarks will measure SRS scheduling over 100k cards in a future phase, guarding against regressions in the hot review path. Benchmarks live in `benches/` of the relevant crate.

## E2E tests

Critical user paths (onboarding, a full review session) are covered by E2E tests using `tauri-driver` or Playwright in a future phase. These run against the built Tauri app and exercise the real IPC boundary between React and Rust.

## TypeScript

- `strict: true` in `tsconfig.json`; `noImplicitAny`, `strictNullChecks`, etc. all enabled.
- No `any` without an inline justification comment.
- ESLint with strict TypeScript rules enforces the style from [AGENTS.md §4.2](../../AGENTS.md).

## Current Phase 0 status

Phase 0 ships **76 tests** workspace-wide (57 in `core` + 19 in `engine`), all passing under:

```sh
cargo test --workspace --exclude word-memorizer
```

The `--exclude word-memorizer` skips the Tauri app crate whose `build.rs` cannot execute in the sandboxed environment (it requires the Tauri build script); the pure-Rust `core` and `engine` crates compile, lint, and test cleanly. This gate is the Phase 0 verification command referenced throughout the [tasks list](https://github.com/your-org/word-memorizer/blob/main/.trae/specs/lay-phase-0-foundation/tasks.md).

| Crate | Tests |
|-------|-------|
| `word-memorizer-core` | 57 |
| `word-memorizer-engine` | 19 |
| **Total** | **76** |

## Cross-links

- [SM-2 SRS Engine](../backend/srs-engine.md) — the algorithm under test.
- [DI Container](../architecture/di-container.md) — wiring tests and the `ContainerBuilder::build` validation tests.
- [Plugin System](../architecture/plugin-system.md) — `PluginManager` lifecycle tests (load, unload, candidate-file scanning).
- [Contributing](../contributing.md) — local setup and commit policy.
