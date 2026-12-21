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

## Making a release

1. Set the new `version` in `Cargo.toml` and run `cargo build` (updates
   `Cargo.lock`).
2. Add a section `## <version> — <date>` at the top of `CHANGELOG.md`. Its
   text becomes the release notes.
3. Keep the [stability promise](docs/PLAN.md#8-stability-promise-from-10):
   anything that breaks it needs a new major version.
4. Commit, wait for CI to pass on `main`, then start the release in one of
   two ways:
   - push a tag:

     ```bash
     git tag -a v<version> -m "Yaroo <version>"
     git push origin v<version>
     ```

   - or, on GitHub's website: **Releases → Draft a new release**, type the new
     tag `v<version>`, target `main`, and press **Publish release**.

The release workflow (`.github/workflows/release.yml`) then tests and builds
the program for Windows, macOS and Linux, and attaches the archives,
`SHA256SUMS.txt` and the changelog text to the release (about 10 minutes).

## Adding a lesson

1. Copy a file from `units/`, rename it to `<new id>.json`.
2. Follow [docs/UNIT_FORMAT.md](docs/UNIT_FORMAT.md).
3. Run `cargo run -- validate` until it reports no errors and no warnings.

To translate a lesson, follow section 9 of the unit format. Translations of
the samples must keep the same questions and answers as the original;
`tests/languages.rs` checks this.
