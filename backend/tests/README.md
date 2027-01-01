# Testing Bodima.lk

## Rust checks

From `backend/`, use stable Rust with the rustfmt and Clippy components. These commands mirror the [backend workflow](../../.github/workflows/backend.yml).

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --locked
```

To run one test suite, use `cargo test --locked --test media` and substitute a target from the table.

| Target | Coverage | Separate integration check |
| --- | --- | --- |
| [auth](auth.rs) | Login, callback, token refresh, session lookup and sign-out with a loopback provider | Development project and browser redirect |
| [mfa](mfa.rs) | Enrollment, challenge, verification and rejection paths with simulated responses | Live authenticator and enforcement on privileged actions |
| [permissions](permissions.rs) | Owner and seeker rules across accounts | Database row-level security and provisioning |
| [media](media.rs) | Ownership, path validation, image limits, conversion and orphan detection | Storage policies and actual uploads |

The Rust tests need no live credentials. Use synthetic inputs and keep tokens, enrollment URIs and personal data out of test output.

## PostgreSQL and PostGIS

Run these separately from Cargo. Start a new `psql` session from `backend/tests/` connected to a **disposable database** with PostGIS available. Check the connection before running the scripts. The first script can install the extension, which persists after the temporary tables disappear.

```sql
\conninfo
```

After confirming the database, run the following in that same session. The relative paths assume the working directory above.

```sql
\set ON_ERROR_STOP on
\i fixtures/properties.sql
\i fixtures/listings.sql
\i property_checks.sql
\i search_baseline.sql
\i search_indexes.sql
```

The fixtures create 40,000 synthetic properties. The integrity checks reject unknown owners, invalid prices and duplicate amenities. The baseline stores both result sets. The final script raises an exception if either set is empty or the sorted IDs change.

Compare the two plans before and after indexing. Record data size, database version, matching rows and execution times. A different plan can be valid. Investigate unexpected results before changing the indexes. See the [recorded comparison](../../docs/decisions/search-indexes.md).

Close the session to discard the temporary tables. Use a fresh session for another run.
