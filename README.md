# Bodima.lk

Bodima.lk is a housing search project for Sri Lanka. We want students and other
renters to see rent, deposits and utility costs before requesting a visit. Owners
will be able to manage listings and availability, and reviewers will handle
verification requests and reports.

## Project status

The local Rust API runs without a web app. See the [architecture](docs/architecture/overview.md)
and [proposed stack](docs/decisions/tech-stack.md) for the planned integrations.

## Run the API

With stable Rust installed, run these commands from the project root.

```sh
cd backend
cargo test --locked
cargo run --locked
```

Open [the health check](http://127.0.0.1:3001/health) and expect `ok`.
See the [auth guide](backend/README.md) for development settings and endpoints.
Tests use synthetic accounts and require no Supabase credentials.

## Working on Bodima

1. Pick your Jira issue and check who owns any shared files you need.
2. Follow [the contribution guide](CONTRIBUTING.md) to create a branch and open a pull request.
3. Keep credentials and real user records out of Git. See [security reporting](SECURITY.md).

GitHub Actions checks repository files, environment templates, Rust formatting,
Clippy, tests and the backend build. Deployment is still pending.
