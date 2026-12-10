# Bodima.lk architecture proposal (KAN-24)

[Open the full diagram](system.svg) · [Technology choices](../decisions/tech-stack.md)

The diagram shows the proposed system. The current implementation covers the local API, authentication adapter and permission tests. Icons come from [Devicon](https://github.com/devicons/devicon).

| Boundary | Responsibility | Dependency |
| --- | --- | --- |
| Browser and Next.js | Public search, maps, sign-in and account screens. Keep access tokens out of URLs. | Deshan, KAN-27 and KAN-86 |
| Supabase Auth | Issue tokens and validate identities. The browser flow in the diagram is the proposed end state. The local API also exposes grant exchanges for testing without a UI. Choose one refresh owner before integration. | Sethul, KAN-28 and callback allowlist |
| Rust API | Check identity, role and resource ownership before changing listings, appointments, saved searches or reviews. Require MFA before privileged review. | Imesh, KAN-22 and API contracts |
| PostgreSQL and storage | Use user-scoped queries with RLS. Keep identity evidence in private buckets with short-lived access. Publish only approved listing media. | Sethul, KAN-25 and KAN-28 |
| External services | Keep payment credentials server-side, verify payment callbacks and deduplicate events. Queue notifications after changes commit. Restrict map keys. | Sandbox accounts and provider contracts |
| Matching | Filter in SQL first. Send only matching features to the optional Python service. Fall back to filtered results on timeout. | Approved feature set and test data |
| Hosting | Separate development, staging and production. Require passing checks and release approval before promotion. | Dulsath, KAN-66 and a staging target |

A seeker can manage their own saved searches. An owner can edit their own listings. An admin reviews reports through separate privileged actions. No public endpoint provisions admins. Database policies and provisioning remain pending schema review.
