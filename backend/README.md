# Local authentication API (KAN-87 and KAN-88)

Run `cargo run --locked` here. The server binds to 127.0.0.1:3001. Set SUPABASE_URL and SUPABASE_PUBLISHABLE_KEY in the process environment for a development project. The program does not load dotenv files. Use a publishable key starting with `sb_publishable_`. With both settings absent, health works and configured auth operations return 503. Tests start their own loopback provider.

| Request | Input | Success |
| --- | --- | --- |
| GET /health | None | 200 with plain text `ok` |
| POST /auth/login | JSON `{"email":"a@example.invalid","password":"example"}` | 200 token pair |
| POST /auth/callback | JSON with auth_code and code_verifier from the same PKCE flow | 200 token pair |
| POST /auth/refresh | JSON with refresh_token | 200 replacement pair |
| GET /auth/session | Authorization header with Bearer access token | 200 e.g. `{"id":"a","role":"owner"}` |
| POST /auth/logout | Same header | 204 for local sign-out |

Token responses contain access_token, refresh_token and expires_in (seconds). Keep these out of logs and discard both on logout. An issued access token can remain usable until expiry. The callback is an exchange endpoint. The web client still needs an allowlisted redirect, state validation and verifier storage.

Invalid credentials and expired tokens return 401. Invalid input may return 400 or 422. Back off on 429. Provider errors return 502 or 503. Auth responses disable caching.

Identity comes from the provider's user endpoint. Only server-controlled `app_metadata.bodima_role` is considered, pending team agreement. A missing or unknown role grants no permissions. The rules in roles.rs are local policy tests. They do not enforce database RLS. Before deployment, verify provisioning, cross-account denials, MFA and rate limits in an isolated environment.

See Supabase's [user validation](https://supabase.com/docs/reference/javascript/auth-getuser), [sessions](https://supabase.com/docs/guides/auth/sessions) and [PKCE flow](https://supabase.com/docs/guides/auth/sessions/pkce-flow).
