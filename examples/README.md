# Examples

This folder demonstrates the repository contracts enforced by `source-of-truth-linter`.

## Layout

- `valid/` keeps configuration in canonical files and uses Markdown only for explanations.
- `violations/` contains Markdown examples that duplicate environment variables and NPM scripts.
- `recursive/nested/` demonstrates why `--recursive` is needed to discover nested Markdown files.

## Canonical configuration

- Environment variables belong in `.env.example`.
- NPM scripts belong in `package.json`.
- Markdown can explain or link to those files, but should not duplicate their dictionaries.

Run the current scanner against this directory with:

```bash
cargo run -- --recursive examples
```
