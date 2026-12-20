# Contributing

Thank you for helping. Yaroo's first rule is **keep it simple**: a change
that makes Yaroo harder for a beginner to use needs a very good reason.

## Before you start

- Read [docs/PLAN.md](docs/PLAN.md) (principles and roadmap) and
  [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) (how the code fits together).
- Use the words in [docs/GLOSSARY.md](docs/GLOSSARY.md). One name per idea.
- All code, comments, documentation and commit messages are in **English**.
  Lesson content may be in any language.

## Checks

Every change must pass the same checks as CI:

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo run -- validate
```

## Style

- Logic goes in the library modules; `src/main.rs` only parses commands and prints.
- Prefer plain functions and data over traits and generics.
- Error messages say what went wrong **and what to do**.
- New dependencies need a reason in the pull request.
- When answer-checking rules change, update both `src/answer.rs` and
  `src/export/script.js`, and the table in `docs/UNIT_FORMAT.md`.

## Adding a lesson

1. Copy a file from `units/`, rename it to `<new id>.json`.
2. Follow [docs/UNIT_FORMAT.md](docs/UNIT_FORMAT.md).
3. Run `cargo run -- validate` until it reports no errors and no warnings.
