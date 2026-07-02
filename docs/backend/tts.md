# Text-to-Speech

`word-memorizer` synthesises speech through a `TtsEngine` strategy interface so the synthesis backend can be swapped at runtime. The default engine chain is the Piper IPC daemon (high-quality offline voices), the platform `tts` crate (system voices), and an in-process mock for tests and offline development. An `AudioCache` helper layer caches synthesised bytes on disk to avoid re-synthesising identical text. This realises the Strategy and Decorator patterns from [AGENTS.md §5.2](../../AGENTS.md).

Source: [`core/src/traits/tts.rs`](https://github.com/your-org/word-memorizer/blob/main/core/src/traits/tts.rs), [`engine/src/tts/`](https://github.com/your-org/word-memorizer/blob/main/engine/src/tts/).

## `TtsEngine` trait

`TtsEngine` is the strategy interface for speech synthesis. Implementations must be `Send+Sync` so they can live behind a `Box<dyn TtsEngine>` in the `ServiceContainer`.

```rust
pub trait TtsEngine: Send+Sync{
    fn id(&self) -> &str;
    fn list_voices(&self) -> Result<Vec<VoiceInfo>, CoreError>;
    fn synthesize(&self, request: &SynthesisRequest) -> Result<SynthesisResult, CoreError>;
}
```

`SynthesisRequest` carries the text, voice id, speed, and pitch; `SynthesisResult` returns the encoded audio bytes, MIME type, and duration in milliseconds.

```rust
pub struct SynthesisRequest{
    pub text: String,
    pub voice_id: String,
    pub speed: f32,
    pub pitch: f32,
}
pub struct SynthesisResult{
    pub audio_bytes: Vec<u8>,
    pub mime_type: String,
    pub duration_ms: u32,
}
```

## Default engines

### `MockTtsEngine` (`engine/src/tts/mock.rs`)

Deterministic, dependency-free engine used for tests and offline development. Exposes one voice (`mock-voice`) and returns a 12-byte fake WAV header (RIFF magic) on every `synthesize` call. The duration is approximated at `text.len()*50` ms — enough to exercise IPC, caching, and wiring without a real Piper daemon. This is the default TTS implementation wired by `ContainerBuilder` in tests.

### `SystemTtsEngine` (`engine/src/tts/system.rs`)

Strategy implementation backed by the host operating system's native speech synthesizer (macOS `say`, Windows SAPI, Linux speech-dispatcher via the `tts` crate). Currently a stub: `synthesize` returns an empty `audio_bytes` with `mime_type: "audio/L16"` and a duration of `text.len()*100` ms. Used as the fallback when the Piper IPC daemon is unavailable.

### `IpcTtsEngine` (`engine/src/tts/ipc.rs`)

Strategy implementation that talks to the Piper daemon over a Unix socket (macOS/Linux) or named pipe (Windows). Currently a stub: `synthesize` returns `CoreError::Config` so the caller can detect the unavailability and fall back. The real implementation will send a JSON request containing the text and voice id and receive the path of a synthesised audio file in response.

```rust
pub struct IpcTtsEngine{
    socket_path: String,
    voice_id: String,
}
impl TtsEngine for IpcTtsEngine{
    fn id(&self) -> &str{
        "ipc_tts"
    }
    fn synthesize(&self, _request: &SynthesisRequest) -> Result<SynthesisResult, CoreError>{
        Err(CoreError::Config("IPC TTS daemon not connected. Using fallback.".to_string()))
    }
}
```

## Piper daemon IPC protocol

The Piper daemon is a separate binary (`piper-daemon/`) that loads a voice model on startup and listens on a socket/pipe. The planned IPC protocol is JSON-over-socket:

- **Request:** `{"text":"hello","voice_id":"en_US","speed":1.0,"pitch":1.0}`
- **Response:** `{"audio_path":"/cache/abc.wav","duration_ms":1200}` or an error.

The `IpcTtsEngine` reuses a single connection for the lifetime of the app. If the daemon fails to start (binary missing, voice model not found), `ContainerBuilder` falls back to `SystemTtsEngine`. See [Piper daemon](https://github.com/your-org/word-memorizer/blob/main/piper-daemon/) source.

## `AudioCache` (`engine/src/tts/cache.rs`)

On-disk cache of synthesised audio bytes. Not a `TtsEngine` itself — it is a helper layer used by a future `CachedTtsEngine` decorator (AGENTS.md §5.2) to avoid re-synthesising identical text. Files are named `<hash>.bin` where `hash` is the 16-char hex `DefaultHasher` digest of `(text, voice_id)`.

```rust
pub struct AudioCache{
    cache_dir: PathBuf,
    max_age_days: u64,
    entries: HashMap<String, CachedAudio>,
}
impl AudioCache{
    pub fn new(cache_dir: PathBuf, max_age_days: u64) -> Self;
    pub fn cache_key(text: &str, voice_id: &str) -> String;
    pub fn get(&self, text: &str, voice_id: &str) -> Option<PathBuf>;
    pub fn store(&mut self, text: &str, voice_id: &str, audio_bytes: &[u8]) -> Result<PathBuf, CoreError>;
    pub fn evict_expired(&mut self) -> usize;
    pub fn clear(&mut self) -> Result<usize, CoreError>;
    pub fn entry_count(&self) -> usize;
}
```

`get` returns `None` for missing or expired entries (expiry is `max_age_days` from creation). `store` is idempotent: storing the same `(text, voice_id)` pair overwrites the previous entry. `evict_expired` is best-effort — file-system errors during deletion are ignored so a single missing file does not abort the sweep.

## Fallback chain

The intended fallback chain at startup is:

1. **Piper daemon** (`IpcTtsEngine`) — if `piper-daemon` binary is bundled and the voice model is present, the IPC engine is wired as the primary.
2. **System TTS** (`SystemTtsEngine`) — if the daemon is unavailable, the platform `tts` crate is used.
3. **Mock TTS** (`MockTtsEngine`) — used in tests and when neither Piper nor system TTS is available.

The current Phase wires `MockTtsEngine` by default (see [DI Container](../architecture/di-container.md) `build_container`). The real Piper daemon wiring lands in the TTS phase; until then the IPC engine signals failure via `CoreError::Config` so the fallback chain can be exercised.

## Cross-links

- [Architecture Overview](../architecture/overview.md) — `tts_engine` slot in `ServiceContainer`.
- [DI Container](../architecture/di-container.md) — `build_container` wires the TTS engine.
- [Study Modes](./study-modes.md) — Listening MC and Listening Typed modes consume TTS audio.
- [Plugin System](../architecture/plugin-system.md) — plugins provide additional `TtsEngine`s.
