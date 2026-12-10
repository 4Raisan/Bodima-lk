# Technology choices (KAN-24)

**Proposed for team review.** The December 13 PRD specifies Next.js handlers and Supabase functions. A Rust API adds another deployment and a language to maintain. Keep that change provisional until the team can run it, explain it and compare a representative search request against the PRD design.

| Component | Choice | Reason |
| --- | --- | --- |
| Web | Next.js and TypeScript | Render public listing pages on the server and type the interface with the API. |
| API | Rust, Axum and Tokio | Keep rules in one modular service with typed requests and explicit error handling. Measure memory, latency and deployment cost under the same workload before committing to it. |
| Data | Supabase PostgreSQL, PostGIS and SQL migrations | Use constraints for ownership and spatial indexes for distance queries. Evaluate SQLx after agreeing how to pass user identity to RLS. |
| Accounts and files | Supabase Auth and Storage | Reuse session handling and private buckets. Verify access with separate development accounts. |
| Matching | Python and FastAPI, optional | Isolate model dependencies. Add a service only if ranking tests show an improvement over SQL filters. |

Keep a single backend implementation during the trial. Revisit the choice if integration costs or team support outweigh measured gains.
