# Bodima.lk backend

[Local setup](#local-setup) · [Image processing](#listing-images) · [Test guide](tests/README.md)

## KAN-89 MFA trial

Send a bearer access token on all three requests. Use JSON for the challenge and verification bodies.

| Step | Request | Input and result |
| --- | --- | --- |
| Enroll | `POST /auth/mfa/enroll` | No body. Store the returned factor `id` and use `totp.uri` in the authenticator. |
| Challenge | `POST /auth/mfa/challenge` | Send `factor_id`. The response includes the challenge `id` and `expires_at`. |
| Verify | `POST /auth/mfa/verify` | Send `factor_id`, `challenge_id` and `code` as a six-digit string. Replace the token pair on success. |

Keep enrollment URIs private. See [Supabase TOTP](https://supabase.com/docs/guides/auth/auth-mfa/totp).

The provider is mocked in tests. Confirm privileged actions and require AAL2 on the server and in database policies before enabling them. Roles alone do not establish MFA.

## Local setup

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

## Listing images

The [media module](src/media.rs) provides Rust functions for local image processing. There is no HTTP upload route yet. Supply the authenticated actor and role alongside a listing loaded from a trusted source.

- `Listing::key` checks ownership and constructs a storage path from validated IDs.
- `Listing::prepare` accepts JPEG or PNG up to 10,000,000 bytes and 6,000 pixels per side. It applies image orientation, limits the longest edge to 1,600 pixels and re-encodes the result as JPEG without the input metadata.
- `Listing::orphan_candidates` returns unlinked object keys for inspection. It never deletes files.
