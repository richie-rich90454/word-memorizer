# Study Modes

`word-memorizer` ships four default study modes (Classic Flashcard, Typed Production, Listening Multiple-Choice, Listening Typed) and a plugin API for adding more. Each mode is a `StudyMode` factory that builds a stateful `StudySession` driven by the frontend review loop; the UI renders only the declarative `render_schema` JSON emitted per question. This realises the Factory Method and Strategy patterns from [AGENTS.md §5.2](../../AGENTS.md).

Source: [`core/src/traits/study_mode.rs`](https://github.com/your-org/word-memorizer/blob/main/core/src/traits/study_mode.rs) (traits), [`engine/src/study_modes/`](https://github.com/your-org/word-memorizer/blob/main/engine/src/study_modes/) (implementations).

## `StudyMode` and `StudySession` traits

`StudyMode` is the factory/strategy interface for one mode. `StudySession` is the stateful handle the review loop drives. Both are object-safe so the DI container can hold `Vec<Box<dyn StudyMode>>` and command handlers can drive a `Box<dyn StudySession>` without knowing the concrete mode.

```rust
pub trait StudyMode: Send+Sync{
    fn id(&self) -> &str;
    fn display_name(&self) -> &str;
    fn create_session(&self, cards: Vec<Card>, config: ModeConfig) -> Result<Box<dyn StudySession>, CoreError>;
}
pub trait StudySession: Send+Sync{
    fn current_question(&self) -> Option<&Question>;
    fn submit(&mut self, answer: &Answer) -> Result<Feedback, CoreError>;
    fn progress(&self) -> SessionProgress;
    fn next(&mut self) -> Result<Option<&Question>, CoreError>;
}
```

`StudyMode::id` is the registry key (e.g. `"classic_flashcard"`) and is matched against `ModeConfig::mode_id` when the frontend selects a mode. `create_session` is the Factory Method (AGENTS.md §5.2) returning a mode-specific `Box<dyn StudySession>`.

## Session lifecycle

The frontend drives every session with the same protocol, regardless of mode:

1. **`current_question`** — read the next `Question` (or `None` if the session has not started/finished).
2. **`submit(answer)`** — forward the user's `Answer` (free text or chosen option index) and obtain `Feedback` (correctness, grade, XP).
3. **`progress`** — snapshot `SessionProgress { total, answered, correct }` for UI progress bars.
4. **`next`** — advance to the following question; `Ok(None)` means the session is done.

All state lives in Rust; the UI only renders the `Question` schema and forwards `Answer`s (see [Architecture Overview](../architecture/overview.md): "State belongs to Rust").

## `Question` and `render_schema`

`Question` is the declarative payload the UI renders. The `question_type` enum tags the high-level widget (`FrontText`, `Audio`, `Cloze`, `MultipleChoice`, `TypedProduction`); `render_schema` is a free-form `serde_json::Value` carrying mode-specific widget details.

```rust
pub struct Question{
    pub card_id: i64,
    pub skill: Skill,
    pub question_type: QuestionType,
    pub prompt: String,
    pub render_schema: serde_json::Value,
    pub expected_answer: Option<String>,
}
```

`render_schema` is the plugin extension point for custom UI schemas. A classic flashcard emits `{"type":"flashcard","front":"spelling","back":"definitions"}`; a listening MC emits a JSON object with `audio_url`, `choices`, and the correct index. The frontend branches on `question_type` for high-level routing and reads `render_schema` for widget-specific rendering.

## Default modes

### Classic Flashcard (`classic_flashcard`)

Shows the card spelling as the prompt; the learner flips and self-grades with a numeric answer (parsed to a 0–5 grade, defaulting to `3.0`). Renders `{"type":"flashcard","front":"spelling","back":"definitions"}`.

### Typed Production (`typed_production`)

Shows the card definition as the prompt; the learner types the spelling. The submitted text is compared to the expected spelling with `check_text_answer` (case-insensitive, trimmed). Builds `QuestionType::TypedProduction` questions.

### Listening Multiple-Choice (`listening_mc`)

Plays audio for the card; the learner picks the correct spelling from 4–6 choices. Builds `QuestionType::MultipleChoice` questions with the choice list embedded in `render_schema`.

### Listening Typed (`listening_typed`)

Plays audio; the learner types the spelling. Combines listening comprehension with typed production. Builds `QuestionType::TypedProduction` questions sourced from the audio.

## Shared helpers (`engine/src/study_modes/base.rs`)

Concrete modes share free functions so the per-mode code only contains the unique logic:

```rust
pub fn build_question(card: &Card, skill: Skill, qtype: QuestionType, prompt: String, expected: Option<String>) -> Question;
pub fn shuffle_cards(cards: Vec<Card>) -> Vec<Card>;
pub fn extract_definitions(card: &Card) -> Vec<String>;
pub fn extract_first_definition(card: &Card) -> Option<String>;
pub fn extract_examples(card: &Card) -> Vec<String>;
pub fn check_text_answer(submitted: &str, expected: &str) -> bool;
```

`shuffle_cards` is a Fisher–Yates shuffle (`rand::thread_rng`); empty or single-element inputs are returned unchanged. `check_text_answer` is the canonical case-insensitive, trimmed comparison used by `typed_production` and `listening_typed`.

## Adding a plugin study mode

Plugins extend the mode registry by implementing `StudyMode` and registering it through the `Plugin` trait (see [Plugin System](../architecture/plugin-system.md)). The new mode is appended to `ServiceContainer.study_mode_registry` and becomes selectable in the UI via its `id`. Because the frontend renders only the `render_schema`, a plugin mode can ship custom widget descriptions without touching the React code.

## Cross-links

- [Architecture Overview](../architecture/overview.md) — where study modes sit in the workspace.
- [Plugin System](../architecture/plugin-system.md) — `Plugin::provide_study_modes` extension point.
- [SM-2 SRS Engine](./srs-engine.md) — `Feedback` grades feed back into the scheduler.
- [Gamification](./gamification.md) — `Feedback::xp_earned` and `grade` drive reward rules.
