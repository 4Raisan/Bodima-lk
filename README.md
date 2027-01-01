<h1 align="center">
  <picture>
    <source media="(prefers-reduced-motion: no-preference)" srcset="docs/brand/banner.svg">
    <img src="docs/brand/banner-still.svg" width="506" alt="Bodima.lk — Find a room in Sri Lanka">
  </picture>
</h1>

<p align="center">
  <a href="#run-the-api">Quick start</a> ·
  <a href="docs/README.md">Documentation</a> ·
  <a href="backend/README.md">API reference</a> ·
  <a href="#architecture">Architecture</a> ·
  <a href="CONTRIBUTING.md">Contribute</a>
</p>

Bodima.lk aims to help students and other renters in Sri Lanka compare rent, deposits and utility costs before booking a visit. Owners will manage listings and availability. Reviewers will handle verification requests and reports.

**The local Rust API** handles sign-in, session validation, MFA and sign-out. The tests and health check work without an account. The housing search interface and deployment are still planned.

## Run the API

Install [stable Rust](https://www.rust-lang.org/tools/install) with Cargo. Run the following commands from the repository root.

```sh
cd backend
cargo test --locked
cargo run --locked
```

Leave the server running and open [127.0.0.1:3001/health](http://127.0.0.1:3001/health), or run this in another terminal.

```sh
curl http://127.0.0.1:3001/health
```

Expect **`ok`**. This checks that the server is listening. It does not test the Supabase connection.

### Try authentication

For live sign-in, set `SUPABASE_URL` and `SUPABASE_PUBLISHABLE_KEY` in the server's environment before starting it. Use a development project and a publishable key. The API does not load `.env.local` automatically.

| Goal | Endpoint |
| --- | --- |
| Sign in with an email and password | `POST /auth/login` |
| Exchange a PKCE code and verifier | `POST /auth/callback` |
| Refresh the token pair | `POST /auth/refresh` |
| Look up the current user | `GET /auth/session` |
| Sign out of this session | `POST /auth/logout` |
| Set up and verify a second factor | [MFA endpoints](backend/README.md#kan-89-mfa-trial) |

The [API reference](backend/README.md) covers request fields, responses and errors. With both settings absent, a valid sign-in request returns `503`. The tests use a local stand-in for Supabase.

### Test listing features

The [image processing module](backend/src/media.rs) validates ownership and prepares photos locally. The [search comparison](docs/decisions/search-indexes.md) uses synthetic properties. Follow the [test guide](backend/tests/README.md) to run the Rust suites or repeat the SQL checks in a disposable database.

## Architecture

### Session lookup on main

The API asks Supabase Auth to validate the bearer token. It reads the role from server-controlled account metadata. A valid user can have no assigned role.

[![A client sends a bearer token to Axum. Supabase verifies the user. The API returns an identity or rejects invalid credentials.](docs/architecture/session.svg)](docs/architecture/session.svg)

[Session handler](backend/src/session.rs) · [Role rules](backend/src/roles.rs) · [Permission tests](backend/tests/permissions.rs)

### Proposed housing platform

The design connects a Next.js web app to the Rust API. PostgreSQL and PostGIS handle price and location filters. Storage keeps public listing photos separate from private verification documents.

[![Proposed Next.js client, Supabase Auth, Rust API, PostgreSQL, storage and external integrations.](docs/architecture/platform.svg)](docs/architecture/platform.svg)

Explore the [full system diagram](docs/architecture/system.svg), [integration boundaries](docs/architecture/overview.md) and [technology decisions](docs/decisions/tech-stack.md). Database access policies, privileged review and external integrations still need end-to-end verification.

## Contributing

Pick a Jira issue and confirm ownership before changing a shared interface. Follow the [contribution guide](CONTRIBUTING.md) for branch and review conventions. The [repository workflow](.github/workflows/repository.yml) checks tracked paths and environment templates. The [backend workflow](.github/workflows/backend.yml) checks Rust and API startup. The [database workflow](.github/workflows/database.yml) tests listing constraints and search results in PostGIS. See [when each check runs](docs/README.md#repository-workflow).

Keep credentials and real identity documents out of commits and test fixtures. Follow the [security guide](SECURITY.md) to report a vulnerability privately.
