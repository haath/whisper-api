# Repository Guidelines

## Technical details

- Blocking I/O operations are prohibited, everything should be done through async.
- `expect()` and `unwrap()` are only allowed in tests, any other errors should be returned as a variant of the crate's error type.
- Add new variants to the crate's error enum as needed.
- When adding a new module, prefer the pattern of creating a folder with a `mod.rs` that does keeps implementations adjacent and re-exports them with `mod foo; pub use foo::*`;
- Symbols that will be useful to the entire repo shall be re-exported in the prelude. Prefer using the prelude to keep imports clean.

## Required Checks

Before considering code changes complete, run:

- `cargo +nightly fmt --all`
- `cargo clippy --workspace --all-targets --all-features -- -D warnings`
- `cargo test --workspace` (or `-p affected_package`)

Use `cargo +nightly fmt` to apply formatting when needed. The repository's
style is defined by rustfmt and Clippy; do not duplicate or reinterpret those
rules in this file.

## Agent Notes

- Keep edits scoped to the requested change.
- Keep responses brief; provide deeper explanations only when asked. Avoid snark, flattery, and sycophantic remarks.
- All placeholders in Rust MUST use the `todo!()` macro. Adding code that seems like it's ready but is not actually implemented yet is forbidden.
- Always correct me if you think that I am wrong about something.
- Always prioritize readability. Ideally, top-level public functions should look like a series of function calls without unnecessary loops and branching.
- Ask before adding new dependencies. Prefer pinning to minor-specific instead of patch-specific versions.
