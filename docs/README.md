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

[Contribution guide](../CONTRIBUTING.md) · [Agent instructions](../AGENTS.md) · [Pull request template](../.github/pull_request_template.md) · [Private security reporting](../SECURITY.md)
