# Source-of-Truth Linter

A Rust library and CLI for enforcing canonical sources of truth across repository documentation and configuration.

See [`examples/`](examples/) for valid configuration, intentional violations, and a nested Markdown file demonstrating recursive scanning.

## Rules

All registered rules are enabled by default. New rules will also be enabled by default unless an explicit rule-selection mechanism is added later.

### `env-in-markdown`

Reports environment-variable dictionaries or assignment blocks in Markdown fenced code blocks.

- **Canonical source:** `.env.example`
- **Example violation:** a fenced environment block containing assignments such as `DATABASE_URL=...` and `API_BASE_URL=...`.

Markdown may still explain what variables mean or link to `.env.example`; the rule targets duplicated configuration definitions.

### `npm-scripts-in-markdown`

Reports NPM script dictionaries in Markdown fenced code blocks.

- **Canonical source:** `package.json`
- **Example violation:** a fenced JSON object containing a `"scripts"` dictionary.

Markdown may still document how to run a script, but the authoritative script dictionary belongs in `package.json`.

## Usage

Scan the current directory's Markdown files:

```bash
cargo run -- .
```

Scan nested directories too:

```bash
cargo run -- --recursive .
```

Scan a specific directory or Markdown file:

```bash
cargo run -- examples/valid
cargo run -- examples/violations/README.md
```

The command exits with:

- `0` when no violations are found
- `1` when one or more violations are found
- `2` when the scan cannot be started, such as an unreadable path

Example violation output:

```text
examples/violations/README.md:8: env-in-markdown: environment-variable definitions belong in .env.example
examples/violations/README.md:9: env-in-markdown: environment-variable definitions belong in .env.example
examples/violations/README.md:10: env-in-markdown: environment-variable definitions belong in .env.example
examples/violations/README.md:19: npm-scripts-in-markdown: NPM script dictionaries belong in package.json
Found 4 violation(s).
```

## Development

```bash
cargo test
cargo fmt -- --check
cargo clippy --all-targets -- -D warnings
```

## Related projects

- [moadim](https://moadim.io/) — loop engineering: build, schedule & run agent loops.
