# Bodima.lk documentation

Start with the [quick start](../README.md#run-the-api) to run the Rust server locally. The health check works without a Supabase project.

## Working software

| I want to… | Read |
| --- | --- |
| Configure Supabase, exchange tokens or try MFA | [Backend guide](../backend/README.md) |
| Trace a session request | [Session diagram](architecture/session.svg) and [handler](../backend/src/session.rs) |
| Test permissions, listing images or database constraints | [Test guide](../backend/tests/README.md) |
| Compare rent and radius queries | [Index measurements](decisions/search-indexes.md) |

## Proposed design

The [platform overview](architecture/platform.svg) shows the intended connections between the web app, API and services. The [full diagram](architecture/system.svg) adds workflows, roles and operational controls. Check [integration dependencies](architecture/overview.md) and [technology choices](decisions/tech-stack.md) before changing a shared interface.

## Repository workflow

| Check | When it runs on PRs to main and pushes to main |
| --- | --- |
| Repository | Every change, including documentation |
| Rust checks | Every change starts the job. Known documentation-only changes skip compilation. Other changes run formatting, Clippy, tests, build and a local health check. |
| Database | SQL files or the database workflow change. The five [SQL scripts](../backend/tests/README.md#postgresql-and-postgis) run in one disposable PostGIS session. |

Run **Backend** or **Database** manually from Actions for a full check of that component. Only main saves Rust dependency caches. A newer PR update cancels older runs of these workflows for that PR.

### Release work still open

[KAN-71](https://mn4raisan.atlassian.net/browse/KAN-71) covers the remaining pipeline work. Add frontend lint, type checks, tests and build once the web app has a lockfile and scripts. Configure required checks on main before relying on merge blocking. Keep the path-filtered database workflow optional unless it reports a result on every PR.

Deployment is disabled. Once hosting, environment secrets and monitoring are ready, deploy a tested build to staging, verify health and rollback, then require approval to promote the same build to production.

[Contribution guide](../CONTRIBUTING.md) · [Agent instructions](../AGENTS.md) · [Pull request template](../.github/pull_request_template.md) · [Private security reporting](../SECURITY.md)
