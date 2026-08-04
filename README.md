# Source-of-Truth Linter

A Rust library and CLI for enforcing canonical sources of truth across repository documentation and configuration.

See [`examples/`](examples/) for valid configuration, intentional violations, and a nested Markdown file demonstrating recursive scanning.

## Rules

All registered rules are enabled by default. New rules will also be enabled by default unless an explicit rule-selection mechanism is added later.

### `env-in-markdown`

Prevents environment-variable dictionaries or assignment blocks from being maintained in Markdown files.

- **Canonical source:** `.env.example`
- **Example violation:**

  ```markdown
  DATABASE_URL=postgres://localhost/app
  API_BASE_URL=http://localhost:3000
  ```

Markdown may still explain what variables mean or link to `.env.example`; the rule targets duplicated configuration definitions.

### `npm-scripts-in-markdown`

Prevents NPM script dictionaries from being duplicated in Markdown files.

- **Canonical source:** `package.json`
- **Example violation:**

  ```markdown
  "scripts": {
    "dev": "vite",
    "test": "cargo test"
  }
  ```

Markdown may still document how to run a script, but the authoritative script definitions belong in `package.json`.

## Scanning

- Markdown scanning is non-recursive by default.
- Pass `--recursive` to include Markdown files in nested directories:

```bash
cargo run -- --recursive
```

The library exposes the same behavior through `ScanOptions` and `markdown_files`.
