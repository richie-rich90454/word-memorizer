# Contributing

Thanks for your interest in contributing to word-memorizer!

## Development Setup

1. Install Rust (latest stable).
2. Install Node.js 20+ and pnpm.
3. Install Tauri CLI: `cargo install tauri-cli`.
4. (Optional) Install Piper TTS daemon for voice synthesis.
5. Clone the repo and run `cargo test --workspace --exclude word-memorizer && pnpm install && pnpm lint`.

## Commit Policy

- **Commit as you go**: every tiny logical change is one commit.
- **Conventional Commits**: `feat(core): add SrsEngine trait`, `fix(srs): correct ease factor bound`, etc.
- **No broken builds**: every commit must pass `cargo test`, `cargo clippy`, `tsc`, and linting.
- **Rebase, don't merge**: keep linear history.

## Code Style

See [AGENTS.md](https://github.com/your-org/word-memorizer/blob/main/AGENTS.md) for the complete style guide. Key points:

- 4-space indentation, no tabs.
- No blank lines anywhere.
- Opening brace on the same line as the statement (no space before it).
- No spaces around operators (`=`, `+`, `-`, `==`).
- Mandatory semicolons.

## Testing

- 100% line + branch coverage required for all Rust code.
- TDD: write the failing test first, then implement.
- Use `proptest` for algorithmic code (SM-2, parsers).
- Mutation testing with `cargo-mutants` weekly.

## Documentation

Every public trait, struct, and module must have a corresponding `.md` file in `docs/`. Update `docs/` in the same commit as the code change.
