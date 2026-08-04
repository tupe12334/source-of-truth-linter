# Source-of-Truth Linter

A Rust library and CLI for enforcing canonical sources of truth across repository documentation and configuration.

## Current behavior

- All registered rules are enabled by default.
- Markdown scanning is non-recursive by default.
- Pass `--recursive` to include Markdown files in nested directories:

```bash
cargo run -- --recursive
```

The initial rule registry includes checks for environment-variable definitions and NPM script dictionaries duplicated in Markdown. Rule implementations will be added on top of this scanning foundation.
