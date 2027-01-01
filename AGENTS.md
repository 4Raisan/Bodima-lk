# Working in Bodima.lk

## Before editing

- Check `git status -sb` and inspect existing changes. Preserve unrelated work.
- Read the [project overview](README.md) and the relevant [component guide](docs/README.md). Compare the issue's acceptance criteria with the current implementation. Identify shared API or schema changes before editing them.
- If this checkout has `.bodima-local/AGENTS.local.md`, consult it for local planning conventions. A fresh clone needs no private files.
- For project tracking, match Jira and Notion by KAN key and release. Check both before updating either. Avoid counting a parent and its subtasks twice.

## Where changes belong

| Area | Start here | Check |
| --- | --- | --- |
| HTTP routes and configuration | [Router](backend/src/lib.rs), [settings](backend/src/config.rs) | Update the [API guide](backend/README.md) when inputs, routes or errors change. |
| Identity and permissions | [Session](backend/src/session.rs), [roles](backend/src/roles.rs), [MFA](backend/src/mfa.rs) | Cover rejected credentials and access across accounts. Derive identity from the provider and ownership from trusted records. |
| Listing images | [Media](backend/src/media.rs) | Exercise malformed, oversized and unauthorized inputs with synthetic files. |
| Search and integrity | [SQL fixtures](backend/tests/fixtures), [test guide](backend/tests/README.md) | Use a disposable database. Coordinate shared migrations with the schema owner. |
| Architecture | [Integration boundaries](docs/architecture/overview.md) | Distinguish working features from proposals and record the reasoning behind changes. |

## Verify and hand off

1. Run the [relevant checks](backend/tests/README.md). Cargo does not run the SQL scripts. State which checks used mocks and which integrations remain unverified.
2. Stage only intended paths. From the root run `git diff --cached --check` and `python .github/scripts/check_repository.py`. Inspect the staged diff for sensitive values as well.
3. Keep credentials, real identity documents, private exports and local planning notes out of Git. Never force-add ignored files. Follow [SECURITY.md](SECURITY.md) for private reporting.
4. Follow [CONTRIBUTING.md](CONTRIBUTING.md) for commits and review. Include the KAN key and test evidence. Keep timestamps accurate and record only confirmed human effort.
