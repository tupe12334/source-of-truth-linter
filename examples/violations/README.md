# Violating example

The following configuration is duplicated in Markdown instead of being kept in the canonical files.

## Environment variables

```dotenv
APP_ENV=development
DATABASE_URL=postgres://localhost/example
API_BASE_URL=http://localhost:3000
```

These definitions should live in `.env.example`.

## NPM scripts

```json
{
  "scripts": {
    "dev": "vite",
    "test": "cargo test"
  }
}
```

The authoritative script dictionary should live in `package.json`.
